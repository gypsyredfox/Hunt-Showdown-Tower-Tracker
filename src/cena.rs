//! O que aparece no mapa por cima do jogo: pontos, marcadores, painel e dica. Só contas e desenho, sem janela.

use serde_json::{json, Value};
use windows::core::Result;

use crate::desenho::{cor, Caixa, Folha, Pintor, Ponto, Tela, APAGADA, CLARA};
use crate::encaixe::{Lugar, INTEIRO};

/// Lado da imagem do mapa: as posições dos pontos são nela.
pub const LADO: f64 = 2048.0;
pub const MARCAS: [&str; 10] = ["inimigo", "armadilha", "barril", "municao", "especial", "cura", "ferramentas", "caixa", "traco", "dinheiro"];
pub const CAMADAS: [&str; 2] = ["principal", "evento"];

/// Um dos quatro mapas.
#[derive(Clone, Default)]
pub struct Mapa {
    pub chave: String,
    pub nome: String,
    pub arquivo: String,
    /// Torres e presentes.
    pub pontos: [Vec<(f64, f64)>; 2],
    pub sem_foto: Vec<usize>,
    pub feitos: [Vec<usize>; 2],
    pub marcas: Vec<(usize, f64, f64)>,
}
/// O progresso e os textos, como a janela principal mandou. As mudanças feitas no jogo entram aqui na hora.
#[derive(Clone, Default)]
pub struct Modelo {
    pub mapas: Vec<Mapa>,
    pub atual: usize,
    pub filtros: [bool; 2],
    pub lingua: String,
    textos: Value,
}
impl Modelo {
    pub fn ler(v: &Value) -> Option<Modelo> {
        let numeros = |v: &Value| -> Vec<usize> { v.as_array().into_iter().flatten().filter_map(|n| n.as_u64()).map(|n| n as usize).collect() };
        let mut mapas = Vec::new();
        for m in v["mapas"].as_array()? {
            let k = m["chave"].as_str()?;
            let pontos = |c: &str| -> Vec<(f64, f64)> { m[c].as_array().into_iter().flatten().filter_map(|p| Some((p[0].as_f64()?, p[1].as_f64()?))).collect() };
            mapas.push(Mapa {
                chave: k.into(),
                nome: m["nome"].as_str()?.into(),
                arquivo: m["arquivo"].as_str()?.into(),
                pontos: [pontos("torres"), pontos("presentes")],
                sem_foto: numeros(&m["semFoto"]),
                feitos: [numeros(&v["v"]["principal"][k]), numeros(&v["v"]["evento"][k])],
                marcas: v["marcas"][k].as_array().into_iter().flatten().filter_map(|p| Some((MARCAS.iter().position(|m| p[0] == *m)?, p[1].as_f64()?, p[2].as_f64()?))).collect(),
            });
        }
        let atual = mapas.iter().position(|m| v["mapa"] == m.chave.as_str())?;
        Some(Modelo { mapas, atual, filtros: [v["filtros"]["principal"] == true, v["filtros"]["evento"] == true], lingua: v["lingua"].as_str().unwrap_or("en").into(), textos: v["textos"].clone() })
    }
    fn t(&self, k: &str) -> &str {
        self.textos[k].as_str().unwrap_or("")
    }
    /// Escreve o progresso no formato de estado.json, sem mexer no resto do arquivo.
    pub fn gravar_em(&self, arquivo: &mut Value) {
        arquivo["current"] = json!(self.mapas[self.atual].chave);
        for m in &self.mapas {
            let ordem = |v: &[usize]| {
                let mut v = v.to_vec();
                v.sort_unstable();
                json!(v)
            };
            arquivo[&m.chave] = json!({ "visited": ordem(&m.feitos[0]) });
            arquivo["evento"][&m.chave] = json!({ "visited": ordem(&m.feitos[1]) });
            arquivo["marcas"][&m.chave] = json!(m.marcas.iter().map(|(t, x, y)| json!([MARCAS[*t], x, y])).collect::<Vec<_>>());
        }
    }
    /// Quantos feitos e quantos ao todo, contando os filtros ligados.
    fn conta(&self, k: usize) -> (usize, usize) {
        (0..2).filter(|c| self.filtros[*c]).fold((0, 0), |s, c| (s.0 + self.mapas[k].feitos[c].len(), s.1 + self.mapas[k].pontos[c].len()))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alvo {
    /// Torre (0) ou presente (1) e o número.
    Ponto(usize, usize),
    Marca(usize),
    Tipo(usize),
    Mapa(usize),
    Limpar,
    /// Marcador do menu do botão direito.
    Opcao(usize),
}

/// Se dá para confiar no lugar do mapa.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Certeza {
    Sei,
    /// Os pontos somem até a foto confirmar.
    Espera,
    Perdido,
    /// Perdido, e pede para afastar o zoom.
    Aviso,
}

/// Medidas para uma altura de interface. Tudo em pontos da tela, a partir do canto da área 16:9 do jogo.
/// Na interface de 2560x1440, o quadrado do mapa tem 983,95 e começa em (789,22; 199,88): medido no jogo.
#[derive(Clone, Copy, Default)]
pub struct Medidas {
    /// Um ponto da interface de 1440.
    pub u: f32,
    pub mapa: Caixa,
    d: f32,
    canto: Caixa,
    tipos: [Caixa; 10],
    mapas: [Caixa; 4],
    limpar: Caixa,
}
impl Medidas {
    pub fn novas(altura: i32) -> Medidas {
        let u = altura as f32 / 1440.0;
        let mapa = Caixa::nova(789.22 * u, 199.88 * u, 983.95 * u, 983.95 * u);
        let b = 1.0; // borda dos botões
        let hb = 13.0 * u + (24.0 + 18.0) * 1.15 * u + 2.0 * b;
        let hl = 13.0 * u + 24.0 * 1.15 * u + 2.0 * b;
        let h = 84.0 * u + 2.0 * hb + 16.0 * u + hl + 10.0 * u;
        let canto = Caixa::nova((2560.0 - 55.0 - 558.0) * u, 1430.0 * u - h, 558.0 * u, h);
        let (x, l) = (canto.x + 20.0 * u, 518.0 * u);
        let passo = (l - 48.0 * u) / 9.0;
        let topo = canto.y + 84.0 * u;
        let meio = (l - 8.0 * u) / 2.0;
        Medidas {
            u,
            mapa,
            d: (mapa.w * 0.027).max(14.0),
            canto,
            tipos: std::array::from_fn(|i| Caixa::nova(x + passo * i as f32, canto.y + 11.0 * u, 48.0 * u, 48.0 * u)),
            mapas: std::array::from_fn(|i| Caixa::nova(x + (meio + 8.0 * u) * (i % 2) as f32, topo + (hb + 8.0 * u) * (i / 2) as f32, meio, hb)),
            limpar: Caixa::nova(x, topo + 2.0 * hb + 16.0 * u, l, hl),
        }
    }
    /// O painel com a pincelada, que passa um pouco dos lados.
    pub fn painel(&self) -> Caixa {
        let (c, u) = (self.canto, self.u);
        Caixa::nova(c.x - 24.0 * u, c.y - 6.0 * u, c.w + 48.0 * u, 1440.0 * u - c.y + 6.0 * u)
    }
}

/// Menu do botão direito: os marcadores ao lado do ponto clicado.
#[derive(Clone, Copy)]
pub struct Menu {
    /// O ponto clicado, no desenho do mapa (0 a 2048) e na área do jogo.
    pub no: (f64, f64),
    pub em: (f32, f32),
    pub caixa: Caixa,
}
impl Menu {
    /// Duas fileiras de cinco, com o nome embaixo; abre para o lado em que cabe dentro do mapa.
    fn novo(no: (f64, f64), (x, y): (f32, f32), med: &Medidas) -> Menu {
        let (q, u) = (med.mapa, med.u);
        let (w, h, folga) = (292.0 * u, 154.0 * u, 16.0 * u);
        let lado = |p: f32, t: f32, fim: f32| if p + folga + t > fim { p - folga - t } else { p + folga };
        let caixa = Caixa::nova(lado(x, w, q.x + q.w).round(), lado(y, h, q.y + q.w).round(), w.ceil(), h.ceil());
        Menu { no, em: (x, y), caixa }
    }
    fn opcao(&self, i: usize, u: f32) -> Caixa {
        Caixa::nova(self.caixa.x + (12.0 + 55.0 * (i % 5) as f32) * u, self.caixa.y + (12.0 + 55.0 * (i / 5) as f32) * u, 48.0 * u, 48.0 * u)
    }
}

pub struct Cena {
    pub m: Modelo,
    pub med: Medidas,
    pub lugar: Lugar,
    pub certeza: Certeza,
    pub sobre: Option<Alvo>,
    /// Marcador escolhido no painel.
    pub na_mao: Option<usize>,
    pub menu: Option<Menu>,
}
impl Cena {
    pub fn nova(m: Modelo, altura: i32) -> Cena {
        Cena { m, med: Medidas::novas(altura), lugar: INTEIRO, certeza: Certeza::Sei, sobre: None, na_mao: None, menu: None }
    }
    pub fn mapa(&self) -> &Mapa {
        &self.m.mapas[self.m.atual]
    }
    pub fn mapa_mut(&mut self) -> &mut Mapa {
        &mut self.m.mapas[self.m.atual]
    }
    pub fn confia(&self) -> bool {
        self.certeza == Certeza::Sei
    }
    /// Fração do quadrado do mapa em que está este ponto da área do jogo.
    pub fn fracao(&self, x: f64, y: f64) -> (f64, f64) {
        let q = self.med.mapa;
        ((x - q.x as f64) / q.w as f64, (y - q.y as f64) / q.w as f64)
    }
    /// O ponto do desenho do mapa (0 a 2048) que está neste lugar da tela. Sem saber onde o mapa está, nenhum.
    pub fn no_mapa(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let (px, py) = self.fracao(x, y);
        let no = |v: f64| (v.clamp(0.0, 1.0) * LADO * 10.0).round() / 10.0;
        (self.confia() && (0.0..=1.0).contains(&px) && (0.0..=1.0).contains(&py)).then(|| (no((px - self.lugar.x) / self.lugar.z), no((py - self.lugar.y) / self.lugar.z)))
    }
    pub fn abrir_menu(&mut self, x: f64, y: f64) -> bool {
        let Some(no) = self.no_mapa(x, y) else { return false };
        (self.menu, self.na_mao, self.sobre) = (Some(Menu::novo(no, (x as f32, y as f32), &self.med)), None, None);
        true
    }
    /// Onde cada coisa aparece, na ordem em que é desenhada: (o quê, fração x, fração y, diâmetro).
    fn pecas(&self) -> Vec<(Alvo, f64, f64, f32)> {
        let (m, l, mut v) = (self.mapa(), self.lugar, Vec::new());
        let mut por = |a, x: f64, y: f64, d| v.push((a, l.x + x / LADO * l.z, l.y + y / LADO * l.z, d));
        for c in (0..2).filter(|c| self.m.filtros[*c]) {
            for (i, (x, y)) in m.pontos[c].iter().enumerate() {
                por(Alvo::Ponto(c, i), *x, *y, if c == 0 { self.med.d } else { self.med.d * 1.3 });
            }
        }
        for (i, (_, x, y)) in m.marcas.iter().enumerate() {
            por(Alvo::Marca(i), *x, *y, self.med.d * 1.3);
        }
        v
    }
    /// Lugares da foto cobertos pelos nossos pontos, em fração do quadrado.
    pub fn cobertos(&self) -> Vec<(f64, f64)> {
        if self.confia() { self.pecas().iter().map(|p| (p.1, p.2)).collect() } else { Vec::new() }
    }
    /// O que está sob o mouse. Com um marcador na mão, o clique em cima de uma torre coloca o marcador.
    pub fn alvo(&self, x: f32, y: f32) -> Option<Alvo> {
        let (m, q) = (&self.med, self.med.mapa);
        // com o menu aberto, só ele responde
        if let Some(n) = &self.menu {
            return (0..MARCAS.len()).find(|i| n.opcao(*i, m.u).tem(x, y)).map(Alvo::Opcao);
        }
        if let Some(i) = m.tipos.iter().position(|c| c.tem(x, y)) {
            return Some(Alvo::Tipo(i));
        }
        if let Some(i) = m.mapas.iter().take(self.m.mapas.len()).position(|c| c.tem(x, y)) {
            return Some(Alvo::Mapa(i));
        }
        if m.limpar.tem(x, y) {
            return Some(Alvo::Limpar);
        }
        if !self.confia() || !q.tem(x, y) {
            return None;
        }
        let a = self.pecas().into_iter().rev().find(|p| {
            let (cx, cy) = (q.x + p.1 as f32 * q.w, q.y + p.2 as f32 * q.w);
            (x - cx).abs() <= p.3 / 2.0 && (y - cy).abs() <= p.3 / 2.0
        })?;
        (!(matches!(a.0, Alvo::Ponto(..)) && self.na_mao.is_some())).then_some(a.0)
    }

