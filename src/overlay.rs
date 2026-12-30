//! Mapa por cima do jogo: ao abrir o mapa do Hunt com Tab, as torres e os presentes aparecem no lugar certo.
//!
//! REGRA: nada é injetado no jogo. O processo dele nunca é aberto, a memória e os arquivos dele não são lidos,
//! e nenhuma tecla ou movimento de mouse é simulado. São só janelas transparentes do programa: o Windows informa as teclas,
//! qual janela está na frente, o tamanho dela e se o cursor está visível (o jogo só mostra o cursor com o mapa aberto).
//! Para acertar o zoom, uma foto do quadrado do mapa na tela é comparada com a imagem do mapa (encaixe.rs),
//! só ao abrir o mapa e quando a rodinha para. A foto fica na memória e não é guardada.
//! As janelas nunca recebem o foco nem o mouse: cliques e rodinha chegam ao jogo como sempre.
//!
//! PESO: tudo é desenhado pelo próprio programa, sem navegador e sem a placa de vídeo (desenho.rs). Com o mapa fechado
//! não existe imagem nenhuma na memória e esta thread dorme.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tauri::AppHandle;
use windows::Win32::Foundation::HWND;

use crate::cena::{Alvo, Cena, Certeza, Medidas, Modelo, CAMADAS, LADO, MARCAS};
use crate::desenho::{webp, Arquivos, Folha, Pintor};
use crate::encaixe::{niveis, passo_zoom, possiveis, reduzir, Achado, Foto, Giro, Lugar, Nivel, INTEIRO, NADA};
use crate::leve::{self, DispatchMessageW, GetMessageW, Msg};
use crate::pagina;

type Alca = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
struct Ponto {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Ret {
    e: i32,
    t: i32,
    d: i32,
    b: i32,
}
#[repr(C)]
struct Aparelho {
    pagina: u16,
    uso: u16,
    opcoes: u32,
    janela: Alca,
}
#[repr(C)]
struct Cursor {
    tam: u32,
    opcoes: u32,
    cursor: Alca,
    p: Ponto,
}

#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(ex: u32, classe: *const u16, nome: *const u16, estilo: u32, x: i32, y: i32, w: i32, h: i32, pai: Alca, menu: Alca, modulo: Alca, p: Alca) -> Alca;
    fn RegisterRawInputDevices(a: *const Aparelho, n: u32, tam: u32) -> i32;
    fn GetRawInputData(h: isize, comando: u32, dados: *mut c_void, tam: *mut u32, cabecalho: u32) -> u32;
    fn PostMessageW(janela: Alca, codigo: u32, w: usize, l: isize) -> i32;
    fn SetTimer(janela: Alca, id: usize, ms: u32, f: Alca) -> usize;
    fn KillTimer(janela: Alca, id: usize) -> i32;
    fn GetAsyncKeyState(tecla: i32) -> i16;
    fn GetWindowThreadProcessId(janela: Alca, pid: *mut u32) -> u32;
    fn GetClientRect(janela: Alca, r: *mut Ret) -> i32;
    fn ClientToScreen(janela: Alca, p: *mut Ponto) -> i32;
    fn GetCursorInfo(c: *mut Cursor) -> i32;
    fn SetWindowPos(janela: Alca, depois: isize, x: i32, y: i32, w: i32, h: i32, opcoes: u32) -> i32;
    fn ShowWindow(janela: Alca, modo: i32) -> i32;
    fn GetDC(janela: Alca) -> Alca;
    fn ReleaseDC(janela: Alca, dc: Alca) -> i32;
    fn GetQueueStatus(quais: u32) -> u32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: Alca) -> Alca;
    fn DeleteDC(dc: Alca) -> i32;
    fn CreateDIBSection(dc: Alca, info: *const [u32; 10], uso: u32, bits: *mut *mut u8, secao: Alca, inicio: u32) -> Alca;
    fn SelectObject(dc: Alca, o: Alca) -> Alca;
    fn DeleteObject(o: Alca) -> i32;
    fn SetStretchBltMode(dc: Alca, modo: i32) -> i32;
    fn StretchBlt(para: Alca, x: i32, y: i32, w: i32, h: i32, de: Alca, dx: i32, dy: i32, dw: i32, dh: i32, op: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThread() -> Alca;
    fn SetThreadPriority(h: Alca, p: i32) -> i32;
}

const WM_INPUT: u32 = 0xFF;
const WM_TIMER: u32 = 0x113;
const FRENTE_MUDOU: u32 = 0x8001;
const CONFERIDO: u32 = 0x8002;
const MODELO_NOVO: u32 = 0x8003;
const TAB: u16 = 0x09;
const ESC: u16 = 0x1B;
const R: u16 = 0x52;
const ALT: i32 = 0x12;
const WIN_E: i32 = 0x5B;
const WIN_D: i32 = 0x5C;

/// Janela invisível que recebe os avisos desta thread.
static CAIXA: AtomicIsize = AtomicIsize::new(0);
/// Falso enquanto há atualização obrigatória pendente.
static LIGADO: AtomicBool = AtomicBool::new(true);

