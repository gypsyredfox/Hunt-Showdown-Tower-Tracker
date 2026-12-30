//! Tamanho da janela em qualquer monitor: ao abrir, ao mudar de monitor (deitado, em pé,
//! outra resolução ou outra escala) e ao girar a tela, a janela se ajusta à área útil.
//! O tamanho escolhido pelo usuário é lembrado separadamente para cada monitor.

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{Monitor, PhysicalPosition, PhysicalSize, Window, WindowEvent};

#[derive(Clone, Copy, PartialEq, Debug)]
struct Ret {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(tecla: i32) -> i16;
}
/// Verdadeiro enquanto o usuário segura o mouse (arrastando ou redimensionando).
fn arrastando() -> bool {
    unsafe { GetAsyncKeyState(1) < 0 || GetAsyncKeyState(2) < 0 }
}

fn area(m: &Monitor) -> Ret {
    let a = m.work_area();
    Ret { x: a.position.x, y: a.position.y, w: a.size.width as i32, h: a.size.height as i32 }
}
fn chave(m: &Monitor) -> String {
    let (p, s) = (m.position(), m.size());
    format!("{}x{}@{},{}*{:.2}", s.width, s.height, p.x, p.y, m.scale_factor())
}
fn atual(w: &Window) -> Option<Ret> {
    let (p, s) = (w.outer_position().ok()?, w.outer_size().ok()?);
    Some(Ret { x: p.x, y: p.y, w: s.width as i32, h: s.height as i32 })
}

/// Tamanho inicial para um monitor sem preferência salva.
fn ideal(a: Ret, escala: f64) -> (i32, i32) {
    let px = |v: f64| (v * escala) as i32;
    let (mw, mh) = (a.w * 94 / 100, a.h * 94 / 100);
    if a.h > a.w {
        // monitor em pé: quase toda a largura, mapa em cima e painel embaixo
        (mw, mh.min(mw * 165 / 100))
    } else {
        (mw.min(px(1400.0).max(a.w * 62 / 100)), mh.min(px(860.0).max(a.h * 80 / 100)))
    }
}

