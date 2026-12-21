"use strict";
const T = window.__TAURI__;
const HB = window.HuntBridge;   // app Android: arquivo próprio do aparelho
const invoke = (c, a) => {
  if (T) return T.core.invoke(c, a);
  try {
    if (c === "load_state") return Promise.resolve((HB ? HB.load() : localStorage.getItem("ht")) || "{}");
    if (c === "save_state") { HB ? HB.save(a.json) : localStorage.setItem("ht", a.json); return Promise.resolve(); }
  } catch (e) { return Promise.resolve("{}"); }
  return Promise.reject(new Error("indisponível"));
};
const $ = id => document.getElementById(id);
const COARSE = matchMedia("(pointer: coarse)").matches;
const EMPE = matchMedia("(max-width: 900px), (max-aspect-ratio: 1/1)");   // mesmo corte do CSS

// ---------- camadas: cada filtro liga uma ----------
const CAMADAS = {
  principal: { pontos: k => MAPS[k].torres, nome: "Torre", feito: "visitada" },
  evento: { pontos: k => MAPS[k].presentes, nome: "Presente", feito: "coletado" },
};
const LISTA = Object.keys(CAMADAS);
const filtros = { principal: true, evento: true };
const ativas = () => LISTA.filter(c => filtros[c]);

let state = {}, current = ORDER[0], tipT = 0;

function fresh() {
  const s = { principal: {}, evento: {} };
  for (const k of ORDER) { s.principal[k] = { visited: new Set(), counter: 0 }; s.evento[k] = { visited: new Set() }; }
  return s;
}
const ints = (a, n) => new Set((Array.isArray(a) ? a : []).filter(i => Number.isInteger(i) && i >= 0 && i < n));
function parse(json) {
  const s = fresh();
  try {
    const raw = JSON.parse(json || "{}");
    for (const k of ORDER) {
      if (raw[k]) {
        s.principal[k].visited = ints(raw[k].visited, MAPS[k].torres.length);
        s.principal[k].counter = Math.max(0, parseInt(raw[k].counter, 10) || 0);
      }
      if (raw.evento && raw.evento[k]) s.evento[k].visited = ints(raw.evento[k].visited, MAPS[k].presentes.length);
    }
    if (ORDER.includes(raw.current)) current = raw.current;
    if (raw.filtros) for (const c of LISTA) if (typeof raw.filtros[c] === "boolean") filtros[c] = raw.filtros[c];
  } catch (e) {}
  return s;
}
let saveT = 0;
function writeNow() {
  saveT = 0;
  // as chaves dos mapas mantêm o formato do rastreador antigo; o evento fica em "evento"
  const out = { current, filtros, evento: {} }, srt = v => [...v].sort((a, b) => a - b);
  for (const k of ORDER) {
    out[k] = { visited: srt(state.principal[k].visited), counter: state.principal[k].counter };
    out.evento[k] = { visited: srt(state.evento[k].visited) };
  }
  invoke("save_state", { json: JSON.stringify(out) }).catch(() => {});
}
function save() { clearTimeout(saveT); saveT = setTimeout(writeNow, 120); }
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
const HALO = r => `<circle class="halo" cx="20" cy="20" r="${r}" fill="none" stroke="#d7263d" stroke-width="2"/>`;
// Presente: quadrado azul-gelo, para não se confundir com o círculo vermelho das torres.
const QUADRO = a => `<rect x="3.5" y="3.5" width="33" height="33" rx="7" ${a}/>`;
const GIFT = QUADRO('fill="rgba(10,24,34,.88)" stroke="#6cc8f2" stroke-width="3"') + `
  <rect x="11.5" y="18" width="17" height="11" fill="#d7263d"/><rect x="10" y="14" width="20" height="5" fill="#e8475b"/>
  <rect x="18.6" y="14" width="2.8" height="15" fill="#f5ebeb"/>
  <path d="M20 14c-2.4-4.6-7.4-4.4-6.6-.8.6 2 4.4 1.6 6.6.8zM20 14c2.4-4.6 7.4-4.4 6.6-.8-.6 2-4.4 1.6-6.6.8z" fill="none" stroke="#f5ebeb" stroke-width="1.6"/>`;