fn apertada(tecla: i32) -> bool {
    unsafe { GetAsyncKeyState(tecla) < 0 }
}
/// Nas provas, o mouse vem de quem está provando: (à vista, posição).
#[cfg(feature = "prova")]
static CURSOR: Mutex<(bool, Ponto)> = Mutex::new((false, Ponto { x: 0, y: 0 }));
#[cfg(feature = "prova")]
fn cursor() -> (bool, Ponto) {
    *CURSOR.lock().unwrap()
}
#[cfg(not(feature = "prova"))]
fn cursor() -> (bool, Ponto) {
    unsafe {
        let mut c: Cursor = std::mem::zeroed();
        c.tam = std::mem::size_of::<Cursor>() as u32;
        GetCursorInfo(&mut c);
        (c.opcoes & 1 != 0, c.p)
    }
}
/// Última janela conferida: (janela, pid, é o Hunt).
static VISTA: Mutex<(isize, u32, bool)> = Mutex::new((0, 0, false));
/// A janela do Hunt, se ela estiver na frente, e o número do processo. O nome vem da lista de programas do
/// Windows (a do Gerenciador de Tarefas): o processo do jogo não é aberto.
fn jogo() -> Option<(Alca, u32)> {
    let (j, mut pid) = (leve::na_frente(), 0);
    unsafe { GetWindowThreadProcessId(j, &mut pid) };
    let mut v = VISTA.lock().ok()?;
    if j.is_null() || pid == 0 {
        return None;
    }
    if (v.0, v.1) != (j as isize, pid) {
        *v = (j as isize, pid, leve::nome_do_programa(pid) == "huntgame.exe");
    }
    v.2.then_some((j, pid))
}
/// O jogo desenha a interface numa área 16:9 no meio da janela: em telas mais largas sobra dos lados,
/// em telas mais altas sobra em cima e embaixo.
fn area_16_9(e: i32, t: i32, w: i32, h: i32) -> Ret {
    let (lw, lh) = if w * 9 >= h * 16 { ((h as f64 * 16.0 / 9.0).round() as i32, h) } else { (w, (w as f64 * 9.0 / 16.0).round() as i32) };
    let (x, y) = (e + (w - lw) / 2, t + (h - lh) / 2);
    Ret { e: x, t: y, d: x + lw, b: y + lh }
}
fn interface_do_jogo(j: Alca) -> Option<Ret> {
    let (mut r, mut p) = (Ret::default(), Ponto::default());
    unsafe {
        GetClientRect(j, &mut r);
        ClientToScreen(j, &mut p);
    }
    (r.d > 300 && r.b > 200).then(|| area_16_9(p.x, p.y, r.d, r.b))
}
/// O quadrado do mapa na tela, em tons de cinza e com FOTO x FOTO pontos.
fn fotografar(a: Ret) -> Option<Vec<u8>> {
    const FOTO: i32 = crate::encaixe::FOTO as i32;
    let u = (a.b - a.t) as f64 / 1440.0; // mesmas medidas de cena.rs
    let p = |v: f64| (v * u).round() as i32;
    let (x, y, l) = (a.e + p(789.22), a.t + p(199.88), p(983.95));
    unsafe {
        let nulo = std::ptr::null_mut();
        // o Windows não monta a imagem de uma área invisível: nas provas, a foto é da janela do jogo de mentira
        #[cfg(feature = "prova")]
        let nulo2 = leve::na_frente();
        #[cfg(not(feature = "prova"))]
        let nulo2 = nulo;
        let tela = GetDC(nulo2);
        let dc = CreateCompatibleDC(tela);
        // BITMAPINFOHEADER: 32 bits por ponto, de cima para baixo
        let info = [40u32, FOTO as u32, -FOTO as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0];
        let mut bits: *mut u8 = std::ptr::null_mut();
        let b = CreateDIBSection(dc, &info, 0, &mut bits, nulo, 0);
        let mut foto = None;
        if !b.is_null() && !bits.is_null() {
            let antes = SelectObject(dc, b);
            SetStretchBltMode(dc, 4); // HALFTONE: média dos pontos ao reduzir
            if StretchBlt(dc, 0, 0, FOTO, FOTO, tela, x, y, l, l, 0x00CC_0020) != 0 {
                let v = std::slice::from_raw_parts(bits, (FOTO * FOTO * 4) as usize);
                foto = Some(v.chunks_exact(4).map(|c| ((c[0] as u32 * 29 + c[1] as u32 * 150 + c[2] as u32 * 77) >> 8) as u8).collect());
            }
            SelectObject(dc, antes);
            DeleteObject(b);
        }
        DeleteDC(dc);
        ReleaseDC(nulo2, tela);
        foto
    }
}
fn ouvir(uso: u16, ligar: bool, caixa: Alca) {
    // INPUTSINK: recebe sem foco e sem tirar nada do jogo; REMOVE: para de receber
    let a = Aparelho { pagina: 1, uso, opcoes: if ligar { 0x100 } else { 1 }, janela: if ligar { caixa } else { std::ptr::null_mut() } };
    unsafe { RegisterRawInputDevices(&a, 1, std::mem::size_of::<Aparelho>() as u32) };
}

#[derive(Clone, Copy, PartialEq)]
enum Estado {
    Fechado,
    /// Tab apertado: espera o jogo mostrar o cursor.
    Abrindo(Instant),
    Aberto,
    /// Saiu do jogo com o mapa aberto (Alt+Tab).
    Fora,
    /// Voltou ao jogo: confere se o mapa continua aberto.
    Voltando(Instant),
}

/// Último mapa que a janela principal mandou, à espera de ser usado.
static MODELO: Mutex<Option<Modelo>> = Mutex::new(None);

/// O progresso, os filtros e os textos da janela principal. Chega a cada mudança feita nela.
#[tauri::command]
pub fn mapa_estado(app: AppHandle, dados: Value) {
    let Some(m) = Modelo::ler(&dados) else { return };
    if let Ok(mut g) = MODELO.lock() {
        *g = Some(m);
    }
    avisar_caixa(MODELO_NOVO);
    pagina::pronta(&app);
}
fn avisar_caixa(codigo: u32) {
    let c = CAIXA.load(Ordering::Relaxed);
    if c != 0 {
        unsafe { PostMessageW(c as Alca, codigo, 0, 0) };
    }
}

// ---------- que mapa está na tela e em que lugar ----------

/// O mapa arrastado: de onde o mouse saiu, onde o mapa estava e se ele anda mesmo junto.
#[derive(Clone, Copy)]
struct Puxa {
    de: (f64, f64),
    ali: Lugar,
    segue: bool,
    fim: Option<(f64, f64)>,
}
fn puxado(e: Lugar, de: (f64, f64), x: f64, y: f64) -> Lugar {
    let lim = |v: f64| 0f64.min((1.0 - e.z).max(v));
    Lugar { z: e.z, x: lim(e.x + x - de.0), y: lim(e.y + y - de.1) }
}
/// Tudo o que é preciso para conferir uma foto fora da thread do mapa.
struct Caso {
    foto: Vec<u8>,
    /// Mouse na hora da foto, em fração do quadrado.
    mouse: (f64, f64),
    parou: bool,
    vez: u32,
    n: u32,
    visto: bool,
    /// Mapa a comparar primeiro.
    mapa: usize,
    lugar: Lugar,
    perdido: bool,
    certo: Lugar,
    giros: Vec<Giro>,
    puxa: Option<Puxa>,
    /// Pontos e dica nossos que saíram na foto: não contam.
    cobertos: Vec<(f64, f64)>,
    dica: Option<[f64; 4]>,
    procurou: u32,
    fotos: u32,
    /// Ninguém mexeu no mapa desde que ele abriu.
    intacto: bool,
    /// Arquivo de cada mapa.
    arquivos: Vec<String>,
}
enum Veredito {
    /// Não deu para decidir com esta foto.
    Nada,
    /// Mapa ainda aparecendo: espera a próxima foto.
    Espera,
    NaoAchou,
    Achou { mapa: usize, lugar: Lugar, bruto: Lugar },
}
struct Resposta {
    vez: u32,
    n: u32,
    parou: bool,
    mouse: (f64, f64),
    procurou: u32,
    v: Veredito,
}
/// Abertura do mapa e número do último giro ou arrasto: se mudarem, a conferência em andamento para.
static VEZ: Mutex<(u32, u32)> = Mutex::new((0, 0));

/// Comparando com a imagem de cada mapa, o certo dá nota de 0,35 a 0,75; os outros, ou uma tela sem mapa, no máximo 0,14.
const RECONHECE: f64 = 0.25;
const BOM: f64 = 0.35;

