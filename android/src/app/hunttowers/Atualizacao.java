package app.hunttowers;

import android.app.Activity;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;

import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;

/**
 * Required updates, like the desktop app: reads versao-android.json from the latest GitHub release,
 * downloads the APK, checks its SHA-256 and hands it to Android's installer. Android itself refuses
 * an APK that is not signed with the same key.
 */
final class Atualizacao {
    private static final String REPO = "https://github.com/gypsyredfox/Hunt-Showdown-Tower-Tracker/releases/";
    private static final String APK = "Hunt-Showdown-Towers.apk";
    private static JSONObject nova;

    private Atualizacao() {}

    static long codigo(PackageInfo p) {
        return Build.VERSION.SDK_INT >= 28 ? p.getLongVersionCode() : p.versionCode;
    }

    private static HttpURLConnection abrir(String url) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
        c.setConnectTimeout(20000);
        c.setReadTimeout(60000);
        c.setRequestProperty("User-Agent", "Hunt-Showdown-Tower-Tracker");
        if (c.getResponseCode() != 200) throw new Exception("HTTP " + c.getResponseCode());
        return c;
    }

    /** What the page's app_update_check expects. */
    static String procurar(Context ctx) throws Exception {
        PackageInfo eu = ctx.getPackageManager().getPackageInfo(ctx.getPackageName(), 0);
        HttpURLConnection c = abrir(REPO + "latest/download/versao-android.json");
        JSONObject v;
        try (InputStream in = c.getInputStream()) {
            ByteArrayOutputStream buf = new ByteArrayOutputStream();
            byte[] b = new byte[8192];
            for (int n; (n = in.read(b)) > 0; ) {
                buf.write(b, 0, n);
                if (buf.size() > 1 << 20) throw new Exception("versao-android.json");
            }
            v = new JSONObject(buf.toString("UTF-8"));
        } finally {
            c.disconnect();
        }
        nova = v;
        JSONObject r = new JSONObject();
        r.put("pendente", v.getLong("codigo") > codigo(eu));
        r.put("atual", eu.versionName);
        r.put("nova", v.getString("versao"));
        r.put("notas", v.optString("notas"));
        r.put("traducoes", v.optJSONObject("traducoes"));
        r.put("imagem", v.optString("imagem"));
        return r.toString();
    }

    /** Returns "permissao" when the user must first allow this app to install apps (Android 8+). */
    static String instalar(Activity a, MainActivity.Bridge ponte) throws Exception {
        if (nova == null) procurar(a);
        if (Build.VERSION.SDK_INT >= 26 && !a.getPackageManager().canRequestPackageInstalls()) {
            a.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + a.getPackageName())));
            return "\"permissao\"";
        }
        File apk = new File(a.getCacheDir(), "atualizacao.apk");
        long total = nova.getLong("tamanho"), baixado = 0;
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        HttpURLConnection c = abrir(REPO + "download/v" + nova.getString("release") + "/" + APK);
        try (InputStream in = c.getInputStream(); OutputStream out = new FileOutputStream(apk)) {
            byte[] b = new byte[65536];
            long aviso = 0;
            for (int n; (n = in.read(b)) > 0; ) {
                out.write(b, 0, n);
                sha.update(b, 0, n);
                baixado += n;
                if (baixado > total) throw new Exception("tamanho");
                if (baixado - aviso > 150000 || baixado == total) {
                    aviso = baixado;
                    ponte.js("window.progressoAtualizacao&&progressoAtualizacao({baixado:" + baixado + ",total:" + total + "})");
                }
            }
        } finally {
            c.disconnect();
        }
        StringBuilder hex = new StringBuilder();
        for (byte x : sha.digest()) hex.append(String.format("%02x", x));
        if (baixado != total || !hex.toString().equalsIgnoreCase(nova.getString("sha256"))) {
            apk.delete();
            throw new Exception("sha256");
        }

        PackageInstaller pi = a.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams p = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        p.setAppPackageName(a.getPackageName());
        // Android 12+ may skip the confirmation once this app has installed its own update before.
        if (Build.VERSION.SDK_INT >= 31) p.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        int id = pi.createSession(p);
        try (PackageInstaller.Session s = pi.openSession(id)) {
            try (InputStream in = new FileInputStream(apk); OutputStream out = s.openWrite("apk", 0, total)) {
                byte[] b = new byte[65536];
                for (int n; (n = in.read(b)) > 0; ) out.write(b, 0, n);
                s.fsync(out);
            }
            int f = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            s.commit(PendingIntent.getBroadcast(a, id, new Intent(a, Instalador.class), f).getIntentSender());
        }
        apk.delete();
        return "\"instalando\"";
    }
}
