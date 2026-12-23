package com.compass.files;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.graphics.pdf.PdfRenderer;
import android.media.MediaMetadataRetriever;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.webkit.WebResourceResponse;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.nio.file.Files;
import java.util.Arrays;
import java.util.Collections;
import java.util.Locale;
import java.util.concurrent.Semaphore;

/** Cekirdegin cozemedigi turlerin (video, PDF, ses kapagi, HEIC, APK) kucuk resmini sistem uretir. */
final class Thumbs {
    private static final Semaphore SLOTS = new Semaphore(2);
    private static int made;

    static WebResourceResponse get(Context c, Uri u) throws Exception {
        String path = u.getQueryParameter("path");
        if (path == null) return null;
        String x = path.substring(path.lastIndexOf('.') + 1).toLowerCase(Locale.ROOT);
        int kind = Arrays.asList("mp4", "m4v", "mov", "mkv", "webm", "3gp", "avi", "ts").contains(x) ? 1 : x.equals("pdf") ? 2
            : Arrays.asList("m4a", "flac", "ogg", "opus", "aac").contains(x) ? 3 : Arrays.asList("heic", "heif", "avif").contains(x) ? 4 : x.equals("apk") ? 5 : 0;
        if (kind == 0) return null;
        File f = new File(path);
        if (!f.isFile()) return null;
        int px = "320".equals(u.getQueryParameter("s")) ? 320 : 800;
        File dir = new File(c.getCacheDir(), "kucuk");
        dir.mkdirs();
        File out = new File(dir, Integer.toHexString(path.hashCode()) + "-" + Long.toHexString(f.length()) + "-" + Long.toHexString(f.lastModified()) + "-" + px);
        byte[] d;
        if (out.isFile()) d = Files.readAllBytes(out.toPath());
        else {
            SLOTS.acquire();
            try {
                Bitmap b = kind == 1 || kind == 3 ? media(path, kind == 1, px) : kind == 2 ? pdf(f, px) : kind == 4 ? image(path, px) : apk(c, path);
                if (b == null) return null;
                float k = Math.min(1f, (float) px / Math.max(b.getWidth(), b.getHeight()));
                if (k < 1) b = Bitmap.createScaledBitmap(b, Math.max(1, Math.round(b.getWidth() * k)), Math.max(1, Math.round(b.getHeight() * k)), true);
                ByteArrayOutputStream o = new ByteArrayOutputStream();
                b.compress(kind == 5 ? Bitmap.CompressFormat.PNG : Bitmap.CompressFormat.JPEG, 84, o);
                d = o.toByteArray();
            } finally { SLOTS.release(); }
            File t = File.createTempFile("kucuk", ".part", dir);
            try (FileOutputStream w = new FileOutputStream(t)) { w.write(d); }
            t.renameTo(out);
            if (++made % 200 == 1) trim(dir);
        }
        WebResourceResponse r = new WebResourceResponse(kind == 5 ? "image/png" : "image/jpeg", null, new ByteArrayInputStream(d));
        r.setResponseHeaders(Collections.singletonMap("Cache-Control", "private, max-age=31536000, immutable"));
        return r;
    }

    private static Bitmap media(String p, boolean video, int px) throws Exception {
        MediaMetadataRetriever m = new MediaMetadataRetriever();
        try {
            m.setDataSource(p);
            byte[] a = m.getEmbeddedPicture();
            if (a != null) return BitmapFactory.decodeByteArray(a, 0, a.length);
            if (!video) return null;
            String l = m.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION);
            long at = l == null ? 0 : Math.min(Long.parseLong(l) * 100, 10_000_000L); // ilk kare cogu zaman siyahtir
            return m.getFrameAtTime(at, MediaMetadataRetriever.OPTION_CLOSEST_SYNC);
        } finally { m.release(); }
    }

    private static Bitmap pdf(File f, int px) throws Exception {
        try (ParcelFileDescriptor d = ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY); PdfRenderer r = new PdfRenderer(d); PdfRenderer.Page g = r.openPage(0)) {
            float k = (float) px / Math.max(g.getWidth(), g.getHeight());
            Bitmap b = Bitmap.createBitmap(Math.max(1, Math.round(g.getWidth() * k)), Math.max(1, Math.round(g.getHeight() * k)), Bitmap.Config.ARGB_8888);
            b.eraseColor(Color.WHITE);
            g.render(b, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
            return b;
        }
    }

    private static Bitmap image(String p, int px) {
        BitmapFactory.Options o = new BitmapFactory.Options();
        o.inJustDecodeBounds = true;
        BitmapFactory.decodeFile(p, o);
        o.inSampleSize = Math.max(1, Integer.highestOneBit(Math.max(1, Math.max(o.outWidth, o.outHeight) / px)));
        o.inJustDecodeBounds = false;
        return BitmapFactory.decodeFile(p, o);
    }

    private static Bitmap apk(Context c, String p) {
        PackageInfo i = c.getPackageManager().getPackageArchiveInfo(p, 0);
        if (i == null) return null;
        i.applicationInfo.sourceDir = i.applicationInfo.publicSourceDir = p;
        Drawable d = i.applicationInfo.loadIcon(c.getPackageManager());
        Bitmap b = Bitmap.createBitmap(192, 192, Bitmap.Config.ARGB_8888);
        d.setBounds(0, 0, 192, 192);
        d.draw(new Canvas(b));
        return b;
    }

    private static void trim(File dir) {
        File[] l = dir.listFiles();
        if (l == null || l.length < 4000) return;
        Arrays.sort(l, (a, b) -> Long.compare(a.lastModified(), b.lastModified()));
        for (int i = 0; i < l.length - 3000; i++) l[i].delete();
    }
}