    pub fn desenhar_mapa(&self, p: &Pintor, f: &Folha) -> Result<()> {
        let (q, u) = (self.med.mapa, self.med.u);
        p.desenhar(f, |t| {
            if self.certeza == Certeza::Aviso {
                let txt = p.texto(&self.m.lingua, self.m.t("realinhar"), 28.0 * u, 0.0, 35.0 * u, Some(706.0 * u))?;
                let (w, h) = (Pintor::largura(&txt), Pintor::linhas(&txt) * 35.0 * u);
                let c = Caixa::nova((q.w - w) / 2.0 - 26.0 * u, (q.w - h) / 2.0 - 14.0 * u, w + 52.0 * u, h + 28.0 * u);
                t.encher(c, cor(0x0c1013, 0.9));
                t.borda(c, 1.0, cor(0xdae2e4, 0.25));
                t.escrever(&txt, (q.w - w) / 2.0, (q.w - h) / 2.0, CLARA);
            }
            if !self.confia() {
                return Ok(());
            }
            // o canto da janela cai num ponto inteiro da tela; o do quadrado, não
            let (rx, ry) = (q.x - q.x.floor(), q.y - q.y.floor());
            for (a, fx, fy, d) in self.pecas() {
                let (x, y) = (rx + fx as f32 * q.w, ry + fy as f32 * q.w);
                if x < -d || y < -d || x > q.w + d || y > q.w + d {
                    continue;
                }
                let sobre = self.sobre == Some(a);
                match a {
                    Alvo::Ponto(c, i) => t.ponto([Ponto::Torre, Ponto::Presente][c], self.mapa().feitos[c].contains(&i), x, y, if sobre { d * 1.18 } else { d }),
                    Alvo::Marca(i) => t.marcador(self.mapa().marcas[i].0, sobre, x, y, d, u)?,
                    _ => {}
                }
            }
            // mira no ponto exato em que o marcador vai ficar
            if let Some(n) = &self.menu {
                let (x, y, g) = (n.em.0 - q.x.floor(), n.em.1 - q.y.floor(), (2.0 * u).max(1.5));
                for (e, k) in [(1.0, cor(0x000000, 0.8)), (0.0, cor(0xffffff, 1.0))] {
                    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        let (l, c) = (8.0 * u, 8.0 * u); // comprimento do braço e distância do centro ao meio dele
                        let (w, h) = if dx != 0.0 { (l, g) } else { (g, l) };
                        t.encher(Caixa::nova(x + dx * c - w / 2.0, y + dy * c - h / 2.0, w, h).cresce(e), k);
                    }
                }
            }
            Ok(())
        })
    }
    /// O menu do botão direito: (lugar na área do jogo, imagem). Usa a mesma janela da dica.
    pub fn desenhar_menu(&self, p: &Pintor) -> Option<(Caixa, Folha)> {
        let (n, u) = (self.menu.as_ref()?, self.med.u);
        let c = n.caixa;
        let f = Folha::nova(c.w as i32, c.h as i32)?;
        p.desenhar(&f, |t| {
            let todo = Caixa::nova(0.0, 0.0, c.w, c.h);
            t.encher(todo, cor(0x0c1013, 0.95));
            t.borda(todo, 1.0, cor(0xdae2e4, 0.25));
            let mut escolhido = None;
            for i in 0..MARCAS.len() {
                let b = n.opcao(i, u);
                let (b, sobre) = (Caixa { x: b.x - c.x, y: b.y - c.y, ..b }, self.sobre == Some(Alvo::Opcao(i)));
                t.encher(b, if sobre { cor(0x7f1b1d, 1.0) } else { cor(0xdae2e4, 0.05) });
                t.borda(b, 1.0, if sobre { cor(0xffffff, 1.0) } else { cor(0xdae2e4, 0.2) });
                t.icone(i, b.cresce(-(5.0 * u + 1.0)), if sobre { 1.0 } else { 0.86 })?;
                if sobre {
                    escolhido = Some(i);
                }
            }
            let nome = escolhido.and_then(|i| self.m.textos["marcas"][i].as_str()).unwrap_or(self.m.t("escolher"));
            let texto = |tam: f32| p.texto(&self.m.lingua, nome, tam, 0.0, 26.0 * u, None);
            let mut txt = texto(20.0 * u)?;
            let cabe = c.w - 16.0 * u;
            if Pintor::largura(&txt) > cabe {
                txt = texto(20.0 * u * cabe / Pintor::largura(&txt))?;
            }
            t.escrever(&txt, (c.w - Pintor::largura(&txt)) / 2.0, 121.0 * u, if escolhido.is_some() { CLARA } else { APAGADA });
            Ok(())
        })
        .ok()?;
        Some((c, f))
    }

