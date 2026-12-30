//! Compara o mapa por cima do jogo com o que se espera dele. Os arquivos das provas ficam fora do projeto: sem a pasta
//! em HUNT_TOWERS_PROVAS, estas provas não fazem nada.

use std::fs;

use serde_json::{json, Value};

use crate::cena::{Alvo, Cena, Certeza, Medidas, Modelo, MARCAS};
use crate::desenho::{webp, Caixa, Folha, Pintor};
use crate::encaixe::{niveis, passo_zoom, possiveis, reduzir, Foto, Giro, Lugar, INTEIRO};

fn pasta() -> Option<String> {
    std::env::var("HUNT_TOWERS_PROVAS").ok()
}
fn ui(n: &str) -> Option<Vec<u8>> {
    fs::read(format!("{}/ui/{n}", env!("CARGO_MANIFEST_DIR"))).ok()
}
fn folha(c: Caixa) -> Folha {
    Folha::nova((c.x + c.w).ceil() as i32 - c.x.floor() as i32, (c.y + c.h).ceil() as i32 - c.y.floor() as i32).unwrap()
}
fn guardar(nome: &str, f: &Folha, x: i32, y: i32) {
    let mut d = Vec::new();
    for n in [f.w, f.h, x, y] {
        d.extend(n.to_le_bytes());
    }
    d.extend(f.pontos());
    fs::write(nome, d).unwrap();
}

/// casos.json: [{ nome, altura, dados, lugar: [z, x, y], certeza, na_mao, sobre }]
#[test]
fn desenha_casos() {
    let Some(p) = pasta() else { return };
    let casos: Value = serde_json::from_slice(&fs::read(format!("{p}/casos.json")).unwrap()).unwrap();
    for c in casos.as_array().unwrap() {
        let t = std::time::Instant::now();
        let mut pintor = Pintor::novo(Box::new(ui), &MARCAS).unwrap();
        let abrir = t.elapsed();
        let n = c["nome"].as_str().unwrap();
        let mut cena = Cena::nova(Modelo::ler(&c["dados"]).unwrap(), c["altura"].as_i64().unwrap() as i32);
        let l = |i: usize| c["lugar"][i].as_f64().unwrap();
        cena.lugar = Lugar { z: l(0), x: l(1), y: l(2) };
        if c["certeza"] == "aviso" {
            cena.certeza = Certeza::Aviso;
        }
        cena.na_mao = c["na_mao"].as_u64().map(|n| n as usize);
        if let Some(m) = c["menu"].as_array() {
            assert!(cena.abrir_menu(m[0].as_f64().unwrap(), m[1].as_f64().unwrap()));
        }
        if let Some(m) = c["mouse"].as_array() {
            cena.sobre = cena.alvo(m[0].as_f64().unwrap() as f32, m[1].as_f64().unwrap() as f32);
        }
        let (a, b) = (folha(cena.med.mapa), folha(cena.med.painel()));
        let t = std::time::Instant::now();
        cena.desenhar_mapa(&pintor, &a).unwrap();
        let tm = t.elapsed();
        cena.desenhar_mapa(&pintor, &a).unwrap();
        let t = std::time::Instant::now();
        cena.desenhar_mapa(&pintor, &a).unwrap();
        let tm2 = t.elapsed();
        let t = std::time::Instant::now();
        cena.desenhar_painel(&pintor, &b).unwrap();
        let tp = t.elapsed();
        guardar(&format!("{p}/{n}_0.bin"), &a, cena.med.mapa.x.floor() as i32, cena.med.mapa.y.floor() as i32);
        guardar(&format!("{p}/{n}_1.bin"), &b, cena.med.painel().x.floor() as i32, cena.med.painel().y.floor() as i32);
        let t = std::time::Instant::now();
        let _ = fs::remove_file(format!("{p}/{n}_2.bin"));
        if let Some((q, f)) = if cena.menu.is_some() { cena.desenhar_menu(&pintor) } else { cena.desenhar_dica(&mut pintor) } {
            guardar(&format!("{p}/{n}_2.bin"), &f, q.x as i32, q.y as i32);
        }
        println!("{n}: abrir {abrir:?} mapa {tm:?} mapa de novo {tm2:?} painel {tp:?} dica {:?} sobre {:?}", t.elapsed(), cena.sobre);
    }
}

