"use strict";
// Só no APK: barra de zoom abaixo do mapa, para usar com um dedo só.
// Ícones do próprio jogo: a mira de alvo do mapa (botão) e a luneta (Spyglass).
(() => {
  const MAX = 6;   // vai além do limite do PC, para chegar bem perto
  const barra = document.createElement("div");
  barra.className = "zoom"; barra.id = "zoom";
  barra.innerHTML = `<img class="luneta" src="img/luneta.webp" alt="" draggable="false">
    <div class="trilho" id="trilho" role="slider" tabindex="0" aria-label="Zoom" aria-valuemin="1" aria-valuemax="${MAX}">
      <div class="risco"></div><div class="corte"><div class="risco sangue"></div></div><div class="marcas"></div>
      <div class="mira"><img src="img/mira.webp" alt="" draggable="false"></div>
    </div><output id="zoom-n"></output>`;
  $("stage").after(barra);
  const trilho = $("trilho"), mira = barra.querySelector(".mira"), corte = barra.querySelector(".corte"), cheio = barra.querySelector(".sangue"), num = $("zoom-n");
  for (const e of barra.querySelectorAll(".risco")) brushClip(e, 23);
  // zoom em proporção: cada pedaço da barra aproxima o mesmo tanto, do começo ao fim
  const posDe = z => Math.log(z) / Math.log(MAX), zDe = p => Math.pow(MAX, p);
  let larg = 0, alvo = 0, agora = 0, folga = 0, dedo = null, laco = 0, antes = 0, texto = "";

  function mostra(p, animado) {
    barra.classList.toggle("anim", animado === true);
    mira.style.transform = `translate3d(${p * larg}px, 0, 0)`;
    // a pincelada fica parada e só a janela que a mostra anda: nada é redesenhado
    corte.style.transform = `translate3d(${(p - 1) * 100}%, 0, 0)`;
    cheio.style.transform = `translate3d(${(1 - p) * 100}%, 0, 0)`;
    if (!escreve) escreve = setTimeout(numero, 70);
  }
  let escreve = 0;
  function numero() {
    escreve = 0;
    const p = dedo !== null || laco ? alvo : posDe(Z.z);
    const n = zDe(p).toFixed(1) + "×";
    if (n !== texto) { num.textContent = texto = n; trilho.setAttribute("aria-valuenow", n.slice(0, -1)); }
  }
  const aplica = window.applyZoom;
  window.applyZoom = animado => {
    Z.max = MAX;
    aplica(animado);
    if (!laco && dedo === null) mostra(alvo = agora = posDe(Z.z), animado);   // pinça, toque duplo, troca de mapa
  };
  // a mira fica colada no dedo; o mapa a segue quadro a quadro, sem degraus
  function passo(t) {
    const dt = Math.min(50, t - antes || 16); antes = t;
    agora += (alvo - agora) * (1 - Math.exp(-dt / 28));
    if (Math.abs(alvo - agora) < .0004) agora = alvo;
    zoomAt(lado / 2, lado / 2, zDe(agora), false);
    if (agora !== alvo || dedo !== null) laco = requestAnimationFrame(passo);
    else laco = 0;
  }
  const vai = p => { alvo = Math.min(1, Math.max(0, p)); mostra(alvo, false); if (!laco) { antes = 0; laco = requestAnimationFrame(passo); } };
  let esq = 0;   // medido só ao encostar: medir a cada movimento custaria um recálculo da tela
  const xDe = e => e.clientX - esq;
  barra.addEventListener("pointerdown", e => {
    if (dedo !== null) return;
    dedo = e.pointerId; esq = trilho.getBoundingClientRect().left; window.zoomSegurado = true;
    barra.setPointerCapture(dedo); barra.classList.add("segura");
    if (!laco) agora = alvo = posDe(Z.z);
    const d = xDe(e) - alvo * larg;
    folga = Math.abs(d) < 30 ? d : 0;   // pegou na mira: ela não pula; tocou na barra: ela vai até o dedo
    vai((xDe(e) - folga) / larg);
  });
  barra.addEventListener("pointermove", e => { if (e.pointerId === dedo) vai((xDe(e) - folga) / larg); });
  const solta = e => { if (e.pointerId !== dedo) return; dedo = null; window.zoomSegurado = false; barra.classList.remove("segura"); };
  for (const n of ["pointerup", "pointercancel", "lostpointercapture"]) barra.addEventListener(n, solta);
  // mexer direto no mapa interrompe o que faltava da barra
  $("vp").addEventListener("pointerdown", () => { if (laco && dedo === null) { cancelAnimationFrame(laco); laco = 0; } }, true);
  trilho.addEventListener("keydown", e => {
    const d = { ArrowRight: .05, ArrowUp: .05, ArrowLeft: -.05, ArrowDown: -.05 }[e.key];
    if (d) { e.preventDefault(); vai(alvo + d); }
  });
  new ResizeObserver(() => { larg = trilho.clientWidth; mostra(posDe(Z.z), false); }).observe(trilho);
  if (lado) window.applyZoom(false);
})();