/// Imagens dos mapas para comparar. As reduzidas (512) ficam na memória, menos de 3 MB ao todo; a grande só existe com zoom
/// e o mapa aberto.
struct Imagens {
    arquivos: Arquivos,
    pequenas: Vec<Option<Arc<Vec<Nivel>>>>,
    grande: Option<(usize, Arc<Vec<Nivel>>)>,
}
impl Imagens {
    fn cinza(&self, nome: &str) -> Option<(Vec<f32>, usize)> {
        let (w, _, n, d) = webp(&(self.arquivos)(nome)?)?;
        Some((d.chunks_exact(n).map(|p| ((p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) as f32) / 256.0).collect(), w as usize))
    }
    /// Imagem do mapa k boa para o zoom z.
    fn de(&mut self, k: usize, z: f64, nomes: &[String]) -> Option<Arc<Vec<Nivel>>> {
        self.pequenas.resize_with(nomes.len(), || None);
        if self.pequenas[k].is_none() {
            let (g, l) = self.cinza(&nomes[k])?;
            self.pequenas[k] = Some(Arc::new(niveis(reduzir(&g, l, l / 512), 512)));
        }
        let p = self.pequenas[k].clone()?;
        if z <= crate::encaixe::alcance(&p) {
            return Some(p);
        }
        if self.grande.as_ref().is_none_or(|g| g.0 != k) {
            self.grande = None;
            let (g, l) = self.cinza(&nomes[k])?;
            self.grande = Some((k, Arc::new(niveis(g, l))));
        }
        self.grande.as_ref().map(|g| g.1.clone())
    }
}

/// Descobre, pela foto, qual mapa está na tela e o lugar exato dele.
fn conferir(c: &Caso, im: &mut Imagens, procurou: &mut u32) -> Veredito {
    // já mexeu de novo ou fechou: esta foto não serve
    let para = || VEZ.lock().map_or(true, |v| v.0 != c.vez || (v.1 != 0 && v.1 != c.n));
    let foto = Foto::nova(&c.foto);
    let tapado = |x: f64, y: f64| c.cobertos.iter().any(|a| (a.0 - x).abs() < 0.024 && (a.1 - y).abs() < 0.024) || c.dica.is_some_and(|d| x > d[0] && x < d[2] && y > d[1] && y < d[3]);
    let maior = |ps: &[Lugar]| ps.iter().map(|p| p.z).fold(1.0, f64::max);
    let mut k = c.mapa;
    let mut encaixar = |im: &mut Imagens, k: usize, ps: &[Lugar], raio: f64| -> Achado { im.de(k, maior(ps), &c.arquivos).map_or(NADA, |ns| foto.encaixar(&ns, ps, raio, &tapado, &para)) };
    // outro mapa que combine melhor com a foto do que o selecionado
    let outro = |im: &mut Imagens, k: usize, ps: &[Lugar], raio: f64, e: &mut dyn FnMut(&mut Imagens, usize, &[Lugar], f64) -> Achado| -> Option<(usize, Achado)> {
        let mut melhor: Option<(usize, Achado)> = None;
        for o in (0..c.arquivos.len()).filter(|o| *o != k) {
            if para() {
                return None;
            }
            let a = e(im, o, ps, raio);
            if a.nota > melhor.map_or(RECONHECE, |m| m.1.nota) {
                melhor = Some((o, a));
            }
        }
        melhor
    };
    let mut v = possiveis(c.certo, &c.giros);
    let aqui = c.puxa.and_then(|p| p.fim).unwrap_or(c.mouse);
    // depois de arrastar: o mapa andou junto com o mouse, ou o jogo não contou o arrasto
    if let Some(p) = c.puxa {
        let andados: Vec<Lugar> = v.iter().map(|e| puxado(*e, p.de, aqui.0, aqui.1)).collect();
        v.extend(andados);
        if p.segue {
            v.push(puxado(p.ali, p.de, aqui.0, aqui.1));
        }
    }
    v.push(INTEIRO);
    if !c.visto && encaixar(im, k, &v, 0.01).nota < RECONHECE {
        if para() {
            return Veredito::Nada;
        }
        match outro(im, k, &[INTEIRO, c.certo], 0.01, &mut encaixar) {
            Some((o, _)) => k = o,
            // a primeira foto pode pegar o mapa ainda aparecendo: espera a segunda, com os pontos escondidos
            None if c.fotos < 2 && c.intacto => return Veredito::Espera,
            None => {}
        }
    }
    let mut zooms: Vec<Lugar> = Vec::new();
    for e in &v {
        if !zooms.iter().any(|z| (z.z - e.z).abs() < 5e-5) {
            zooms.push(*e);
        }
    }
    // quase sempre a conta já está certa: olha primeiro só os zooms vizinhos dela, que é bem mais leve
    let provaveis: Vec<Lugar> = v.iter().copied().filter(|e| (e.z / c.lugar.z - 1.0).abs() < 0.03).collect();
    let mut m = if c.perdido || provaveis.is_empty() { NADA } else { encaixar(im, k, &provaveis, 0.06) };
    if m.nota < BOM && !c.perdido && provaveis.len() < v.len() {
        m = encaixar(im, k, &v, 0.06);
    }
    if para() || (m.nota < BOM && !c.parou) {
        return Veredito::Nada; // com o mouse andando a foto pode falhar: decide quando ele parar
    }
    // zoom conhecido e lugar não: "centralizar no jogador", ou um arrasto que o jogo contou pela metade
    if m.nota < BOM && (c.perdido || !c.giros.is_empty() || c.puxa.is_some()) && zooms.len() < 12 {
        m = encaixar(im, k, &zooms, f64::INFINITY);
    }
    // programa aberto com o mapa já aproximado: procura em todos os zooms que a rodinha alcança; duas vezes por abertura, no máximo
    if m.nota < BOM && *procurou < 2 && !para() {
        *procurou += 1;
        let todos: Vec<Lugar> = (0..16).flat_map(|i| (0..12).map(move |j| 1.1f64.powi(i) * 0.9f64.powi(j))).filter(|z| (1.0..2.6).contains(z)).map(|z| Lugar { z, x: 0.0, y: 0.0 }).collect();
        let mut l = encaixar(im, k, &todos, f64::INFINITY);
        if !c.visto && l.nota < RECONHECE {
            if let Some((o, a)) = outro(im, k, &todos, f64::INFINITY, &mut encaixar) {
                (k, l) = (o, a);
            }
        }
        // há zooms quase iguais (1,464 e 1,471): decide entre os vizinhos com a busca fina
        let lz = l.l;
        let perto: Vec<Lugar> = todos.iter().filter(|a| (a.z / lz.z - 1.0).abs() < 0.02).map(|a| Lugar { z: a.z, x: 0.5 - (0.5 - lz.x) * a.z / lz.z, y: 0.5 - (0.5 - lz.y) * a.z / lz.z }).collect();
        m = encaixar(im, k, &perto, 0.03);
    }
    if para() {
        return Veredito::Nada;
    }
    if m.nota < BOM {
        return Veredito::NaoAchou;
    }
    // a foto diz o que o jogo contou; com isso a conta dá a posição exata, sem o arredondamento da foto
    let (mut perto, mut exato, b) = (0.9 / 984.0, None, m.l);
    for e in &v {
        let d = (e.x - b.x).abs().max((e.y - b.y).abs());
        if (e.z - b.z).abs() < 1e-6 && d < perto {
            (perto, exato) = (d, Some(*e));
        }
    }
    // encostado numa borda do mapa, a posição também é exata
    let b1 = 1.0 / 984.0;
    let borda = |v: f64| if v > -b1 { 0.0 } else if v < 1.0 - b.z + b1 { 1.0 - b.z } else { v };
    Veredito::Achou { mapa: k, lugar: exato.unwrap_or(Lugar { z: b.z, x: borda(b.x), y: borda(b.y) }), bruto: b }
}

