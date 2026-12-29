// Desenho dos marcadores e foto de cada lugar: usados no programa e no mapa por cima do jogo.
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
  principal: `<circle cx="20" cy="20" r="15" fill="rgba(12,16,19,.72)" stroke="#d7263d" stroke-width="3"/><circle cx="20" cy="20" r="6" fill="#d7263d"/>`,
  evento: GIFT,
};
/** Marcadores livres do mapa por cima do jogo, na ordem de IDIOMAS[...].t.marcas. Só coisas que o jogo não desenha no mapa. */
const MARCAS = ["inimigo", "armadilha", "barril", "municao", "especial", "cura", "ferramentas", "armas", "traco", "dinheiro"];
/** Foto do lugar no jogo; null nas torres que ainda não têm. */
const foto = (k, c, i) => c === "principal" && (MAPS[k].semFoto || []).includes(i + 1) ? null
  : `fotos/${k}_${c === "evento" ? "p" : "t"}${String(i + 1).padStart(2, "0")}.webp`;
