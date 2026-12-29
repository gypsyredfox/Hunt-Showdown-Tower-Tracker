"use strict";
// Onde está o mapa do jogo, com zoom. O jogo conta no máximo um passo da rodinha por quadro, então contar os giros
// não basta: quando ela para, src/overlay.rs manda uma foto da área do mapa na tela (cinza, metade do tamanho)
// e aqui ela é comparada com a imagem do mapa. Só isso é olhado: nada do jogo é lido.
const FOTO = 492;   // lado da foto

/** Tira a luz geral e deixa os traços: valor menos a média em volta. */
function tracos(g, l, raio) {
  const s = new Float64Array((l + 1) * (l + 1)), o = new Float32Array(l * l);
  for (let y = 0; y < l; y++) for (let x = 0, r = 0; x < l; x++) { r += g[y * l + x]; s[(y + 1) * (l + 1) + x + 1] = s[y * (l + 1) + x + 1] + r; }
  for (let y = 0; y < l; y++) {
    const a = Math.max(0, y - raio), b = Math.min(l, y + raio + 1);
    for (let x = 0; x < l; x++) {
      const c = Math.max(0, x - raio), d = Math.min(l, x + raio + 1);
      o[y * l + x] = g[y * l + x] - (s[b * (l + 1) + d] - s[a * (l + 1) + d] - s[b * (l + 1) + c] + s[a * (l + 1) + c]) / ((b - a) * (d - c));
    }
  }
  return o;
}
function metade(g, l, n = 2) {
  const m = l / n | 0, o = new Float32Array(m * m);
  for (let y = 0; y < m; y++) for (let x = 0; x < m; x++) {
    let v = 0;
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) v += g[(y * n + j) * l + x * n + i];
    o[y * m + x] = v / (n * n);
  }
  return o;
}
/** Imagem do mapa em vários tamanhos, para comparar sempre com o mais parecido com o que está na tela. */
function niveis(cinza, l) {
  const v = [];
  for (let g = cinza; l >= 128; g = metade(g, l), l /= 2) v.push({ l, g: tracos(g, l, 5) });
  return v;
}
async function lerMapa(k, l) {
  const i = new Image(); i.src = MAPS[k].file; await i.decode();
  const c = new OffscreenCanvas(l, l).getContext("2d", { willReadFrequently: true }); c.imageSmoothingQuality = "high"; c.drawImage(i, 0, 0, l, l);
  const d = c.getImageData(0, 0, l, l).data, g = new Float32Array(l * l);
  for (let n = 0; n < g.length; n++) g[n] = (d[n * 4] * 77 + d[n * 4 + 1] * 150 + d[n * 4 + 2] * 29) / 256;
  return niveis(g, l);
}
let refs = { k: null, p: null };
function referencia(k) {
  if (refs.k !== k) refs = { k, p: lerMapa(k, MAP_SIZE) };
  return refs.p;
}
/** Versão reduzida, só para reconhecer qual dos mapas está na tela. */
const pequenas = {}, pequena = k => pequenas[k] = pequenas[k] || lerMapa(k, 512);
/** Pontos da foto com mais traço, espalhados; tapado(x, y) diz onde há marcador nosso por cima. */
function amostra(t, l, quantos, tapado, escala) {
  const cel = Math.max(2, Math.round(l / Math.sqrt(quantos))), px = [], py = [], v = [];
  for (let Y = 2; Y < l - cel; Y += cel) for (let X = 2; X < l - cel; X += cel) {
    let m = -1, mx = 0, my = 0;
    for (let y = Y; y < Y + cel; y++) for (let x = X; x < X + cel; x++) { const a = Math.abs(t[y * l + x]); if (a > m && !tapado((x + .5) * escala, (y + .5) * escala)) { m = a; mx = x; my = y; } }
    if (m >= 0) { px.push(mx + .5); py.push(my + .5); v.push(t[my * l + mx]); }
  }
  const n = v.length, media = v.reduce((a, b) => a + b, 0) / n, val = Float32Array.from(v, a => a - media);
  return { n, px: Float32Array.from(px), py: Float32Array.from(py), v: val, e: Math.sqrt(val.reduce((a, b) => a + b * b, 0)) };
}
/** Semelhança (-1 a 1) entre a foto e o mapa com o canto em (ox, oy) e o lado inteiro valendo L. */
function nota(p, ref, ox, oy, L) {
  const { l, g } = ref, f = l / L; let s = 0, q = 0, c = 0;
  for (let i = 0; i < p.n; i++) {
    const x = (p.px[i] - ox) * f - .5, y = (p.py[i] - oy) * f - .5, a = x | 0, b = y | 0;
    if (x < 0 || y < 0 || a >= l - 1 || b >= l - 1) continue;
    const u = x - a, w = y - b, j = b * l + a, v = (g[j] * (1 - u) + g[j + 1] * u) * (1 - w) + (g[j + l] * (1 - u) + g[j + l + 1] * u) * w;
    s += v; q += v * v; c += v * p.v[i];
  }
  const e = Math.sqrt(q - s * s / p.n);
  return e > 0 && p.e > 0 ? c / (e * p.e) : 0;
}
function anota(bons, n, z, x, y) {
  if (bons.length === 3 && n <= bons[2].nota) return;
  const i = bons.findIndex(b => Math.abs(b.x - x) < .03 && Math.abs(b.y - y) < .03);   // o mesmo lugar conta uma vez
  if (i >= 0) { if (n <= bons[i].nota) return; bons.splice(i, 1); }
  bons.push({ nota: n, z, x, y }); bons.sort((a, b) => b.nota - a.nota); bons.length = Math.min(3, bons.length);
}
const nivelPara = (ns, L) => { let b = ns[0]; for (const n of ns) if (n.l >= L * .75) b = n; return b; };

