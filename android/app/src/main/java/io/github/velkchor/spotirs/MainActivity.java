package io.github.velkchor.spotirs;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.util.Calendar;

/**
 * Native Spotify Mobile & Android TV UI for Spotirs.
 * - Dark OLED palette (#090B0E, #12171D, #2EE89B) matching Spotirs Desktop.
 * - Bottom navigation bar (Home, Search, Library, Settings) + Now Playing mini-player.
 * - Live sync with Spotirs Desktop (/api/now-playing on port 9999).
 * - Built-in GitHub Releases in-app updater (matching ABI / TV flavor).
 * - Seamless Spotify Web Player view inside the app when tapping a track or "Open Spotify".
 */
public class MainActivity extends Activity {
    private static final String PREFS = "spotirs_prefs";
    private static final String KEY_HOST = "desktop_host";
    private static final int BG_DARK = Color.parseColor("#090B0E");
    private static final int SURFACE = Color.parseColor("#12171D");
    private static final int SURFACE_ALT = Color.parseColor("#1A212A");
    private static final int ACCENT = Color.parseColor("#2EE89B");
    private static final int TEXT_PRI = Color.parseColor("#FAF9FF");
    private static final int TEXT_MUTED = Color.parseColor("#8D98A5");

    private SharedPreferences prefs;
    private FrameLayout contentHost;
    private LinearLayout webContainer;
    private WebView webView;
    private TextView miniTitle;
    private TextView miniArtist;
    private ProgressBar miniProgress;
    private TextView updateStatusView;
    private Button updateActionBtn;
    private String pendingUpdateUrl;
    private String pendingUpdateTag;
    private String engineStatus = "Rust engine loading…";
    private String lastTrackTitle = "";
    private String lastTrackArtist = "";
    private int currentTab = 0;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private boolean polling = true;

    private final TextView[] navItems = new TextView[5];

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        getWindow().setStatusBarColor(BG_DARK);
        getWindow().setNavigationBarColor(Color.parseColor("#0C1015"));

        prefs = getSharedPreferences(PREFS, MODE_PRIVATE);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(BG_DARK);

        contentHost = new FrameLayout(this);
        root.addView(contentHost, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        // Web player container (toggled when opening Spotify Web / OBS overlay)
        webContainer = new LinearLayout(this);
        webContainer.setOrientation(LinearLayout.VERTICAL);
        webContainer.setBackgroundColor(BG_DARK);
        webContainer.setVisibility(View.GONE);

        LinearLayout webTop = new LinearLayout(this);
        webTop.setOrientation(LinearLayout.HORIZONTAL);
        webTop.setBackgroundColor(Color.parseColor("#0E1217"));
        webTop.setPadding(dp(12), dp(8), dp(12), dp(8));
        webTop.setGravity(Gravity.CENTER_VERTICAL);
        Button backBtn = makePillButton("← Back", SURFACE_ALT, TEXT_PRI);
        backBtn.setOnClickListener(v -> webContainer.setVisibility(View.GONE));
        webTop.addView(backBtn);
        TextView webLbl = makeText("  Spotirs Player", 15, TEXT_PRI, true);
        webTop.addView(webLbl);
        webContainer.addView(webTop);

        webView = new WebView(this);
        webView.setBackgroundColor(BG_DARK);
        webView.setWebViewClient(new WebViewClient());
        webView.setWebChromeClient(new WebChromeClient());
        WebSettings ws = webView.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setMediaPlaybackRequiresUserGesture(false);
        ws.setUseWideViewPort(true);
        ws.setLoadWithOverviewMode(true);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        webContainer.addView(webView, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));
        contentHost.addView(webContainer);

        // Mini-player bar (Spotify mobile style)
        LinearLayout miniBar = new LinearLayout(this);
        miniBar.setOrientation(LinearLayout.VERTICAL);
        miniBar.setBackground(roundBox(SURFACE, dp(14), Color.parseColor("#22FFFFFF"), 1));
        LinearLayout.LayoutParams miniLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        miniLp.setMargins(dp(10), dp(4), dp(10), dp(4));
        miniBar.setLayoutParams(miniLp);
        miniBar.setOnClickListener(v -> openUrl("https://open.spotify.com"));

