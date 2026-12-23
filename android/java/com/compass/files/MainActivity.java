package com.compass.files;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.Settings;
import android.view.View;
import android.view.WindowInsetsController;
import android.webkit.JavascriptInterface;
import android.webkit.MimeTypeMap;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.security.SecureRandom;
import java.util.Map;

/** Rust cekirdegini alt surec olarak baslatir, arayuzunu WebView'da gosterir. */
public class MainActivity extends Activity {
    private static Process core;      // etkinlik yeniden olussa da cekirdek tek kalir
    private static String origin, token;
    private WebView web;
    private ValueCallback<Uri[]> picker;

    @Override protected void onCreate(Bundle b) { super.onCreate(b); bars(); }

    @Override public void onConfigurationChanged(Configuration c) { super.onConfigurationChanged(c); bars(); }

    /** Sistem cubuklari temayla birlikte degisir; etkinlik yeniden kurulmaz. */
    private void bars() {
        boolean dark = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
        int bg = dark ? 0xFF1C1C1E : 0xFFFFFFFF, f = 0;
        getWindow().setStatusBarColor(bg);
        if (!dark) f |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
        getWindow().setNavigationBarColor(0xFF000000); // tuslar bazi cihazlarda hep beyaz; siyah zeminde her zaman gorunur
        if (Build.VERSION.SDK_INT >= 30) {
            int m = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS;
            getWindow().getDecorView().getWindowInsetsController().setSystemBarsAppearance(dark ? 0 : m, m);
        } else getWindow().getDecorView().setSystemUiVisibility(f);
        if (web != null) web.setBackgroundColor(bg);
    }

    @Override protected void onResume() {
        super.onResume();
        if (web != null) return;
        if (allowed()) start(); else askPermission();
    }

    private boolean allowed() {
        if (Build.VERSION.SDK_INT >= 30) return Environment.isExternalStorageManager();
        return checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;
    }

