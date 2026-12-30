//! Onde está o mapa do jogo, com zoom. O jogo conta no máximo um passo da rodinha por quadro, então contar os giros
//! não basta: quando ela para, uma foto da área do mapa na tela (cinza, metade do tamanho) é comparada com a imagem
//! do mapa. Só isso é olhado: nada do jogo é lido.

/// Lado da foto.
pub const FOTO: usize = 492;

/// Lugar do mapa: zoom e canto, em fração do lado do quadrado (x e y de 1-z a 0).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lugar {
    pub z: f64,
    pub x: f64,
    pub y: f64,
}
pub const INTEIRO: Lugar = Lugar { z: 1.0, x: 0.0, y: 0.0 };

#[derive(Clone, Copy, Debug)]
pub struct Achado {
    pub nota: f64,
    pub l: Lugar,
}
pub const NADA: Achado = Achado { nota: -2.0, l: INTEIRO };

/// A imagem do mapa num tamanho, já só com os traços.
pub struct Nivel {
    l: usize,
    g: Vec<f32>,
}

/// Tira a luz geral e deixa os traços: valor menos a média em volta.
fn tracos(g: &[f32], l: usize, raio: usize) -> Vec<f32> {
    let k = l + 1;
    let mut s = vec![0f64; k * k];
    for y in 0..l {
        let mut r = 0f64;
        for x in 0..l {
            r += g[y * l + x] as f64;
            s[(y + 1) * k + x + 1] = s[y * k + x + 1] + r;
        }
    }
    let mut o = vec![0f32; l * l];
    for y in 0..l {
        let (a, b) = (y.saturating_sub(raio), l.min(y + raio + 1));
        for x in 0..l {
            let (c, d) = (x.saturating_sub(raio), l.min(x + raio + 1));
            let m = (s[b * k + d] - s[a * k + d] - s[b * k + c] + s[a * k + c]) / ((b - a) * (d - c)) as f64;
            o[y * l + x] = (g[y * l + x] as f64 - m) as f32;
        }
    }
    o
}
pub fn reduzir(g: &[f32], l: usize, n: usize) -> Vec<f32> {
    let m = l / n;
    let mut o = vec![0f32; m * m];
    for y in 0..m {
        for x in 0..m {
            let mut v = 0f32;
            for j in 0..n {
                let i = (y * n + j) * l + x * n;
                v += g[i..i + n].iter().sum::<f32>();
            }
            o[y * m + x] = v / (n * n) as f32;
        }
    }
    o
}
/// Imagem do mapa em vários tamanhos, para comparar sempre com o mais parecido com o que está na tela.
pub fn niveis(cinza: Vec<f32>, l: usize) -> Vec<Nivel> {
    let (mut v, mut g, mut l) = (Vec::new(), cinza, l);
    while l >= 128 {
        v.push(Nivel { l, g: tracos(&g, l, 5) });
        g = reduzir(&g, l, 2);
        l /= 2;
    }
    v
}
/// O maior zoom que estes níveis atendem sem perder precisão.
pub fn alcance(ns: &[Nivel]) -> f64 {
    ns[0].l as f64 / 0.75 / FOTO as f64
}