const CERTO = `<path d="M12.5 20.5 L18 26 L28 14.5" fill="none" stroke="#f2f7ee" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>`;
const ON = `<circle cx="20" cy="20" r="15" fill="#3f6b33" stroke="#8cc46c" stroke-width="3"/>` + CERTO;
const FEITO = { principal: ON, evento: QUADRO('fill="#3f6b33" stroke="#8cc46c" stroke-width="3"') + CERTO };
const SVG = {
  principal: HALO(15) + `<circle cx="20" cy="20" r="15" fill="rgba(12,16,19,.72)" stroke="#d7263d" stroke-width="3"/><circle cx="20" cy="20" r="6" fill="#d7263d"/>`,
  evento: QUADRO('class="halo" fill="none" stroke="#6cc8f2" stroke-width="2"') + GIFT,
};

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
  $("mapimg").src = MAPS[k].file;
  $("nomes").innerHTML = "";
  for (const [txt, x, y, destaque] of MAPS[k].nomes) {
    const e = document.createElement("span");
    e.className = "nome" + (destaque ? " destaque" : "");
    e.textContent = txt.replace(/\|/g, "\n");
    e.style.left = x / MAP_SIZE * 100 + "%"; e.style.top = y / MAP_SIZE * 100 + "%";
    $("nomes").appendChild(e);
  }
  drawDots(); fit(); resetZoom(false); panel(); save();
}
function drawDots() {
  const wrap = $("dots"); wrap.innerHTML = "";
  $("tip").classList.remove("show");
  for (const c of ativas()) CAMADAS[c].pontos(current).forEach(([x, y], i) => {
    const on = state[c][current].visited.has(i), b = document.createElement("button");
    b.className = "dot" + (on ? " on" : "") + (c === "evento" ? " gift" : "");
    b.dataset.camada = c; b.dataset.i = i;
    b.style.left = x / MAP_SIZE * 100 + "%"; b.style.top = y / MAP_SIZE * 100 + "%";
    b.setAttribute("aria-label", `${CAMADAS[c].nome} ${i + 1}`);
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
  b.querySelector("svg").innerHTML = on ? FEITO[c] : SVG[c];
  b.classList.remove("flash"); void b.offsetWidth; b.classList.add("flash");
  tip(c, i, b); panel(); save();
}
function tip(c, i, b) {
  const t = $("tip"), on = state[c][current].visited.has(i);
  const sr = $("stage").getBoundingClientRect(), br = b.getBoundingClientRect();
  t.innerHTML = `${CAMADAS[c].nome} ${i + 1} <i>· ${on ? CAMADAS[c].feito : "clique para marcar"}</i>`;
  const half = t.offsetWidth / 2, x = br.left + br.width / 2 - sr.left;
  t.style.left = Math.max(half, Math.min(sr.width - half, x)) + "px";
  const emBaixo = br.top - sr.top < 50;
  t.style.top = (br.top - sr.top + (emBaixo ? br.height + 56 : 0)) + "px";
  t.classList.add("show");
  clearTimeout(tipT);
  if (COARSE) tipT = setTimeout(() => t.classList.remove("show"), 1600);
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
  $("counter").textContent = state.principal[current].counter;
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
  if (EMPE.matches) stage.style.height = l + borda + 14 + "px";
  if (lado) { Z.x *= l / lado; Z.y *= l / lado; }   // mantém o mesmo pedaço à vista
  lado = l;
  // limite do zoom: até onde a imagem de 2048 px ainda tem detalhe para mostrar
  Z.max = Math.min(8, Math.max(3.5, MAP_SIZE * 1.7 / (l * (window.devicePixelRatio || 1))));
  applyZoom(false);
}

// ---------- zoom ----------
const Z = { z: 1, x: 0, y: 0, max: 5 };
function applyZoom(animate) {
  const m = $("map");
  Z.z = Math.min(Z.max, Math.max(1, Z.z));
  const min = lado - lado * Z.z;
  Z.x = Math.min(0, Math.max(min, Z.x)); Z.y = Math.min(0, Math.max(min, Z.y));
  m.classList.toggle("anim", !!animate);
  m.style.width = m.style.height = lado * Z.z + "px";
  m.style.transform = `translate(${Math.round(Z.x)}px, ${Math.round(Z.y)}px)`;
  // marcadores e nomes crescem devagar: com zoom, sobra espaço entre eles
  const g = Math.pow(Z.z, .35);
  m.style.setProperty("--d", Math.round(Math.max(COARSE ? 26 : 17, Math.min(44, lado * .034)) * Math.min(1.35, g)) + "px");
  m.style.setProperty("--n", (Math.max(9.5, Math.min(26, lado * .0215)) * g).toFixed(1) + "px");
  $("vp").classList.toggle("zoomed", Z.z > 1.01);
  $("tip").classList.remove("show");
}
function zoomAt(cx, cy, nz, animate) {   // o ponto do mapa sob (cx, cy) fica parado
  nz = Math.min(Z.max, Math.max(1, nz));
  Z.x = cx - (cx - Z.x) * (nz / Z.z); Z.y = cy - (cy - Z.y) * (nz / Z.z);
  Z.z = nz; applyZoom(animate);
}
function resetZoom(animate) { Z.z = 1; Z.x = Z.y = 0; applyZoom(animate); }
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
    pts.set(e.pointerId, local(e));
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
      moved = true; applyZoom(false);
    } else if (!start.pinch && Z.z > 1.01) {
      const dx = p[0].x - start.px, dy = p[0].y - start.py;
      if (Math.abs(p[0].x - start.ox) + Math.abs(p[0].y - start.oy) > 6) { moved = true; vp.classList.add("dragging"); }
      if (moved) { Z.x = start.x + dx; Z.y = start.y + dy; applyZoom(false); }
    } else if (Math.abs(p[0].x - start.ox) + Math.abs(p[0].y - start.oy) > 6) moved = true;
  });
  const end = e => {
    if (!pts.has(e.pointerId)) return;
    const at = pts.get(e.pointerId);
    pts.delete(e.pointerId);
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
    zoomAt(p.x, p.y, Z.z * (e.deltaY < 0 ? 1.25 : 1 / 1.25), false);
  }, { passive: false });
})();