/**
 * foto: cinza FOTO x FOTO. palpites: [{ z, x, y }] em fração do lado do quadrado (x e y de 1-z a 0).
 * raio: quanto procurar em volta de cada palpite, na mesma fração; Infinity = em qualquer lugar.
 * Devolve { z, x, y, nota } do melhor encaixe.
 */
function encaixar(foto, ns, palpites, raio, tapado = () => false) {
  // a busca começa numa versão 4 vezes menor; sem saber o lugar nem o zoom, 6 vezes, porque são muito mais posições
  const longe = raio > 1 && palpites.length > 3, grosso = longe ? 6 : 4, gl = FOTO / grosso, tg = tracos(metade(foto, FOTO, grosso), gl, longe ? 4 : 5), tf = tracos(foto, FOTO, 6);
  const pg = amostra(tg, gl, longe ? 220 : 300, tapado, 1 / gl), pf = amostra(tf, FOTO, 1500, tapado, 1 / FOTO), cand = [];
  for (const { z, x, y } of palpites) {
    const L = gl * z, ref = nivelPara(ns, L), min = gl - L, r = Math.min(raio * gl, L);
    const faixa = c => [Math.max(min, Math.floor(c * gl - r)), Math.min(0, Math.ceil(c * gl + r))];
    const [x0, x1] = faixa(x), [y0, y1] = faixa(y), bons = [];   // os 3 melhores lugares de cada zoom
    for (let oy = y0; ; oy = Math.min(oy + 1, y1)) {
      for (let ox = x0; ; ox = Math.min(ox + 1, x1)) { anota(bons, nota(pg, ref, ox, oy, L), z, ox / gl, oy / gl); if (ox >= x1) break; }
      if (oy >= y1) break;
    }
    cand.push(...bons);
  }
  cand.sort((a, b) => b.nota - a.nota);
  let melhor = { nota: -2 };
  for (const c of cand.slice(0, 14)) {
    const L = FOTO * c.z, ref = nivelPara(ns, L), lim = v => Math.min(0, Math.max(FOTO - L, v)), n = (x, y) => nota(pf, ref, x, y, L);
    let x = c.x * FOTO, y = c.y * FOTO, m = n(x, y);
    for (const passo of [4, 2, 1, .5, .25, .125]) for (let k = 0, andou = true; andou && k < 14; k++) {
      andou = false;
      for (const [i, j] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]]) {
        const a = lim(x + i * passo), b = lim(y + j * passo), v = n(a, b);
        if (v > m) { m = v; x = a; y = b; andou = true; }
      }
    }
    if (m > melhor.nota) melhor = { nota: m, z: c.z, x: x / FOTO, y: y / FOTO };
  }
  return melhor;
}

/** Um passo da rodinha, como o jogo faz. e = estado e mouse em fração do lado do quadrado. */
function passoZoom(e, mx, my, s) {
  const z = Math.min(8, Math.max(1, e.z * (s > 0 ? 1.1 : .9))), f = z / e.z, lim = v => Math.min(0, Math.max(1 - z, v));
  return { z, x: lim(mx - (mx - e.x) * f), y: lim(my - (my - e.y) * f) };
}
/** Todos os estados possíveis depois dos giros: um giro logo depois de outro pode ter caído no mesmo quadro. */
function possiveis(base, giros) {
  let v = [base], antes = -1e9;
  for (const g of giros) {
    const novo = new Map(), junta = e => { const k = `${e.z.toFixed(4)} ${Math.round(e.x * 60)} ${Math.round(e.y * 60)}`; if (!novo.has(k)) novo.set(k, e); };
    for (const e of v) { junta(passoZoom(e, g.x, g.y, g.s)); if (g.t - antes < 60) junta(e); }
    antes = g.t; v = [...novo.values()].slice(0, 300);
  }
  return v;
}
if (typeof module !== "undefined") module.exports = { encaixar, niveis, possiveis, passoZoom, metade, FOTO };
