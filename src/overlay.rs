//! Mapa por cima do jogo: ao abrir o mapa do Hunt com Tab, as torres e os presentes aparecem no lugar certo.
//!
//! REGRA: nada é injetado no jogo. O processo dele nunca é aberto, a memória e os arquivos dele não são lidos,
//! e nenhuma tecla ou movimento de mouse é simulado. É só uma janela transparente do programa: o Windows informa as teclas,
//! qual janela está na frente, o tamanho dela e se o cursor está visível (o jogo só mostra o cursor com o mapa aberto).
//! Para acertar o zoom, uma foto do quadrado do mapa na tela é comparada com a imagem do mapa (ui/js/encaixe.js),
//! só ao abrir o mapa e quando a rodinha para. A foto fica na memória e não é guardada.
//! A janela nunca recebe o foco nem o mouse: cliques e rodinha chegam ao jogo como sempre, e a página
//! é avisada deles por aqui. Com o mapa fechado a janela fica escondida e esta thread dorme.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::leve::{self, DispatchMessageW, GetForegroundWindow, GetMessageW, Msg};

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
    fn GetWindowLongPtrW(janela: Alca, i: i32) -> isize;
    fn SetWindowLongPtrW(janela: Alca, i: i32, v: isize) -> isize;
    fn SetWindowPos(janela: Alca, depois: isize, x: i32, y: i32, w: i32, h: i32, opcoes: u32) -> i32;
    fn ShowWindow(janela: Alca, modo: i32) -> i32;
    fn GetDC(janela: Alca) -> Alca;
    fn ReleaseDC(janela: Alca, dc: Alca) -> i32;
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
    let (j, mut pid) = (unsafe { GetForegroundWindow() }, 0);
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
/// Lado da foto do mapa (o mesmo FOTO de ui/js/encaixe.js).
const FOTO: i32 = 492;
/// O quadrado do mapa na tela, em tons de cinza e com FOTO x FOTO pontos.
fn fotografar(a: Ret) -> Option<Vec<u8>> {
    let u = (a.b - a.t) as f64 / 1440.0; // mesmas medidas de ui/js/overlay.js
    let p = |v: f64| (v * u).round() as i32;
    let (x, y, l) = (a.e + p(789.22), a.t + p(199.88), p(983.95));
    unsafe {
        let nulo = std::ptr::null_mut();
        let tela = GetDC(nulo);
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
        ReleaseDC(nulo, tela);
        foto
    }
}
fn base64(d: &[u8]) -> String {
    const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { L[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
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

struct Mapa {
    app: AppHandle,
    janela: Alca,
    caixa: Alca,
    estado: Estado,
    tab: bool,
    r: bool,
    area: Ret,
    mouse: Ponto,
    pid: u32,
    inicio: Instant,
    /// Giros e arrastos até agora: a página só usa a foto tirada depois do último.
    passos: u32,
    /// Onde o botão esquerdo foi apertado, enquanto está apertado.
    aperto: Option<Ponto>,
    arrasto: bool,
    avisou: Instant,
    foto_ja: Option<Instant>,
    foto_em: Option<Instant>,
    /// Ao abrir, a primeira foto pode pegar o mapa ainda aparecendo.
    outra_foto: bool,
}

impl Mapa {
    fn pedir_foto(&mut self, ms: u64) {
        self.foto_em = Some(Instant::now() + Duration::from_millis(ms));
    }
    fn avisar(&self, oque: &str, dados: serde_json::Value) {
        let _ = self.app.emit_to("overlay", oque, dados);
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
    /// Posição do mouse na página, em pixels da tela a partir do canto da janela.
    fn local(&self, p: Ponto) -> (i32, i32) {
        (p.x - self.area.e, p.y - self.area.t)
    }
    fn mostrar(&mut self, j: Alca, pid: u32) {
        let Some(a) = interface_do_jogo(j) else { return self.fechar() };
        if pid != self.pid {
            self.pid = pid;
            self.avisar("mapa-zera", json!(null)); // jogo aberto de novo: o zoom dele começa do zero
        }
        self.area = a;
        self.estado = Estado::Aberto;
        self.mouse = Ponto { x: i32::MIN, y: 0 };
        self.aperto = None;
        self.foto_ja = None;
        unsafe {
            // por cima de tudo, sem ativar; 1 px a menos embaixo para o Windows não a tratar como tela cheia
            SetWindowPos(self.janela, -1, a.e, a.t, a.d - a.e, a.b - a.t - 1, 0x0010 | 0x0040);
        }
        self.avisar("mapa-abre", json!({ "h": a.b - a.t }));
        ouvir(2, true, self.caixa);
        self.relogio(25);
        self.pedir_foto(200);
        self.outra_foto = true;
    }
    fn esconder(&mut self) {
        if self.estado == Estado::Aberto {
            ouvir(2, false, self.caixa);
            unsafe { ShowWindow(self.janela, 0) };
            self.avisar("mapa-fecha", json!(null));
        }
        leve::mapa_aberto(false);
        self.relogio(0);
    }
    fn fechar(&mut self) {
        self.esconder();
        self.estado = Estado::Fechado;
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
                    self.avisar("mapa-centro", json!(null));
                    self.pedir_foto(120);
                }
                self.r = baixo;
            }
            _ => {}
        }
    }
    fn mouse(&mut self, botoes: u16, valor: i16) {
        if self.estado != Estado::Aberto || (botoes == 0 && self.aperto.is_none()) {
            return;
        }
        let p = cursor().1;
        let (x, y) = self.local(p);
        if botoes & 1 != 0 {
            self.aperto = Some(p);
            self.arrasto = false;
        }
        if let Some(a) = self.aperto {
            let (ax, ay) = self.local(a);
            if !self.arrasto && ((p.x - a.x).abs() > 3 || (p.y - a.y).abs() > 3) {
                self.arrasto = true;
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
                self.avisar("mapa-arrasta", json!({ "x": x, "y": y, "ax": ax, "ay": ay, "fim": solta, "n": self.passos }));
            }
            if solta {
                // clique é apertar e soltar no mesmo lugar: arrastar por cima de uma torre não a marca
                if !self.arrasto {
                    self.avisar("mapa-clique", json!({ "x": x, "y": y }));
                }
                self.aperto = None;
                self.arrasto = false;
                self.foto_ja = None;
            }
        }
        if botoes & 0x400 != 0 && valor != 0 {
            self.passos += 1;
            self.avisar("mapa-roda", json!({ "x": x, "y": y, "s": valor.signum(), "t": self.inicio.elapsed().as_secs_f64() * 1000.0, "n": self.passos }));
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
                            let (x, y) = self.local(p);
                            self.avisar("mapa-mouse", json!({ "x": x, "y": y }));
                        }
                        let vencida = |t: &mut Option<Instant>| t.take_if(|t| *t <= Instant::now()).is_some();
                        let (parou, andando) = (vencida(&mut self.foto_em), vencida(&mut self.foto_ja));
                        if parou || andando {
                            if parou && std::mem::take(&mut self.outra_foto) {
                                self.pedir_foto(450);
                            }
                            let (x, y) = self.local(p);
                            if let Some(f) = fotografar(self.area) {
                                self.avisar("mapa-foto", json!({ "n": self.passos, "x": x, "y": y, "parou": parou, "g": base64(&f) }));
                            }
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
            1 => self.tecla(u(15), u(13) & 1 == 0),
            0 => self.mouse(u(14), u(15) as i16),
            _ => {}
        }
    }
}

/// A janela em primeiro plano mudou (aviso de leve.rs).
pub fn frente_mudou() {
    let c = CAIXA.load(Ordering::Relaxed);
    if c != 0 {
        unsafe { PostMessageW(c as Alca, FRENTE_MUDOU, 0, 0) };
    }
}

/// Com atualização obrigatória pendente, o mapa por cima do jogo também espera.
#[tauri::command]
pub fn overlay_ligado(sim: bool) {
    LIGADO.store(sim, Ordering::Relaxed);
}

pub fn criar(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let w = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("overlay.html".into()))
        .title("Hunt Showdown: mapa")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .inner_size(1280.0, 720.0)
        .build()?;
    let _ = w.set_ignore_cursor_events(true);
    let j = w.hwnd()?.0 as Alca as isize;
    unsafe {
        // NOACTIVATE | TOOLWINDOW: nunca recebe o foco nem aparece no Alt+Tab
        let ex = GetWindowLongPtrW(j as Alca, -20);
        SetWindowLongPtrW(j as Alca, -20, (ex | 0x0800_0000 | 0x80) & !0x4_0000);
    }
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
        ouvir(6, true, caixa);
        let mut mapa = Mapa { app, janela: j as Alca, caixa, estado: Estado::Fechado, tab: false, r: false, area: Ret::default(), mouse: Ponto::default(), pid: 0, inicio: Instant::now(), passos: 0, aperto: None, arrasto: false, avisou: Instant::now(), foto_ja: None, foto_em: None, outra_foto: false };
        let mut m: Msg = std::mem::zeroed();
        while GetMessageW(&mut m, nulo, 0, 0) > 0 {
            match m.codigo {
                WM_INPUT => mapa.entrada(m.l),
                WM_TIMER => mapa.passo(),
                FRENTE_MUDOU => mapa.frente(),
                _ => {}
            }
            DispatchMessageW(&m);
        }
    });
    Ok(w)
}

/// Fecha o mapa junto com a janela principal, senão o programa continuaria aberto sem aparecer.
pub fn encerrar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.destroy();
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codifica_a_foto() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(a.as_bytes()), b);
        }
    }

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
