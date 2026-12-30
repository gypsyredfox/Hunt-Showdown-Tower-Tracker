//! Em segundo plano (com o jogo na frente), o programa e os processos do WebView2 ficam por último
//! na fila do processador e no modo econômico do Windows. Ao voltar o foco ou o mouse, tudo volta ao normal.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;

use tauri::Window;

type Alca = *mut c_void;

#[repr(C)]
struct Processo {
    tam: u32,
    uso: u32,
    pid: u32,
    heap: usize,
    modulo: u32,
    threads: u32,
    pai: u32,
    base: i32,
    opcoes: u32,
    exe: [u16; 260],
}
#[repr(C)]
struct Economia {
    versao: u32,
    controle: u32,
    estado: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(opcoes: u32, pid: u32) -> Alca;
    fn Process32FirstW(foto: Alca, p: *mut Processo) -> i32;
    fn Process32NextW(foto: Alca, p: *mut Processo) -> i32;
    fn OpenProcess(acesso: u32, herda: i32, pid: u32) -> Alca;
    fn CloseHandle(h: Alca) -> i32;
    fn GetPriorityClass(h: Alca) -> u32;
    fn SetPriorityClass(h: Alca, classe: u32) -> i32;
    fn SetProcessInformation(h: Alca, classe: i32, dados: *const c_void, tam: u32) -> i32;
}
const OCIOSA: u32 = 0x40; // IDLE_PRIORITY_CLASS

/// Lista de programas abertos, a mesma do Gerenciador de Tarefas: (pid, pai, nome). Nenhum processo é aberto.
fn programas() -> Vec<(u32, u32, String)> {
    let mut lista = Vec::new();
    unsafe {
        let foto = CreateToolhelp32Snapshot(2, 0);
        if foto as isize != -1 {
            let mut p: Processo = std::mem::zeroed();
            p.tam = std::mem::size_of::<Processo>() as u32;
            let mut ok = Process32FirstW(foto, &mut p);
            while ok != 0 {
                let n = p.exe.iter().position(|c| *c == 0).unwrap_or(p.exe.len());
                lista.push((p.pid, p.pai, String::from_utf16_lossy(&p.exe[..n]).to_lowercase()));
                ok = Process32NextW(foto, &mut p);
            }
            CloseHandle(foto);
        }
    }
    lista
}
pub fn nome_do_programa(pid: u32) -> String {
    programas().into_iter().find(|p| p.0 == pid).map(|p| p.2).unwrap_or_default()
}

/// Este processo e os do WebView2 que ele abriu. Só estes têm a prioridade mudada: nunca outro programa.
fn familia() -> Vec<u32> {
    let lista = programas();
    let mut nossos = vec![std::process::id()];
    let mut i = 0;
    while i < nossos.len() {
        for (pid, pai, nome) in &lista {
            if nome == "msedgewebview2.exe" && *pai == nossos[i] && !nossos.contains(pid) {
                nossos.push(*pid);
            }
        }
        i += 1;
    }
    nossos
}

/// Prioridade que cada processo tinha antes de baixar.
static ANTES: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

fn prioridade(sim: bool) {
    let Ok(mut guardado) = ANTES.lock() else { return };
    let antes = guardado.get_or_insert_with(HashMap::new);
    for pid in familia() {
        unsafe {
            let h = OpenProcess(0x1200, 0, pid); // SET_INFORMATION | QUERY_LIMITED_INFORMATION
            if h.is_null() {
                continue;
            }
            if sim {
                if let Some(classe) = antes.get(&pid) {
                    SetPriorityClass(h, *classe);
                }
            } else {
                let classe = GetPriorityClass(h);
                if classe != 0 && classe != OCIOSA {
                    antes.insert(pid, classe);
                    SetPriorityClass(h, OCIOSA);
                }
            }
            // controle 0 devolve a decisão ao Windows
            let e = Economia { versao: 1, controle: !sim as u32, estado: !sim as u32 };
            SetProcessInformation(h, 4, &e as *const _ as *const c_void, std::mem::size_of::<Economia>() as u32);
            CloseHandle(h);
        }
    }
    if sim {
        antes.clear();
    }
}

#[repr(C)]
pub struct Msg {
    janela: Alca,
    pub codigo: u32,
    pub w: usize,
    pub l: isize,
    hora: u32,
    x: i32,
    y: i32,
    extra: u32,
}
type Aviso = unsafe extern "system" fn(Alca, u32, Alca, i32, i32, u32, u32);
#[link(name = "user32")]
extern "system" {
    fn SetWinEventHook(de: u32, ate: u32, modulo: Alca, f: Aviso, pid: u32, thread: u32, opcoes: u32) -> Alca;
    pub fn GetMessageW(m: *mut Msg, janela: Alca, de: u32, ate: u32) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    fn GetForegroundWindow() -> Alca;
    fn IsIconic(janela: Alca) -> i32;
    fn SetForegroundWindow(janela: Alca) -> i32;
}