        LinearLayout miniRow = new LinearLayout(this);
        miniRow.setOrientation(LinearLayout.HORIZONTAL);
        miniRow.setGravity(Gravity.CENTER_VERTICAL);
        miniRow.setPadding(dp(12), dp(9), dp(12), dp(7));

        View dot = new View(this);
        dot.setBackground(roundBox(ACCENT, dp(8), Color.TRANSPARENT, 0));
        miniRow.addView(dot, new LinearLayout.LayoutParams(dp(34), dp(34)));

        LinearLayout meta = new LinearLayout(this);
        meta.setOrientation(LinearLayout.VERTICAL);
        meta.setPadding(dp(12), 0, dp(8), 0);
        miniTitle = makeText("Ready to play", 14, TEXT_PRI, true);
        miniTitle.setSingleLine(true);
        miniArtist = makeText("Connect Desktop or open Spotify", 12, TEXT_MUTED, false);
        miniArtist.setSingleLine(true);
        meta.addView(miniTitle);
        meta.addView(miniArtist);
        miniRow.addView(meta, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        TextView playGlyph = makeText("▶", 18, ACCENT, true);
        playGlyph.setPadding(dp(10), dp(4), dp(10), dp(4));
        playGlyph.setFocusable(true);
        playGlyph.setOnClickListener(v -> openUrl("https://open.spotify.com"));
        miniRow.addView(playGlyph);
        miniBar.addView(miniRow);

        miniProgress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        miniProgress.setMax(1000);
        miniProgress.setProgress(0);
        miniBar.addView(miniProgress, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(3)));
        root.addView(miniBar);

        // Bottom navigation bar
        LinearLayout nav = new LinearLayout(this);
        nav.setOrientation(LinearLayout.HORIZONTAL);
        nav.setBackgroundColor(Color.parseColor("#0C1015"));
        nav.setPadding(dp(4), dp(8), dp(4), dp(10));
        String[] labels = {"Home", "Search", "Library", "AI", "Settings"};
        for (int i = 0; i < labels.length; i++) {
            final int idx = i;
            TextView tv = makeText(labels[i], 12, i == 0 ? ACCENT : TEXT_MUTED, true);
            tv.setGravity(Gravity.CENTER);
            tv.setPadding(dp(6), dp(8), dp(6), dp(8));
            tv.setFocusable(true);
            tv.setOnClickListener(v -> showTab(idx));
            navItems[i] = tv;
            nav.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        }
        root.addView(nav);

