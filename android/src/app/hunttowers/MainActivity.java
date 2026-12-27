package app.hunttowers;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.Window;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;

/**
 * Hunt Showdown - Towers for Android: the same interface as the desktop EXE (assets/www),
 * shown in a WebView. Progress is kept in the app's private storage, files/estado.json,
 * in the same JSON shape the desktop app uses.
 */
public class MainActivity extends Activity {
    private WebView web;
    static Bridge ponte;   // for the installer's answers

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Window w = getWindow();
        w.setStatusBarColor(0xFF0C1013);
        w.setNavigationBarColor(0xFF0C1013);
        // A companion screen next to the game: keep it on while the app is open.
        w.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        web = new WebView(this);
        web.setBackgroundColor(0xFF0C1013);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setAllowFileAccess(true);
        s.setAllowContentAccess(false);
        s.setAllowFileAccessFromFileURLs(false);
        s.setAllowUniversalAccessFromFileURLs(false);
        // The page zooms only the map (pinch / drag / double tap on it); the WebView itself never zooms.
        s.setSupportZoom(false);
        s.setBuiltInZoomControls(false);
        s.setDisplayZoomControls(false);
        s.setUseWideViewPort(true);
        s.setLoadWithOverviewMode(false);
        s.setTextZoom(100);                  // the layout is sized in px; ignore the system font scale
        s.setCacheMode(WebSettings.LOAD_NO_CACHE);
        web.setOverScrollMode(WebView.OVER_SCROLL_NEVER);
        ponte = new Bridge(getFilesDir(), this, web);
        web.addJavascriptInterface(ponte, "HuntBridge");
        web.setWebViewClient(new AssetsOnly());
        setContentView(web);
        if (saved != null) web.restoreState(saved);
        else web.loadUrl("file:///android_asset/www/index.html");
    }

    @Override
    protected void onSaveInstanceState(Bundle out) {
        super.onSaveInstanceState(out);
        if (web != null) web.saveState(out);
    }

    @Override
    protected void onResume() {
        super.onResume();
        // Back from Android's "install unknown apps" screen: the update goes on by itself.
        if (web != null) web.evaluateJavascript("window.voltouAoApp&&voltouAoApp()", null);
    }

    @Override
    protected void onPause() {
        // The page saves 120 ms after each change; write anything still pending before the app goes away.
        if (web != null) web.evaluateJavascript("window.flushSave && window.flushSave()", null);
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (web != null) { ponte = null; web.destroy(); web = null; }
        super.onDestroy();
    }

    /** The app never navigates away from its own pages. (A named class: d8 8.2 fails on JDK 21 anonymous classes.) */
    private static final class AssetsOnly extends WebViewClient {
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, String url) {
            return !url.startsWith("file:///android_asset/");
        }
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest req) {
            return !req.getUrl().toString().startsWith("file:///android_asset/");
        }
    }

    /** Static, with its folder passed in: d8 8.2 fails on the hidden outer-instance parameter of inner classes. */
    static final class Bridge {
        private final File dir;
        private final Activity tela;
        private final WebView web;
        Bridge(File dir, Activity tela, WebView web) { this.dir = dir; this.tela = tela; this.web = web; }

        /** The author's Discord profile, in the Discord app or the browser. */
        @JavascriptInterface
        public void abrirDiscord() {
            try {
                tela.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse("https://discord.com/users/1316535684051370056")));
            } catch (Exception e) {
                android.util.Log.w("HuntTowers", "discord", e);   // no browser at all
            }
        }

        @JavascriptInterface
        public boolean podeInstalar() {
            return Build.VERSION.SDK_INT < 26 || tela.getPackageManager().canRequestPackageInstalls();
        }

        void js(String codigo) { web.post(new Js(this, codigo)); }

        /** The page asks for "check" or "install"; the answer comes back in window.respostaAtualizacao(ok, value). */
        @JavascriptInterface
        public void atualizacao(String pedido) { new Thread(new Pedido(this, pedido)).start(); }

        private File file() { return new File(dir, "estado.json"); }

        @JavascriptInterface
        public String load() {
            File f = file();
            if (!f.isFile()) return "{}";
            try (InputStream in = new FileInputStream(f)) {
                ByteArrayOutputStream buf = new ByteArrayOutputStream();
                byte[] b = new byte[8192];
                for (int n; (n = in.read(b)) > 0; ) buf.write(b, 0, n);
                return buf.toString("UTF-8");
            } catch (Exception e) {
                return "{}";
            }
        }

        @JavascriptInterface
        public void save(String json) {
            if (json == null || !json.trim().startsWith("{")) return;
            synchronized (this) {
                File tmp = new File(dir, "estado.json.tmp");
                try (FileOutputStream out = new FileOutputStream(tmp)) {
                    out.write(json.getBytes("UTF-8"));
                    out.getFD().sync();
                } catch (Exception e) {
                    return;
                }
                File f = file();
                if (!tmp.renameTo(f)) { f.delete(); tmp.renameTo(f); }
            }
        }
    }

    private static final class Js implements Runnable {
        private final Bridge b;
        private final String codigo;
        Js(Bridge b, String codigo) { this.b = b; this.codigo = codigo; }
        @Override
        public void run() { if (ponte == b) b.web.evaluateJavascript(codigo, null); }
    }

    private static final class Pedido implements Runnable {
        private final Bridge b;
        private final String pedido;
        Pedido(Bridge b, String pedido) { this.b = b; this.pedido = pedido; }
        @Override
        public void run() {
            String r;
            boolean ok = true;
            try {
                r = "install".equals(pedido) ? Atualizacao.instalar(b.tela, b) : Atualizacao.procurar(b.tela);
            } catch (Exception e) {
                ok = false;
                android.util.Log.w("HuntTowers", "update " + pedido, e);
                r = JSONObject.quote(String.valueOf(e.getMessage()));
            }
            b.js("respostaAtualizacao(" + JSONObject.quote(pedido) + "," + ok + "," + r + ")");
        }
    }
}