    pub fn desenhar_painel(&self, p: &Pintor, f: &Folha) -> Result<()> {
        let (m, u, j) = (&self.med, self.med.u, self.med.painel());
        let na = |c: Caixa| Caixa { x: c.x - j.x.floor(), y: c.y - j.y.floor(), ..c };
        let c = na(m.canto);
        let botao = |t: &Tela, c: Caixa, atual: bool, sobre: bool| {
            t.encher(c, if atual { cor(0x7f1b1d, 1.0) } else { cor(0xdae2e4, 0.05) });
            t.borda(c, 1.0, if atual { cor(0xd7263d, 1.0) } else { cor(0xdae2e4, if sobre { 0.6 } else { 0.2 }) });
        };
        p.desenhar(f, |t| {
            t.degrade(Caixa::nova(c.x - 4.0 * u, c.y + 24.0 * u, c.w + 10.0 * u, c.h - 16.0 * u), cor(0x050607, 0.9), cor(0x050607, 0.8))?;
            t.pincelada(Caixa::nova(c.x - 24.0 * u, c.y - 6.0 * u, c.w + 48.0 * u, 81.0 * u));
            for (i, b) in m.tipos.iter().enumerate() {
                let (b, atual, sobre) = (na(*b), self.na_mao == Some(i), self.sobre == Some(Alvo::Tipo(i)));
                botao(t, b, atual, sobre);
                t.icone(i, b.cresce(-(5.0 * u + 1.0)), if atual || sobre { 1.0 } else { 0.86 })?;
            }
            for (i, b) in m.mapas.iter().enumerate().take(self.m.mapas.len()) {
                let (b, atual, sobre) = (na(*b), self.m.atual == i, self.sobre == Some(Alvo::Mapa(i)));
                botao(t, b, atual, sobre);
                let k = if atual || sobre { cor(0xffffff, 1.0) } else { cor(0xaab4b6, 1.0) };
                let nome = p.texto(&self.m.lingua, &self.m.mapas[i].nome, 24.0 * u, 0.0, 27.6 * u, None)?;
                t.escrever(&nome, b.x + (b.w - Pintor::largura(&nome)) / 2.0, b.y + 1.0 + 7.0 * u, k);
                let (v, n) = self.m.conta(i);
                let conta = p.texto(&self.m.lingua, &if n > 0 { format!("{v} / {n}") } else { "–".into() }, 18.0 * u, 0.0, 20.7 * u, None)?;
                t.escrever(&conta, b.x + (b.w - Pintor::largura(&conta)) / 2.0, b.y + 1.0 + 34.6 * u, windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F { a: 0.75, ..k });
            }
            let b = na(m.limpar);
            let sobre = self.sobre == Some(Alvo::Limpar);
            botao(t, b, false, sobre);
            let txt = p.texto(&self.m.lingua, self.m.t("resetar"), 24.0 * u, 0.0, 27.6 * u, None)?;
            t.escrever(&txt, b.x + (b.w - Pintor::largura(&txt)) / 2.0, b.y + 1.0 + 7.0 * u, if sobre { cor(0xffffff, 1.0) } else { CLARA });
            // moldura branca do escolhido, por cima de tudo
            let atuais = self.na_mao.map(|i| m.tipos[i]).into_iter().chain([m.mapas[self.m.atual]]);
            for b in atuais {
                t.moldura(na(b).cresce(7.0 * u - 1.0), u);
            }
            Ok(())
        })
    }

