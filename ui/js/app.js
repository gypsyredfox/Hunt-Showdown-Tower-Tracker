"use strict";
const T = window.__TAURI__;
const HB = window.HuntBridge;   // app Android: arquivo próprio do aparelho
const invoke = (c, a) => {
  if (T) return T.core.invoke(c, a);
  try {
    if (c === "load_state") return Promise.resolve((HB ? HB.load() : localStorage.getItem("ht")) || "{}");
    if (HB && HB.atualizacao && c === "app_update_check") return pedirAoAndroid("check");
    if (HB && HB.atualizacao && c === "app_update_install") return pedirAoAndroid("install");
    if (c === "save_state") { HB ? HB.save(a.json) : localStorage.setItem("ht", a.json); return Promise.resolve(); }
  } catch (e) { return Promise.resolve("{}"); }
  return Promise.reject(new Error("indisponível"));
};
// app Android: procura, baixa e instala a versão nova (android/src); a resposta volta por respostaAtualizacao
const ATUALIZA = !!T || !!(HB && HB.atualizacao), pedidos = {};
const pedirAoAndroid = p => new Promise((sim, nao) => { pedidos[p] = [sim, nao]; HB.atualizacao(p); });
window.respostaAtualizacao = (p, ok, v) => { const r = pedidos[p]; delete pedidos[p]; if (r) r[ok ? 0 : 1](v); };
const $ = id => document.getElementById(id);
const COARSE = matchMedia("(pointer: coarse)").matches;
const EMPE = matchMedia("(max-width: 900px), (max-aspect-ratio: 1/1)");   // mesmo corte do CSS

// ---------- idioma: o do Windows, até a pessoa escolher outro na lista ----------
let lingua = "en", escolhida = null, update = null;
const t = (k, v = {}) => IDIOMAS[lingua].t[k].replace(/\{(\w)\}/g, (_, n) => v[n]);
function traduzir() {
  document.documentElement.lang = lingua;
  for (const e of document.querySelectorAll("[data-t]")) e.innerHTML = t(e.dataset.t);
  $("lingua-img").src = `flags/${IDIOMAS[lingua].bandeira}.svg`;
  for (const o of $("lingua-lista").children) o.setAttribute("aria-selected", o.dataset.l === lingua);
  document.title = "Hunt Showdown: " + t("titulo");
  if (T) invoke("nomear_janela", { portugues: lingua === "pt-BR" }).catch(() => {});
  if (update) notasDaVersao(update);
  if (!$("upd-btn").disabled) $("upd-txt").textContent = t("agora");
  if (lado) { drawDots(); fit(); }   // o cabeçalho pode mudar de altura
  if ($("virada")) festejar();
  paraMapa();   // os textos do mapa por cima do jogo
}
function abrirIdiomas(abrir) {
  $("lingua").classList.toggle("aberta", abrir);
  $("lingua-btn").setAttribute("aria-expanded", abrir);
  if (abrir) ($("lingua-lista").querySelector("[aria-selected=true]") || $("lingua-lista").firstChild).focus();
}
function montarIdiomas() {
  for (const [k, v] of Object.entries(IDIOMAS)) {
    const b = document.createElement("button");
    b.dataset.l = b.lang = k; b.setAttribute("role", "option");
    b.innerHTML = `<img src="flags/${v.bandeira}.svg" alt=""><span>${v.nome}</span>`;
    b.addEventListener("click", () => { lingua = escolhida = k; traduzir(); abrirIdiomas(false); b.blur(); save(); });
    $("lingua-lista").appendChild(b);
  }
  $("lingua-btn").addEventListener("click", () => abrirIdiomas(!$("lingua").classList.contains("aberta")));
  addEventListener("pointerdown", e => { if (!e.target.closest("#lingua")) abrirIdiomas(false); }, true);
  $("lingua").addEventListener("keydown", e => {
    if (e.key === "Escape") { abrirIdiomas(false); $("lingua-btn").focus(); }
    const passo = { ArrowDown: 1, ArrowUp: -1 }[e.key], l = [...$("lingua-lista").children];
    if (passo && $("lingua").classList.contains("aberta")) { e.preventDefault(); l[(l.indexOf(document.activeElement) + passo + l.length) % l.length].focus(); }
  });
}

// ---------- camadas: cada filtro liga uma ----------
const CAMADAS = {
  principal: { pontos: k => MAPS[k].torres, nome: "torre", feito: "visitada" },
  evento: { pontos: k => MAPS[k].presentes, nome: "presente", feito: "coletado" },
};
const LISTA = Object.keys(CAMADAS);
const filtros = { principal: true, evento: true };
const ativas = () => LISTA.filter(c => filtros[c]);

