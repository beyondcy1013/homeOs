package com.beyondcy.homeos;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import androidx.core.content.FileProvider;

import java.io.BufferedInputStream;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URI;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public final class UpdateManager {
    private static final Pattern SAFE_DOWNLOAD_PATTERN =
            Pattern.compile("^/api/update/[A-Za-z0-9_./?=&%-]+$");

    public static final class UpdateManifest {
        public final String version;
        public final int versionCode;
        public final String downloadUrl;
        public final long size;
        public final String sha256;

        public UpdateManifest(String version, int versionCode, String downloadUrl, long size, String sha256) {
            this.version = version;
            this.versionCode = versionCode;
            this.downloadUrl = downloadUrl;
            this.size = size;
            this.sha256 = sha256;
        }
    }

    private UpdateManager() {}

    public static String buildManifestUrl(String activeOrigin) {
        String normalized = SourceRegistry.resolveBaseUrl(activeOrigin);
        return normalized + "api/update/manifest/android";
    }

    public static String resolveDownloadUrl(String activeOrigin, String relativeDownloadUrl) {
        if (relativeDownloadUrl == null) {
            throw new IllegalArgumentException("download_url cannot be null");
        }
        String trimmed = relativeDownloadUrl.trim();
        if (trimmed.contains("..") || trimmed.contains("#") || !SAFE_DOWNLOAD_PATTERN.matcher(trimmed).matches()) {
            throw new IllegalArgumentException("Unsafe update download path: " + trimmed);
        }
        URI base = URI.create(SourceRegistry.resolveBaseUrl(activeOrigin));
        String basePath = base.getRawPath();
        if (basePath == null) {
            basePath = "/";
        }
        if (basePath.endsWith("/")) {
            basePath = basePath.substring(0, basePath.length() - 1);
        }
        int port = base.getPort();
        StringBuilder sb = new StringBuilder();
        sb.append(base.getScheme()).append("://").append(base.getHost());
        if (port != -1) {
            sb.append(":").append(port);
        }
        sb.append(basePath).append(trimmed);
        return sb.toString();
    }

    public static UpdateManifest parseManifestJson(String json) {
        if (json == null || json.trim().isEmpty()) {
            throw new IllegalArgumentException("Empty manifest JSON");
        }
        String version = extractJsonString(json, "version");
        String downloadUrl = extractJsonString(json, "download_url");
        String sha256 = extractJsonString(json, "sha256");
        long versionCode = extractJsonLong(json, "version_code");
        long size = extractJsonLong(json, "size");
        if (version == null || downloadUrl == null || sha256 == null || versionCode <= 0) {
            throw new IllegalArgumentException("Incomplete manifest fields");
        }
        return new UpdateManifest(version, (int) versionCode, downloadUrl, size, sha256.toLowerCase(Locale.ROOT));
    }

    private static String extractJsonString(String json, String key) {
        Pattern p = Pattern.compile("\"" + Pattern.quote(key) + "\"\\s*:\\s*\"([^\"]+)\"");
        Matcher m = p.matcher(json);
        return m.find() ? m.group(1) : null;
    }

    private static long extractJsonLong(String json, String key) {
        Pattern p = Pattern.compile("\"" + Pattern.quote(key) + "\"\\s*:\\s*(\\d+)");
        Matcher m = p.matcher(json);
        return m.find() ? Long.parseLong(m.group(1)) : -1L;
    }

    public static void checkForUpdate(
            Activity activity,
            String activeOrigin,
            int currentVersionCode,
            ExecutorService executor
    ) {
        if (activeOrigin == null || executor.isShutdown()) {
            return;
        }
        executor.execute(() -> {
            try {
                String manifestUrl = buildManifestUrl(activeOrigin);
                String body = fetchString(manifestUrl);
                UpdateManifest manifest = parseManifestJson(body);
                if (manifest.versionCode <= currentVersionCode) {
                    return;
                }
                String resolvedApkUrl = resolveDownloadUrl(activeOrigin, manifest.downloadUrl);
                activity.runOnUiThread(() -> {
                    if (activity.isFinishing() || activity.isDestroyed()) {
                        return;
                    }
                    new AlertDialog.Builder(activity)
                            .setTitle("发现新版本 " + manifest.version)
                            .setMessage("当前客户端有新版本可用，是否立即下载并安装？")
                            .setPositiveButton("立即更新", (d, w) ->
                                    downloadAndInstall(activity, manifest, resolvedApkUrl, executor))
                            .setNegativeButton("稍后", null)
                            .show();
                });
            } catch (Exception ignored) {
                // Silent failure for background update check
            }
        });
    }

    private static void downloadAndInstall(
            Activity activity,
            UpdateManifest manifest,
            String apkUrl,
            ExecutorService executor
    ) {
        executor.execute(() -> {
            HttpURLConnection conn = null;
            try {
                File updatesDir = new File(activity.getCacheDir(), "updates");
                if (!updatesDir.exists() && !updatesDir.mkdirs()) {
                    return;
                }
                File apkFile = new File(updatesDir, "update.apk");
                conn = (HttpURLConnection) URI.create(apkUrl).toURL().openConnection();
                conn.setConnectTimeout(5000);
                conn.setReadTimeout(15000);
                if (conn.getResponseCode() != 200) {
                    return;
                }

                MessageDigest digest = MessageDigest.getInstance("SHA-256");
                byte[] buf = new byte[8192];
                try (InputStream in = new BufferedInputStream(conn.getInputStream());
                     FileOutputStream out = new FileOutputStream(apkFile)) {
                    int n;
                    while ((n = in.read(buf)) != -1) {
                        out.write(buf, 0, n);
                        digest.update(buf, 0, n);
                    }
                }

                StringBuilder hex = new StringBuilder();
                for (byte b : digest.digest()) {
                    hex.append(String.format(Locale.ROOT, "%02x", b));
                }
                if (!hex.toString().equalsIgnoreCase(manifest.sha256)) {
                    apkFile.delete();
                    return;
                }

                Uri contentUri = FileProvider.getUriForFile(
                        activity,
                        activity.getPackageName() + ".fileprovider",
                        apkFile
                );
                Intent install = new Intent(Intent.ACTION_VIEW);
                install.setDataAndType(contentUri, "application/vnd.android.package-archive");
                install.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
                activity.runOnUiThread(() -> {
                    if (!activity.isFinishing() && !activity.isDestroyed()) {
                        activity.startActivity(install);
                    }
                });
            } catch (Exception ignored) {
                // Ignore transient download failures
            } finally {
                if (conn != null) {
                    conn.disconnect();
                }
            }
        });
    }

    private static String fetchString(String urlStr) throws Exception {
        HttpURLConnection conn = null;
        try {
            URL url = URI.create(urlStr).toURL();
            conn = (HttpURLConnection) url.openConnection();
            conn.setRequestMethod("GET");
            conn.setConnectTimeout(3000);
            conn.setReadTimeout(3000);
            if (conn.getResponseCode() != 200) {
                throw new IllegalStateException("HTTP " + conn.getResponseCode());
            }
            StringBuilder sb = new StringBuilder();
            try (BufferedReader reader = new BufferedReader(
                    new InputStreamReader(conn.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    sb.append(line);
                }
            }
            return sb.toString();
        } finally {
            if (conn != null) {
                conn.disconnect();
            }
        }
    }
}
