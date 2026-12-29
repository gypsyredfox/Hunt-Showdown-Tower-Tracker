#!/usr/bin/env bash
# Builds "Hunt Showdown - Towers.apk" without Gradle: aapt2 -> javac -> d8 -> zipalign -> apksigner.
# The interface is the desktop app's own folder (../ui), copied into assets/www, so both stay identical.
# Needs a JDK (17+) and the Android SDK (build-tools 34, platform android-34).
#   ./build.sh
set -euo pipefail
cd "$(dirname "$0")"

SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
[ -n "$SDK" ] || for d in /c/Android/Sdk "$HOME/Android/Sdk" "$HOME/Library/Android/sdk"; do [ -d "$d/build-tools" ] && SDK="$d" && break; done
[ -d "${SDK:-}/build-tools" ] || { echo "Android SDK not found (set ANDROID_HOME)"; exit 1; }
BT="$SDK/build-tools/$(ls "$SDK/build-tools" | sort -V | tail -1)"
AJ="$SDK/platforms/android-34/android.jar"
[ -f "$AJ" ] || { echo "platform android-34 not found"; exit 1; }
JAVA="${JAVA_HOME:+$JAVA_HOME/bin/}java"; JAVAC="${JAVA_HOME:+$JAVA_HOME/bin/}javac"; KEYTOOL="${JAVA_HOME:+$JAVA_HOME/bin/}keytool"
CPSEP=:; WIN=; case "$(uname -s 2>/dev/null)" in MINGW*|MSYS*|CYGWIN*) CPSEP=";"; WIN=1 ;; esac
d8() { if [ -n "$WIN" ]; then "$JAVA" -Xmx1024M -cp "$BT/lib/d8.jar" com.android.tools.r8.D8 "$@"; else "$BT/d8" "$@"; fi; }
apksigner() { if [ -n "$WIN" ]; then "$JAVA" -jar "$BT/lib/apksigner.jar" "$@"; else "$BT/apksigner" "$@"; fi; }

# Same version as the desktop app. APK_REV counts APK-only fixes: 1.3.0 rev 2 -> 1.3.0.2, code 103002.
# Raise it on every APK handed out; back to 1 when the desktop version changes.
APK_REV="${APK_REV:-1}"
VERSION_NAME="$(grep -m1 '^version' ../Cargo.toml 2>/dev/null | cut -d'"' -f2)"
[ -n "$VERSION_NAME" ] || { echo "version not found in ../Cargo.toml"; exit 1; }
IFS=. read -r A B C <<<"$VERSION_NAME"; VERSION_CODE=$(((A*10000+B*100+C)*10+APK_REV)); VERSION_NAME="$VERSION_NAME.$APK_REV"
OUT=out
rm -rf "$OUT"; mkdir -p "$OUT/assets/www" "$OUT/classes" "$OUT/gen"
cp -r ../ui/. "$OUT/assets/www/"
# Touch-only additions (press and hold for the photo, touch wording), kept out of the desktop app.
cp -r www/. "$OUT/assets/www/"
sed -i 's#<script src="js/app.js"></script>#<script src="js/celular.js"></script>\n&\n<script src="js/mapa.js"></script>\n<script src="js/barra.js"></script>#; s#</head>#<link rel="stylesheet" href="css/celular.css">\n&#' "$OUT/assets/www/index.html"
# A phone lying down keeps the side-by-side layout: only a portrait screen stacks map and panel.
sed -i 's#(max-width: 900px), (max-aspect-ratio: 1/1)#(max-aspect-ratio: 1/1)#' "$OUT/assets/www/css/app.css" "$OUT/assets/www/js/app.js"
[ "$(cat "$OUT/assets/www/css/app.css" "$OUT/assets/www/js/app.js" | grep -c '(max-width: 900px), (max-aspect-ratio')" = 0 ] || { echo "layout breakpoint not replaced"; exit 1; }
grep -q js/celular.js "$OUT/assets/www/index.html" && grep -q js/mapa.js "$OUT/assets/www/index.html" && grep -q js/barra.js "$OUT/assets/www/index.html" && grep -q css/celular.css "$OUT/assets/www/index.html" || { echo "touch additions not injected"; exit 1; }
# Light on the phone: nothing is loaded ahead of time, and backgrounds hidden by celular.css stay out.
sed -i '/new Image()\.src = /d' "$OUT/assets/www/js/app.js"
! grep -q 'new Image()' "$OUT/assets/www/js/app.js" || { echo "preload not removed"; exit 1; }
# The map over the game exists only on the PC.
rm -f "$OUT/assets/www/overlay.html" "$OUT/assets/www/js/overlay.js" "$OUT/assets/www/js/encaixe.js" "$OUT/assets/www/css/overlay.css"
(cd "$OUT/assets/www/img" && rm -f bg_scene.jpg map_paper.jpg paper.jpg app_icon.png && rm -rf marcas painel festa)
sed -i -E 's#url\("\.\./img/(bg_scene|map_paper|paper)\.jpg"\)#none#' "$OUT/assets/www/css/app.css"