// marcadores que a pessoa coloca no mapa por cima do jogo: { mapa: [[tipo, x, y]] }, em pontos da imagem do mapa
let marcas = {};
let state = {}, current = ORDER[0], tipT = 0;

function fresh() {
  const s = { principal: {}, evento: {} }; marcas = Object.fromEntries(ORDER.map(k => [k, []]));
  for (const k of ORDER) { s.principal[k] = { visited: new Set() }; s.evento[k] = { visited: new Set() }; }
  return s;
}
const marcaBoa = m => Array.isArray(m) && MARCAS.includes(m[0]) && [m[1], m[2]].every(v => Number.isFinite(v) && v >= 0 && v <= MAP_SIZE);
const ints = (a, n) => new Set((Array.isArray(a) ? a : []).filter(i => Number.isInteger(i) && i >= 0 && i < n));
function parse(json) {
  const s = fresh();
  try {
    const raw = JSON.parse(json || "{}");
    for (const k of ORDER) {
      if (raw[k]) {
        s.principal[k].visited = ints(raw[k].visited, MAPS[k].torres.length);
      }
      if (raw.marcas && Array.isArray(raw.marcas[k])) marcas[k] = raw.marcas[k].filter(marcaBoa);
      if (raw.evento && raw.evento[k]) s.evento[k].visited = ints(raw.evento[k].visited, MAPS[k].presentes.length);
    }
    if (ORDER.includes(raw.current)) current = raw.current;
    if (IDIOMAS[raw.idioma]) escolhida = raw.idioma;
    if (raw.filtros) for (const c of LISTA) if (typeof raw.filtros[c] === "boolean") filtros[c] = raw.filtros[c];
  } catch (e) {}
  return s;
}
let saveT = 0;
function writeNow() {
  saveT = 0;
  // as chaves dos mapas mantêm o formato do rastreador antigo; o evento fica em "evento"
  const out = { current, filtros, evento: {}, marcas }, srt = v => [...v].sort((a, b) => a - b);
  if (escolhida) out.idioma = escolhida;
  for (const k of ORDER) {
    out[k] = { visited: srt(state.principal[k].visited) };
    out.evento[k] = { visited: srt(state.evento[k].visited) };
  }
  invoke("save_state", { json: JSON.stringify(out) }).catch(() => {});
}
function save() { paraMapa(); clearTimeout(saveT); saveT = setTimeout(writeNow, 120); }
window.flushSave = () => { if (saveT) { clearTimeout(saveT); writeNow(); } };   // o Android chama ao pausar

// ---------- desenho ----------
// Borda irregular de pincelada (abas e botões).
function brushClip(el, seed) {
  let r = seed * 9301 + 49297; const rnd = () => ((r = (r * 9301 + 49297) % 233280) / 233280);
  const p = [], N = 14;
  for (let i = 0; i <= N; i++) p.push(`${(i / N * 100).toFixed(1)}% ${(rnd() * 14).toFixed(1)}%`);
  p.push(`${100 - rnd() * 1.5}% 50%`);
  for (let i = N; i >= 0; i--) p.push(`${(i / N * 100).toFixed(1)}% ${(100 - rnd() * 14).toFixed(1)}%`);
  p.push(`${rnd() * 2}% 50%`);
  el.style.clipPath = `polygon(${p.join(",")})`;
}

