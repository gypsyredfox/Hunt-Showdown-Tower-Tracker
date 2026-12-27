"use strict";
// Só no APK, carregado depois de app.js: troca o desenho do zoom por um que o celular aguenta.
// No PC o mapa muda de tamanho a cada movimento e o navegador redesenha tudo. Aqui cada peça é uma
// camada pronta na placa de vídeo, e mexer no mapa só desloca e amplia essas camadas.
(() => {
  const m = $("map"), vp = $("vp"), alta = $("mapimg"), dpr = window.devicePixelRatio || 1;
  // duas cópias da imagem: uma do tamanho da tela (mapa inteiro, nítida) e a de 2048 px (com zoom)
  const baixa = new Image();
  baixa.className = "base baixa"; baixa.alt = ""; baixa.draggable = false;
  m.insertBefore(baixa, alta);
  const ladoAlta = MAP_SIZE / dpr;
  alta.style.width = alta.style.height = ladoAlta + "px";
  let pecas = [], gBase = 0, quadro = 0, fim = 0, anima = false, ladoFeito = 0;

  const cresce = () => Math.pow(Z.z, .35);
  function tamanhos() {   // tamanho real de pontos e nomes; só com o mapa parado
    gBase = cresce();
    const base = Math.max(26, Math.min(44, lado * .034));
    m.style.setProperty("--d", Math.round(base * Math.min(1.35, gBase)) + "px");
    m.style.setProperty("--n", (Math.max(9.5, Math.min(26, lado * .0215)) * gBase).toFixed(1) + "px");
  }
  let zFeito = 0;
  function pinta() {
    quadro = 0;
    vp.classList.toggle("anim", anima);
    m.style.transform = `translate3d(${Z.x}px, ${Z.y}px, 0)`;
    if (zFeito === Z.z) return;   // só arrastou: basta mover o conjunto
    zFeito = Z.z;
    const L = lado * Z.z, g = cresce();
    baixa.style.transform = `scale(${Z.z})`;
    alta.style.transform = `scale(${L / ladoAlta})`;
    alta.style.opacity = L * dpr > 1250 ? 1 : 0;
    const sn = g / gBase, sd = Math.min(1.35, g) / Math.min(1.35, gBase);
    for (const p of pecas) p.e.style.transform = `translate3d(${p.x * L}px, ${p.y * L}px, 0) translate(-50%, -50%) scale(${p.nome ? sn : sd})`;
  }
  function assenta() {
    if (window.zoomSegurado) { fim = setTimeout(assenta, 160); return; }   // só com a barra solta
    fim = 0; if (cresce() !== gBase) { tamanhos(); zFeito = 0; anima = false; pinta(); } }

  window.applyZoom = animate => {
    Z.z = Math.min(Z.max, Math.max(1, Z.z));
    const min = lado - lado * Z.z;
    Z.x = Math.min(0, Math.max(min, Z.x)); Z.y = Math.min(0, Math.max(min, Z.y));
    anima = animate === true;
    if (lado !== ladoFeito) { ladoFeito = lado; baixa.style.width = baixa.style.height = lado + "px"; tamanhos(); zFeito = 0; }
    vp.classList.toggle("zoomed", Z.z > 1.01);
    $("tip").classList.remove("show");
    if (!quadro) quadro = requestAnimationFrame(pinta);
    clearTimeout(fim); fim = setTimeout(assenta, anima ? 260 : 160);
  };
  const desenha = window.drawDots;
  window.drawDots = () => {
    desenha();
    if (baixa.getAttribute("src") !== MAPS[current].file) baixa.src = MAPS[current].file;
    pecas = [...document.querySelectorAll("#nomes .nome, #dots .dot")].map(e => {
      const p = { e, nome: e.classList.contains("nome"), x: e.dataset.x || parseFloat(e.style.left) / 100, y: e.dataset.y || parseFloat(e.style.top) / 100 };
      e.dataset.x = p.x; e.dataset.y = p.y; e.style.left = e.style.top = "0";
      return p;
    });
    if (lado) { zFeito = 0; anima = false; if (!gBase) tamanhos(); pinta(); }
  };
  // app.js já pode ter aberto o primeiro mapa antes deste arquivo: refaz com o desenho novo
  m.style.width = m.style.height = "";
  if (alta.getAttribute("src")) { window.drawDots(); window.applyZoom(false); }
})();
