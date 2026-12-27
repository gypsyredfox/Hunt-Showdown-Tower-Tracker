"use strict";
// Só no APK: carregado depois de idiomas.js e antes de app.js. O programa de PC não usa este arquivo.
// Textos de quem usa o dedo, não o mouse.
const TOQUE = {
  "pt-BR": ["toque para marcar", "Passou por uma <em>torre</em> ou pegou um <em>presente</em>? Toque nele e o ponto fica <em>verde</em>. Para só ver a <em>foto do lugar</em>, segure o dedo no ponto. Cada mapa guarda o seu progresso. Afaste dois dedos para aproximar o mapa e arraste para movê-lo."],
  en: ["tap to mark", "Been to a <em>tower</em> or picked up a <em>gift</em>? Tap it and the marker turns <em>green</em>. To just see a <em>photo of the spot</em>, press and hold. Progress is saved separately for each map. Pinch to zoom, drag to move around."],
  fr: ["touchez pour cocher", "Vous êtes passé par une <em>tour</em> ou avez ramassé un <em>cadeau</em> ? Touchez-le : le repère passe au <em>vert</em>. Pour voir seulement la <em>photo du lieu</em>, gardez le doigt appuyé. La progression est propre à chaque carte. Écartez deux doigts pour zoomer, glissez pour vous déplacer."],
  de: ["zum Abhaken antippen", "An einem <em>Turm</em> gewesen oder ein <em>Geschenk</em> eingesammelt? Tipp darauf, dann wird die Markierung <em>grün</em>. Nur das <em>Foto vom Ort</em> sehen? Finger gedrückt halten. Der Fortschritt wird für jede Karte einzeln gespeichert. Mit zwei Fingern zoomen, Ziehen zum Verschieben."],
  it: ["tocca per segnare", "Sei passato da una <em>torre</em> o hai preso un <em>regalo</em>? Toccalo e il punto diventa <em>verde</em>. Per vedere solo la <em>foto del posto</em>, tieni premuto. I progressi sono separati per ogni mappa. Allarga due dita per ingrandire, trascina per spostarti."],
  ja: ["タップでチェック", "<em>タワー</em>を回ったり<em>プレゼント</em>を取ったりしたらタップ。マーカーが<em>緑色</em>に変わります。<em>場所の写真</em>だけ見たいときは長押し。進行状況はマップごとに保存されます。ピンチで拡大、ドラッグで移動できます。"],
  ko: ["탭해서 체크", "<em>타워</em>에 들렀거나 <em>선물</em>을 챙겼다면 탭하세요. 표시가 <em>초록색</em>으로 바뀝니다. <em>장소 사진</em>만 보려면 길게 누르세요. 진행 상황은 맵마다 따로 저장됩니다. 두 손가락으로 확대하고, 드래그해서 움직일 수 있습니다."],
  pl: ["dotknij, by odhaczyć", "<em>Wieża</em> sprawdzona albo <em>prezent</em> zebrany? Dotknij, a znacznik zmieni się na <em>zielony</em>. Chcesz tylko zobaczyć <em>zdjęcie miejsca</em>? Przytrzymaj palec. Postęp zapisuje się osobno dla każdej mapy. Rozsuń dwa palce, by przybliżyć, i przeciągaj, by przesuwać mapę."],
  ru: ["коснитесь, чтобы отметить", "Проверили <em>вышку</em> или забрали <em>подарок</em>? Коснитесь метки, и она станет <em>зелёной</em>. Чтобы просто посмотреть <em>фото места</em>, удерживайте палец. Прогресс хранится отдельно для каждой карты. Масштаб меняется двумя пальцами, карту можно перетаскивать."],
  "zh-Hans": ["点按标记", "搜完<em>塔楼</em>或拿到<em>礼物</em>后点一下，标记就会变<em>绿</em>。只想看<em>实地照片</em>就长按。每张地图的进度分开保存。双指缩放，拖动可移动地图。"],
  es: ["toca para marcar", "¿Has pasado por una <em>torre</em> o has recogido un <em>regalo</em>? Tócalo y el punto se pondrá <em>verde</em>. Para ver solo la <em>foto del lugar</em>, mantén el dedo pulsado. Cada mapa guarda su propio progreso. Separa dos dedos para acercar y arrastra para moverte."],
  "zh-Hant": ["點一下標記", "搜完<em>塔樓</em>或拿到<em>禮物</em>後點一下，標記就會變<em>綠</em>。只想看<em>實地照片</em>就長按。每張地圖的進度分開儲存。雙指縮放，拖曳可移動地圖。"],
  tr: ["işaretlemek için dokun", "Bir <em>kuleye</em> uğradın ya da bir <em>hediye</em> mi aldın? Üstüne dokun, nokta <em>yeşile</em> döner. Yalnızca <em>yerin fotoğrafını</em> görmek için basılı tut. Her haritanın ilerlemesi ayrı kaydedilir. İki parmakla yakınlaştır, sürükleyerek gezin."],
  uk: ["торкніться, щоб позначити", "Перевірили <em>вежу</em> чи забрали <em>подарунок</em>? Торкніться позначки, і вона стане <em>зеленою</em>. Щоб лише глянути <em>фото місця</em>, утримуйте палець. Поступ зберігається окремо для кожної мапи. Масштаб змінюється двома пальцями, мапу можна перетягувати."],
};
for (const [k, [clique, ajuda]] of Object.entries(TOQUE)) Object.assign(IDIOMAS[k].t, { clique, ajuda });