function buildTabs() {
  ORDER.forEach((k, i) => {
    const b = document.createElement("button");
    b.className = "tab"; b.dataset.map = k;
    b.innerHTML = `<i class="brush"></i><span>${MAPS[k].label}</span><span class="count"></span>`;
    brushClip(b.querySelector(".brush"), i + 3);
    b.addEventListener("click", () => { select(k); b.blur(); });
    $("tabs").appendChild(b);
  });
}
function select(k) {
  current = k;
  const nav = $("tabs");
  for (const b of nav.children) {
    const on = b.dataset.map === k;
    b.classList.toggle("active", on);
    if (on && nav.scrollWidth > nav.clientWidth) nav.scrollLeft = b.offsetLeft - (nav.clientWidth - b.offsetWidth) / 2;
  }
  $("mapimg").src = $("mapfundo").src = MAPS[k].file;
  $("nomes").innerHTML = "";
  for (const [txt, x, y, destaque] of MAPS[k].nomes) {
    const e = document.createElement("span");
    e.className = "nome" + (destaque ? " destaque" : "");
    e.textContent = txt.replace(/\|/g, "\n");
    e.style.left = x / MAP_SIZE * 100 + "%"; e.style.top = y / MAP_SIZE * 100 + "%";
    $("nomes").appendChild(e);
  }
  drawDots(); fit(); resetZoom(false); panel(); save();
  // as fotos do mapa aberto já ficam prontas para aparecer na hora
  setTimeout(() => { if (current === k) for (const c of LISTA) CAMADAS[c].pontos(k).forEach((_, i) => { const f = foto(k, c, i); if (f) new Image().src = f; }); }, 400);
}
function drawDots() {
  const wrap = $("dots"); wrap.innerHTML = ""; pecas = null;
  $("tip").classList.remove("show");
  for (const c of ativas()) CAMADAS[c].pontos(current).forEach(([x, y], i) => {
    const on = state[c][current].visited.has(i), b = document.createElement("button");
    b.className = "dot" + (on ? " on" : "") + (c === "evento" ? " gift" : "");
    b.dataset.camada = c; b.dataset.i = i;
    b.style.left = x / MAP_SIZE * 100 + "%"; b.style.top = y / MAP_SIZE * 100 + "%";
    b.setAttribute("aria-label", `${t(CAMADAS[c].nome)} ${i + 1}`);
    b.innerHTML = `<svg viewBox="0 0 40 40">${on ? FEITO[c] : SVG[c]}</svg>`;
    b.addEventListener("click", () => { toggle(c, i, b); b.blur(); });
    b.addEventListener("mouseenter", () => tip(c, i, b));
    b.addEventListener("mouseleave", () => $("tip").classList.remove("show"));
    wrap.appendChild(b);
  });
}
function toggle(c, i, b) {
  const v = state[c][current].visited;
  v.has(i) ? v.delete(i) : v.add(i);
  const on = v.has(i);
  b.classList.toggle("on", on);
  b.querySelector(":scope > svg").innerHTML = on ? FEITO[c] : SVG[c];
  b.classList.remove("flash"); void b.offsetWidth; b.classList.add("flash");
  tip(c, i, b); panel(); save();
}
function tip(c, i, b) {
  const tp = $("tip"), on = state[c][current].visited.has(i), f = foto(current, c, i);
  const sr = $("stage").getBoundingClientRect(), br = b.getBoundingClientRect();
  const topo = Math.max(EMPE.matches ? document.querySelector("header").getBoundingClientRect().bottom : 0, 0) + 6, livreA = br.top - topo - 14, livreB = innerHeight - br.bottom - 20;
  // a foto ocupa o que couber no lado com mais espaço, até 460 px de largura
  const larg = Math.round(Math.max(200, Math.min(460, sr.width - 24, (Math.max(livreA, livreB) - 38) * 16 / 9)));
  tp.style.setProperty("--foto", larg + "px");
  tp.innerHTML = (f ? `<img src="${f}" alt="">` : "") + `<span>${t(CAMADAS[c].nome)} ${i + 1} <i>· ${t(on ? CAMADAS[c].feito : "clique")}</i></span>` + (f ? "" : `<small>${t("semFoto")}</small>`);
  const half = tp.offsetWidth / 2, alt = tp.offsetHeight, x = br.left + br.width / 2 - sr.left;
  tp.style.left = Math.max(half, Math.min(sr.width - half, x)) + "px";
  const cima = livreA >= alt || livreA >= livreB;
  tp.style.top = (cima ? br.top - 12 - alt : br.bottom + 12) - sr.top + "px";
  tp.classList.add("show");
  clearTimeout(tipT);
  if (COARSE) tipT = setTimeout(() => tp.classList.remove("show"), f ? 3500 : 1600);
}
function panel() {
  let feitos = 0, total = 0;
  for (const c of LISTA) {
    const n = CAMADAS[c].pontos(current).length, v = state[c][current].visited.size, el = $("p-" + c);
    el.hidden = !filtros[c];
    el.querySelector(".val").innerHTML = `${v} <small>/ ${n}</small>`;
    el.querySelector(".bar i").style.width = v / n * 100 + "%";
    el.querySelector(".bar").classList.toggle("full", v === n);
    if (filtros[c]) { feitos += v; total += n; }
  }
  $("vazio").hidden = total > 0;
  $("reset").hidden = total === 0;
  $("cleared").classList.toggle("show", total > 0 && feitos === total);
  for (const b of $("tabs").children) {
    const k = b.dataset.map; let v = 0, n = 0;
    for (const c of ativas()) { v += state[c][k].visited.size; n += CAMADAS[c].pontos(k).length; }
    b.querySelector(".count").textContent = n ? `${v} / ${n}` : "–";
  }
}

