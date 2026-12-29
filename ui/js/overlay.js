"use strict";
// Torres e presentes por cima do mapa do jogo. A janela não recebe o mouse: src/overlay.rs avisa cliques, rodinha e posição.
const EV = window.__TAURI__.event, $ = id => document.getElementById(id);
const PONTOS = { principal: k => MAPS[k].torres, evento: k => MAPS[k].presentes };
const NOME = { principal: ["torre", "visitada"], evento: ["presente", "coletado"] };
const LISTA = Object.keys(PONTOS);

// ---------- onde o jogo desenha o mapa ----------
// Medido no Hunt em 3440x1440 (erro médio 0,2 px): na interface 16:9 de 2560x1440, o quadrado do mapa
// tem 983,95 px e começa em (789,22; 199,88). Tudo é proporcional à altura da interface.
const JOGO = { h: 1440, x: 789.22, y: 199.88, lado: 983.95 };
// Zoom do jogo: x1,1 por passo para perto e x0,9 para longe, de 1 a 8, com o ponto sob o mouse parado
// e o mapa sempre cobrindo o quadrado. O jogo guarda o zoom entre uma abertura e outra.
// A conta só vale até a rodinha parar: aí a foto do mapa confirma o zoom de verdade (encaixe.js).
const Z = { z: 1, x: 0, y: 0, perdido: false, espera: false };   // x e y em fração do lado do quadrado, de 1-z a 0
let certo = { z: 1, x: 0, y: 0 }, giros = [], ultimo = 0, tUltimo = -1e9;   // último zoom confirmado e os giros desde então
let q = { x: 0, y: 0, l: 1 }, u = 1, dpr = 1, altura = 0;

let est = null, pecas = [], sobre = null, naMao = null;   // naMao: marcador escolhido no painel
const t = k => IDIOMAS[est.lingua].t[k];

function medir() {
  dpr = window.devicePixelRatio || 1;
  u = (altura || innerHeight * dpr) / JOGO.h / dpr;   // px da página para cada px da interface do jogo em 1440p
  q = { x: JOGO.x * u, y: JOGO.y * u, l: JOGO.lado * u };
  const s = document.documentElement.style, d = Math.max(14, q.l * .027);
  s.setProperty("--u", u + "px"); s.setProperty("--d", d + "px"); s.setProperty("--dg", d * 1.3 + "px");
  const v = $("vp").style;
  v.left = q.x + "px"; v.top = q.y + "px"; v.width = v.height = q.l + "px";
  $("aviso").style.left = q.x + q.l / 2 + "px"; $("aviso").style.top = q.y + q.l / 2 + "px";
}
/** Só muda de lugar: o tamanho dos pontos é o mesmo em qualquer zoom. */
function posicionar() {
  $("pontos").hidden = !!Z.perdido || Z.espera; $("aviso").hidden = Z.perdido !== "aviso";
  if ($("pontos").hidden) return;
  for (const p of pecas) p.e.style.transform = `translate(${(Z.x + p.x / MAP_SIZE * Z.z) * q.l}px, ${(Z.y + p.y / MAP_SIZE * Z.z) * q.l}px)`;
}
function desenhar() {
  if (!est) return;
  document.documentElement.lang = est.lingua;
  const w = $("pontos"); w.innerHTML = ""; pecas = [];
  for (const c of LISTA) if (est.filtros[c]) PONTOS[c](est.mapa).forEach(([x, y], i) => {
    const e = document.createElement("div"), on = est.v[c][est.mapa].includes(i);
    e.className = "dot" + (c === "evento" ? " gift" : "");
    e.innerHTML = `<svg viewBox="0 0 40 40">${on ? FEITO[c] : SVG[c]}</svg>`;
    e.ponto = { c, i }; w.appendChild(e); pecas.push({ e, x, y });
  });
  est.marcas[est.mapa].forEach(([m, x, y], i) => {
    const e = document.createElement("div"); e.className = "dot marca"; e.innerHTML = `<img src="img/marcas/${m}.webp" alt="">`;
    e.marca = { m, i }; w.appendChild(e); pecas.push({ e, x, y });
  });
  const mk = $("marcas"); mk.innerHTML = "";
  for (const m of MARCAS) {
    const b = document.createElement("button"); b.tipo = m; b.className = m === naMao ? "atual" : "";
    b.innerHTML = `<img src="img/marcas/${m}.webp" alt="">`; mk.appendChild(b);
  }
  $("aviso").textContent = t("realinhar"); $("limpar").textContent = t("resetar");
  const l = $("mapas").querySelector("div"); l.innerHTML = "";
  for (const k of ORDER) {
    const b = document.createElement("button"); let v = 0, n = 0;
    for (const c of LISTA) if (est.filtros[c]) { v += est.v[c][k].length; n += PONTOS[c](k).length; }
    b.className = k === est.mapa ? "atual" : ""; b.mapa = k;
    b.innerHTML = `${MAPS[k].label}<small>${n ? `${v} / ${n}` : "–"}</small>`;
    l.appendChild(b);
  }
  sobre = null; $("tip").classList.remove("show");
  posicionar();
}