    private void askPermission() {
        message("Dosyalarınızı gösterebilmek için Compass’a tüm dosyalara erişim izni verin.", "İzin ver", v -> {
            if (Build.VERSION.SDK_INT >= 30) startActivity(new Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:" + getPackageName())));
            else requestPermissions(new String[]{Manifest.permission.WRITE_EXTERNAL_STORAGE}, 1);
        });
    }

    private void message(String text, String button, View.OnClickListener l) {
        int p = (int) (28 * getResources().getDisplayMetrics().density);
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setGravity(android.view.Gravity.CENTER);
        box.setPadding(p, p, p, p);
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(17);
        t.setGravity(android.view.Gravity.CENTER);
        t.setPadding(0, 0, 0, p);
        box.addView(t);
        Button k = new Button(this);
        k.setText(button);
        k.setOnClickListener(l);
        box.addView(k);
        setContentView(box);
    }

    private void start() {
        new Thread(() -> {
            String err = null;
            synchronized (MainActivity.class) {
                if (core == null || !core.isAlive()) try { launch(); } catch (Exception e) { err = String.valueOf(e.getMessage()); }
            }
            final String e = err;
            runOnUiThread(() -> { if (e == null) show(); else message("Compass başlatılamadı: " + e, "Yeniden dene", v -> start()); });
        }).start();
    }

    private void launch() throws Exception {
        byte[] r = new byte[32];
        new SecureRandom().nextBytes(r);
        StringBuilder s = new StringBuilder();
        for (byte x : r) s.append(String.format("%02x", x));
        token = s.toString();
        ProcessBuilder pb = new ProcessBuilder(getApplicationInfo().nativeLibraryDir + "/libcompass.so", "android");
        Map<String, String> env = pb.environment();
        env.put("COMPASS_TOKEN", token);
        env.put("COMPASS_DATA", new File(getFilesDir(), "compass").getPath());
        env.put("COMPASS_HOME", Environment.getExternalStorageDirectory().getPath());
        env.put("COMPASS_DEVICE", Build.MODEL);
        StringBuilder vols = new StringBuilder();
        for (File f : getExternalFilesDirs(null)) {
            int i = f == null ? -1 : f.getPath().indexOf("/Android/");
            if (i > 0 && Environment.isExternalStorageRemovable(f)) vols.append(vols.length() > 0 ? ":" : "").append(f.getPath(), 0, i);
        }
        env.put("COMPASS_VOLUMES", vols.toString());
        env.put("TMPDIR", getCacheDir().getPath());
        pb.redirectErrorStream(true);
        core = pb.start();
        BufferedReader in = new BufferedReader(new InputStreamReader(core.getInputStream()));
        StringBuilder log = new StringBuilder();
        for (String l; (l = in.readLine()) != null; ) {
            if (l.startsWith("HAZIR ")) {
                origin = l.substring(6).trim();
                Thread drain = new Thread(() -> { try { while (in.readLine() != null) { } } catch (Exception ignored) { } });
                drain.setDaemon(true);
                drain.start();
                return;
            }
            log.append(l).append('\n');
        }
        throw new Exception(log.length() == 0 ? "çekirdek kapandı (" + core.waitFor() + ")" : log.toString());
    }

    private void show() {
        if (web != null || isDestroyed()) return;
        web = new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        web.getSettings().setMediaPlaybackRequiresUserGesture(false);
        web.getSettings().setAllowFileAccess(false);
        web.getSettings().setAllowContentAccess(false);
        web.addJavascriptInterface(new Bridge(), "CompassAndroid");
        web.setWebViewClient(new WebViewClient() {
            @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest q) {
                Uri u = q.getUrl();
                if (!"/api/thumb".equals(u.getPath()) || !u.toString().startsWith(origin)) return null;
                try { return Thumbs.get(MainActivity.this, u); } catch (Throwable e) { android.util.Log.w("Compass", "kucuk resim", e); return null; } // null: cekirdek yanitlar
            }
            // Kopru yalnizca kendi arayuzumuze acik: baska adres asla yuklenmez.
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest q) { return !q.getUrl().toString().startsWith(origin); }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onShowFileChooser(WebView v, ValueCallback<Uri[]> cb, FileChooserParams p) {
                if (picker != null) picker.onReceiveValue(null);
                picker = cb;
                Intent i = new Intent(Intent.ACTION_GET_CONTENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
                try { startActivityForResult(i, 2); } catch (Exception e) { picker = null; return false; }
                return true;
            }
        });
        setContentView(web);
        web.loadUrl(origin + "?k=" + token);
    }

    @Override protected void onActivityResult(int q, int res, Intent d) {
        if (q != 2 || picker == null) return;
        Uri[] out = null;
        if (res == RESULT_OK && d != null) {
            if (d.getClipData() != null) {
                out = new Uri[d.getClipData().getItemCount()];
                for (int i = 0; i < out.length; i++) out[i] = d.getClipData().getItemAt(i).getUri();
            } else if (d.getData() != null) out = new Uri[]{d.getData()};
        }
        picker.onReceiveValue(out);
        picker = null;
    }

    @Override public void onBackPressed() {
        if (web == null) { super.onBackPressed(); return; }
        web.evaluateJavascript("window.compassBack?window.compassBack():false", r -> { if (!"true".equals(r)) moveTaskToBack(true); });
    }

    private class Bridge {
        @JavascriptInterface public boolean open(String path) {
            String n = path.toLowerCase(java.util.Locale.ROOT);
            String type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(n.substring(n.lastIndexOf('.') + 1));
            Uri u = new Uri.Builder().scheme("content").authority("com.compass.files.files").path(path).build();
            Intent i = new Intent(Intent.ACTION_VIEW).setDataAndType(u, type == null ? "*/*" : type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            try { startActivity(Intent.createChooser(i, null).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)); return true; } catch (Exception e) { return false; }
        }
    }
}