// ---------- tamanho do mapa ----------
let lado = 0;   // lado do mapa sem zoom, em px da tela
function fit() {
  const stage = $("stage"), borda = 18;
  stage.style.height = "";
  const r = stage.getBoundingClientRect();
  let l;
  if (EMPE.matches) {
    // em pé: largura toda, mas o mapa inteiro sempre cabe na tela abaixo do cabeçalho
    const livre = innerHeight - document.querySelector("header").offsetHeight - 34;
    l = Math.min(r.width - 14, Math.max(300, livre)) - borda;
  } else l = Math.min(r.width, r.height) - borda - 14;
  l = Math.floor(Math.max(160, l));
  const f = $("frame");
  f.style.width = f.style.height = l + borda + "px";
  stage.style.setProperty("--mapa", l + borda + "px");   // lugar dos desenhos de Ano Novo
  stage.classList.toggle("justo", r.width - l - borda < 150);
  if (EMPE.matches) stage.style.height = l + borda + 14 + "px";
  if (lado) { Z.x *= l / lado; Z.y *= l / lado; }   // mantém o mesmo pedaço à vista
  lado = l;
  // limite do zoom: até onde a imagem de 2048 px ainda tem detalhe para mostrar
  Z.max = Math.min(8, Math.max(3.5, MAP_SIZE * 1.7 / (l * (window.devicePixelRatio || 1))));
  applyZoom(false);
}