struct Amostra {
    px: Vec<f32>,
    py: Vec<f32>,
    v: Vec<f32>,
    e: f64,
}
/// Pontos da foto com mais traço, espalhados; tapado(x, y) diz onde há marcador nosso por cima.
fn amostra(t: &[f32], l: usize, quantos: f64, tapado: &dyn Fn(f64, f64) -> bool) -> Amostra {
    let cel = 2.max((l as f64 / quantos.sqrt()).round() as usize);
    let (mut px, mut py, mut v) = (Vec::new(), Vec::new(), Vec::new());
    let mut cy = 2;
    while cy < l - cel {
        let mut cx = 2;
        while cx < l - cel {
            let (mut m, mut mx, mut my) = (-1f32, 0, 0);
            for y in cy..cy + cel {
                for x in cx..cx + cel {
                    let a = t[y * l + x].abs();
                    if a > m && !tapado((x as f64 + 0.5) / l as f64, (y as f64 + 0.5) / l as f64) {
                        (m, mx, my) = (a, x, y);
                    }
                }
            }
            if m >= 0.0 {
                px.push(mx as f32 + 0.5);
                py.push(my as f32 + 0.5);
                v.push(t[my * l + mx]);
            }
            cx += cel;
        }
        cy += cel;
    }
    let media = v.iter().map(|a| *a as f64).sum::<f64>() / v.len().max(1) as f64;
    v.iter_mut().for_each(|a| *a = (*a as f64 - media) as f32);
    let e = v.iter().map(|a| (*a as f64).powi(2)).sum::<f64>().sqrt();
    Amostra { px, py, v, e }
}
/// Semelhança (-1 a 1) entre a foto e o mapa com o canto em (ox, oy) e o lado inteiro valendo lado.
fn nota(p: &Amostra, r: &Nivel, ox: f64, oy: f64, lado: f64) -> f64 {
    let (l, f) = (r.l, (r.l as f64 / lado) as f32);
    let (ox, oy, fim) = (ox as f32, oy as f32, (l - 1) as f32);
    let (mut s, mut q, mut c) = (0f64, 0f64, 0f64);
    for i in 0..p.v.len() {
        let (x, y) = ((p.px[i] - ox) * f - 0.5, (p.py[i] - oy) * f - 0.5);
        if x < 0.0 || y < 0.0 || x >= fim || y >= fim {
            continue;
        }
        let (a, b) = (x as usize, y as usize);
        let (u, w, j) = (x - a as f32, y - b as f32, b * l + a);
        let v = ((r.g[j] * (1.0 - u) + r.g[j + 1] * u) * (1.0 - w) + (r.g[j + l] * (1.0 - u) + r.g[j + l + 1] * u) * w) as f64;
        s += v;
        q += v * v;
        c += v * p.v[i] as f64;
    }
    let e = (q - s * s / p.v.len().max(1) as f64).max(0.0).sqrt();
    if e > 0.0 && p.e > 0.0 { c / (e * p.e) } else { 0.0 }
}
fn anota(bons: &mut Vec<Achado>, n: f64, z: f64, x: f64, y: f64) {
    if bons.len() == 3 && n <= bons[2].nota {
        return;
    }
    // o mesmo lugar conta uma vez
    if let Some(i) = bons.iter().position(|b| (b.l.x - x).abs() < 0.03 && (b.l.y - y).abs() < 0.03) {
        if n <= bons[i].nota {
            return;
        }
        bons.remove(i);
    }
    bons.push(Achado { nota: n, l: Lugar { z, x, y } });
    bons.sort_by(|a, b| b.nota.total_cmp(&a.nota));
    bons.truncate(3);
}
fn nivel_para(ns: &[Nivel], lado: f64) -> &Nivel {
    ns.iter().rfind(|n| n.l as f64 >= lado * 0.75).unwrap_or(&ns[0])
}