/// Janela transparente, sem foco e sem mouse, por cima do jogo. Só guarda memória enquanto está à vista.
struct Janela {
    h: Alca,
    a_vista: bool,
}
impl Janela {
    fn nova() -> Janela {
        let nulo = std::ptr::null_mut();
        let classe: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // LAYERED | TRANSPARENT | NOACTIVATE | TOOLWINDOW | TOPMOST: nunca recebe o foco nem aparece no Alt+Tab
        let h = unsafe { CreateWindowExW(0x0808_00A8, classe.as_ptr(), std::ptr::null(), 0x8000_0000, 0, 0, 0, 0, nulo, nulo, nulo, nulo) };
        Janela { h, a_vista: false }
    }
    fn pintar(&mut self, f: &Folha, x: i32, y: i32) {
        f.mostrar(HWND(self.h), x, y);
        if !self.a_vista {
            self.a_vista = true;
            // por cima de tudo, sem ativar e sem mexer no tamanho
            unsafe { SetWindowPos(self.h, -1, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010 | 0x0040) };
        }
    }
    fn esconder(&mut self) {
        if std::mem::take(&mut self.a_vista) {
            unsafe { ShowWindow(self.h, 0) };
        }
    }
}

struct Mapa {
    app: AppHandle,
    caixa: Alca,
    estado: Estado,
    tab: bool,
    r: bool,
    area: Ret,
    mouse: Ponto,
    pid: u32,
    inicio: Instant,
    /// Giros e arrastos até agora: só vale a foto tirada depois do último.
    passos: u32,
    /// Onde o botão esquerdo foi apertado, enquanto está apertado.
    aperto: Option<Ponto>,
    /// Onde o botão direito foi apertado.
    direito: Option<Ponto>,
    aspas: bool,
    arrasto: bool,
    avisou: Instant,
    foto_ja: Option<Instant>,
    foto_em: Option<Instant>,
    /// Ao abrir, a primeira foto pode pegar o mapa ainda aparecendo.
    outra_foto: bool,

    // ---- desenho ----
    janelas: [Janela; 3], // mapa, painel e dica
    pintor: Option<Pintor>,
    folhas: [Option<Folha>; 2],
    cena: Option<Cena>,
    /// O que precisa ser desenhado de novo: mapa, painel e dica.
    sujo: [bool; 3],
    /// Falso quando a tela não é o mapa do jogo.
    a_vista: bool,
    dica: Option<[f64; 4]>,

    // ---- lugar do mapa ----
    vez: u32,
    ultimo: u32,
    t_ultimo: f64,
    no_abrir: u32,
    visto: bool,
    /// Mapa que o jogo mostra; a pessoa pode escolher outro no painel.
    real: Option<usize>,
    fotos: u32,
    procurou: u32,
    certo: Lugar,
    lugar: Lugar,
    certeza: Certeza,
    giros: Vec<Giro>,
    puxa: Option<Puxa>,
    casos: Sender<Option<Caso>>,
    respostas: Receiver<Resposta>,
}

impl Mapa {
    fn pedir_foto(&mut self, ms: u64) {
        self.foto_em = Some(Instant::now() + Duration::from_millis(ms));
    }
    fn relogio(&self, ms: u32) {
        unsafe {
            if ms > 0 {
                SetTimer(self.caixa, 1, ms, std::ptr::null_mut());
            } else {
                KillTimer(self.caixa, 1);
            }
        }
    }
    /// Posição do mouse a partir do canto da área do jogo.
    fn local(&self, p: Ponto) -> (i32, i32) {
        (p.x - self.area.e, p.y - self.area.t)
    }
    fn marcar_vez(&self, vez: u32) {
        if let Ok(mut v) = VEZ.lock() {
            *v = (vez, self.ultimo);
        }
    }
    fn mostrar(&mut self, j: Alca, pid: u32) {
        let (Some(a), Some(m)) = (interface_do_jogo(j), MODELO.lock().ok().and_then(|m| m.clone())) else { return self.fechar() };
        if pid != self.pid {
            self.pid = pid; // jogo aberto de novo: o zoom dele começa do zero
            (self.certo, self.lugar, self.certeza) = (INTEIRO, INTEIRO, Certeza::Sei);
            (self.giros, self.puxa) = (Vec::new(), None);
        }
        if self.pintor.is_none() {
            self.pintor = Pintor::novo(arquivos(&self.app), &MARCAS).ok();
        }
        self.area = a;
        self.estado = Estado::Aberto;
        self.mouse = Ponto { x: i32::MIN, y: 0 };
        self.aperto = None;
        self.foto_ja = None;
        self.vez += 1;
        (self.visto, self.real, self.fotos, self.procurou) = (false, None, 0, 0);
        self.no_abrir = self.ultimo;
        self.puxa = None;
        if self.certeza == Certeza::Espera {
            self.certeza = Certeza::Sei;
        }
        self.marcar_vez(self.vez);
        let med = Medidas::novas(a.b - a.t);
        let folha = |c: crate::desenho::Caixa| Folha::nova((c.x + c.w).ceil() as i32 - c.x.floor() as i32, (c.y + c.h).ceil() as i32 - c.y.floor() as i32);
        self.folhas = [folha(med.mapa), folha(med.painel())];
        self.cena = Some(Cena::nova(m, a.b - a.t));
        self.a_vista = true;
        self.sujo = [true; 3];
        ouvir(2, true, self.caixa);
        self.relogio(25);
        self.pedir_foto(200);
        self.outra_foto = true;
    }
    fn esconder(&mut self) {
        if self.estado == Estado::Aberto {
            ouvir(2, false, self.caixa);
            self.janelas.iter_mut().for_each(Janela::esconder);
            self.marcar_vez(0);
            // nada de imagem na memória com o mapa fechado
            (self.cena, self.folhas, self.pintor, self.dica) = (None, [None, None], None, None);
            let _ = self.casos.send(None);
        }
        leve::mapa_aberto(false);
        self.relogio(0);
    }
    fn fechar(&mut self) {
        self.esconder();
        self.estado = Estado::Fechado;
    }