// ---------- zoom ----------
const Z = { z: 1, x: 0, y: 0, max: 5 };
// Parado, o mapa fica desenhado no tamanho exato (assenta). Em movimento, o que já está desenhado vira
// camadas na placa de vídeo que só são deslocadas e ampliadas (pinta): nada é redesenhado a cada quadro.
const R = { lado: 0, z: 1, d: 0, n: 0 };        // como está desenhado agora
const P = { z: 1, x: 0, y: 0 };                 // o que está na tela, a caminho de Z
let pecas = null, zPintado = 0, laco = 0, fimT = 0, segurando = false;
const cresce = z => Math.pow(z, .35);
// marcadores e nomes crescem devagar: com zoom, sobra espaço entre eles
const tamPonto = z => Math.max(COARSE ? 26 : 17, Math.min(44, lado * .034)) * Math.min(1.35, cresce(z));
const tamNome = z => Math.max(9.5, Math.min(26, lado * .0215)) * cresce(z);
function assenta() {
  const m = $("map");
  cancelAnimationFrame(laco); clearTimeout(fimT); laco = fimT = 0;
  $("vp").classList.remove("movendo");
  if (pecas) for (const p of pecas) p.e.style.transform = "";
  pecas = null;
  P.z = Z.z; P.x = Z.x; P.y = Z.y;
  R.lado = lado; R.z = Z.z; R.d = Math.round(tamPonto(Z.z)); R.n = +tamNome(Z.z).toFixed(1);
  m.style.width = m.style.height = lado * Z.z + "px";
  m.style.transform = `translate(${Math.round(Z.x)}px, ${Math.round(Z.y)}px)`;
  const f = $("mapfundo"), lf = MAP_SIZE / (window.devicePixelRatio || 1);   // sempre com os 2048 px, em qualquer zoom
  f.style.width = f.style.height = lf + "px"; f.style.transform = `scale(${lado * Z.z / lf})`;
  m.style.setProperty("--d", R.d + "px");
  m.style.setProperty("--n", R.n + "px");
}
function pinta() {
  if (!pecas) {
    $("vp").classList.add("movendo");
    pecas = [...document.querySelectorAll("#nomes .nome, #dots .dot")].map(e => ({ e, nome: e.classList.contains("nome") }));
    zPintado = 0;
  }
  const r = P.z / R.z;
  $("map").style.transform = `translate(${P.x}px, ${P.y}px) scale(${r})`;
  if (zPintado === P.z) return;   // só arrastou
  zPintado = P.z;
  const d = tamPonto(P.z) / R.d / r, n = tamNome(P.z) / R.n / r;
  for (const p of pecas) p.e.style.transform = `translate(-50%, -50%) scale(${p.nome ? n : d})`;
}
/** modo: vazio = na hora; "gesto" = segue o dedo ou o mouse; "roda" = desliza até lá; true = animação curta. */
function applyZoom(modo) {
  Z.z = Math.min(Z.max, Math.max(1, Z.z));
  const min = lado - lado * Z.z;
  Z.x = Math.min(0, Math.max(min, Z.x)); Z.y = Math.min(0, Math.max(min, Z.y));
  $("vp").classList.toggle("zoomed", Z.z > 1.01);
  $("tip").classList.remove("show");
  if (!modo || lado !== R.lado) return assenta();
  clearTimeout(fimT); fimT = 0;
  cancelAnimationFrame(laco);
  const de = { ...P }, t0 = performance.now();
  let antes = t0;
  const passo = t => {
    let f = 1;
    if (modo === "roda") { f = 1 - Math.exp(-Math.max(0, Math.min(50, t - antes)) / 45); antes = t; }
    else if (modo === true) { const u = Math.min(1, Math.max(0, (t - t0) / 200)); f = 1 - Math.pow(1 - u, 3); }
    const o = modo === "roda" ? P : de;
    for (const k of ["z", "x", "y"]) P[k] = o[k] + (Z[k] - o[k]) * f;
    if (Math.abs(P.z - Z.z) < .001 && Math.abs(P.x - Z.x) + Math.abs(P.y - Z.y) < .3) { P.z = Z.z; P.x = Z.x; P.y = Z.y; }
    pinta();
    if (P.z !== Z.z || P.x !== Z.x || P.y !== Z.y) laco = requestAnimationFrame(passo);
    else { laco = 0; fimT = setTimeout(pousa, 140); }
  };
  laco = requestAnimationFrame(passo);
}
function pousa() { segurando ? fimT = setTimeout(pousa, 140) : assenta(); }
function zoomAt(cx, cy, nz, modo) {   // o ponto do mapa sob (cx, cy) fica parado
  nz = Math.min(Z.max, Math.max(1, nz));
  Z.x = cx - (cx - Z.x) * (nz / Z.z); Z.y = cy - (cy - Z.y) * (nz / Z.z);
  Z.z = nz; applyZoom(modo);
}
function resetZoom(modo) { Z.z = 1; Z.x = Z.y = 0; applyZoom(modo); }
(function zoomGestures() {
  const vp = $("vp"), pts = new Map();
  let start = null, moved = false, lastTap = { t: 0, x: 0, y: 0 };
  const local = e => { const r = vp.getBoundingClientRect(); return { x: e.clientX - r.left, y: e.clientY - r.top }; };
  const begin = () => {
    const p = [...pts.values()];
    if (p.length >= 2) {
      const mid = { x: (p[0].x + p[1].x) / 2, y: (p[0].y + p[1].y) / 2 };
      start = { pinch: true, d: Math.hypot(p[0].x - p[1].x, p[0].y - p[1].y) || 1, mid, z: Z.z, x: Z.x, y: Z.y };
    } else if (p.length === 1) {
      start = { pinch: false, px: p[0].x, py: p[0].y, x: Z.x, y: Z.y, ox: p[0].x, oy: p[0].y };
    } else start = null;
  };
  vp.addEventListener("pointerdown", e => {
    pts.set(e.pointerId, local(e)); segurando = true;
    if (pts.size === 1) moved = false;
    begin();
  });
  window.addEventListener("pointermove", e => {
    if (!pts.has(e.pointerId) || !start) return;
    pts.set(e.pointerId, local(e));
    const p = [...pts.values()];
    if (start.pinch && p.length >= 2) {
      const d = Math.hypot(p[0].x - p[1].x, p[0].y - p[1].y);
      const mid = { x: (p[0].x + p[1].x) / 2, y: (p[0].y + p[1].y) / 2 };
      const nz = Math.min(Z.max, Math.max(1, start.z * d / start.d));
      Z.z = nz;
      Z.x = mid.x - (start.mid.x - start.x) * (nz / start.z);
      Z.y = mid.y - (start.mid.y - start.y) * (nz / start.z);
      moved = true; applyZoom("gesto");
    } else if (!start.pinch && Z.z > 1.01) {
      const dx = p[0].x - start.px, dy = p[0].y - start.py;
      if (Math.abs(p[0].x - start.ox) + Math.abs(p[0].y - start.oy) > 6) { moved = true; vp.classList.add("dragging"); }
      if (moved) { Z.x = start.x + dx; Z.y = start.y + dy; applyZoom("gesto"); }
    } else if (Math.abs(p[0].x - start.ox) + Math.abs(p[0].y - start.oy) > 6) moved = true;
  });
  const end = e => {
    if (!pts.has(e.pointerId)) return;
    const at = pts.get(e.pointerId);
    pts.delete(e.pointerId); segurando = pts.size > 0;
    vp.classList.remove("dragging");
    if (pts.size === 0 && !moved && e.type === "pointerup" && !e.target.closest(".dot")) {
      const now = Date.now();   // double tap / double click on the map: zoom in there, or back out
      if (now - lastTap.t < 320 && Math.hypot(at.x - lastTap.x, at.y - lastTap.y) < 30) {
        Z.z > 1.01 ? resetZoom(true) : zoomAt(at.x, at.y, 2.6, true);
        lastTap.t = 0;
      } else lastTap = { t: now, x: at.x, y: at.y };
    }
    begin();
  };
  window.addEventListener("pointerup", end);
  window.addEventListener("pointercancel", end);
  // A drag or pinch that ends over a marker must not toggle it.
  vp.addEventListener("click", e => { if (moved) { e.stopPropagation(); e.preventDefault(); moved = false; } }, true);
  vp.addEventListener("wheel", e => {
    e.preventDefault();
    const p = local(e);
    zoomAt(p.x, p.y, Z.z * (e.deltaY < 0 ? 1.25 : 1 / 1.25), "roda");
  }, { passive: false });
})();


