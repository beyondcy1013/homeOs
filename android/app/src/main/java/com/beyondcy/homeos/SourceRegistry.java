package com.beyondcy.homeos;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URI;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.CompletionService;
import java.util.concurrent.ExecutorCompletionService;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Future;

public final class SourceRegistry {
    public static final String DEFAULT_SCHEME = "http";
    public static final int DEFAULT_PORT = 18610;
    public static final String DEFAULT_BASE_PATH = "/";
    public static final int CONNECT_TIMEOUT_MS = 2500;
    public static final int READ_TIMEOUT_MS = 2500;

    public static final List<String> DEFAULT_CANDIDATE_HOSTS = Collections.unmodifiableList(
            Arrays.asList("192.168.3.2", "fpsq.xyz")
    );

    public interface ProbeFn {
        boolean probe(String candidateBaseUrl);
    }

    private SourceRegistry() {}

    public static List<String> defaultCandidates() {
        List<String> list = new ArrayList<>();
        for (String h : DEFAULT_CANDIDATE_HOSTS) {
            list.add(resolveBaseUrl(h));
        }
        return list;
    }

    public static String resolveBaseUrl(String rawInput) {
        if (rawInput == null) {
            throw new IllegalArgumentException("Server address cannot be null");
        }
        String trimmed = rawInput.trim();
        if (trimmed.isEmpty()) {
            throw new IllegalArgumentException("Server address cannot be empty");
        }

        boolean hasScheme = trimmed.contains("://");
        String candidateStr = hasScheme ? trimmed : (DEFAULT_SCHEME + "://" + trimmed);
        URI uri;
        try {
            uri = URI.create(candidateStr);
        } catch (IllegalArgumentException e) {
            throw new IllegalArgumentException("Invalid URI: " + rawInput, e);
        }

        String scheme = uri.getScheme();
        if (scheme == null || (!scheme.equalsIgnoreCase("http") && !scheme.equalsIgnoreCase("https"))) {
            throw new IllegalArgumentException("Unsupported scheme: " + scheme);
        }
        scheme = scheme.toLowerCase(Locale.ROOT);

        if (uri.getRawUserInfo() != null) {
            throw new IllegalArgumentException("User info is not allowed in server URL");
        }
        if (uri.getRawQuery() != null || uri.getRawFragment() != null) {
            throw new IllegalArgumentException("Query and fragment are not allowed in base URL");
        }

        String host = uri.getHost();
        if (host == null || host.trim().isEmpty()) {
            throw new IllegalArgumentException("Missing host in: " + rawInput);
        }
        host = host.toLowerCase(Locale.ROOT);

        int port = uri.getPort();
        if (port == -1) {
            if (!hasScheme) {
                port = DEFAULT_PORT;
            }
        } else if (port < 1 || port > 65535) {
            throw new IllegalArgumentException("Invalid port: " + port);
        }

        String path = uri.getRawPath();
        if (path == null || path.isEmpty()) {
            path = DEFAULT_BASE_PATH;
        }
        if (!path.endsWith("/")) {
            path = path + "/";
        }

        StringBuilder sb = new StringBuilder();
        sb.append(scheme).append("://").append(host);
        if (port != -1) {
            sb.append(":").append(port);
        }
        sb.append(path);
        return sb.toString();
    }

    public static String originKey(String urlString) {
        if (urlString == null || urlString.trim().isEmpty()) {
            return "";
        }
        URI uri = URI.create(urlString.trim());
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
        String host = uri.getHost() == null ? "" : uri.getHost().toLowerCase(Locale.ROOT);
        int port = uri.getPort();
        if (port == -1) {
            port = "https".equals(scheme) ? 443 : 80;
        }
        return scheme + "://" + host + ":" + port;
    }

    public static boolean isTrustedOrigin(String urlString, List<String> candidates) {
        if (urlString == null || candidates == null) {
            return false;
        }
        try {
            String key = originKey(urlString);
            if (key.isEmpty()) {
                return false;
            }
            for (String c : candidates) {
                if (key.equals(originKey(c))) {
                    return true;
                }
            }
            return false;
        } catch (IllegalArgumentException e) {
            return false;
        }
    }

    public static boolean isHealthyResponse(int statusCode, String body) {
        if (statusCode != 200 || body == null) {
            return false;
        }
        String compact = body.replaceAll("\\s+", "");
        return compact.contains("\"ok\":true") && compact.contains("\"service\":\"homeOs\"");
    }

    public static boolean probeHealthHttp(String baseUrl) {
        HttpURLConnection conn = null;
        try {
            String healthUrl = baseUrl.endsWith("/") ? baseUrl + "healthz" : baseUrl + "/healthz";
            URL url = URI.create(healthUrl).toURL();
            conn = (HttpURLConnection) url.openConnection();
            conn.setRequestMethod("GET");
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(CONNECT_TIMEOUT_MS);
            conn.setReadTimeout(READ_TIMEOUT_MS);
            conn.setRequestProperty("Accept", "application/json");
            int code = conn.getResponseCode();
            if (code != 200) {
                return false;
            }
            StringBuilder sb = new StringBuilder();
            try (BufferedReader reader = new BufferedReader(
                    new InputStreamReader(conn.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    sb.append(line);
                    if (sb.length() > 4096) {
                        break;
                    }
                }
            }
            return isHealthyResponse(code, sb.toString());
        } catch (Exception e) {
            return false;
        } finally {
            if (conn != null) {
                conn.disconnect();
            }
        }
    }

    public static String raceFirstHealthy(
            List<String> candidates,
            Set<String> rejectedOrigins,
            ProbeFn probeFn,
            ExecutorService executor
    ) {
        List<String> eligible = new ArrayList<>();
        for (String c : candidates) {
            if (rejectedOrigins == null || !rejectedOrigins.contains(originKey(c))) {
                eligible.add(c);
            }
        }
        if (eligible.isEmpty()) {
            return null;
        }

        CompletionService<String> completion = new ExecutorCompletionService<>(executor);
        List<Future<String>> futures = new ArrayList<>(eligible.size());
        for (String candidate : eligible) {
            futures.add(completion.submit(() -> probeFn.probe(candidate) ? candidate : null));
        }

        String winner = null;
        try {
            for (int i = 0; i < futures.size(); i++) {
                try {
                    Future<String> done = completion.take();
                    String result = done.get();
                    if (result != null) {
                        winner = result;
                        break;
                    }
                } catch (Exception ignored) {
                    // Continue waiting for other concurrent probes
                }
            }
        } finally {
            for (Future<String> f : futures) {
                f.cancel(true);
            }
        }
        return winner;
    }
}
