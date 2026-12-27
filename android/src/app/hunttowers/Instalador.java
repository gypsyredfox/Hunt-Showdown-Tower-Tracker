package app.hunttowers;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInstaller;
import android.os.Build;

/** Answers from Android's installer; after the update, reopens the app where Android allows it (up to 9). */
public class Instalador extends BroadcastReceiver {
    @Override
    public void onReceive(Context ctx, Intent i) {
        if (Intent.ACTION_MY_PACKAGE_REPLACED.equals(i.getAction())) {
            if (Build.VERSION.SDK_INT < 29) ctx.startActivity(new Intent(ctx, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            return;
        }
        int s = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        if (s == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            Intent confirma = i.getParcelableExtra(Intent.EXTRA_INTENT);
            if (confirma != null) ctx.startActivity(confirma.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        } else if (s != PackageInstaller.STATUS_SUCCESS) {
            MainActivity.Bridge b = MainActivity.ponte;
            if (b != null) b.js("window.falhaAtualizacao&&falhaAtualizacao(" + (s == PackageInstaller.STATUS_FAILURE_ABORTED) + ")");
        }
    }
}