/// fotos.json: [{ foto, mapa, palpites: [[z, x, y]], raio, nota, z, x, y }] com as respostas da versão em JavaScript
#[test]
fn encaixa_como_antes() {
    let Some(p) = pasta() else { return };
    let casos: Value = serde_json::from_slice(&fs::read(format!("{p}/fotos.json")).unwrap()).unwrap();
    let mut refs = std::collections::HashMap::new();
    let (mut pior_nota, mut pior_lugar, mut trocas, mut n) = (0f64, 0f64, 0, 0);
    for c in casos.as_array().unwrap() {
        let k = c["mapa"].as_str().unwrap().to_string();
        let grande = refs.entry(k.clone()).or_insert_with(|| {
            let (w, _, n, d) = webp(&ui(&format!("img/{k}.webp")).unwrap()).unwrap();
            let g: Vec<f32> = d.chunks_exact(n).map(|p| ((p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) as f32) / 256.0).collect();
            let peq = niveis(reduzir(&g, w as usize, 4), 512);
            (niveis(g, w as usize), peq)
        });
        let f = Foto::nova(&fs::read(c["foto"].as_str().unwrap()).unwrap());
        let ps: Vec<Lugar> = c["palpites"].as_array().unwrap().iter().map(|p| Lugar { z: p[0].as_f64().unwrap(), x: p[1].as_f64().unwrap(), y: p[2].as_f64().unwrap() }).collect();
        let maior = ps.iter().map(|p| p.z).fold(1.0, f64::max);
        let ns = if maior <= crate::encaixe::alcance(&grande.1) { &grande.1 } else { &grande.0 };
        let r = f.encaixar(ns, &ps, c["raio"].as_f64().unwrap_or(f64::INFINITY), &|_, _| false, &|| false);
        let v = |n: &str| c[n].as_f64().unwrap();
        n += 1;
        pior_nota = pior_nota.max((r.nota - v("nota")).abs());
        if v("nota") > 0.35 {
            let d = ((r.l.x - v("x")).abs().max((r.l.y - v("y")).abs())) * 984.0;
            if (r.l.z - v("z")).abs() > 1e-6 || d > 1.0 {
                trocas += 1;
                println!("diferente: {} {k} js {:.4} {:.4} {:.4} nota {:.3} | rust {:?} {:.3}", c["foto"], v("z"), v("x"), v("y"), v("nota"), r.l, r.nota);
            } else {
                pior_lugar = pior_lugar.max(d);
            }
        } else {
            assert!(r.nota < 0.35, "achou onde não havia: {r:?} {}", c["foto"]);
        }
    }
    println!("{n} comparações, maior diferença de nota {pior_nota:.4}, de lugar {pior_lugar:.2} px, diferentes {trocas}");
}

fn modelo() -> Modelo {
    let m = |k: &str, t: Value| json!({ "chave": k, "nome": k, "arquivo": "", "torres": t, "presentes": [[1000, 1000]], "semFoto": [] });
    Modelo::ler(&json!({
        "mapa": "a", "lingua": "pt-BR", "filtros": { "principal": true, "evento": true }, "textos": {},
        "mapas": [m("a", json!([[200, 200], [1800, 300]])), m("b", json!([[5, 5]]))],
        "v": { "principal": { "a": [1], "b": [] }, "evento": { "a": [], "b": [] } },
        "marcas": { "a": [["cura", 500, 600.5], ["nada", 1, 1]], "b": [] }
    }))
    .unwrap()
}
#[test]
fn acha_o_que_esta_sob_o_mouse() {
    for h in [768, 1080, 1440, 2160] {
        let mut c = Cena::nova(modelo(), h);
        let q = Medidas::novas(h).mapa;
        let em = |c: &Cena, x: f64, y: f64| c.alvo(q.x + ((c.lugar.x + x / 2048.0 * c.lugar.z) as f32) * q.w, q.y + ((c.lugar.y + y / 2048.0 * c.lugar.z) as f32) * q.w);
        assert_eq!(em(&c, 200.0, 200.0), Some(Alvo::Ponto(0, 0)));
        assert_eq!(em(&c, 1000.0, 1000.0), Some(Alvo::Ponto(1, 0)));
        assert_eq!(em(&c, 500.0, 600.5), Some(Alvo::Marca(0)));
        assert_eq!(em(&c, 700.0, 1500.0), None);
        c.lugar = passo_zoom(passo_zoom(INTEIRO, 0.2, 0.2, true), 0.2, 0.2, true);
        assert_eq!(em(&c, 200.0, 200.0), Some(Alvo::Ponto(0, 0)));
        c.na_mao = Some(0);
        assert_eq!(em(&c, 200.0, 200.0), None); // com um marcador na mão, coloca em cima da torre
        assert_eq!(em(&c, 500.0, 600.5), Some(Alvo::Marca(0)));
        c.certeza = Certeza::Espera;
        assert_eq!(em(&c, 500.0, 600.5), None); // escondidos não recebem clique
    }
}
#[test]
fn grava_sem_perder_o_resto() {
    let mut a = json!({ "current": "b", "idioma": "fr", "filtros": { "principal": false, "evento": true }, "a": { "visited": [0] }, "evento": { "a": { "visited": [] } } });
    let mut m = modelo();
    m.mapas[0].feitos[0] = vec![1, 0];
    m.gravar_em(&mut a);
    assert_eq!(a["current"], "a");
    assert_eq!(a["idioma"], "fr");
    assert_eq!(a["filtros"]["principal"], false);
    assert_eq!(a["a"]["visited"], json!([0, 1]));
    assert_eq!(a["marcas"]["a"], json!([["cura", 500.0, 600.5]]));
    assert_eq!(a["evento"]["b"]["visited"], json!([]));
}
#[test]
fn giros_com_e_sem_duvida() {
    let g = |t: f64, perto| Giro { x: 0.3, y: 0.7, perto, t };
    assert_eq!(possiveis(INTEIRO, &[g(0.0, true), g(200.0, true)]).len(), 1); // espaçados: só há uma resposta
    let v = possiveis(INTEIRO, &[g(0.0, true), g(20.0, true)]);
    assert_eq!(v.len(), 2); // juntos: o segundo pode não ter contado
    assert!((v[0].z - 1.21).abs() < 1e-9 && (v[1].z - 1.1).abs() < 1e-9);
}