"$BT/aapt2" compile --dir res -o "$OUT/res.zip"
# Images and the font stay uncompressed: the WebView reads them straight from the APK.
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJ" --manifest AndroidManifest.xml --java "$OUT/gen" "$OUT/res.zip" \
  --min-sdk-version 21 --target-sdk-version 34 --version-code $VERSION_CODE --version-name $VERSION_NAME \
  -A "$OUT/assets" -0 jpg -0 png -0 webp -0 woff2

# Windows aapt2 writes asset paths with backslashes ("assets/www\img\x.jpg"); Android then cannot find them.
if [ -n "$WIN" ]; then
  cat > "$OUT/FixAssets.java" <<'EOF'
import java.nio.file.*;
import java.util.zip.*;
class FixAssets {
    public static void main(String[] a) throws Exception {
        Path apk = Paths.get(a[0]), tmp = apk.resolveSibling(apk.getFileName() + ".fixed");
        int renamed = 0;
        try (ZipInputStream in = new ZipInputStream(Files.newInputStream(apk));
             ZipOutputStream out = new ZipOutputStream(Files.newOutputStream(tmp))) {
            for (ZipEntry e; (e = in.getNextEntry()) != null; ) {
                byte[] d = in.readAllBytes();
                String name = e.getName().replace('\\', '/');
                if (!name.equals(e.getName())) renamed++;
                ZipEntry n = new ZipEntry(name);
                if (e.getMethod() == ZipEntry.STORED) {
                    n.setMethod(ZipEntry.STORED); n.setSize(d.length); n.setCompressedSize(d.length);
                    CRC32 c = new CRC32(); c.update(d); n.setCrc(c.getValue());
                }
                out.putNextEntry(n); out.write(d); out.closeEntry();
            }
        }
        Files.move(tmp, apk, StandardCopyOption.REPLACE_EXISTING);
        System.out.println("FixAssets: " + renamed + " paths fixed");
    }
}
EOF
  "$JAVA" "$OUT/FixAssets.java" "$OUT/base.apk"
fi

"$JAVAC" -nowarn -Xlint:-options -source 8 -target 8 -bootclasspath "$AJ$CPSEP$BT/core-lambda-stubs.jar" -classpath "$AJ" \
  -encoding UTF-8 -d "$OUT/classes" $(find src "$OUT/gen" -name '*.java')
d8 --release --min-api 21 --lib "$AJ" --output "$OUT" $(find "$OUT/classes" -name '*.class')
if command -v zip >/dev/null; then (cd "$OUT" && zip -qj base.apk classes.dex)
else "${JAVA_HOME:+$JAVA_HOME/bin/}jar" -u -M -f "$OUT/base.apk" -C "$OUT" classes.dex; fi
"$BT/zipalign" -f -p 4 "$OUT/base.apk" "$OUT/aligned.apk"

# Own signing key, created once, never in the repository (see .gitignore): whoever has it can sign updates.
# Android only accepts an update signed with the same key: keep hunttowers.keystore and chave.txt (its password).
[ -f chave.txt ] || { [ ! -f hunttowers.keystore ] && (umask 077; od -An -N24 -tx1 /dev/urandom | tr -d ' \n' > chave.txt); }
[ -s chave.txt ] || { echo "chave.txt (password of hunttowers.keystore) not found"; exit 1; }
if [ ! -f hunttowers.keystore ]; then
  "$KEYTOOL" -genkeypair -keystore hunttowers.keystore -alias hunttowers -keyalg RSA -keysize 2048 -validity 20000 \
    -storepass:file chave.txt -keypass:file chave.txt -dname "CN=Hunt Showdown - Towers" >/dev/null 2>&1
fi
apksigner sign --ks hunttowers.keystore --ks-pass file:chave.txt \
  --v1-signing-enabled true --v2-signing-enabled true --out "Hunt Showdown - Towers.apk" "$OUT/aligned.apk"
apksigner verify --min-sdk-version 21 "Hunt Showdown - Towers.apk"
echo "Built: $(pwd)/Hunt Showdown - Towers.apk ($(du -h "Hunt Showdown - Towers.apk" | cut -f1))"
printf '{"versao":"%s","codigo":%s}' "$VERSION_NAME" "$VERSION_CODE" > "$OUT/versao.json"   # read by tools/release.py
