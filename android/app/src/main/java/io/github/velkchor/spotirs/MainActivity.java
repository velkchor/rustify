package io.github.velkchor.spotirs;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * Spotirs Mobile & Android TV client shell.
 * Supports DPAD remote navigation, Spotify Web Player, and connecting to a Spotirs Desktop
 * overlay/API host on your local network (default port 9999).
 */
public class MainActivity extends Activity {
    private static final String PREFS = "spotirs_prefs";
    private static final String KEY_URL = "last_url";
    private static final String SPOTIFY_URL = "https://open.spotify.com";

    private WebView webView;
    private LinearLayout hostBar;
    private EditText hostInput;
    private SharedPreferences prefs;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        getWindow().setStatusBarColor(Color.parseColor("#090B0E"));
        getWindow().setNavigationBarColor(Color.parseColor("#090B0E"));

        prefs = getSharedPreferences(PREFS, MODE_PRIVATE);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.parseColor("#090B0E"));

        hostBar = new LinearLayout(this);
        hostBar.setOrientation(LinearLayout.HORIZONTAL);
        hostBar.setPadding(16, 12, 16, 12);
        hostBar.setBackgroundColor(Color.parseColor("#11161C"));

        TextView brand = new TextView(this);
        brand.setText("Spotirs");
        brand.setTextColor(Color.parseColor("#2EE89B"));
        brand.setTextSize(16f);
        brand.setPadding(0, 0, 18, 0);
        hostBar.addView(brand);

        hostInput = new EditText(this);
        hostInput.setHint("http://192.168.1.x:9999/overlay");
        hostInput.setTextColor(Color.WHITE);
        hostInput.setHintTextColor(Color.parseColor("#8A93A2"));
        hostInput.setSingleLine(true);
        LinearLayout.LayoutParams inputLp = new LinearLayout.LayoutParams(
                0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        hostBar.addView(hostInput, inputLp);

        Button btnDesk = makeButton("Desktop");
        btnDesk.setOnClickListener(v -> {
            String raw = hostInput.getText().toString().trim();
            if (!raw.isEmpty()) {
                if (!raw.startsWith("http://") && !raw.startsWith("https://")) {
                    raw = "http://" + raw;
                }
                loadAndSave(raw);
            }
        });
        hostBar.addView(btnDesk);

        Button btnWeb = makeButton("Spotify");
        btnWeb.setOnClickListener(v -> loadAndSave(SPOTIFY_URL));
        hostBar.addView(btnWeb);

        root.addView(hostBar, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT));

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#090B0E"));
        webView.setWebViewClient(new WebViewClient());
        webView.setWebChromeClient(new WebChromeClient());
        WebSettings ws = webView.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setMediaPlaybackRequiresUserGesture(false);
        ws.setUseWideViewPort(true);
        ws.setLoadWithOverviewMode(true);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);

        root.addView(webView, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                0, 1f));

        setContentView(root);

        try {
            Intent svc = new Intent(this, PlaybackService.class);
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                startForegroundService(svc);
            } else {
                startService(svc);
            }
        } catch (Throwable ignored) {}

        String saved = prefs.getString(KEY_URL, SPOTIFY_URL);
        if (!SPOTIFY_URL.equals(saved)) {
            hostInput.setText(saved);
        }
        webView.loadUrl(saved);
    }

    private Button makeButton(String label) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextColor(Color.parseColor("#090B0E"));
        b.setBackgroundColor(Color.parseColor("#2EE89B"));
        b.setFocusable(true);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.leftMargin = 10;
        b.setLayoutParams(lp);
        return b;
    }

    private void loadAndSave(String url) {
        prefs.edit().putString(KEY_URL, url).apply();
        webView.loadUrl(url);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE || keyCode == KeyEvent.KEYCODE_HEADSETHOOK) {
            if (webView != null) webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-playpause\"]')?.click()", null);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_MEDIA_NEXT) {
            if (webView != null) webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-skip-forward\"]')?.click()", null);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_MEDIA_PREVIOUS) {
            if (webView != null) webView.evaluateJavascript("document.querySelector('[data-testid=\"control-button-skip-back\"]')?.click()", null);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_MENU) {
            hostBar.setVisibility(hostBar.getVisibility() == View.VISIBLE ? View.GONE : View.VISIBLE);
            return true;
        }
        if (keyCode == KeyEvent.KEYCODE_BACK && webView != null && webView.canGoBack()) {
            webView.goBack();
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }
}
