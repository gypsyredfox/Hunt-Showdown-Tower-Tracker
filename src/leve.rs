//! Em segundo plano (com o jogo na frente), o programa e os processos do WebView2 ficam por último
//! na fila do processador e no modo econômico do Windows. Ao voltar o foco ou o mouse, tudo volta ao normal.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;

use tauri::{Emitter, WebviewWindow};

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

/// Este processo e todos os que ele abriu (WebView2: navegador, GPU, página...).
fn familia() -> Vec<u32> {
    let mut lista = Vec::new();
    unsafe {
        let foto = CreateToolhelp32Snapshot(2, 0);
        if foto as isize != -1 {
            let mut p: Processo = std::mem::zeroed();
            p.tam = std::mem::size_of::<Processo>() as u32;
            let mut ok = Process32FirstW(foto, &mut p);
            while ok != 0 {
                lista.push((p.pid, p.pai));
                ok = Process32NextW(foto, &mut p);
            }
            CloseHandle(foto);
        }
    }
    let mut nossos = vec![std::process::id()];
    let mut i = 0;
    while i < nossos.len() {
        for (pid, pai) in &lista {
            if *pai == nossos[i] && !nossos.contains(pid) {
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
struct Msg {
    janela: Alca,
    codigo: u32,
    w: usize,
    l: isize,
    hora: u32,
    x: i32,
    y: i32,
    extra: u32,
}
type Aviso = unsafe extern "system" fn(Alca, u32, Alca, i32, i32, u32, u32);
#[link(name = "user32")]
extern "system" {
    fn SetWinEventHook(de: u32, ate: u32, modulo: Alca, f: Aviso, pid: u32, thread: u32, opcoes: u32) -> Alca;
    fn GetMessageW(m: *mut Msg, janela: Alca, de: u32, ate: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn GetForegroundWindow() -> Alca;
    fn IsIconic(janela: Alca) -> i32;
}

static JANELA: AtomicIsize = AtomicIsize::new(0);
static MOUSE: AtomicBool = AtomicBool::new(false);
static EM_USO: AtomicBool = AtomicBool::new(true);
static PAGINA: Mutex<Option<WebviewWindow>> = Mutex::new(None);

fn conferir() {
    let j = JANELA.load(Ordering::Relaxed) as Alca;
    let sim = unsafe { IsIconic(j) == 0 && (GetForegroundWindow() == j || MOUSE.load(Ordering::Relaxed)) };
    let Ok(pagina) = PAGINA.lock() else { return };
    if EM_USO.swap(sim, Ordering::Relaxed) != sim {
        prioridade(sim);
        if let Some(w) = pagina.as_ref() {
            let _ = w.emit("em-uso", sim);
        }
    }
}

unsafe extern "system" fn mudou(_: Alca, _: u32, _: Alca, _: i32, _: i32, _: u32, _: u32) {
    conferir();
}

/// A página avisa quando o mouse entra e sai (dá para consultar o mapa sem clicar nele).
#[tauri::command]
pub async fn mouse_em_cima(sim: bool) {
    MOUSE.store(sim, Ordering::Relaxed);
    conferir();
}

/// O Windows avisa a cada troca de janela em primeiro plano; entre uma e outra, esta thread dorme.
pub fn iniciar(w: &WebviewWindow) {
    let Ok(j) = w.hwnd() else { return };
    JANELA.store(j.0 as isize, Ordering::Relaxed);
    if let Ok(mut p) = PAGINA.lock() {
        *p = Some(w.clone());
    }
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
    EM_USO.store(true, Ordering::Relaxed);
    conferir();
}