// ---------- mouse ----------
const alvo = (x, y) => { const e = document.elementFromPoint(x, y); const a = e && e.closest(".dot, #canto button");
  return a && a.ponto && naMao ? null : a; };   // com um marcador na mão, o clique em cima de uma torre coloca o marcador
function apontar(x, y) {
  const e = alvo(x, y);
  if (e === sobre) return;
  if (sobre) sobre.classList.remove("sobre");
  sobre = e;
  if (e) e.classList.add("sobre");
  e && (e.ponto || e.marca || e.tipo) ? dica(e) : $("tip").classList.remove("show");
}
const nomeMarca = m => t("marcas")[MARCAS.indexOf(m)];
function dica(e) {
  const tp = $("tip"), r = e.getBoundingClientRect(), folga = 12 * u;
  if (!e.ponto) {
    const m = e.tipo || e.marca.m;
    tp.innerHTML = `<span>${nomeMarca(m)} <i>· ${t(e.tipo ? "colocar" : "tirar")}</i></span>`;
    // a dica do painel abre para baixo, por cima do próprio painel, para não tapar os Traits do jogo
    return mostrarDica(tp, r, folga, !!e.tipo);
  }
  const { c, i } = e.ponto, f = foto(est.mapa, c, i), on = est.v[c][est.mapa].includes(i);
  tp.innerHTML = (f ? `<img src="${f}" alt="">` : "") + `<span>${t(NOME[c][0])} ${i + 1} <i>· ${t(on ? NOME[c][1] : "clique")}</i></span>` + (f ? "" : `<small>${t("semFoto")}</small>`);
  mostrarDica(tp, r, folga, false);
}
function mostrarDica(tp, r, folga, baixo) {
  const w = tp.offsetWidth, h = tp.offsetHeight;
  const x = Math.max(4, Math.min(innerWidth - w - 4, r.left + r.width / 2 - w / 2));
  const y = !baixo && r.top - folga - h > 4 ? r.top - folga - h : r.bottom + folga;
  tp.style.transform = `translate(${x}px, ${y}px)`;
  tp.classList.add("show");
}
function clicar(x, y) {
  if (!est) return;
  const e = alvo(x, y);
  if (!e) {
    const px = (x - q.x) / q.l, py = (y - q.y) / q.l;
    if (!naMao || px < 0 || py < 0 || px > 1 || py > 1 || Z.perdido || Z.espera) return;   // sem saber o lugar do mapa, não coloca
    const no = v => Math.round(Math.min(1, Math.max(0, v)) * MAP_SIZE * 10) / 10, m = [naMao, no((px - Z.x) / Z.z), no((py - Z.y) / Z.z)];
    est.marcas[est.mapa].push(m); EV.emitTo("main", "mapa-poe", { mapa: est.mapa, m });
  } else if (e.tipo) naMao = naMao === e.tipo ? null : e.tipo;
  else if (e.marca) {
    est.marcas[est.mapa].splice(e.marca.i, 1); EV.emitTo("main", "mapa-tira", { mapa: est.mapa, i: e.marca.i });
  } else if (e.id === "limpar") {
    for (const c of LISTA) if (est.filtros[c]) est.v[c][est.mapa] = [];   // como no programa: só o que está à vista
    est.marcas[est.mapa] = [];
    EV.emitTo("main", "mapa-limpa", { mapa: est.mapa });
  } else if (e.mapa) {
    if (e.mapa === est.mapa) return;
    est.mapa = e.mapa; EV.emitTo("main", "mapa-troca", { mapa: e.mapa });
  } else {
    const { c, i } = e.ponto, v = est.v[c][est.mapa];
    v.includes(i) ? v.splice(v.indexOf(i), 1) : v.push(i);
    EV.emitTo("main", "mapa-marca", { mapa: est.mapa, c, i });
  }
  desenhar(); apontar(x, y);
}
const fica = e => { Z.z = e.z; Z.x = e.x; Z.y = e.y; };
function rodar(x, y, s, ms, n) {
  x = (x - q.x) / q.l; y = (y - q.y) / q.l; ultimo = n;
  if (x < 0 || y < 0 || x > 1 || y > 1) return;   // fora do mapa o jogo também não dá zoom
  if (puxa && puxa.fim) { certo = { z: Z.z, x: Z.x, y: Z.y }; giros = []; puxa = null; Z.espera = true; }   // girou antes de a foto do arrasto chegar
  // giro rápido: não dá para saber se o jogo contou, então os pontos somem até a foto confirmar o lugar
  if (giros.length && ms - giros[giros.length - 1].t < 35) Z.espera = true;
  giros.push({ x, y, s, t: ms });
  if (giros.length > 60) giros.shift();
  if (ms - tUltimo < 12) return posicionar();   // caiu no mesmo quadro do jogo que o giro anterior
  tUltimo = ms; fica(passoZoom(Z, x, y, s));
  if (Z.z === 1) Z.perdido = false;   // no zoom mínimo só existe uma posição possível
  posicionar();
}
const ALCANCE = []; let procurou = 0;
for (let i = 0; i < 16; i++) for (let j = 0; j < 12; j++) { const z = 1.1 ** i * .9 ** j; if (z >= 1 && z < 2.6) ALCANCE.push({ z, x: 0, y: 0 }); }
// ---------- arrastar o mapa ----------
// Com zoom, o mapa do jogo segue o mouse 1 para 1 enquanto o botão esquerdo está apertado.
let puxa = null;   // { de: mouse, ali: lugar do mapa naquele momento, segue }
const noQuadro = (z, x, y) => ({ z, x: Math.min(0, Math.max(1 - z, x)), y: Math.min(0, Math.max(1 - z, y)) });
const puxado = (e, de, x, y) => noQuadro(e.z, e.x + x - de.x, e.y + y - de.y);
function arrastar({ payload: p }) {
  const f = (v, eixo) => (v / dpr - q[eixo]) / q.l, x = f(p.x, "x"), y = f(p.y, "y");
  ultimo = p.n; apontar(-1, -1);
  if (Z.z === 1 && !Z.perdido && !giros.length) return;   // sem zoom o mapa não sai do lugar
  if (!puxa) { puxa = { de: { x: f(p.ax, "x"), y: f(p.ay, "y") }, ali: { ...Z }, segue: false }; Z.espera = true; }   // some até a foto confirmar que ele anda
  if (puxa.segue) fica(puxado(puxa.ali, puxa.de, x, y)); else Z.espera = true;
  if (p.fim) puxa.fim = { x, y };
  posicionar();
}
// ---------- qual mapa está na tela ----------
// Comparando com a imagem de cada mapa, o certo dá nota de 0,35 a 0,75 e os outros, ou uma tela sem mapa, no máximo 0,14.
const RECONHECE = .25;
let vez = 0, visto = false, real = null, fotos = 0, noAbrir = 0;   // vez: conta as aberturas (0 = fechado); real: mapa que o jogo mostra
/** Uma foto por vez; se chegarem outras no meio, só a mais nova interessa. */
let ocupado = false, proxima = null;
async function chegou({ payload }) {
  proxima = payload;
  if (ocupado) return;
  ocupado = true;
  try { while (proxima) { const p = proxima; proxima = null; await conferir(p); } } finally { ocupado = false; }
}
/** Outro mapa que combine melhor com a foto do que o selecionado, ou null. */
async function outroMapa(foto, palpites, raio, tapado, vale) {
  let melhor = { nota: RECONHECE };
  for (const k of ORDER) if (k !== (real || est.mapa)) {
    const ns = await pequena(k);
    await new Promise(r => setTimeout(r));   // deixa passar os avisos do mouse
    if (!vale()) return null;
    const m = encaixar(foto, ns, palpites, raio, tapado);
    if (m.nota > melhor.nota) melhor = { ...m, k };
  }
  return melhor.k ? melhor : null;
}
function mostrarMapa(k) {
  real = k;
  if (est.mapa !== k) { est.mapa = k; EV.emitTo("main", "mapa-troca", { mapa: k }); desenhar(); }
}
/** Confere o lugar do mapa com a foto e corrige os pontos se for preciso. */
async function conferir({ n, g, x, y, parou }) {
  if (!est || !vez) return;
  const agora = vez, vale = () => vez === agora && !(n !== ultimo && ultimo);   // já mexeu de novo ou fechou: esta foto não serve
  let ns = await referencia(real || est.mapa);
  if (!vale()) return;
  const foto = Float32Array.from(atob(g), c => c.charCodeAt(0));
  if (parou) fotos++;
  // os nossos marcadores também saem na foto: as áreas deles não contam
  const areas = Z.perdido || Z.espera ? [] : pecas.map(p => [Z.x + p.x / MAP_SIZE * Z.z, Z.y + p.y / MAP_SIZE * Z.z]), r = .024;
  const d = $("tip").classList.contains("show") ? $("tip").getBoundingClientRect() : null, tapado = (x, y) => {
    for (const a of areas) if (Math.abs(a[0] - x) < r && Math.abs(a[1] - y) < r) return true;
    const X = x * q.l + q.x, Y = y * q.l + q.y;
    return !!d && X > d.left - 4 && X < d.right + 4 && Y > d.top - 4 && Y < d.bottom + 4;
  };
  const min = { z: 1, x: 0, y: 0 }, bom = .35, v = possiveis(certo, giros), aqui = puxa && (puxa.fim || { x: (x / dpr - q.x) / q.l, y: (y / dpr - q.y) / q.l });
  // depois de arrastar: o mapa andou junto com o mouse, ou o jogo não contou o arrasto
  if (puxa) v.push(...v.map(e => puxado(e, puxa.de, aqui.x, aqui.y)), ...(puxa.segue ? [puxado(puxa.ali, puxa.de, aqui.x, aqui.y)] : []));
  v.push(min);
  if (!visto && encaixar(foto, ns, v, .01, tapado).nota < RECONHECE) {
    const o = await outroMapa(foto, [min, certo], .01, tapado, vale);
    if (!vale()) return;
    if (o) { mostrarMapa(o.k); ns = await referencia(o.k); if (!vale()) return; }
    // a primeira foto pode pegar o mapa ainda aparecendo: espera a segunda, com os pontos escondidos
    else if (fotos < 2 && ultimo === noAbrir) { Z.espera = true; return posicionar(); }
  }
  const zooms = [...new Map(v.map(e => [e.z.toFixed(4), e])).values()];
  // quase sempre a conta já está certa: olha primeiro só os zooms vizinhos dela, que é bem mais leve, e o resto se não combinar
  const provaveis = v.filter(e => Math.abs(e.z / Z.z - 1) < .03);
  let m = Z.perdido || !provaveis.length ? { nota: -2 } : encaixar(foto, ns, provaveis, .06, tapado);
  if (m.nota < bom && !Z.perdido && provaveis.length < v.length) m = encaixar(foto, ns, v, .06, tapado);
  if (m.nota < bom && !parou) return;   // com o mouse andando a foto pode falhar: decide quando ele parar
  // zoom conhecido e lugar não: "centralizar no jogador", ou um arrasto que o jogo contou pela metade
  if (m.nota < bom && (Z.perdido || giros.length || puxa) && zooms.length < 12) m = encaixar(foto, ns, zooms, Infinity, tapado);
  // programa aberto com o mapa já aproximado: procura em todos os zooms que a rodinha alcança; duas vezes por abertura, no máximo
  if (m.nota < bom && procurou < 2) {
    procurou++; let l = encaixar(foto, ns, ALCANCE, Infinity, tapado);
    if (!visto && l.nota < RECONHECE) {
      const o = await outroMapa(foto, ALCANCE, Infinity, tapado, vale);
      if (!vale()) return;
      if (o) { l = o; mostrarMapa(o.k); ns = await referencia(o.k); if (!vale()) return; }
    }
    // há zooms quase iguais (1,464 e 1,471): decide entre os vizinhos com a busca fina
    m = encaixar(foto, ns, ALCANCE.filter(a => Math.abs(a.z / l.z - 1) < .02).map(({ z }) => ({ z, x: .5 - (.5 - l.x) * z / l.z, y: .5 - (.5 - l.y) * z / l.z })), .03, tapado);
  }
  if (m.nota < bom) {
    // não reconheceu: melhor esconder do que mostrar no lugar errado
    if (!visto && ultimo === noAbrir && Z.z === 1 && !Z.perdido) return aparecer(false);   // não é o mapa que está na tela
    if (!visto || Z.z > 1 || Z.perdido) { Z.perdido = "aviso"; aparecer(true); }
    Z.espera = false; if (parou && puxa && puxa.fim) puxa = null;
    return posicionar();
  }
  visto = true; real = real || est.mapa; aparecer(true);
  // a foto diz o que o jogo contou; com isso a conta dá a posição exata, sem o arredondamento da foto
  let perto = .9 / 984, exato = null;
  for (const e of v) {
    const d = Math.max(Math.abs(e.x - m.x), Math.abs(e.y - m.y));
    if (Math.abs(e.z - m.z) < 1e-6 && d < perto) { perto = d; exato = e; }
  }
  // encostado numa borda do mapa, a posição também é exata
  const b1 = 1 / 984, borda = v => v > -b1 ? 0 : v < 1 - m.z + b1 ? 1 - m.z : v;
  if (!exato) exato = { z: m.z, x: borda(m.x), y: borda(m.y) };
  Z.perdido = Z.espera = false;
  if (puxa && !puxa.fim) {
    // ainda segurando. Mouse parado: vale a foto. Andando: ela só diz se o mapa está indo junto
    const andou = Math.max(Math.abs(m.x - puxa.ali.x), Math.abs(m.y - puxa.ali.y)) > 4 / 984;
    if (parou) puxa = { de: aqui, ali: { z: exato.z, x: exato.x, y: exato.y }, segue: puxa.segue || andou };
    else { puxa.segue = andou; Z.espera = !andou; }
    if (parou || andou) fica(puxa.segue ? puxado(puxa.ali, puxa.de, aqui.x, aqui.y) : puxa.ali);
    return posicionar();
  }
  puxa = null; certo = { z: exato.z, x: exato.x, y: exato.y }; giros = []; fica(certo); posicionar();
}