/// Põe a janela com este tamanho externo dentro da área útil, perto de onde ela já está.
fn aplicar(w: &Window, a: Ret, tam: (i32, i32), perto: Option<(i32, i32)>) {
    let (tw, th) = (tam.0.min(a.w), tam.1.min(a.h));
    let (x, y) = perto.unwrap_or((a.x + (a.w - tw) / 2, a.y + (a.h - th) / 2));
    let x = x.clamp(a.x, a.x + a.w - tw);
    let y = y.clamp(a.y, a.y + a.h - th);
    // a posição vai primeiro: em outro monitor a escala (DPI) e a borda mudam
    let _ = w.set_position(PhysicalPosition::new(x, y));
    std::thread::sleep(Duration::from_millis(60));
    let (bw, bh) = match (w.outer_size(), w.inner_size()) {
        (Ok(o), Ok(i)) => (o.width as i32 - i.width as i32, o.height as i32 - i.height as i32),
        _ => (0, 0),
    };
    let _ = w.set_size(PhysicalSize::new((tw - bw).max(1) as u32, (th - bh).max(1) as u32));
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

fn arquivo() -> std::path::PathBuf {
    crate::data_dir().join("janela.json")
}
fn ler() -> Value {
    std::fs::read_to_string(arquivo()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| json!({}))
}

pub fn iniciar(w: Window) {
    let salvo = ler();
    let mut tamanhos: BTreeMap<String, (i32, i32)> = BTreeMap::new();
    if let Some(m) = salvo["tamanhos"].as_object() {
        for (k, v) in m {
            if let (Some(a), Some(b)) = (v[0].as_i64(), v[1].as_i64()) {
                tamanhos.insert(k.clone(), (a as i32, b as i32));
            }
        }
    }
    let monitores = w.available_monitors().unwrap_or_default();
    let ponto = salvo["x"].as_i64().zip(salvo["y"].as_i64()).map(|(x, y)| (x as i32, y as i32));
    let ultimo = salvo["monitor"].as_str().unwrap_or("");
    // reabre no mesmo monitor; se ele não existe mais (ou girou), usa o principal
    let igual = monitores.iter().find(|m| chave(m) == ultimo).cloned();
    let perto = if igual.is_some() { ponto } else { None };
    if let Some(m) = igual.or_else(|| w.primary_monitor().ok().flatten()).or_else(|| monitores.first().cloned()) {
        let a = area(&m);
        aplicar(&w, a, tamanhos.get(&chave(&m)).copied().unwrap_or_else(|| ideal(a, m.scale_factor())), perto);
    }
    if salvo["max"].as_bool() == Some(true) {
        let _ = w.maximize();
    }
    let (avisa, avisos) = std::sync::mpsc::channel();
    w.on_window_event(move |e| {
        if matches!(e, WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
            let _ = avisa.send(());
        }
    });
    std::thread::spawn(move || vigiar(w, tamanhos, avisos));
}

/// Acompanha a janela: troca de monitor, tela girada e tamanho escolhido pelo usuário.
/// Dorme até a janela se mexer; sem isso, só confere a cada 5 s se a tela mudou de resolução ou de posição.
fn vigiar(w: Window, mut tamanhos: BTreeMap<String, (i32, i32)>, avisos: Receiver<()>) {
    let mut monitor = w.current_monitor().ok().flatten().map(|m| (chave(&m), area(&m)));
    let mut antes = atual(&w);
    let mut era_max = w.is_maximized().unwrap_or(false);
    let mut gravado = String::new();
    let mut calma = 0; // voltas seguidas sem nada mudar
    loop {
        if calma < 3 {
            std::thread::sleep(Duration::from_millis(250));
            if avisos.try_iter().count() > 0 {
                calma = 0;
            }
        } else if crate::pagina::dormindo() {
            // com o jogo na frente, nem isso: só acorda se a janela se mexer
            match avisos.recv() {
                Ok(()) => calma = 0,
                Err(_) => return,
            }
        } else {
            match avisos.recv_timeout(Duration::from_secs(5)) {
                Ok(()) => calma = 0,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        if arrastando() {
            calma = 0;
            continue;
        }
        calma += 1;
        if w.is_minimized().unwrap_or(true) {
            continue;
        }
        let Ok(Some(m)) = w.current_monitor() else { continue };
        let (k, a) = (chave(&m), area(&m));
        let maximizada = w.is_maximized().unwrap_or(false);
        let Some(r) = atual(&w) else { continue };
        let mudou = monitor.as_ref().map(|(c, _)| c != &k).unwrap_or(true);
        if !maximizada && (mudou || (era_max && (r.w > a.w || r.h > a.h))) {
            aplicar(&w, a, tamanhos.get(&k).copied().unwrap_or_else(|| ideal(a, m.scale_factor())), Some((r.x, r.y)));
            monitor = Some((k, a));
            era_max = false;
            antes = atual(&w);
            calma = 0;
            continue;
        }
        monitor = Some((k.clone(), a));
        // parada há uma volta: é o tamanho que o usuário escolheu para este monitor
        if antes == Some(r) {
            if !maximizada {
                tamanhos.insert(k.clone(), (r.w, r.h));
            }
            let t: serde_json::Map<String, Value> = tamanhos.iter().map(|(k, v)| (k.clone(), json!([v.0, v.1]))).collect();
            let txt = json!({ "x": r.x, "y": r.y, "max": maximizada, "monitor": k, "tamanhos": t }).to_string();
            if txt != gravado && crate::escrever(&arquivo(), &txt).is_ok() {
                gravado = txt;
            }
        }
        era_max = maximizada;
        antes = Some(r);
    }
}