// ---------- contador, filtros e reset ----------
const bloqueado = () => $("upd").classList.contains("show");
function addOne() {
  if (bloqueado()) return;
  state.principal[current].counter++;
  const c = $("counter"); c.classList.remove("bump"); void c.offsetWidth; c.classList.add("bump");
  panel(); save();
}
const isSpace = e => e.code === "Space" || e.key === " ";
addEventListener("keydown", e => { if (isSpace(e) && !bloqueado()) { e.preventDefault(); if (!e.repeat) addOne(); } }, true);
addEventListener("keyup", e => { if (isSpace(e) && !bloqueado()) e.preventDefault(); }, true);   // não aciona botão ou filtro em foco
$("plus").addEventListener("click", () => { addOne(); $("plus").blur(); });
for (const c of LISTA) $("f-" + c).addEventListener("change", e => {
  filtros[c] = e.target.checked; e.target.blur();
  drawDots(); panel(); save();
});
$("reset").addEventListener("click", () => {
  for (const c of ativas()) state[c][current].visited.clear();   // só o que está à vista
  if (filtros.principal) state.principal[current].counter = 0;
  drawDots(); panel(); save(); $("reset").blur();
});
addEventListener("contextmenu", e => e.preventDefault());

// ---------- atualização obrigatória ----------
async function procurarAtualizacao() {
  if (!T || bloqueado()) return;
  let u; try { u = await invoke("app_update_check"); } catch (e) { setTimeout(procurarAtualizacao, 5 * 60 * 1000); return; }   // sem internet: segue normal e tenta de novo
  if (!u.pendente) return;
  $("upd-v").textContent = `Versão ${u.atual} → ${u.nova}`;
  const itens = (u.notas || "").split("\n").map(l => l.replace(/^[-*]\s+/, "").replace(/\*\*/g, "").trim()).filter(l => l && !l.startsWith("#"));
  const box = $("upd-notas"); box.innerHTML = "";
  if (itens.length) {
    const h = document.createElement("h3"), ul = document.createElement("ul"); h.textContent = "O que mudou";
    for (const t of itens) { const li = document.createElement("li"); li.textContent = t; ul.appendChild(li); }
    box.append(h, ul);
  }
  window.flushSave();
  $("app").inert = true;
  $("upd").classList.add("show");   // só sai daqui atualizando
  $("upd-btn").focus();
}
$("upd-btn").addEventListener("click", async () => {
  const b = $("upd-btn"), txt = $("upd-txt"), erro = $("upd-erro");
  b.disabled = true; erro.classList.remove("show"); $("upd").classList.add("baixando"); txt.textContent = "Baixando…";
  window.flushSave();
  try { await invoke("app_update_install"); txt.textContent = "Reiniciando…"; }
  catch (e) {
    erro.textContent = "Não deu certo: " + e; erro.classList.add("show");
    $("upd").classList.remove("baixando"); $("upd-bar").style.width = "0"; b.disabled = false; txt.textContent = "Tentar de novo";
  }
});
if (T) T.event.listen("atualizacao-progresso", ({ payload: p }) => {
  const f = p.total ? p.baixado / p.total : 0;
  $("upd-bar").style.width = f * 100 + "%";
  $("upd-txt").textContent = f >= 1 ? "Instalando…" : `Baixando ${Math.round(f * 100)}%`;
});

// ---------- início ----------
if (window.ResizeObserver) new ResizeObserver(() => lado && fit()).observe($("stage").parentElement);
addEventListener("resize", () => lado && fit());
$("lg-on").innerHTML = ON; $("lg-gift").innerHTML = GIFT; $("ico-evento").innerHTML = GIFT;
[...document.querySelectorAll(".reset .brush, .plus .brush")].forEach((e, i) => brushClip(e, 11 + i));
buildTabs();
invoke("load_state").catch(() => "{}").then(async json => {
  state = parse(json);
  for (const c of LISTA) $("f-" + c).checked = filtros[c];
  select(current);
  try { await Promise.race([$("mapimg").decode(), new Promise(r => setTimeout(r, 1500))]); } catch (e) {}
  fit();
  if (T) invoke("show_window").catch(() => {});   // a janela só aparece com o mapa pronto
  for (const k of ORDER) if (k !== current) new Image().src = MAPS[k].file;   // troca de mapa instantânea
  procurarAtualizacao();
  setInterval(procurarAtualizacao, 30 * 60 * 1000);
});