const aparecer = sim => document.body.classList.toggle("aberto", sim);
const local = f => ({ payload: p }) => f(p.x / dpr, p.y / dpr, p.s, p.t, p.n);
EV.listen("mapa-mouse", local((x, y) => { if (!puxa || puxa.fim) apontar(x, y); }));
EV.listen("mapa-clique", local(clicar));
EV.listen("mapa-roda", local((x, y, s, ms, n) => { rodar(x, y, s, ms, n); apontar(x, y); }));
EV.listen("mapa-foto", chegou);
EV.listen("mapa-arrasta", arrastar);
EV.listen("mapa-centro", () => { if (Z.z > 1) { Z.perdido = true; apontar(-1, -1); posicionar(); } });
EV.listen("mapa-zera", () => { certo = { z: 1, x: 0, y: 0 }; giros = []; puxa = null; fica(certo); Z.perdido = Z.espera = false; real = null; posicionar(); });
let aberturas = 0;
EV.listen("mapa-abre", ({ payload: { h } }) => {
  vez = ++aberturas; visto = false; real = null; fotos = 0; noAbrir = ultimo; proxima = null;
  if (h !== altura || dpr !== window.devicePixelRatio) {
    altura = h; medir(); posicionar();
  }
  procurou = 0; puxa = null; Z.espera = false; posicionar(); aparecer(true);
});
EV.listen("mapa-fecha", () => { vez = 0; apontar(-1, -1); aparecer(false); if (naMao) { naMao = null; desenhar(); } });
EV.listen("mapa-estado", ({ payload }) => {
  const igual = est && JSON.stringify(est) === JSON.stringify(payload);
  est = payload;
  if (!igual) desenhar();
  referencia(est.mapa);   // a imagem do mapa já fica pronta para conferir o zoom
}).then(() => EV.emitTo("main", "mapa-pede", null));
addEventListener("resize", () => { medir(); posicionar(); });
medir();
