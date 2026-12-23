package io.github.velkchor.spotirs;

import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.net.Uri;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;

/**
 * Checks GitHub Releases (velkchor/spotirs) for a newer APK matching this device ABI / TV flavor,
 * downloads it, and opens the Android package installer directly.
 */
public class ApkUpdater {
    private static final String RELEASES_API = "https://api.github.com/repos/velkchor/spotirs/releases/latest";

    public interface Callback {
        void onStatus(String message);
        void onUpdateAvailable(String latestTag, String downloadUrl);
    }

    public static String currentVersion(Activity activity) {
        try {
            PackageInfo pi = activity.getPackageManager().getPackageInfo(activity.getPackageName(), 0);
            return pi.versionName != null ? pi.versionName : "0.0.0";
        } catch (Exception e) {
            return "0.0.0";
        }
    }

    private static boolean isTvFlavor(Activity activity) {
        return activity.getPackageName().endsWith(".tv");
    }

    private static String pickAbiAssetSuffix(Activity activity) {
        if (isTvFlavor(activity)) {
            return "android-tv.apk";
        }
        String[] abis = Build.SUPPORTED_ABIS;
        if (abis != null && abis.length > 0) {
            String primary = abis[0];
            if ("arm64-v8a".equals(primary)) return "android-arm64-v8a.apk";
            if ("armeabi-v7a".equals(primary)) return "android-armeabi-v7a.apk";
            if ("x86_64".equals(primary)) return "android-x86_64.apk";
            if ("x86".equals(primary)) return "android-x86.apk";
        }
        return "android-universal.apk";
    }

    private static boolean isNewer(String latestTag, String current) {
        String a = latestTag.replaceFirst("^v", "").trim();
        String b = current.replaceFirst("^v", "").trim();
        String[] pa = a.split("\\.");
        String[] pb = b.split("\\.");
        int len = Math.max(pa.length, pb.length);
        for (int i = 0; i < len; i++) {
            int va = i < pa.length ? safeInt(pa[i]) : 0;
            int vb = i < pb.length ? safeInt(pb[i]) : 0;
            if (va != vb) return va > vb;
        }
        return false;
    }

    private static int safeInt(String s) {
        try {
            return Integer.parseInt(s.replaceAll("[^0-9]", ""));
        } catch (Exception e) {
            return 0;
        }
    }

    public static void check(Activity activity, Callback cb) {
        Handler ui = new Handler(Looper.getMainLooper());
        String cur = currentVersion(activity);
        ui.post(() -> cb.onStatus("Checking GitHub releases…"));
        new Thread(() -> {
            HttpURLConnection conn = null;
            try {
                conn = (HttpURLConnection) new URL(RELEASES_API).openConnection();
                conn.setRequestProperty("Accept", "application/vnd.github+json");
                conn.setRequestProperty("User-Agent", "Spotirs-Android/" + cur);
                conn.setConnectTimeout(10000);
                conn.setReadTimeout(10000);
                if (conn.getResponseCode() != 200) {
                    int code = conn.getResponseCode();
                    ui.post(() -> cb.onStatus("Update check failed (HTTP " + code + ")"));
                    return;
                }
                BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream()));
                StringBuilder sb = new StringBuilder();
                String line;
                while ((line = br.readLine()) != null) sb.append(line);
                br.close();

                JSONObject rel = new JSONObject(sb.toString());
                String tag = rel.optString("tag_name", "");
                JSONArray assets = rel.optJSONArray("assets");
                String suffix = pickAbiAssetSuffix(activity);
                String dlUrl = null;
                String universalUrl = null;
                if (assets != null) {
                    for (int i = 0; i < assets.length(); i++) {
                        JSONObject asset = assets.getJSONObject(i);
                        String name = asset.optString("name", "");
                        String u = asset.optString("browser_download_url", "");
                        if (name.endsWith(suffix)) {
                            dlUrl = u;
                            break;
                        }
                        if (name.endsWith("android-universal.apk")) {
                            universalUrl = u;
                        }
                    }
                }
                String chosen = dlUrl != null ? dlUrl : universalUrl;
                if (tag.isEmpty() || !isNewer(tag, cur)) {
                    ui.post(() -> cb.onStatus("Up to date (" + cur + ")"));
                } else if (chosen == null) {
                    ui.post(() -> cb.onStatus("New release " + tag + " found, APK pending."));
                } else {
                    final String finalUrl = chosen;
                    ui.post(() -> cb.onUpdateAvailable(tag, finalUrl));
                }
            } catch (Exception e) {
                ui.post(() -> cb.onStatus("Offline or unreachable."));
            } finally {
                if (conn != null) conn.disconnect();
            }
        }).start();
    }

    public static void downloadAndInstall(Activity activity, String url, String tag, Callback cb) {
        Handler ui = new Handler(Looper.getMainLooper());
        ui.post(() -> cb.onStatus("Downloading " + tag + "…"));
        new Thread(() -> {
            HttpURLConnection conn = null;
            try {
                File dir = new File(activity.getCacheDir(), "updates");
                if (!dir.exists()) dir.mkdirs();
                File apk = new File(dir, "spotirs-update.apk");

                conn = (HttpURLConnection) new URL(url).openConnection();
                conn.setInstanceFollowRedirects(true);
                conn.setConnectTimeout(15000);
                conn.setReadTimeout(30000);
                try (InputStream in = conn.getInputStream();
                     FileOutputStream out = new FileOutputStream(apk)) {
                    byte[] buf = new byte[16384];
                    int n;
                    while ((n = in.read(buf)) != -1) {
                        out.write(buf, 0, n);
                    }
                }
                ui.post(() -> {
                    cb.onStatus("Opening installer for " + tag + "…");
                    try {
                        Intent intent = new Intent(Intent.ACTION_VIEW);
                        intent.setDataAndType(Uri.parse(url), "application/vnd.android.package-archive");
                        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                        activity.startActivity(intent);
                    } catch (Exception ex) {
                        Intent browser = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                        browser.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                        activity.startActivity(browser);
                    }
                    Toast.makeText(activity, "Spotirs " + tag + " ready", Toast.LENGTH_SHORT).show();
                });
            } catch (Exception e) {
                ui.post(() -> {
                    cb.onStatus("Download failed — opening release page.");
                    Intent browser = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                    activity.startActivity(browser);
                });
            } finally {
                if (conn != null) conn.disconnect();
            }
        }).start();
    }
}