        setContentView(root);
        if (NativeBridge.isLoaded()) {
            try {
                String info = NativeBridge.nativeInit(getFilesDir().getAbsolutePath());
                JSONObject obj = new JSONObject(info);
                engineStatus = "Rust v" + obj.optString("version") + " (" + obj.optString("arch") + ") · 81 langs";
            } catch (Throwable e) {
                engineStatus = "Rust engine loaded";
            }
        } else {
            engineStatus = "Fallback mode (native lib unavailable)";
        }
        startPlaybackService();
        showTab(0);
        startDesktopPoll();
    }

    private void startPlaybackService() {
        try {
            Intent svc = new Intent(this, PlaybackService.class);
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                startForegroundService(svc);
            } else {
                startService(svc);
            }
        } catch (Throwable ignored) {}
    }

    private void showTab(int index) {
        currentTab = index;
        webContainer.setVisibility(View.GONE);
        for (int i = 0; i < navItems.length; i++) {
            navItems[i].setTextColor(i == index ? ACCENT : TEXT_MUTED);
        }
        // Remove previous tab page (keep webContainer at index 0)
        while (contentHost.getChildCount() > 1) {
            contentHost.removeViewAt(1);
        }
        ScrollView sv = new ScrollView(this);
        sv.setBackgroundColor(BG_DARK);
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(dp(16), dp(18), dp(16), dp(18));

        if (index == 0) buildHome(page);
        else if (index == 1) buildSearch(page);
        else if (index == 2) buildLibrary(page);
        else if (index == 3) buildAi(page);
        else buildSettings(page);

        sv.addView(page);
        contentHost.addView(sv, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }

    private void buildHome(LinearLayout page) {
        int hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY);
        String greet = hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";
        page.addView(makeText(greet, 26, TEXT_PRI, true));
        page.addView(makeSpacer(4));
        page.addView(makeText("Spotirs Mobile & TV  ·  Native Edition", 13, ACCENT, false));
        page.addView(makeSpacer(18));

        // Quick-pick 2x2 grid (Spotify mobile style)
        addQuickRow(page, "Liked Songs", "https://open.spotify.com/collection/tracks",
                "Recents", "https://open.spotify.com/recent-played");
        addQuickRow(page, "Podcasts", "https://open.spotify.com/genre/podcasts-web",
                "Desktop Overlay", desktopUrl("/overlay"));

        page.addView(makeSpacer(18));
        page.addView(makeText("Quick Actions", 18, TEXT_PRI, true));
        page.addView(makeSpacer(10));

        LinearLayout heroCard = new LinearLayout(this);
        heroCard.setOrientation(LinearLayout.VERTICAL);
        heroCard.setBackground(roundBox(SURFACE, dp(16), Color.parseColor("#2A2EE89B"), 1));
        heroCard.setPadding(dp(18), dp(18), dp(18), dp(18));
        heroCard.addView(makeText("Spotify Full Player", 18, TEXT_PRI, true));
        heroCard.addView(makeSpacer(4));
        heroCard.addView(makeText("Stream playlists, podcasts, albums, and artists seamlessly.", 13, TEXT_MUTED, false));
        heroCard.addView(makeSpacer(14));
        Button openBtn = makePillButton("Open Player", ACCENT, BG_DARK);
        openBtn.setOnClickListener(v -> openUrl("https://open.spotify.com"));
        heroCard.addView(openBtn);
        page.addView(heroCard);

        page.addView(makeSpacer(12));
        LinearLayout deskCard = new LinearLayout(this);
        deskCard.setOrientation(LinearLayout.VERTICAL);
        deskCard.setBackground(roundBox(SURFACE_ALT, dp(16), Color.parseColor("#1FFFFFFF"), 1));
        deskCard.setPadding(dp(18), dp(18), dp(18), dp(18));
        deskCard.addView(makeText("Spotirs Desktop Sync", 16, TEXT_PRI, true));
        deskCard.addView(makeSpacer(4));
        deskCard.addView(makeText("Live lyrics & now-playing from your PC on Wi-Fi.", 13, TEXT_MUTED, false));
        deskCard.addView(makeSpacer(12));
        Button syncBtn = makePillButton("Open Live Overlay", SURFACE, ACCENT);
        syncBtn.setOnClickListener(v -> openUrl(desktopUrl("/overlay")));
        deskCard.addView(syncBtn);
        page.addView(deskCard);
    }

    private void addQuickRow(LinearLayout parent, String l1, String u1, String l2, String u2) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        lp.bottomMargin = dp(8);
        row.setLayoutParams(lp);

        row.addView(makeTile(l1, u1), new LinearLayout.LayoutParams(0, dp(56), 1f));
        View gap = new View(this);
        row.addView(gap, new LinearLayout.LayoutParams(dp(8), dp(1)));
        row.addView(makeTile(l2, u2), new LinearLayout.LayoutParams(0, dp(56), 1f));
        parent.addView(row);
    }

    private Button makeTile(String label, String url) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextColor(TEXT_PRI);
        b.setTextSize(13.5f);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setBackground(roundBox(SURFACE, dp(12), Color.parseColor("#1AFFFFFF"), 1));
        b.setFocusable(true);
        b.setOnClickListener(v -> openUrl(url));
        return b;
    }

    private void buildSearch(LinearLayout page) {
        page.addView(makeText("Search", 26, TEXT_PRI, true));
        page.addView(makeSpacer(12));
        EditText q = new EditText(this);
        q.setHint("Artists, songs, or podcasts");
        q.setHintTextColor(TEXT_MUTED);
        q.setTextColor(TEXT_PRI);
        q.setSingleLine(true);
        q.setPadding(dp(16), dp(12), dp(16), dp(12));
        q.setBackground(roundBox(SURFACE_ALT, dp(24), Color.parseColor("#25FFFFFF"), 1));
        page.addView(q);
        page.addView(makeSpacer(10));
        Button go = makePillButton("Search Spotify", ACCENT, BG_DARK);
        go.setOnClickListener(v -> {
            String term = q.getText().toString().trim();
            if (term.isEmpty()) {
                openUrl("https://open.spotify.com/search");
            } else {
                openUrl("https://open.spotify.com/search/" + android.net.Uri.encode(term));
            }
        });
        page.addView(go);
        page.addView(makeSpacer(18));
        page.addView(makeText("Browse Genres", 17, TEXT_PRI, true));
        page.addView(makeSpacer(10));
        addQuickRow(page, "Hip-Hop", "https://open.spotify.com/search/hip-hop",
                "Electronic", "https://open.spotify.com/search/electronic");
        addQuickRow(page, "Turkish Pop", "https://open.spotify.com/search/turkish%20pop",
                "Rock", "https://open.spotify.com/search/rock");
        addQuickRow(page, "Lo-Fi", "https://open.spotify.com/search/lofi",
                "Podcasts", "https://open.spotify.com/genre/podcasts-web");
    }

    private void buildLibrary(LinearLayout page) {
        page.addView(makeText("Your Library", 26, TEXT_PRI, true));
        page.addView(makeSpacer(14));
        String[][] entries = {
                {"Liked Songs", "All your saved tracks", "https://open.spotify.com/collection/tracks"},
                {"Your Playlists", "Folders and mixes", "https://open.spotify.com/collection/playlists"},
                {"Artists", "People you follow", "https://open.spotify.com/collection/artists"},
                {"Albums", "Saved full albums", "https://open.spotify.com/collection/albums"},
                {"Podcasts & Shows", "Latest episodes", "https://open.spotify.com/collection/podcasts"},
        };
        for (String[] e : entries) {
            LinearLayout card = new LinearLayout(this);
            card.setOrientation(LinearLayout.VERTICAL);
            card.setBackground(roundBox(SURFACE, dp(14), Color.parseColor("#18FFFFFF"), 1));
            card.setPadding(dp(16), dp(14), dp(16), dp(14));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.bottomMargin = dp(8);
            card.setLayoutParams(lp);
            card.setFocusable(true);
            card.addView(makeText(e[0], 16, TEXT_PRI, true));
            card.addView(makeText(e[1], 12.5f, TEXT_MUTED, false));
            final String url = e[2];
            card.setOnClickListener(v -> openUrl(url));
            page.addView(card);
        }
    }

    private void buildAi(LinearLayout page) {
        page.addView(makeText("Spotirs AI", 26, TEXT_PRI, true));
        page.addView(makeSpacer(4));
        page.addView(makeText(engineStatus, 12.5f, ACCENT, false));
        page.addView(makeSpacer(14));

        TextView replyBox = makeText(
                "Selam! İsmimi/notlarımı hatırlayabilirim veya 'durdur', 'sonraki', 'ne çalıyor', '<şarkı> çal' yazabilirsin.",
                14, TEXT_PRI, false);
        replyBox.setBackground(roundBox(SURFACE, dp(16), Color.parseColor("#2A2EE89B"), 1));
        replyBox.setPadding(dp(16), dp(16), dp(16), dp(16));
        page.addView(replyBox);
        page.addView(makeSpacer(12));

        EditText input = new EditText(this);
        input.setHint("ismim Emir  ·  hatırla: synthwave  ·  Daft Punk çal");
        input.setHintTextColor(TEXT_MUTED);
        input.setTextColor(TEXT_PRI);
        input.setSingleLine(true);
        input.setPadding(dp(16), dp(12), dp(16), dp(12));
        input.setBackground(roundBox(SURFACE_ALT, dp(24), Color.parseColor("#25FFFFFF"), 1));
        page.addView(input);
        page.addView(makeSpacer(10));

        Button send = makePillButton("Send to Spotirs AI", ACCENT, BG_DARK);
        send.setOnClickListener(v -> {
            String p = input.getText().toString().trim();
            input.setText("");
            if (!NativeBridge.isLoaded()) {
                replyBox.setText("Native Rust AI engine not loaded on this build.");
                return;
            }
            try {
                String raw = NativeBridge.nativeAiPrompt(p, lastTrackTitle, lastTrackArtist);
                JSONObject r = new JSONObject(raw);
                String action = r.optString("action", "reply");
                replyBox.setText(r.optString("reply", "Done."));
                if ("pause".equals(action) || "resume".equals(action)) {
                    webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-playpause\"]')?.click()", null);
                } else if ("next".equals(action)) {
                    webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-skip-forward\"]')?.click()", null);
                } else if ("prev".equals(action)) {
                    webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-skip-back\"]')?.click()", null);
                } else if ("search".equals(action)) {
                    String target = r.optString("target", p);
                    openUrl("https://open.spotify.com/search/" + android.net.Uri.encode(target));
                }
            } catch (Exception ex) {
                replyBox.setText("AI error: " + ex.getMessage());
            }
        });
        page.addView(send);
    }

    private void buildSettings(LinearLayout page) {
        page.addView(makeText("Settings", 26, TEXT_PRI, true));
        page.addView(makeSpacer(4));
        page.addView(makeText(engineStatus, 12.5f, ACCENT, false));
        page.addView(makeSpacer(14));

        // Desktop Host Card
        LinearLayout hostCard = new LinearLayout(this);
        hostCard.setOrientation(LinearLayout.VERTICAL);
        hostCard.setBackground(roundBox(SURFACE, dp(16), Color.parseColor("#1CFFFFFF"), 1));
        hostCard.setPadding(dp(16), dp(16), dp(16), dp(16));
        hostCard.addView(makeText("Spotirs Desktop Host (LAN)", 15.5f, TEXT_PRI, true));
        hostCard.addView(makeSpacer(6));
        EditText hostEdit = new EditText(this);
        hostEdit.setHint("http://192.168.1.x:9999");
        hostEdit.setText(prefs.getString(KEY_HOST, ""));
        hostEdit.setTextColor(TEXT_PRI);
        hostEdit.setHintTextColor(TEXT_MUTED);
        hostEdit.setSingleLine(true);
        hostEdit.setPadding(dp(12), dp(10), dp(12), dp(10));
        hostEdit.setBackground(roundBox(SURFACE_ALT, dp(10), Color.parseColor("#24FFFFFF"), 1));
        hostCard.addView(hostEdit);
        hostCard.addView(makeSpacer(10));
        Button saveHost = makePillButton("Save Host", ACCENT, BG_DARK);
        saveHost.setOnClickListener(v -> {
            String raw = hostEdit.getText().toString().trim();
            if (!raw.isEmpty() && !raw.startsWith("http://") && !raw.startsWith("https://")) {
                raw = "http://" + raw;
            }
            prefs.edit().putString(KEY_HOST, raw).apply();
            Toast.makeText(this, "Desktop host saved", Toast.LENGTH_SHORT).show();
        });
        hostCard.addView(saveHost);
        page.addView(hostCard);

        page.addView(makeSpacer(12));

        // GitHub Auto-Updater Card
        LinearLayout updCard = new LinearLayout(this);
        updCard.setOrientation(LinearLayout.VERTICAL);
        updCard.setBackground(roundBox(SURFACE, dp(16), Color.parseColor("#2A2EE89B"), 1));
        updCard.setPadding(dp(16), dp(16), dp(16), dp(16));
        updCard.addView(makeText("Updates (GitHub)", 15.5f, TEXT_PRI, true));
        updCard.addView(makeSpacer(4));
        updateStatusView = makeText(
                "Installed: v" + ApkUpdater.currentVersion(this), 13, TEXT_MUTED, false);
        updCard.addView(updateStatusView);
        updCard.addView(makeSpacer(12));
        updateActionBtn = makePillButton("Check for updates", ACCENT, BG_DARK);
        updateActionBtn.setOnClickListener(v -> {
            if (pendingUpdateUrl != null && pendingUpdateTag != null) {
                ApkUpdater.downloadAndInstall(this, pendingUpdateUrl, pendingUpdateTag, updaterCb());
            } else {
                ApkUpdater.check(this, updaterCb());
            }
        });
        updCard.addView(updateActionBtn);
        page.addView(updCard);
    }

    private ApkUpdater.Callback updaterCb() {
        return new ApkUpdater.Callback() {
            @Override
            public void onStatus(String message) {
                if (updateStatusView != null) updateStatusView.setText(message);
            }

            @Override
            public void onUpdateAvailable(String latestTag, String downloadUrl) {
                pendingUpdateTag = latestTag;
                pendingUpdateUrl = downloadUrl;
                if (updateStatusView != null) {
                    updateStatusView.setText("Update available: " + latestTag);
                }
                if (updateActionBtn != null) {
                    updateActionBtn.setText("Install " + latestTag);
                }
            }
        };
    }

    private String desktopUrl(String path) {
        String h = prefs.getString(KEY_HOST, "").trim();
        if (h.isEmpty()) return "https://open.spotify.com";
        while (h.endsWith("/")) h = h.substring(0, h.length() - 1);
        return h + path;
    }

    private void openUrl(String url) {
        webContainer.setVisibility(View.VISIBLE);
        webContainer.bringToFront();
        webView.loadUrl(url);
    }

    private void startDesktopPoll() {
        Runnable tick = new Runnable() {
            @Override
            public void run() {
                if (!polling) return;
                String h = prefs.getString(KEY_HOST, "").trim();
                if (!h.isEmpty()) {
                    final String api = desktopUrl("/api/now-playing");
                    new Thread(() -> {
                        try {
                            HttpURLConnection c = (HttpURLConnection) new URL(api).openConnection();
                            c.setConnectTimeout(1800);
                            c.setReadTimeout(1800);
                            if (c.getResponseCode() == 200) {
                                BufferedReader br = new BufferedReader(new InputStreamReader(c.getInputStream()));
                                StringBuilder sb = new StringBuilder();
                                String line;
                                while ((line = br.readLine()) != null) sb.append(line);
                                br.close();
                                JSONObject o = new JSONObject(sb.toString());
                                String t = o.optString("title", "");
                                String a = o.optString("artist", "");
                                long pos = o.optLong("position_ms", 0);
                                long dur = o.optLong("duration_ms", 1);
                                int pct = dur > 0 ? (int) Math.min(1000, (pos * 1000) / dur) : 0;
                                if (!t.isEmpty()) {
                                    lastTrackTitle = t;
                                    lastTrackArtist = a;
                                    handler.post(() -> {
                                        miniTitle.setText(t);
                                        miniArtist.setText(a.isEmpty() ? "Spotirs Desktop" : a);
                                        miniProgress.setProgress(pct);
                                    });
                                }
                            }
                            c.disconnect();
                        } catch (Exception ignored) {}
                    }).start();
                }
                handler.postDelayed(this, 1600);
            }
        };
        handler.post(tick);
    }

    private TextView makeText(String s, float sp, int color, boolean bold) {
        TextView tv = new TextView(this);
        tv.setText(s);
        tv.setTextSize(sp);
        tv.setTextColor(color);
        if (bold) tv.setTypeface(Typeface.DEFAULT_BOLD);
        return tv;
    }

    private Button makePillButton(String label, int bg, int fg) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextColor(fg);
        b.setTextSize(13.5f);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setPadding(dp(18), dp(10), dp(18), dp(10));
        b.setBackground(roundBox(bg, dp(24), Color.TRANSPARENT, 0));
        b.setFocusable(true);
        return b;
    }

    private GradientDrawable roundBox(int fill, int radius, int strokeColor, int strokePx) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fill);
        d.setCornerRadius(radius);
        if (strokePx > 0) d.setStroke(strokePx, strokeColor);
        return d;
    }

    private View makeSpacer(int heightDp) {
        View v = new View(this);
        v.setLayoutParams(new LinearLayout.LayoutParams(1, dp(heightDp)));
        return v;
    }

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE || keyCode == KeyEvent.KEYCODE_HEADSETHOOK) {
            webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-playpause\"]')?.click()", null);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_MEDIA_NEXT) {
            webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-skip-forward\"]')?.click()", null);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_MEDIA_PREVIOUS) {
            webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-skip-back\"]')?.click()", null);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_BACK && webContainer.getVisibility() == View.VISIBLE) {
            if (webView.canGoBack()) webView.goBack();
            else webContainer.setVisibility(View.GONE);
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    protected void onDestroy() {
        polling = false;
        handler.removeCallbacksAndMessages(null);
        super.onDestroy();
    }
}