    /// Foto e nome do que está sob o mouse: (lugar na área do jogo, imagem).
    pub fn desenhar_dica(&self, p: &mut Pintor) -> Option<(Caixa, Folha)> {
        let (m, u, q) = (&self.m, self.med.u, self.med.mapa);
        let maiuscula = |k: &str| m.t(k).to_string();
        let (nome, acao, foto) = match self.sobre? {
            Alvo::Tipo(i) => (m.textos["marcas"][i].as_str()?.into(), maiuscula("colocar"), None),
            Alvo::Marca(i) => (m.textos["marcas"][self.mapa().marcas.get(i)?.0].as_str()?.into(), maiuscula("tirar"), None),
            Alvo::Ponto(c, i) => {
                let feito = self.mapa().feitos[c].contains(&i);
                let arquivo = (c == 1 || !self.mapa().sem_foto.contains(&(i + 1))).then(|| format!("fotos/{}_{}{:02}.webp", self.mapa().chave, ["t", "p"][c], i + 1));
                (format!("{} {}", m.t(["torre", "presente"][c]), i + 1), maiuscula(if feito { ["visitada", "coletado"][c] } else { "clique" }), Some(arquivo))
            }
            _ => return None,
        };
        let com_foto = matches!(&foto, Some(Some(a)) if p.abrir_foto(a));
        let sem = matches!(&foto, Some(None));
        let (hl, hs) = (20.0 * 1.3 * u, 18.0 * 1.3 * u);
        let antes = format!("{nome} ").encode_utf16().count() as u32;
        let todo = format!("{nome} · {acao}");
        let n = todo.encode_utf16().count() as u32;
        let txt = p.texto(&m.lingua, &todo, 20.0 * u, 0.1, hl, None).ok()?;
        let aviso = if sem { Some(p.texto(&m.lingua, m.t("semFoto"), 18.0 * u, 0.02, hs, None).ok()?) } else { None };
        let (lt, la) = (Pintor::largura(&txt), aviso.as_ref().map_or(0.0, Pintor::largura));
        let (fw, fh) = if com_foto { (460.0 * u, 258.75 * u) } else { (0.0, 0.0) };
        let e = 5.0 * u + 1.0;
        let w = (lt.max(la).max(fw) + 2.0 * e).ceil();
        let h = (2.0 * e + if com_foto { fh + 5.0 * u } else { 0.0 } + hl + if sem { hs } else { 0.0 }).ceil();
        let f = Folha::nova(w as i32, h as i32)?;
        p.desenhar(&f, |t| {
            let c = Caixa::nova(0.0, 0.0, w, h);
            t.encher(c, cor(0x0c1013, 0.95));
            t.borda(c, 1.0, cor(0xdae2e4, 0.25));
            let mut y = e;
            if com_foto {
                t.foto(Caixa::nova((w - fw) / 2.0, y, fw, fh))?;
                y += fh + 5.0 * u;
            }
            t.colorir(&txt, antes, n - antes, APAGADA)?;
            t.escrever(&txt, (w - lt) / 2.0, y, CLARA);
            if let Some(a) = &aviso {
                t.escrever(a, (w - la) / 2.0, y + hl, APAGADA);
            }
            Ok(())
        })
        .ok()?;
        // acima do ponto se couber; a dica do painel abre para baixo, para não tapar os Traits do jogo
        let (alvo, baixo) = match self.sobre? {
            Alvo::Tipo(i) => (self.med.tipos[i], true),
            a => {
                let (_, fx, fy, d) = self.pecas().into_iter().find(|p| p.0 == a)?;
                (Caixa::nova(q.x + fx as f32 * q.w - d / 2.0, q.y + fy as f32 * q.w - d / 2.0, d, d), false)
            }
        };
        let (larg, folga) = (2560.0 * u, 12.0 * u);
        let x = (alvo.x + alvo.w / 2.0 - w / 2.0).min(larg - w - 4.0).max(4.0);
        let y = if !baixo && alvo.y - folga - h > 4.0 { alvo.y - folga - h } else { alvo.y + alvo.h + folga };
        Some((Caixa::nova(x.round(), y.round(), w, h), f))
    }
}