    // ---------- desenho ----------
    fn posicionar(&mut self) {
        if let Some(c) = &mut self.cena {
            if (c.lugar, c.certeza) != (self.lugar, self.certeza) {
                if c.menu.is_some() && (c.lugar.z != self.lugar.z || self.certeza != Certeza::Sei) {
                    (c.menu, c.sobre) = (None, None); // o mapa mudou de lugar embaixo do menu
                    self.sujo[2] = true;
                }
                (c.lugar, c.certeza) = (self.lugar, self.certeza);
                self.sujo[0] = true;
            }
        }
    }
    /// Desenha o que mudou. Chamado quando não há mais nenhum aviso do Windows esperando.
    fn pintar(&mut self) {
        let (Some(c), Some(p)) = (&self.cena, &mut self.pintor) else { return };
        if !self.a_vista {
            return self.janelas.iter_mut().for_each(Janela::esconder);
        }
        let sujo = std::mem::take(&mut self.sujo);
        let em = |q: crate::desenho::Caixa| (self.area.e + q.x.floor() as i32, self.area.t + q.y.floor() as i32);
        for (i, q) in [c.med.mapa, c.med.painel()].into_iter().enumerate() {
            if let (true, Some(f)) = (sujo[i], &self.folhas[i]) {
                if (if i == 0 { c.desenhar_mapa(p, f) } else { c.desenhar_painel(p, f) }).is_ok() {
                    let (x, y) = em(q);
                    self.janelas[i].pintar(f, x, y);
                }
            }
        }
        if sujo[2] {
            match if c.menu.is_some() { c.desenhar_menu(p) } else { c.desenhar_dica(p) } {
                Some((q, f)) => {
                    let (x, y) = em(q);
                    self.janelas[2].pintar(&f, x, y);
                    let ((a, b), (d, e)) = (c.fracao(q.x as f64 - 4.0, q.y as f64 - 4.0), c.fracao((q.x + q.w) as f64 + 4.0, (q.y + q.h) as f64 + 4.0));
                    self.dica = Some([a, b, d, e]);
                }
                None => {
                    self.janelas[2].esconder();
                    self.dica = None;
                }
            }
        }
    }
    fn apontar(&mut self, onde: Option<(i32, i32)>) {
        let Some(c) = &mut self.cena else { return };
        let novo = onde.and_then(|(x, y)| c.alvo(x as f32 + 0.5, y as f32 + 0.5));
        if novo == c.sobre {
            return;
        }
        let painel = |a: &Option<Alvo>| matches!(a, Some(Alvo::Tipo(_) | Alvo::Mapa(_) | Alvo::Limpar));
        let mapa = |a: &Option<Alvo>| matches!(a, Some(Alvo::Ponto(..) | Alvo::Marca(_)));
        self.sujo[0] |= mapa(&novo) || mapa(&c.sobre);
        self.sujo[1] |= painel(&novo) || painel(&c.sobre);
        self.sujo[2] = true;
        c.sobre = novo;
    }
    /// Guarda uma mudança feita no jogo: a janela principal faz a mesma; se ela estiver dormindo, vai direto para o arquivo.
    fn mudou(&self, oque: &str, dados: Value) {
        let Some(c) = &self.cena else { return };
        if let Ok(mut m) = MODELO.lock() {
            *m = Some(c.m.clone());
        }
        pagina::avisar(&self.app, oque, dados, &c.m);
    }
    fn trocar_mapa(&mut self, k: usize) {
        let Some(c) = &mut self.cena else { return };
        if c.m.atual != k {
            (c.m.atual, c.sobre, c.menu) = (k, None, None);
            self.sujo = [true; 3];
            let chave = c.mapa().chave.clone();
            self.mudou("mapa-troca", json!({ "mapa": chave }));
        }
    }
    fn clicar(&mut self, x: i32, y: i32) {
        let agora = self.certeza == Certeza::Sei;
        let Some(c) = &mut self.cena else { return };
        if !self.a_vista {
            return;
        }
        let chave = c.mapa().chave.clone();
        // com o menu aberto, o clique escolhe o marcador ou só fecha o menu
        if let Some(n) = c.menu {
            let t = match c.alvo(x as f32 + 0.5, y as f32 + 0.5) {
                Some(Alvo::Opcao(t)) => Some(t),
                _ if n.caixa.tem(x as f32 + 0.5, y as f32 + 0.5) => return, // entre um ícone e outro
                _ => None,
            };
            (c.menu, c.sobre) = (None, None);
            self.sujo = [true; 3];
            if let Some(t) = t {
                c.mapa_mut().marcas.push((t, n.no.0, n.no.1));
                self.mudou("mapa-poe", json!({ "mapa": chave, "m": [MARCAS[t], n.no.0, n.no.1] }));
            }
            return self.apontar(Some((x, y)));
        }
        let aviso = match c.alvo(x as f32 + 0.5, y as f32 + 0.5) {
            None => {
                // sem saber o lugar do mapa, não coloca
                let (Some(t), true, Some((mx, my))) = (c.na_mao, agora, c.no_mapa(x as f64 + 0.5, y as f64 + 0.5)) else { return };
                c.mapa_mut().marcas.push((t, mx, my));
                Some(("mapa-poe", json!({ "mapa": chave, "m": [MARCAS[t], mx, my] })))
            }
            Some(Alvo::Tipo(i)) => {
                c.na_mao = (c.na_mao != Some(i)).then_some(i);
                None
            }
            Some(Alvo::Marca(i)) => {
                c.mapa_mut().marcas.remove(i);
                Some(("mapa-tira", json!({ "mapa": chave, "i": i })))
            }
            Some(Alvo::Limpar) => return self.limpar(),
            Some(Alvo::Opcao(_)) => return,
            Some(Alvo::Mapa(k)) => return self.trocar_mapa(k),
            Some(Alvo::Ponto(k, i)) => {
                let v = &mut c.mapa_mut().feitos[k];
                match v.iter().position(|n| *n == i) {
                    Some(p) => {
                        v.remove(p);
                    }
                    None => v.push(i),
                }
                Some(("mapa-marca", json!({ "mapa": chave, "c": CAMADAS[k], "i": i })))
            }
        };
        self.sujo = [true; 3];
        c.sobre = None;
        if let Some((oque, dados)) = aviso {
            self.mudou(oque, dados);
        }
        self.apontar(Some((x, y)));
    }

