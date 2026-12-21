//! Atualização obrigatória pelas versões publicadas no GitHub.
//! A versão nova precisa ter dois arquivos: o EXE e o .sha256 dele.

use std::fs;
use std::io::{Read, Write};
use std::time::Duration;

use sha2::{Digest, Sha256};
use tauri::Emitter;

const REPO: &str = "gypsyredfox/Hunt-Showdown-Towers";
const ASSET: &str = "Hunt-Showdown-Towers.exe";
const AGENTE: &str = "HuntShowdownTowers-updater";
const LIMITE: u64 = 200 * 1024 * 1024;

fn partes(s: &str) -> Vec<u64> {
    s.trim().trim_start_matches('v').split('.').map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)).collect()
}
fn mais_nova(nova: &str, atual: &str) -> bool {
    let (mut a, mut b) = (partes(nova), partes(atual));
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}
/// Versão em uso. HUNT_TOWERS_FAKE_VERSION só serve para testar a atualização.
fn versao() -> String {
    std::env::var("HUNT_TOWERS_FAKE_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string())
}
fn agente() -> ureq::Agent {
    // sem limite de tempo total (conexão lenta), só por conexão e por leitura
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(60)).user_agent(AGENTE).build()
}

struct Versao {
    tag: String,
    notas: String,
    exe: String,
    sha: String,
    tamanho: u64,
}

fn ultima() -> Result<Versao, String> {
    let txt = agente()
        .get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
    let arquivos = v["assets"].as_array().cloned().unwrap_or_default();
    let prefixo = format!("https://github.com/{REPO}/releases/download/");
    let achar = |nome: &str| -> Result<(String, u64), String> {
        let a = arquivos.iter().find(|a| a["name"].as_str() == Some(nome)).ok_or(format!("a versão nova não tem {nome}"))?;
        let url = a["browser_download_url"].as_str().unwrap_or("").to_string();
        if !url.starts_with(&prefixo) {
            return Err("endereço de download inesperado".into());
        }
        Ok((url, a["size"].as_u64().unwrap_or(0)))
    };
    let (exe, tamanho) = achar(ASSET)?;
    let (sha, _) = achar(&format!("{ASSET}.sha256"))?;
    Ok(Versao { tag: v["tag_name"].as_str().ok_or("versão sem nome")?.into(), notas: v["body"].as_str().unwrap_or("").into(), exe, sha, tamanho })
}

#[tauri::command]
pub fn app_version() -> String {
    versao()
}

#[tauri::command]
pub async fn app_update_check() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (cur, r) = (versao(), ultima()?);
        Ok(serde_json::json!({
            "atual": cur, "nova": r.tag.trim_start_matches('v'), "pendente": mais_nova(&r.tag, &cur), "notas": r.notas, "tamanho": r.tamanho
        }))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Baixa o EXE novo, confere o SHA-256, troca o arquivo e reinicia o programa.
#[tauri::command]
pub async fn app_update_install(app: tauri::AppHandle) -> Result<(), String> {
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || instalar(&app2)).await.map_err(|e| e.to_string())??;
    app.exit(0);
    Ok(())
}

fn instalar(app: &tauri::AppHandle) -> Result<(), String> {
    let v = ultima()?;
    if !mais_nova(&v.tag, &versao()) {
        return Err("o programa já está na versão mais nova".into());
    }
    let ag = agente();
    let esperado = ag.get(&v.sha).call().map_err(|e| e.to_string())?.into_string().map_err(|e| e.to_string())?;
    let esperado = esperado.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    if esperado.len() != 64 || !esperado.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("arquivo de conferência inválido".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (novo, velho) = (exe.with_extension("exe.new"), exe.with_extension("exe.old"));
    let r = baixar(app, &ag, &v, &novo, &esperado);
    if r.is_err() {
        let _ = fs::remove_file(&novo);
        return r;
    }
    let _ = fs::remove_file(&velho);
    fs::rename(&exe, &velho).map_err(|e| {
        let _ = fs::remove_file(&novo);
        format!("não consegui trocar o programa: {e}")
    })?;
    if let Err(e) = fs::rename(&novo, &exe) {
        let _ = fs::rename(&velho, &exe);
        return Err(format!("não consegui trocar o programa: {e}"));
    }
    if let Err(e) = std::process::Command::new(&exe).args(["--atualizado", &std::process::id().to_string()]).env_remove("HUNT_TOWERS_FAKE_VERSION").spawn() {
        let _ = fs::remove_file(&exe);
        let _ = fs::rename(&velho, &exe);
        return Err(format!("não consegui reiniciar: {e}"));
    }
    Ok(())
}

fn baixar(app: &tauri::AppHandle, ag: &ureq::Agent, v: &Versao, novo: &std::path::Path, esperado: &str) -> Result<(), String> {
    let resp = ag.get(&v.exe).call().map_err(|e| e.to_string())?;
    let total: u64 = resp.header("Content-Length").and_then(|s| s.parse().ok()).unwrap_or(v.tamanho);
    let mut leitor = resp.into_reader().take(LIMITE);
    let mut saida = fs::File::create(novo).map_err(|e| format!("não consegui gravar na pasta do programa: {e}"))?;
    let (mut hash, mut baixado, mut aviso, mut buf, mut inicio) = (Sha256::new(), 0u64, 0u64, vec![0u8; 64 * 1024], Vec::new());
    loop {
        let n = leitor.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if inicio.len() < 2 {
            inicio.extend_from_slice(&buf[..n.min(2)]);
        }
        hash.update(&buf[..n]);
        saida.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        baixado += n as u64;
        if baixado - aviso > 128 * 1024 || baixado == total {
            aviso = baixado;
            let _ = app.emit("atualizacao-progresso", serde_json::json!({ "baixado": baixado, "total": total }));
        }
    }
    saida.sync_all().map_err(|e| e.to_string())?;
    let obtido: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if obtido != esperado || !inicio.starts_with(b"MZ") {
        return Err("o arquivo baixado não confere (download incompleto). Tente de novo.".into());
    }
    Ok(())
}

/// No começo do programa: espera a versão antiga fechar e apaga o que sobrou da troca.
pub fn depois_de_atualizar() {
    let args: Vec<String> = std::env::args().collect();
    let veio = args.iter().any(|a| a == "--atualizado");
    let Ok(exe) = std::env::current_exe() else { return };
    let velho = exe.with_extension("exe.old");
    // o Windows só deixa apagar o EXE antigo depois que ele fechou de vez
    for _ in 0..if veio { 80 } else { 1 } {
        if !velho.exists() || fs::remove_file(&velho).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = fs::remove_file(exe.with_extension("exe.new"));
}

#[cfg(test)]
mod testes {
    use super::mais_nova;
    #[test]
    fn compara_versoes() {
        assert!(mais_nova("v1.1.0", "1.0.9"));
        assert!(mais_nova("1.10.0", "1.9.9"));
        assert!(!mais_nova("v1.1.0", "1.1.0"));
        assert!(!mais_nova("1.1", "1.1.0"));
        assert!(!mais_nova("1.0.9", "1.1.0"));
    }
}