// ---------- filtros e reset ----------
const bloqueado = () => $("upd").classList.contains("show") && !$("upd").classList.contains("nov");
for (const c of LISTA) $("f-" + c).addEventListener("change", e => {
  filtros[c] = e.target.checked; e.target.blur();
  drawDots(); panel(); save();
});
function limparMapa() {
  for (const c of ativas()) state[c][current].visited.clear();   // só o que está à vista
  marcas[current] = [];
  drawDots(); panel(); save();
}
$("reset").addEventListener("click", () => { limparMapa(); $("reset").blur(); });
addEventListener("contextmenu", e => e.preventDefault());

// ---------- atualização obrigatória ----------
async function procurarAtualizacao() {
  if (!ATUALIZA || bloqueado()) return;
  try { update = await invoke("app_update_check"); } catch (e) { setTimeout(procurarAtualizacao, 5 * 60 * 1000); return; }   // sem internet: segue normal e tenta de novo
  if (!update.pendente) { const u = update; update = null; return novidade(u); }
  $("upd").classList.remove("nov"); $("upd-t").textContent = t("updT"); $("upd-txt").textContent = t("agora");
  notasDaVersao(update);
  abrirIdiomas(false);
  window.flushSave();
  $("app").inert = true;
  if (T) invoke("overlay_ligado", { sim: false }).catch(() => {});
  $("upd").classList.add("show");   // só sai daqui atualizando
  $("upd-btn").focus();
}
// Quem atualizou de uma versão que não mostrava a imagem vê o que mudou uma vez, já no programa novo. Não bloqueia nada.
async function novidade(u) {
  if (!T || !u.imagem || !await invoke("novidade", { vista: false }).catch(() => false)) return;
  notasDaVersao(u);
  $("upd-t").textContent = t("mudou"); $("upd-v").textContent = u.nova; $("upd-txt").textContent = t("continuar");
  $("upd").classList.add("nov", "show"); $("upd-btn").focus();
}
function fecharNovidade() {
  $("upd").classList.remove("nov", "show"); $("upd-img").removeAttribute("src");
  $("upd-t").textContent = t("updT"); $("upd-txt").textContent = t("agora");
  invoke("novidade", { vista: true }).catch(() => {});
}
addEventListener("keydown", e => { if (e.key === "Escape" && $("upd").classList.contains("nov")) fecharNovidade(); });
function notasDaVersao(u) {
  const tr = u.traducoes || {}, img = $("upd-img");
  $("upd-v").textContent = t("versao", { a: u.atual, b: u.nova });
  // a imagem vem dentro do aviso da versão: nada mais é baixado, e só webp embutido é aceito
  img.hidden = !/^data:image\/webp;base64,[A-Za-z0-9+/=]+$/.test(u.imagem || "");
  if (!img.hidden) img.src = u.imagem;
  const itens = (lingua === "pt-BR" ? u.notas : tr[lingua] || tr.en || u.notas || "").split("\n").map(l => l.replace(/^[-*]\s+/, "").replace(/\*\*/g, "").trim()).filter(l => l && !l.startsWith("#"));
  const box = $("upd-notas"); box.innerHTML = "";
  if (itens.length) {
    const h = document.createElement("h3"), ul = document.createElement("ul"); h.textContent = t("mudou");
    for (const it of itens) { const li = document.createElement("li"); li.textContent = it; ul.appendChild(li); }
    box.append(h, ul);
  }
}
$("upd-btn").addEventListener("click", async () => {
  if ($("upd").classList.contains("nov")) return fecharNovidade();
  const b = $("upd-btn"), txt = $("upd-txt"), erro = $("upd-erro");
  b.disabled = true; erro.classList.remove("show"); $("upd").classList.add("baixando"); txt.textContent = t("baixando");
  window.flushSave();
  try {
    const r = await invoke("app_update_install");
    if (HB) return esperarAndroid(r);
    txt.textContent = t("reiniciando");
  } catch (e) {
    erro.textContent = t("erro") + (lingua === "pt-BR" ? " (" + e + ")" : ""); erro.classList.add("show");
    $("upd").classList.remove("baixando"); $("upd-bar").style.width = "0"; b.disabled = false; txt.textContent = t("tentar");
  }
});
window.progressoAtualizacao = p => {
  const f = p.total ? p.baixado / p.total : 0;
  $("upd-bar").style.width = f * 100 + "%";
  if (HB && f >= 1) { $("upd-erro").textContent = t("confirme"); $("upd-erro").classList.add("show"); }   // o app fecha para o Android trocar os arquivos
  $("upd-txt").textContent = f >= 1 ? t("instalando") : t("baixandoN", { n: Math.round(f * 100) });
};
if (T) T.event.listen("atualizacao-progresso", e => progressoAtualizacao(e.payload));