    /// Resetar o mapa: pelo botão do painel ou pela tecla abaixo do Esc.
    fn limpar(&mut self) {
        let Some(c) = self.cena.as_mut().filter(|_| self.a_vista) else { return };
        // como na janela principal: só o que está à vista
        let f = c.m.filtros;
        let m = c.mapa_mut();
        (0..2).filter(|k| f[*k]).for_each(|k| m.feitos[k].clear());
        m.marcas.clear();
        let chave = m.chave.clone();
        (c.sobre, c.menu) = (None, None);
        self.sujo = [true; 3];
        self.mudou("mapa-limpa", json!({ "mapa": chave }));
        self.mouse = Ponto { x: i32::MIN, y: 0 }; // confere de novo o que está sob o mouse
    }
    /// A tecla abaixo do Esc (aspas no teclado brasileiro), com o mapa aberto.
    fn tecla_limpar(&mut self, baixo: bool) {
        let nova = baixo && !self.aspas;
        self.aspas = baixo;
        if nova && self.estado == Estado::Aberto && !apertada(ALT) && !apertada(WIN_E) && !apertada(WIN_D) {
            self.limpar();
        }
    }
    fn fechar_menu(&mut self) {
        if let Some(c) = self.cena.as_mut().filter(|c| c.menu.is_some()) {
            (c.menu, c.sobre) = (None, None);
            self.sujo = [true; 3];
        }
    }
    /// Botão direito no mapa: os marcadores para colocar bem ali. O programa só ouve o clique, que continua sendo do jogo.
    fn clicar_direito(&mut self, x: i32, y: i32) {
        let Some(c) = self.cena.as_mut().filter(|_| self.a_vista && self.certeza == Certeza::Sei) else { return };
        if c.menu.is_some_and(|n| n.caixa.tem(x as f32 + 0.5, y as f32 + 0.5)) {
            return;
        }
        let abriu = c.abrir_menu(x as f64 + 0.5, y as f64 + 0.5);
        if !abriu {
            return self.fechar_menu();
        }
        self.sujo = [true; 3];
    }