#[cfg(not(feature = "prova"))]
pub fn na_frente() -> Alca {
    unsafe { GetForegroundWindow() }
}
/// Numa área de trabalho invisível não há janela "em primeiro plano": vale a que está por cima das outras.
#[cfg(feature = "prova")]
pub fn na_frente() -> Alca {
    use windows::Win32::UI::WindowsAndMessaging as w;
    unsafe {
        let mut h = w::GetTopWindow(None).ok();
        while let Some(j) = h {
            if w::IsWindowVisible(j).as_bool() && w::GetWindowLongPtrW(j, w::GWL_EXSTYLE) & 0x80 == 0 && w::InternalGetWindowText(j, &mut [0; 40]) > 0 {
                return j.0;
            }
            h = w::GetWindow(j, w::GW_HWNDNEXT).ok();
        }
        std::ptr::null_mut()
    }
}

/// Traz a janela para a frente só com o pedido normal do Windows. O set_focus do Tauri simula a tecla Alt
/// quando o Windows recusa, e ela iria para o jogo.
pub fn trazer(w: &Window) {
    if let Ok(j) = w.hwnd() {
        unsafe { SetForegroundWindow(j.0 as Alca) };
    }
}

static JANELA: AtomicIsize = AtomicIsize::new(0);
static MOUSE: AtomicBool = AtomicBool::new(false);
static MAPA: AtomicBool = AtomicBool::new(false);
static RAPIDO: AtomicBool = AtomicBool::new(true);
static VEZ: Mutex<()> = Mutex::new(()); // uma troca de prioridade de cada vez, na ordem

fn conferir() {
    let Ok(_vez) = VEZ.lock() else { return };
    let j = JANELA.load(Ordering::Relaxed) as Alca;
    let sim = unsafe { IsIconic(j) == 0 && (na_frente() == j || MOUSE.load(Ordering::Relaxed)) };
    // com o mapa por cima do jogo, o programa precisa responder na hora
    let rapido = sim || MAPA.load(Ordering::Relaxed);
    if RAPIDO.swap(rapido, Ordering::Relaxed) != rapido {
        prioridade(rapido);
    }
    drop(_vez);
    crate::pagina::talvez_dormir();
}
pub fn mouse() -> bool {
    MOUSE.load(Ordering::Relaxed)
}
/// A página fechou com o jogo na frente: não há mais quem avise que o mouse saiu.
pub fn pagina_fechou() {
    MOUSE.store(false, Ordering::Relaxed);
}
/// A página vai abrir de novo: velocidade normal até ela ficar pronta.
pub fn acordar() {
    let Ok(_vez) = VEZ.lock() else { return };
    RAPIDO.store(true, Ordering::Relaxed);
    prioridade(true);
}

unsafe extern "system" fn mudou(_: Alca, _: u32, _: Alca, _: i32, _: i32, _: u32, _: u32) {
    crate::overlay::frente_mudou();
    conferir();
}

/// O mapa por cima do jogo abriu ou fechou.
pub fn mapa_aberto(sim: bool) {
    if MAPA.swap(sim, Ordering::Relaxed) != sim {
        std::thread::spawn(conferir);
    }
}

/// A página avisa quando o mouse entra e sai (dá para consultar o mapa sem clicar nele).
#[tauri::command]
pub async fn mouse_em_cima(sim: bool) {
    MOUSE.store(sim, Ordering::Relaxed);
    conferir();
}

/// O Windows avisa a cada troca de janela em primeiro plano; entre uma e outra, esta thread dorme.
pub fn iniciar(w: &Window) {
    let Ok(j) = w.hwnd() else { return };
    JANELA.store(j.0 as isize, Ordering::Relaxed);
    #[cfg(feature = "prova")]
    std::thread::spawn(|| {
        let mut antes = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let j = na_frente() as isize;
            if j != std::mem::replace(&mut antes, j) {
                unsafe { mudou(j as Alca, 0, j as Alca, 0, 0, 0, 0) };
            }
        }
    });
    std::thread::spawn(|| unsafe {
        // EVENT_SYSTEM_FOREGROUND e EVENT_SYSTEM_MINIMIZESTART/END, fora do processo que mudou
        SetWinEventHook(3, 3, std::ptr::null_mut(), mudou, 0, 0, 0);
        SetWinEventHook(0x16, 0x17, std::ptr::null_mut(), mudou, std::process::id(), 0, 0);
        let mut m: Msg = std::mem::zeroed();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
        }
    });
}

/// Chamado quando a página já está pronta: aplica a situação do momento.
pub fn pronta() {
    RAPIDO.store(true, Ordering::Relaxed);
    conferir();
}