// Android: quem instala é o sistema, depois de a pessoa confirmar.
let esperaPermissao = false;
window.voltouAoApp = () => { if (esperaPermissao && HB.podeInstalar()) { esperaPermissao = false; $("upd-btn").click(); } };
function esperarAndroid(r) {
  const b = $("upd-btn"), erro = $("upd-erro");
  esperaPermissao = r === "permissao";
  erro.textContent = t(r === "permissao" ? "permita" : "confirme"); erro.classList.add("show");
  $("upd").classList.remove("baixando"); $("upd-bar").style.width = "0";
  b.disabled = false; $("upd-txt").textContent = t("agora");
}
window.falhaAtualizacao = cancelou => { $("upd-erro").textContent = t(cancelou ? "confirme" : "erro"); $("upd-erro").classList.add("show"); $("upd-txt").textContent = t("tentar"); };

// Perfil do autor no Discord: abre no navegador (ou no app do Discord, no celular). O endereço fica no próprio programa.
$("discord").addEventListener("click", () => {
  if (HB && HB.abrirDiscord) HB.abrirDiscord();
  else invoke("abrir_discord").catch(() => {});
  $("discord").blur();
});

// ---------- em segundo plano (jogando) não gasta nada ----------
// Sem foco e sem o mouse em cima, o Windows deixa o programa por último na fila.
// Quem sabe do foco é o Windows (src/leve.rs); a página só conta se o mouse está em cima.
if (T) {
  let dentro = false;
  const mouse = sim => { if (sim !== dentro) { dentro = sim; invoke("mouse_em_cima", { sim }).catch(() => {}); } };
  document.documentElement.addEventListener("mouseenter", () => mouse(true));
  document.documentElement.addEventListener("mouseleave", () => mouse(false));
}

