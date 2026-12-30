//! A página da janela principal (WebView2) só existe enquanto alguém olha para ela. Com o Hunt na frente ela é fechada:
//! os processos do navegador terminam e a memória, inclusive a da placa de vídeo, volta para o jogo. No lugar fica uma
//! imagem parada da janela. Ao passar o mouse, clicar ou voltar para o programa, a página abre de novo.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, LogicalPosition, Manager, PhysicalPosition, WebviewBuilder, WebviewUrl, Window};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::cena::Modelo;
use crate::{leve, overlay};

/// Quanto tempo o jogo precisa estar na frente antes de a página fechar.
const ESPERA: Duration = Duration::from_secs(4);

const ABRINDO: u8 = 0;
const VIVA: u8 = 1;
const FECHANDO: u8 = 2;
const DORMINDO: u8 = 3;
static ESTADO: AtomicU8 = AtomicU8::new(ABRINDO);
/// Muda a cada troca de janela: um pedido antigo de dormir deixa de valer.
static PEDIDO: AtomicU32 = AtomicU32::new(0);
/// A página já leu o progresso do arquivo: o que mudar daqui até ela ficar pronta precisa ser contado a ela.
static LEU: AtomicBool = AtomicBool::new(false);
static FILA: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());
static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
/// Imagem parada da janela enquanto a página não existe: (bitmap, largura, altura).
static IMAGEM: Mutex<Option<(isize, i32, i32)>> = Mutex::new(None);
/// Clique dado na imagem parada, para repetir na página quando ela abrir.
static CLIQUE: Mutex<Option<(i32, i32)>> = Mutex::new(None);

pub fn dormindo() -> bool {
    ESTADO.load(Relaxed) == DORMINDO
}
fn janela(app: &AppHandle) -> Option<(Window, HWND)> {
    let w = app.get_window("main")?;
    let h = w.hwnd().ok()?;
    Some((w, HWND(h.0 as *mut c_void)))
}

/// Abre a página fora da vista; ela aparece quando estiver pronta (show_window).
pub fn abrir(w: &Window) -> tauri::Result<()> {
    LEU.store(false, Relaxed);
    let t = w.inner_size()?;
    let b = WebviewBuilder::new("main", WebviewUrl::App("index.html".into())).background_color(tauri::window::Color(12, 16, 19, 255)).focused(false);
    w.add_child(b, PhysicalPosition::new(t.width as i32 + 50, 0), t)?;
    Ok(())
}
/// A página já desenhou tudo.
pub fn aparecer(app: &AppHandle) {
    let Some((w, h)) = janela(app) else { return };
    if let (Some(p), Ok(t)) = (app.get_webview("main"), w.inner_size()) {
        let _ = p.set_size(t);
        let _ = p.set_position(LogicalPosition::new(0, 0));
        let _ = p.set_auto_resize(true);
        if leve::na_frente() == h.0 {
            let _ = p.set_focus();
        }
        if let Some((x, y)) = CLIQUE.lock().ok().and_then(|mut c| c.take()) {
            let _ = p.eval(format!("{{const d=devicePixelRatio,e=document.elementFromPoint({x}/d,{y}/d);e&&(e.closest('button,label')||e).click()}}"));
        }
    }
    soltar_imagem();
}
/// O progresso saiu da página: ela está pronta.
pub fn pronta(app: &AppHandle) {
    if ESTADO.compare_exchange(ABRINDO, VIVA, Relaxed, Relaxed).is_ok() {
        let fila = FILA.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default();
        for (oque, dados) in fila {
            let _ = app.emit_to("main", &oque, dados);
        }
        talvez_dormir();
    }
}
pub fn leu_o_progresso() {
    LEU.store(true, Relaxed);
}

/// Uma mudança feita no mapa por cima do jogo. Com a página aberta, ela faz a mudança e grava; sem ela, vai para o arquivo.
pub fn avisar(app: &AppHandle, oque: &str, dados: Value, m: &Modelo) {
    if ESTADO.load(Relaxed) == VIVA {
        let _ = app.emit_to("main", oque, dados);
        return;
    }
    let mut arquivo = serde_json::from_str::<Value>(&crate::estado_salvo()).unwrap_or_else(|_| json!({}));
    m.gravar_em(&mut arquivo);
    let _ = crate::escrever(&crate::data_dir().join("estado.json"), &arquivo.to_string());
    if LEU.load(Relaxed) && !dormindo() {
        if let Ok(mut f) = FILA.lock() {
            f.push((oque.into(), dados));
        }
    }
}

