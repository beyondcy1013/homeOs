package com.beyondcy.homeos;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.NetworkRequest;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.webkit.CookieManager;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;

public class MainActivity extends Activity {
    private static final int FILE_CHOOSER_REQ = 1001;

    private final ExecutorService executor = Executors.newFixedThreadPool(4);
    private final List<String> candidates = SourceRegistry.defaultCandidates();
    private final Set<String> rejectedOrigins = Collections.synchronizedSet(new HashSet<>());
    private final AtomicBoolean reEvalInFlight = new AtomicBoolean(false);
    private final AtomicBoolean pendingReEval = new AtomicBoolean(false);
    private final AtomicBoolean updateChecked = new AtomicBoolean(false);
    private final AtomicLong selectionGeneration = new AtomicLong(0);

    private WebView webView;
    private LinearLayout errorPanel;
    private TextView errorMessageView;
    private volatile String activeOrigin;
    private ValueCallback<Uri[]> filePathCallback;
    private ConnectivityManager connectivityManager;
    private ConnectivityManager.NetworkCallback networkCallback;

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setLayoutParams(new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.MATCH_PARENT
        ));

        webView = new WebView(this);
        webView.setLayoutParams(new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.MATCH_PARENT
        ));

        errorPanel = buildFailureSurface();
        errorPanel.setVisibility(View.GONE);

        root.addView(webView);
        root.addView(errorPanel);
        setContentView(root);

        configureWebView();
        registerNetworkObserver();
        resolveColdStart();
    }

    private LinearLayout buildFailureSurface() {
        LinearLayout panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setGravity(android.view.Gravity.CENTER);
        panel.setPadding(48, 48, 48, 48);
        panel.setLayoutParams(new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.MATCH_PARENT
        ));

        TextView title = new TextView(this);
        title.setText("无法连接到 HomeOS 服务器");
        title.setTextSize(18f);
        title.setGravity(android.view.Gravity.CENTER);

        errorMessageView = new TextView(this);
        errorMessageView.setText("已并发探测局域网 (192.168.3.2) 与公网 (fpsq.xyz) 数据源，均未响应。");
        errorMessageView.setPadding(0, 16, 0, 24);
        errorMessageView.setGravity(android.view.Gravity.CENTER);

        Button retryBtn = new Button(this);
        retryBtn.setText("重试连接");
        retryBtn.setOnClickListener(v -> {
            rejectedOrigins.clear();
            errorPanel.setVisibility(View.GONE);
            webView.setVisibility(View.VISIBLE);
            resolveColdStart();
        });

        panel.addView(title);
        panel.addView(errorMessageView);
        panel.addView(retryBtn);
        return panel;
    }

    @SuppressLint("SetJavaScriptEnabled")
    private void configureWebView() {
        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setCacheMode(WebSettings.LOAD_NO_CACHE);
        settings.setSupportZoom(false);

        CookieManager cookieManager = CookieManager.getInstance();
        cookieManager.setAcceptCookie(true);
        cookieManager.setAcceptThirdPartyCookies(webView, true);

        webView.setDownloadListener((url, userAgent, contentDisposition, mimetype, contentLength) -> {
            try {
                Intent browserIntent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                startActivity(browserIntent);
            } catch (Exception ignored) {}
        });

        webView.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(
                    WebView view,
                    ValueCallback<Uri[]> filePathCallback,
                    FileChooserParams fileChooserParams
            ) {
                if (MainActivity.this.filePathCallback != null) {
                    MainActivity.this.filePathCallback.onReceiveValue(null);
                }
                MainActivity.this.filePathCallback = filePathCallback;
                try {
                    Intent intent = fileChooserParams.createIntent();
                    startActivityForResult(intent, FILE_CHOOSER_REQ);
                } catch (Exception e) {
                    MainActivity.this.filePathCallback = null;
                    return false;
                }
                return true;
            }
        });

        webView.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                String target = request.getUrl().toString();
                if (SourceRegistry.isTrustedOrigin(target, candidates)) {
                    return false;
                }
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, request.getUrl()));
                } catch (Exception ignored) {}
                return true;
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                String current = activeOrigin;
                if (current != null && SourceRegistry.originKey(url).equals(SourceRegistry.originKey(current))) {
                    errorPanel.setVisibility(View.GONE);
                    webView.setVisibility(View.VISIBLE);
                    if (updateChecked.compareAndSet(false, true)) {
                        UpdateManager.checkForUpdate(
                                MainActivity.this,
                                current,
                                BuildConfig.VERSION_CODE,
                                executor
                        );
                    }
                }
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (!request.isForMainFrame()) {
                    return;
                }
                final String failingUrl = request.getUrl().toString();
                final long reqGen = selectionGeneration.get();
                handleMainFrameFailure(failingUrl, reqGen);
            }
        });
    }

    private void resolveColdStart() {
        executor.execute(() -> {
            String winner = SourceRegistry.raceFirstHealthy(
                    candidates,
                    rejectedOrigins,
                    SourceRegistry::probeHealthHttp,
                    executor
            );
            runOnUiThread(() -> {
                if (isFinishing() || isDestroyed()) {
                    return;
                }
                if (winner != null) {
                    selectAndNavigate(winner);
                } else {
                    webView.setVisibility(View.GONE);
                    errorPanel.setVisibility(View.VISIBLE);
                }
            });
        });
    }

    private void handleMainFrameFailure(String failingUrl, long requestGen) {
        if (requestGen != selectionGeneration.get()) {
            return;
        }
        String current = activeOrigin;
        if (current == null || !SourceRegistry.originKey(failingUrl).equals(SourceRegistry.originKey(current))) {
            return;
        }
        rejectedOrigins.add(SourceRegistry.originKey(current));
        triggerRuntimeReEvaluation(false);
    }

    private void triggerRuntimeReEvaluation(boolean clearRejected) {
        if (reEvalInFlight.compareAndSet(false, true)) {
            if (clearRejected) {
                rejectedOrigins.clear();
            }
            dispatchReEvaluationPass();
        } else {
            pendingReEval.set(true);
        }
    }

    private void dispatchReEvaluationPass() {
        executor.execute(() -> {
            String current = activeOrigin;
            String winner = null;
            if (current != null
                    && !rejectedOrigins.contains(SourceRegistry.originKey(current))
                    && SourceRegistry.probeHealthHttp(current)) {
                winner = current;
            } else {
                winner = SourceRegistry.raceFirstHealthy(
                        candidates,
                        rejectedOrigins,
                        SourceRegistry::probeHealthHttp,
                        executor
                );
            }

            final String finalWinner = winner;
            runOnUiThread(() -> {
                if (isFinishing() || isDestroyed()) {
                    reEvalInFlight.set(false);
                    return;
                }
                boolean foundHealthy = finalWinner != null;
                if (foundHealthy) {
                    if (activeOrigin == null || !SourceRegistry.originKey(finalWinner).equals(SourceRegistry.originKey(activeOrigin))) {
                        selectAndNavigate(finalWinner);
                    }
                    pendingReEval.set(false);
                    reEvalInFlight.set(false);
                } else if (pendingReEval.compareAndSet(true, false)) {
                    dispatchReEvaluationPass();
                } else {
                    reEvalInFlight.set(false);
                    if (activeOrigin == null) {
                        webView.setVisibility(View.GONE);
                        errorPanel.setVisibility(View.VISIBLE);
                    }
                }
            });
        });
    }

    private void selectAndNavigate(String winnerOrigin) {
        activeOrigin = winnerOrigin;
        selectionGeneration.incrementAndGet();
        errorPanel.setVisibility(View.GONE);
        webView.setVisibility(View.VISIBLE);
        webView.loadUrl(winnerOrigin);
    }

    private void registerNetworkObserver() {
        try {
            connectivityManager = (ConnectivityManager) getSystemService(Context.CONNECTIVITY_SERVICE);
            if (connectivityManager == null) {
                return;
            }
            NetworkRequest req = new NetworkRequest.Builder()
                    .addCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED)
                    .build();
            networkCallback = new ConnectivityManager.NetworkCallback() {
                @Override
                public void onAvailable(Network network) {
                    triggerRuntimeReEvaluation(true);
                }
            };
            connectivityManager.registerNetworkCallback(req, networkCallback);
        } catch (Exception ignored) {}
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == FILE_CHOOSER_REQ && filePathCallback != null) {
            Uri[] result = WebChromeClient.FileChooserParams.parseResult(resultCode, data);
            filePathCallback.onReceiveValue(result);
            filePathCallback = null;
        }
    }

    @Override
    public void onBackPressed() {
        if (webView != null && webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }

    @Override
    protected void onDestroy() {
        if (connectivityManager != null && networkCallback != null) {
            try {
                connectivityManager.unregisterNetworkCallback(networkCallback);
            } catch (Exception ignored) {}
        }
        executor.shutdownNow();
        if (webView != null) {
            webView.destroy();
        }
        super.onDestroy();
    }
}