// ---------- mapa por cima do jogo (src/overlay.rs) ----------
// Quem desenha o mapa é o programa; ele recebe daqui o progresso, os pontos e os textos e pede as mudanças de volta.
// Com esta página fechada (src/pagina.rs), as mudanças vão direto para o arquivo.
const paraMapa = () => {
  if (!T || !lado) return;
  const v = {};
  for (const c of LISTA) { v[c] = {}; for (const k of ORDER) v[c][k] = [...state[c][k].visited]; }
  const alto = k => t(k).toLocaleUpperCase(lingua), textos = { resetar: t("resetar"), realinhar: t("realinhar"), semFoto: t("semFoto"), marcas: IDIOMAS[lingua].t.marcas.map(m => m.toLocaleUpperCase(lingua)) };
  for (const k of ["torre", "presente", "visitada", "coletado", "clique", "colocar", "tirar", "escolher"]) textos[k] = alto(k);
  const mapas = ORDER.map(k => ({ chave: k, nome: MAPS[k].label, arquivo: MAPS[k].file, torres: MAPS[k].torres, presentes: MAPS[k].presentes, semFoto: MAPS[k].semFoto || [] }));
  invoke("mapa_estado", { dados: { mapa: current, filtros, lingua, v, marcas, mapas, textos } }).catch(() => {});
};
if (T) {
  // o Hunt está na frente: grava o que falta, tira da tela o que ficaria velho numa imagem parada e fecha
  T.event.listen("vai-dormir", () => {
    window.flushSave(); $("tip").classList.remove("show"); abrirIdiomas(false); document.activeElement.blur();
    document.documentElement.classList.add("dorme");
    setTimeout(() => invoke("pagina_dormir").catch(() => {}), 120);
  });
  T.event.listen("nao-dorme", () => document.documentElement.classList.remove("dorme"));
  T.event.listen("mapa-marca", ({ payload: { mapa, c, i } }) => {
    if (bloqueado() || !CAMADAS[c] || !MAPS[mapa] || !CAMADAS[c].pontos(mapa)[i]) return;
    const v = state[c][mapa].visited;
    v.has(i) ? v.delete(i) : v.add(i);
    if (mapa === current) drawDots();
    panel(); save();
  });
  T.event.listen("mapa-poe", ({ payload: { mapa, m } }) => { if (!bloqueado() && MAPS[mapa] && marcaBoa(m)) { marcas[mapa].push(m); save(); } });
  T.event.listen("mapa-tira", ({ payload: { mapa, i } }) => { if (!bloqueado() && MAPS[mapa] && marcas[mapa][i]) { marcas[mapa].splice(i, 1); save(); } });
  T.event.listen("mapa-limpa", ({ payload: { mapa } }) => { if (!bloqueado() && mapa === current) limparMapa(); });
  T.event.listen("mapa-troca", ({ payload: { mapa } }) => { if (!bloqueado() && MAPS[mapa] && mapa !== current) select(mapa); });
}

// ---------- Ano Novo: desenhos parados na janela principal e a contagem embaixo da ajuda (26/12 a 6/1) ----------
let viradaT = 0;
function festejar() {
  const h = new Date(), d = (h.getMonth() + 1) * 100 + h.getDate(), sim = d >= 1226 || d <= 106;
  document.documentElement.classList.toggle("festa", sim);
  if (!sim) { if ($("virada")) $("virada").remove(); return; }
  if (!$("virada")) { const e = document.createElement("div"); e.id = "virada"; e.className = "card"; document.querySelector("aside").appendChild(e); }
  let m = Math.ceil((new Date(h.getFullYear() + 1, 0, 1) - h) / 60000);
  const un = (n, unit, unitDisplay) => new Intl.NumberFormat(lingua, { style: "unit", unit, unitDisplay }).format(n), dias = Math.floor(m / 1440);
  $("virada").innerHTML = d <= 106 ? `<b>${t("anoNovo")}</b>`
    : `<h2><img src="img/crosses.png" alt=""><span>${t("virada")}</span></h2><b>${[dias && un(dias, "day", "long"), un(Math.floor(m % 1440 / 60), "hour", "short"), un(m % 60, "minute", "short")].filter(Boolean).join(" · ")}</b><span>${t("boasFestas")}</span>`;
  clearTimeout(viradaT); viradaT = setTimeout(festejar, 60000 - Date.now() % 60000 + 50);   // só muda uma vez por minuto
}

// ---------- início ----------
if (T) festejar();
if (window.ResizeObserver) new ResizeObserver(() => lado && fit()).observe($("stage").parentElement);
addEventListener("resize", () => lado && fit());
$("lg-on").innerHTML = ON; $("lg-gift").innerHTML = GIFT; $("ico-evento").innerHTML = GIFT;
[...document.querySelectorAll(".reset .brush")].forEach((e, i) => brushClip(e, 11 + i));
buildTabs();
montarIdiomas();
invoke("load_state").catch(() => "{}").then(async json => {
  state = parse(json);
  lingua = escolhida || idiomaPara(T ? await invoke("idioma_do_windows").catch(() => "") : navigator.language);
  traduzir();
  for (const c of LISTA) $("f-" + c).checked = filtros[c];
  select(current);
  try { await Promise.race([$("mapimg").decode(), new Promise(r => setTimeout(r, 1500))]); } catch (e) {}
  fit();
  paraMapa();
  if (T) invoke("show_window").catch(() => {});   // a janela só aparece com o mapa pronto
  setTimeout(() => document.documentElement.classList.remove("nasce"), 300);
  for (const k of ORDER) if (k !== current) new Image().src = MAPS[k].file;   // troca de mapa instantânea
  procurarAtualizacao();
  setInterval(procurarAtualizacao, 30 * 60 * 1000);
});