    // ---------- zoom e arrasto ----------
    fn fracao(&self, x: i32, y: i32) -> (f64, f64) {
        self.cena.as_ref().map_or((-1.0, -1.0), |c| c.fracao(x as f64, y as f64))
    }
    fn rodar(&mut self, x: i32, y: i32, perto: bool, ms: f64) {
        let (x, y) = self.fracao(x, y);
        self.ultimo = self.passos;
        self.marcar_vez(self.vez);
        if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
            return; // fora do mapa o jogo também não dá zoom
        }
        if self.puxa.is_some_and(|p| p.fim.is_some()) {
            // girou antes de a foto do arrasto chegar
            self.certo = self.lugar;
            (self.giros, self.puxa) = (Vec::new(), None);
            self.duvidar();
        }
        // giro rápido: não dá para saber se o jogo contou, então os pontos somem até a foto confirmar o lugar
        if self.giros.last().is_some_and(|g| ms - g.t < 35.0) {
            self.duvidar();
        }
        self.giros.push(Giro { x, y, perto, t: ms });
        if self.giros.len() > 60 {
            self.giros.remove(0);
        }
        if ms - self.t_ultimo >= 12.0 {
            // antes disso, caiu no mesmo quadro do jogo que o giro anterior
            self.t_ultimo = ms;
            self.lugar = passo_zoom(self.lugar, x, y, perto);
            if self.lugar.z == 1.0 && matches!(self.certeza, Certeza::Perdido | Certeza::Aviso) {
                self.certeza = Certeza::Sei; // no zoom mínimo só existe uma posição possível
            }
        }
        self.posicionar();
    }
    fn duvidar(&mut self) {
        if self.certeza == Certeza::Sei {
            self.certeza = Certeza::Espera;
        }
    }
    fn arrastar(&mut self, de: (i32, i32), x: i32, y: i32, fim: bool) {
        let (de, (x, y)) = (self.fracao(de.0, de.1), self.fracao(x, y));
        self.ultimo = self.passos;
        self.marcar_vez(self.vez);
        self.apontar(None);
        if self.lugar.z == 1.0 && matches!(self.certeza, Certeza::Sei | Certeza::Espera) && self.giros.is_empty() {
            return; // sem zoom o mapa não sai do lugar
        }
        if self.puxa.is_none() {
            // some até a foto confirmar que ele anda
            self.puxa = Some(Puxa { de, ali: self.lugar, segue: false, fim: None });
            self.duvidar();
        }
        let p = self.puxa.as_mut().unwrap();
        if fim {
            p.fim = Some((x, y));
        }
        let p = *p;
        if p.segue {
            self.lugar = puxado(p.ali, p.de, x, y);
        } else {
            self.duvidar();
        }
        self.posicionar();
    }
    fn mandar_foto(&mut self, p: Ponto, parou: bool) {
        let Some(foto) = fotografar(self.area) else { return };
        let (x, y) = self.local(p);
        let mouse = self.fracao(x, y);
        self.fotos += parou as u32;
        let Some(c) = &self.cena else { return };
        let _ = self.casos.send(Some(Caso {
            foto,
            mouse,
            parou,
            vez: self.vez,
            n: self.passos,
            visto: self.visto,
            mapa: self.real.unwrap_or(c.m.atual),
            lugar: self.lugar,
            perdido: matches!(self.certeza, Certeza::Perdido | Certeza::Aviso),
            certo: self.certo,
            giros: self.giros.clone(),
            puxa: self.puxa,
            cobertos: c.cobertos(),
            dica: self.dica,
            procurou: self.procurou,
            fotos: self.fotos,
            intacto: self.ultimo == self.no_abrir,
            arquivos: c.m.mapas.iter().map(|m| m.arquivo.clone()).collect(),
        }));
    }
    fn decidir(&mut self, r: Resposta) {
        if self.estado != Estado::Aberto || r.vez != self.vez || (self.ultimo != 0 && r.n != self.ultimo) {
            return;
        }
        self.procurou = r.procurou;
        match r.v {
            Veredito::Nada => return,
            Veredito::Espera => self.duvidar(),
            Veredito::NaoAchou => {
                // não reconheceu: melhor esconder do que mostrar no lugar errado
                let perdido = matches!(self.certeza, Certeza::Perdido | Certeza::Aviso);
                if !self.visto && self.ultimo == self.no_abrir && self.lugar.z == 1.0 && !perdido {
                    self.a_vista = false; // não é o mapa que está na tela
                    return;
                }
                if !self.visto || self.lugar.z > 1.0 || perdido {
                    self.certeza = Certeza::Aviso;
                    self.a_vista = true;
                } else {
                    self.certeza = Certeza::Sei;
                }
                if r.parou && self.puxa.is_some_and(|p| p.fim.is_some()) {
                    self.puxa = None;
                }
            }
            Veredito::Achou { mapa, lugar, bruto } => {
                (self.visto, self.a_vista) = (true, true);
                if self.real != Some(mapa) {
                    self.real = Some(mapa);
                    self.trocar_mapa(mapa);
                }
                self.certeza = Certeza::Sei;
                match &mut self.puxa {
                    Some(p) if p.fim.is_none() => {
                        // ainda segurando. Mouse parado: vale a foto. Andando: ela só diz se o mapa está indo junto
                        let andou = (bruto.x - p.ali.x).abs().max((bruto.y - p.ali.y).abs()) > 4.0 / 984.0;
                        if r.parou {
                            *p = Puxa { de: r.mouse, ali: lugar, segue: p.segue || andou, fim: None };
                        } else {
                            p.segue = andou;
                            if !andou {
                                self.certeza = Certeza::Espera;
                            }
                        }
                        if r.parou || andou {
                            self.lugar = if p.segue { puxado(p.ali, p.de, r.mouse.0, r.mouse.1) } else { p.ali };
                        }
                    }
                    _ => {
                        self.puxa = None;
                        self.giros.clear();
                        (self.certo, self.lugar) = (lugar, lugar);
                    }
                }
            }
        }
        self.posicionar();
        self.mouse = Ponto { x: i32::MIN, y: 0 }; // o que está sob o mouse pode ter mudado
    }
    fn tecla(&mut self, vk: u16, baixo: bool) {
        match vk {
            TAB => {
                let nova = baixo && !self.tab;
                self.tab = baixo;
                // Alt+Tab e Win+Tab trocam de janela: não são o mapa
                if !nova || apertada(ALT) || apertada(WIN_E) || apertada(WIN_D) {
                    return;
                }
                if self.estado == Estado::Aberto {
                    return self.fechar();
                }
                // cursor já à vista: é um menu do jogo, ou o mapa que está sendo fechado
                if !LIGADO.load(Ordering::Relaxed) || cursor().0 || jogo().is_none() {
                    return;
                }
                leve::mapa_aberto(true);
                self.estado = Estado::Abrindo(Instant::now());
                self.relogio(10);
            }
            ESC if baixo && self.estado != Estado::Fechado => self.fechar(),
            R => {
                if baixo && !self.r && self.estado == Estado::Aberto {
                    if self.lugar.z > 1.0 {
                        self.certeza = Certeza::Perdido;
                        self.apontar(None);
                        self.posicionar();
                    }
                    self.pedir_foto(120);
                }
                self.r = baixo;
            }
            _ => {}
        }
    }
    fn mouse(&mut self, botoes: u16, valor: i16) {
        if self.estado != Estado::Aberto {
            self.direito = None;
            return;
        }
        if botoes == 0 && self.aperto.is_none() {
            return;
        }
        let p = cursor().1;
        let (x, y) = self.local(p);
        if botoes & 4 != 0 {
            self.direito = Some(p);
        }
        if botoes & 8 != 0 {
            // apertar e soltar no mesmo lugar
            if self.direito.take().is_some_and(|d| (p.x - d.x).abs() <= 3 && (p.y - d.y).abs() <= 3) && self.aperto.is_none() {
                self.clicar_direito(x, y);
            }
        }
        if botoes & 1 != 0 {
            self.aperto = Some(p);
            self.arrasto = false;
        }
        if let Some(a) = self.aperto {
            let (ax, ay) = self.local(a);
            if !self.arrasto && ((p.x - a.x).abs() > 3 || (p.y - a.y).abs() > 3) {
                self.arrasto = true;
                self.fechar_menu();
                self.passos += 1;
                self.foto_ja = Some(Instant::now() + Duration::from_millis(60)); // o mapa está mesmo andando?
            }
            let solta = botoes & 2 != 0;
            if self.arrasto {
                self.pedir_foto(80); // sai quando o mouse para
            }
            // no máximo 60 vezes por segundo: cada redesenho dos pontos disputa a placa de vídeo com o jogo
            if self.arrasto && (solta || self.avisou.elapsed() > Duration::from_millis(16)) {
                self.avisou = Instant::now();
                self.passos += solta as u32;
                self.arrastar((ax, ay), x, y, solta);
            }
            if solta {
                // clique é apertar e soltar no mesmo lugar: arrastar por cima de uma torre não a marca
                if !self.arrasto {
                    self.clicar(x, y);
                }
                self.aperto = None;
                self.arrasto = false;
                self.foto_ja = None;
            }
        }
        if botoes & 0x400 != 0 && valor != 0 {
            self.passos += 1;
            self.rodar(x, y, valor > 0, self.inicio.elapsed().as_secs_f64() * 1000.0);
            self.apontar(Some((x, y)));
            self.pedir_foto(90); // conta de novo a cada giro: a foto sai quando a rodinha para
        }
    }
    fn passo(&mut self) {
        match self.estado {
            Estado::Abrindo(t) => {
                if cursor().0 {
                    match jogo() {
                        Some((j, pid)) => self.mostrar(j, pid),
                        None => self.fechar(),
                    }
                } else if t.elapsed() > Duration::from_millis(700) {
                    self.fechar();
                }
            }
            Estado::Aberto => {
                let (a_vista, p) = cursor();
                match jogo() {
                    None => {
                        self.esconder();
                        self.estado = Estado::Fora;
                    }
                    Some(_) if !a_vista => self.fechar(),
                    Some((j, pid)) => {
                        if interface_do_jogo(j).is_some_and(|a| a != self.area) {
                            self.mostrar(j, pid); // a resolução mudou
                        } else if p != self.mouse {
                            self.mouse = p;
                            if self.puxa.is_none_or(|p| p.fim.is_some()) {
                                self.apontar(Some(self.local(p)));
                            }
                        }
                        let vencida = |t: &mut Option<Instant>| t.take_if(|t| *t <= Instant::now()).is_some();
                        let (parou, andando) = (vencida(&mut self.foto_em), vencida(&mut self.foto_ja));
                        if parou || andando {
                            if parou && std::mem::take(&mut self.outra_foto) {
                                self.pedir_foto(450);
                            }
                            self.mandar_foto(p, parou);
                        }
                    }
                }
            }
            Estado::Voltando(t) => match jogo() {
                None => {
                    self.relogio(0);
                    self.estado = Estado::Fora;
                }
                // o jogo leva um instante para esconder o cursor quando o mapa já estava fechado
                Some(_) if t.elapsed() > Duration::from_millis(60) && !cursor().0 => self.fechar(),
                Some((j, pid)) if t.elapsed() > Duration::from_millis(250) => {
                    leve::mapa_aberto(true);
                    self.mostrar(j, pid);
                }
                _ => {}
            },
            _ => self.relogio(0),
        }
    }
    /// Mudou algo na janela principal com o mapa aberto (segundo monitor).
    fn modelo_novo(&mut self) {
        let Some(c) = &mut self.cena else { return };
        if let Some(m) = MODELO.lock().ok().and_then(|m| m.clone()) {
            (c.m, c.sobre) = (m, None);
            self.sujo = [true; 3];
            self.mouse = Ponto { x: i32::MIN, y: 0 };
        }
    }
    fn frente(&mut self) {
        if self.estado == Estado::Fora && LIGADO.load(Ordering::Relaxed) && jogo().is_some() {
            self.estado = Estado::Voltando(Instant::now());
            self.relogio(25);
        }
    }
    fn entrada(&mut self, h: isize) {
        let (mut b, mut n) = ([0u64; 8], 64u32);
        if unsafe { GetRawInputData(h, 0x10000003, b.as_mut_ptr() as *mut c_void, &mut n, 24) } as i32 <= 0 {
            return;
        }
        let u = |i: usize| (b[i / 4] >> (16 * (i % 4))) as u16; // palavras de 16 bits; o cabeçalho ocupa 12
        match b[0] as u32 {
            // pela posição, e não pela letra: a tecla abaixo do Esc muda de letra em cada teclado
            1 if u(12) == 0x29 && u(13) & 6 == 0 => self.tecla_limpar(u(13) & 1 == 0),
            1 => self.tecla(u(15), u(13) & 1 == 0),
            0 => self.mouse(u(14), u(15) as i16),
            _ => {}
        }
    }
}