/// O Hunt está na frente e ninguém está com o mouse no programa?
fn pode_dormir() -> bool {
    overlay::jogando() && !leve::mouse() && overlay::ligado()
}
/// Chamado a cada troca de janela na frente e quando o mouse sai do programa.
pub fn talvez_dormir() {
    let n = PEDIDO.fetch_add(1, Relaxed) + 1;
    if ESTADO.load(Relaxed) != VIVA || !pode_dormir() {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(ESPERA);
        if PEDIDO.load(Relaxed) != n || !pode_dormir() || ESTADO.compare_exchange(VIVA, FECHANDO, Relaxed, Relaxed).is_err() {
            return;
        }
        // a página grava o que faltar, se arruma para a foto e chama pagina_dormir
        if let Some(a) = APP.lock().ok().and_then(|a| a.clone()) {
            let _ = a.emit_to("main", "vai-dormir", json!(null));
        }
        std::thread::sleep(Duration::from_secs(3));
        let _ = ESTADO.compare_exchange(FECHANDO, VIVA, Relaxed, Relaxed); // a página não respondeu: fica como está
    });
}
#[tauri::command]
pub async fn pagina_dormir(app: AppHandle) {
    let Some((w, h)) = janela(&app) else { return };
    if !pode_dormir() || ESTADO.load(Relaxed) != FECHANDO {
        let _ = app.emit_to("main", "nao-dorme", json!(null));
        return;
    }
    fotografar(h);
    let app2 = app.clone();
    let _ = w.run_on_main_thread(move || {
        if ESTADO.compare_exchange(FECHANDO, DORMINDO, Relaxed, Relaxed).is_err() {
            return;
        }
        if let Some(p) = app2.get_webview("main") {
            let _ = p.close();
        }
        if let Some((_, h)) = janela(&app2) {
            unsafe {
                let _ = InvalidateRect(Some(h), None, false);
            }
        }
        leve::pagina_fechou();
    });
}
/// Volta a abrir a página.
pub fn acordar() {
    if ESTADO.compare_exchange(DORMINDO, ABRINDO, Relaxed, Relaxed).is_err() {
        return;
    }
    let Some(app) = APP.lock().ok().and_then(|a| a.clone()) else { return };
    std::thread::spawn(move || {
        leve::acordar();
        if janela(&app).is_none_or(|(w, _)| abrir(&w).is_err()) {
            ESTADO.store(DORMINDO, Relaxed);
        }
    });
}

// ---------- a imagem parada ----------
fn soltar_imagem() {
    if let Some((b, ..)) = IMAGEM.lock().ok().and_then(|mut i| i.take()) {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(b as *mut c_void));
        }
    }
}
fn fotografar(h: HWND) {
    soltar_imagem();
    unsafe {
        let mut r = RECT::default();
        if IsIconic(h).as_bool() || GetClientRect(h, &mut r).is_err() || r.right < 1 || r.bottom < 1 {
            return;
        }
        let tela = GetDC(None);
        let dc = CreateCompatibleDC(Some(tela));
        let b = CreateCompatibleBitmap(tela, r.right, r.bottom);
        let antes = SelectObject(dc, b.into());
        let ok = PrintWindow(h, dc, PRINT_WINDOW_FLAGS(3)).as_bool(); // só a área interna, com o conteúdo do navegador
        SelectObject(dc, antes);
        let _ = DeleteDC(dc);
        ReleaseDC(None, tela);
        if ok {
            if let Ok(mut i) = IMAGEM.lock() {
                *i = Some((b.0 as isize, r.right, r.bottom));
            }
        } else {
            let _ = DeleteObject(b.into());
        }
    }
}
unsafe extern "system" fn quadro(h: HWND, m: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    if matches!(ESTADO.load(Relaxed), DORMINDO | ABRINDO) {
        match m {
            WM_ERASEBKGND => return LRESULT(1),
            WM_PAINT => {
                let mut p = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut p);
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let img = IMAGEM.lock().ok().and_then(|i| *i);
                match img {
                    Some((b, bw, bh)) => {
                        let mem = CreateCompatibleDC(Some(dc));
                        let antes = SelectObject(mem, HGDIOBJ(b as *mut c_void));
                        SetStretchBltMode(dc, HALFTONE);
                        let _ = StretchBlt(dc, 0, 0, r.right, r.bottom, Some(mem), 0, 0, bw, bh, SRCCOPY);
                        SelectObject(mem, antes);
                        let _ = DeleteDC(mem);
                    }
                    None => {
                        let fundo = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x13100c));
                        FillRect(dc, &r, fundo);
                        let _ = DeleteObject(fundo.into());
                    }
                }
                let _ = EndPaint(h, &p);
                return LRESULT(0);
            }
            WM_SIZE => {
                let _ = InvalidateRect(Some(h), None, false);
            }
            WM_LBUTTONUP => {
                if let Ok(mut c) = CLIQUE.lock() {
                    *c = Some((l.0 as i16 as i32, (l.0 >> 16) as i16 as i32));
                }
            }
            _ => {}
        }
    }
    if dormindo() {
        match m {
            WM_NCHITTEST => {
                // só com o mouse mesmo em cima: o jogo deixa o cursor escondido no meio da tela dele
                let mut p = POINT::default();
                let mut c = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
                if GetCursorInfo(&mut c).is_ok() && c.flags.0 & 1 != 0 && GetCursorPos(&mut p).is_ok() && WindowFromPoint(p) == h {
                    acordar();
                }
            }
            WM_ACTIVATE if w.0 & 0xFFFF != 0 => acordar(),
            _ => {}
        }
    }
    DefSubclassProc(h, m, w, l)
}
pub fn iniciar(w: &Window) -> tauri::Result<()> {
    if let Ok(mut a) = APP.lock() {
        *a = Some(w.app_handle().clone());
    }
    let h = HWND(w.hwnd()?.0 as *mut c_void);
    unsafe {
        let _ = SetWindowSubclass(h, Some(quadro), 7, 0);
        // a página é uma janela filha: sem isto o Windows pintaria por cima dela
        SetWindowLongPtrW(h, GWL_STYLE, GetWindowLongPtrW(h, GWL_STYLE) | WS_CLIPCHILDREN.0 as isize);
    }
    abrir(w)
}
