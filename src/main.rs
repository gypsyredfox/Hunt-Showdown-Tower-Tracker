#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Hunt Showdown: Tower Tracker (Hunt Showdown: Torres, no Windows em português): um único EXE com a interface inteira embutida.
//! O progresso fica em %LOCALAPPDATA%\HuntShowdownTowers\estado.json e a janela em janela.json.
//! Na primeira vez, importa o arquivo do rastreador antigo
//! (%LOCALAPPDATA%\HuntTowerTracker\hunt_tracker_estado.json).

mod atualizacao;
mod cena;
mod desenho;
mod encaixe;
mod janela;
mod leve;
mod overlay;
mod pagina;
#[cfg(test)]
mod provas;

use std::fs;
use std::path::{Path, PathBuf};

use tauri::Manager;

fn local_appdata() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Local")))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Pasta dos dados. HUNT_TOWERS_DATA_DIR troca a pasta (testes isolados).
pub fn data_dir() -> PathBuf {
    std::env::var_os("HUNT_TOWERS_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| local_appdata().join("HuntShowdownTowers"))
}

pub fn escrever(p: &Path, texto: &str) -> Result<(), String> {
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("json.tmp");
    fs::write(&tmp, texto.as_bytes()).map_err(|e| e.to_string())?;
    fs::rename(&tmp, p).map_err(|e| e.to_string())
}

fn valid(s: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(s).map(|v| v.is_object()).unwrap_or(false)
}

#[tauri::command]
fn load_state() -> String {
    pagina::leu_o_progresso();
    estado_salvo()
}
pub fn estado_salvo() -> String {
    if let Ok(s) = fs::read_to_string(data_dir().join("estado.json")) {
        if valid(&s) {
            return s;
        }
    }
    if std::env::var_os("HUNT_TOWERS_DATA_DIR").is_none() {
        if let Ok(s) = fs::read_to_string(local_appdata().join("HuntTowerTracker").join("hunt_tracker_estado.json")) {
            if valid(&s) {
                return s;
            }
        }
    }
    "{}".into()
}

#[tauri::command]
fn save_state(json: String) -> Result<(), String> {
    if !valid(&json) {
        return Err("estado inválido".into());
    }
    escrever(&data_dir().join("estado.json"), &json)
}

#[tauri::command]
fn show_window(app: tauri::AppHandle, window: tauri::Window) {
    pagina::aparecer(&app);
    // Os testes automáticos rodam o EXE real sem nunca tirar o foco de um jogo.
    if std::env::var_os("HUNT_TOWERS_HIDDEN").is_some() && !cfg!(feature = "prova") {
        leve::pronta();
        return;
    }
    // ao acordar a janela já está no lugar dela: não toma a frente de ninguém
    if !window.is_visible().unwrap_or(false) {
        let _ = window.show();
        leve::trazer(&window);
    }
    leve::pronta();
}

/// Idioma de exibição do Windows ("pt-BR", "ja-JP"...). HUNT_TOWERS_LANG troca a resposta nos testes.
#[tauri::command]
fn idioma_do_windows() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(lcid: u32, nome: *mut u16, tam: i32, opcoes: u32) -> i32;
    }
    if let Ok(l) = std::env::var("HUNT_TOWERS_LANG") {
        return l;
    }
    let mut b = [0u16; 85];
    let n = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, b.as_mut_ptr(), b.len() as i32, 0) };
    String::from_utf16_lossy(&b[..(n - 1).max(0) as usize])
}

/// Perfil do autor no Discord, no navegador padrão. Nos testes escondidos, só devolve o endereço.
#[tauri::command]
async fn abrir_discord() -> Result<String, String> {
    const PERFIL: &str = "https://discord.com/users/1316535684051370056";
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(janela: isize, acao: *const u16, alvo: *const u16, args: *const u16, pasta: *const u16, mostrar: i32) -> isize;
    }
    if std::env::var_os("HUNT_TOWERS_HIDDEN").is_none() {
        let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (acao, alvo) = (w("open"), w(PERFIL));
        let r = unsafe { ShellExecuteW(0, acao.as_ptr(), alvo.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
        if r <= 32 {
            return Err(format!("ShellExecute {r}"));
        }
    }
    Ok(PERFIL.into())
}

/// O nome do programa é "Torres" em português e "Tower Tracker" nos outros idiomas.
#[tauri::command]
fn nomear_janela(window: tauri::Window, portugues: bool) {
    let _ = window.set_title(if portugues { "Hunt Showdown: Torres" } else { "Hunt Showdown: Tower Tracker" });
}

fn main() {
    atualizacao::depois_de_atualizar();
    let mut contexto = tauri::generate_context!();
    if std::env::var_os("HUNT_TOWERS_HIDDEN").is_some() {
        // cópia de teste: não conversa com o programa aberto nem divide a pasta do WebView2 com ele
        contexto.config_mut().identifier = "app.hunttowers.teste".into();
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                pagina::acordar();
                leve::trazer(&w);
            }
        }))
        .setup(|app| {
            {
                let w = tauri::window::WindowBuilder::new(app, "main")
                    .title("Hunt Showdown: Tower Tracker")
                    .inner_size(1400.0, 860.0)
                    .min_inner_size(340.0, 420.0)
                    .center()
                    .visible(false)
                    .build()?;
                nomear_janela(w.clone(), idioma_do_windows().starts_with("pt"));
                leve::iniciar(&w);
                overlay::iniciar(app.handle());
                pagina::iniciar(&w)?;
                janela::iniciar(w);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_state,
            show_window,
            idioma_do_windows,
            nomear_janela,
            abrir_discord,
            leve::mouse_em_cima,
            overlay::overlay_ligado,
            overlay::mapa_estado,
            pagina::pagina_dormir,
            atualizacao::app_version,
            atualizacao::app_update_check,
            atualizacao::novidade,
            atualizacao::app_update_install
        ])
        .run(contexto)
        .expect("falha ao iniciar o programa");
}