/// A janela em primeiro plano mudou (aviso de leve.rs).
pub fn frente_mudou() {
    avisar_caixa(FRENTE_MUDOU);
}
/// O Hunt está na frente?
pub fn jogando() -> bool {
    jogo().is_some()
}

/// Com atualização obrigatória pendente, o mapa por cima do jogo também espera.
#[tauri::command]
pub fn overlay_ligado(sim: bool) {
    LIGADO.store(sim, Ordering::Relaxed);
}
pub fn ligado() -> bool {
    LIGADO.load(Ordering::Relaxed)
}

/// Arquivos da interface embutidos no programa.
fn arquivos(app: &AppHandle) -> Arquivos {
    let a = app.asset_resolver();
    Box::new(move |n| a.get(n.into()).map(|a| a.bytes))
}

pub fn iniciar(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || unsafe {
        // sempre dormindo; quando o Tab chega, responde na hora mesmo com o jogo ocupando o processador
        SetThreadPriority(GetCurrentThread(), 15);
        let classe: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let nulo = std::ptr::null_mut();
        let caixa = CreateWindowExW(0, classe.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, -3isize as Alca, nulo, nulo, nulo);
        if caixa.is_null() {
            return;
        }
        CAIXA.store(caixa as isize, Ordering::Relaxed);
        #[cfg(feature = "prova")]
        let _ = std::fs::write(crate::data_dir().join("caixa.txt"), (caixa as isize).to_string());
        ouvir(6, true, caixa);
        let ((casos, chegam), (responde, respostas)) = (std::sync::mpsc::channel::<Option<Caso>>(), std::sync::mpsc::channel());
        let mut im = Imagens { arquivos: arquivos(&app), pequenas: Vec::new(), grande: None };
        std::thread::spawn(move || {
            while let Ok(mut c) = chegam.recv() {
                // se chegarem outras no meio, só a mais nova interessa
                while let Ok(n) = chegam.try_recv() {
                    c = n;
                }
                let Some(c) = c else {
                    im.grande = None; // mapa fechado
                    continue;
                };
                let mut procurou = c.procurou;
                let v = conferir(&c, &mut im, &mut procurou);
                if responde.send(Resposta { vez: c.vez, n: c.n, parou: c.parou, mouse: c.mouse, procurou, v }).is_err() {
                    return;
                }
                avisar_caixa(CONFERIDO);
            }
        });
        let mut mapa = Mapa {
            app, caixa, estado: Estado::Fechado, tab: false, r: false, area: Ret::default(), mouse: Ponto::default(), pid: 0, inicio: Instant::now(), passos: 0,
            aperto: None, direito: None, aspas: false, arrasto: false, avisou: Instant::now(), foto_ja: None, foto_em: None, outra_foto: false,
            janelas: [Janela::nova(), Janela::nova(), Janela::nova()], pintor: None, folhas: [None, None], cena: None, sujo: [false; 3], a_vista: false, dica: None,
            vez: 0, ultimo: 0, t_ultimo: -1e9, no_abrir: 0, visto: false, real: None, fotos: 0, procurou: 0, certo: INTEIRO, lugar: INTEIRO, certeza: Certeza::Sei,
            giros: Vec::new(), puxa: None, casos, respostas,
        };
        let mut m: Msg = std::mem::zeroed();
        while GetMessageW(&mut m, nulo, 0, 0) > 0 {
            #[cfg(feature = "prova")]
            let n = m.w;
            match m.codigo {
                WM_INPUT => mapa.entrada(m.l),
                WM_TIMER => mapa.passo(),
                FRENTE_MUDOU => mapa.frente(),
                CONFERIDO => {
                    while let Ok(r) = mapa.respostas.try_recv() {
                        mapa.decidir(r);
                    }
                }
                MODELO_NOVO => mapa.modelo_novo(),
                #[cfg(feature = "prova")]
                0x8010 if m.w == 0x129 => mapa.tecla_limpar(m.l != 0),
                #[cfg(feature = "prova")]
                0x8010 => mapa.tecla(m.w as u16, m.l != 0),
                #[cfg(feature = "prova")]
                0x8013 => {
                    let m = &mapa;
                    let c = m.cena.as_ref();
                    let j = json!({ "n": n, "aberto": m.estado == Estado::Aberto, "vista": m.a_vista, "z": m.lugar.z, "x": m.lugar.x, "y": m.lugar.y, "certeza": format!("{:?}", m.certeza), "visto": m.visto,
                        "mapa": c.map(|c| c.mapa().chave.clone()), "sobre": c.map(|c| format!("{:?}", c.sobre)), "na_mao": c.map(|c| c.na_mao), "janelas": m.janelas.iter().map(|j| j.a_vista).collect::<Vec<_>>() });
                    let _ = crate::escrever(&crate::data_dir().join("prova.json"), &j.to_string());
                }
                #[cfg(feature = "prova")]
                0x8011 => mapa.mouse(m.w as u16, m.l as i16),
                #[cfg(feature = "prova")]
                0x8012 => *CURSOR.lock().unwrap() = (m.w != 0, Ponto { x: m.l as i16 as i32, y: (m.l >> 16) as i16 as i32 }),
                _ => {}
            }
            DispatchMessageW(&m);
            // junta tudo o que já chegou e desenha uma vez só
            if mapa.sujo != [false; 3] && GetQueueStatus(0x04FF) >> 16 == 0 {
                mapa.pintar();
            }
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn interface_no_meio_de_qualquer_tela() {
        let a = |w, h| area_16_9(0, 0, w, h);
        assert_eq!(a(3440, 1440), Ret { e: 440, t: 0, d: 3000, b: 1440 }); // ultrawide medido no jogo
        assert_eq!(a(1920, 1080), Ret { e: 0, t: 0, d: 1920, b: 1080 });
        assert_eq!(a(2560, 1440), Ret { e: 0, t: 0, d: 2560, b: 1440 });
        assert_eq!(a(5120, 1440), Ret { e: 1280, t: 0, d: 3840, b: 1440 });
        assert_eq!(a(1920, 1200), Ret { e: 0, t: 60, d: 1920, b: 1140 });
    }
}