// Atualização: [falta permitir a instalação, falta confirmar na janela do Android]
const INSTALAR = {
  "pt-BR": ["Permita que este app instale atualizações, volte aqui e toque em “Atualizar agora”.", "Confirme a instalação na janela do Android. Se o app fechar, é só abrir de novo: seu progresso continua salvo."],
  "en": ["Allow this app to install updates, then come back and tap “Update now”.", "Confirm the installation when Android asks. If the app closes, just open it again: your progress is kept."],
  "fr": ["Autorisez cette appli à installer des mises à jour, puis revenez ici et relancez la mise à jour.", "Confirmez l’installation quand Android le demande. Si l’appli se ferme, rouvrez-la : votre progression est conservée."],
  "de": ["Erlaube dieser App, Updates zu installieren, komm dann zurück und starte das Update erneut.", "Bestätige die Installation, wenn Android fragt. Falls sich die App schließt, öffne sie einfach wieder: Dein Fortschritt bleibt erhalten."],
  "it": ["Consenti a questa app di installare aggiornamenti, poi torna qui e riavvia l’aggiornamento.", "Conferma l’installazione quando Android lo chiede. Se l’app si chiude, riaprila: i progressi restano salvati."],
  "ja": ["このアプリにインストールを許可してから、ここに戻ってもう一度更新してください。", "Androidの確認画面でインストールを許可してください。アプリが閉じたら開き直すだけで、進行状況はそのまま残ります。"],
  "ko": ["이 앱의 설치 권한을 허용한 뒤 돌아와서 다시 업데이트해 주세요.", "Android가 물어보면 설치를 확인해 주세요. 앱이 닫히면 다시 열면 됩니다. 진행 상황은 그대로 남아 있습니다."],
  "pl": ["Zezwól tej aplikacji na instalowanie aktualizacji, wróć tutaj i spróbuj ponownie.", "Potwierdź instalację, gdy Android o to zapyta. Jeśli aplikacja się zamknie, po prostu otwórz ją ponownie: postęp zostanie zachowany."],
  "ru": ["Разрешите этому приложению устанавливать обновления, вернитесь сюда и запустите обновление ещё раз.", "Подтвердите установку в окне Android. Если приложение закроется, просто откройте его снова: прогресс сохранится."],
  "zh-Hans": ["请允许此应用安装更新，然后返回这里重新点击更新。", "请在 Android 弹出的窗口中确认安装。如果应用关闭，重新打开即可，进度会保留。"],
  "es": ["Permite que esta app instale actualizaciones, vuelve aquí y pulsa de nuevo para actualizar.", "Confirma la instalación cuando Android lo pida. Si la app se cierra, ábrela de nuevo: tu progreso se conserva."],
  "zh-Hant": ["請允許此應用程式安裝更新，然後回到這裡重新點選更新。", "請在 Android 跳出的視窗中確認安裝。如果應用程式關閉，重新開啟即可，進度會保留。"],
  "tr": ["Bu uygulamanın güncelleme yüklemesine izin ver, sonra buraya dönüp yeniden güncelle.", "Android sorduğunda yüklemeyi onayla. Uygulama kapanırsa yeniden açman yeterli: ilerlemen korunur."],
  "uk": ["Дозвольте цьому застосунку встановлювати оновлення, поверніться сюди й запустіть оновлення ще раз.", "Підтвердьте встановлення у вікні Android. Якщо застосунок закриється, просто відкрийте його знову: поступ збережеться."],
};
for (const [k, [permita, confirme]] of Object.entries(INSTALAR)) Object.assign(IDIOMAS[k].t, { permita, confirme });

// Segurar o dedo num ponto mostra a foto sem marcar; ela fica até o próximo toque.
(() => {
  let espera = 0, segurou = false, id = null, x = 0, y = 0;
  const cancela = () => { clearTimeout(espera); espera = 0; };
  addEventListener("pointerdown", e => {
    cancela(); segurou = false;
    document.getElementById("tip").classList.remove("show");
    const b = e.target.closest && e.target.closest(".dot");
    if (!b || !e.isPrimary) return;   // segundo dedo: é zoom
    const f = foto(current, b.dataset.camada, +b.dataset.i);
    if (f) new Image().src = f;   // só a foto deste ponto, enquanto o dedo ainda está descendo
    id = e.pointerId; x = e.clientX; y = e.clientY;
    espera = setTimeout(() => {
      segurou = true;
      tip(b.dataset.camada, +b.dataset.i, b);
      clearTimeout(tipT);
    }, 380);
  }, true);
  addEventListener("pointermove", e => { if (e.pointerId === id && Math.hypot(e.clientX - x, e.clientY - y) > 9) cancela(); }, true);
  for (const n of ["pointerup", "pointercancel"]) addEventListener(n, cancela, true);
  // o toque que mostrou a foto não marca o ponto
  addEventListener("click", e => { if (segurou) { segurou = false; e.stopPropagation(); e.preventDefault(); } }, true);
})();