/// A foto pronta para comparar. Serve para vários mapas e palpites.
pub struct Foto {
    g: Vec<f32>,
}
impl Foto {
    pub fn nova(cinza: &[u8]) -> Self {
        Foto { g: cinza.iter().map(|c| *c as f32).collect() }
    }
    /// raio: quanto procurar em volta de cada palpite, em fração do quadrado; INFINITY = em qualquer lugar.
    /// para: interrompe a busca quando ela já não interessa.
    pub fn encaixar(&self, ns: &[Nivel], palpites: &[Lugar], raio: f64, tapado: &dyn Fn(f64, f64) -> bool, para: &dyn Fn() -> bool) -> Achado {
        // a busca começa numa versão 4 vezes menor; sem saber o lugar nem o zoom, 6 vezes, porque são muito mais posições
        let longe = raio > 1.0 && palpites.len() > 3;
        let grosso = if longe { 6 } else { 4 };
        let gl = FOTO / grosso;
        let glf = gl as f64;
        let tg = tracos(&reduzir(&self.g, FOTO, grosso), gl, if longe { 4 } else { 5 });
        let pg = amostra(&tg, gl, if longe { 220.0 } else { 300.0 }, tapado);
        let mut cand = Vec::new();
        for p in palpites {
            if para() {
                return NADA;
            }
            let lado = glf * p.z;
            let (r, min, ref_) = ((raio * glf).min(lado), glf - lado, nivel_para(ns, lado));
            let faixa = |c: f64| (min.max((c * glf - r).floor()), 0f64.min((c * glf + r).ceil()));
            let ((x0, x1), (y0, y1)) = (faixa(p.x), faixa(p.y));
            let mut bons = Vec::with_capacity(4); // os 3 melhores lugares de cada zoom
            let mut oy = y0;
            loop {
                let mut ox = x0;
                loop {
                    anota(&mut bons, nota(&pg, ref_, ox, oy, lado), p.z, ox / glf, oy / glf);
                    if ox >= x1 {
                        break;
                    }
                    ox = x1.min(ox + 1.0);
                }
                if oy >= y1 {
                    break;
                }
                oy = y1.min(oy + 1.0);
            }
            cand.extend(bons);
        }
        cand.sort_by(|a: &Achado, b| b.nota.total_cmp(&a.nota));
        let pf = amostra(&tracos(&self.g, FOTO, 6), FOTO, 1500.0, tapado);
        let (ff, mut melhor) = (FOTO as f64, NADA);
        for c in cand.iter().take(14) {
            if para() {
                return NADA;
            }
            let lado = ff * c.l.z;
            let ref_ = nivel_para(ns, lado);
            let lim = |v: f64| 0f64.min((ff - lado).max(v));
            let (mut x, mut y) = (c.l.x * ff, c.l.y * ff);
            let mut m = nota(&pf, ref_, x, y, lado);
            for passo in [4.0, 2.0, 1.0, 0.5, 0.25, 0.125] {
                for _ in 0..14 {
                    let mut andou = false;
                    for (i, j) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
                        let (a, b) = (lim(x + i * passo), lim(y + j * passo));
                        let v = nota(&pf, ref_, a, b, lado);
                        if v > m {
                            (m, x, y, andou) = (v, a, b, true);
                        }
                    }
                    if !andou {
                        break;
                    }
                }
            }
            if m > melhor.nota {
                melhor = Achado { nota: m, l: Lugar { z: c.l.z, x: x / ff, y: y / ff } };
            }
        }
        melhor
    }
}

/// Um passo da rodinha, como o jogo faz: x1,1 para perto e x0,9 para longe, de 1 a 8, com o ponto sob o mouse parado.
pub fn passo_zoom(e: Lugar, mx: f64, my: f64, perto: bool) -> Lugar {
    let z = (e.z * if perto { 1.1 } else { 0.9 }).clamp(1.0, 8.0);
    let f = z / e.z;
    let lim = |v: f64| 0f64.min((1.0 - z).max(v));
    Lugar { z, x: lim(mx - (mx - e.x) * f), y: lim(my - (my - e.y) * f) }
}
#[derive(Clone, Copy, Debug)]
pub struct Giro {
    pub x: f64,
    pub y: f64,
    pub perto: bool,
    /// Em milissegundos.
    pub t: f64,
}
/// Todos os estados possíveis depois dos giros: um giro logo depois de outro pode ter caído no mesmo quadro.
pub fn possiveis(base: Lugar, giros: &[Giro]) -> Vec<Lugar> {
    let (mut v, mut antes) = (vec![base], -1e9);
    for g in giros {
        let mut vistos = std::collections::HashSet::new();
        let mut novo: Vec<Lugar> = Vec::new();
        let mut junta = |e: Lugar| {
            if vistos.insert(((e.z * 1e4).round() as i64, (e.x * 60.0).round() as i64, (e.y * 60.0).round() as i64)) {
                novo.push(e);
            }
        };
        for e in &v {
            junta(passo_zoom(*e, g.x, g.y, g.perto));
            if g.t - antes < 60.0 {
                junta(*e);
            }
        }
        antes = g.t;
        novo.truncate(300);
        v = novo;
    }
    v
}
