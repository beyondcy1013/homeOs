package com.beyondcy.homeos;

import org.junit.Test;

import java.util.Arrays;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

public class SourceRegistryTest {
    @Test
    public void resolvesBareHostsAndOverrides() {
        assertEquals("http://192.168.3.2:18610/", SourceRegistry.resolveBaseUrl("192.168.3.2"));
        assertEquals("http://fpsq.xyz:18610/", SourceRegistry.resolveBaseUrl("fpsq.xyz"));
        assertEquals("http://fpsq.xyz:19000/", SourceRegistry.resolveBaseUrl("fpsq.xyz:19000"));
        assertEquals("https://home.example.com/app/", SourceRegistry.resolveBaseUrl("https://home.example.com/app"));
    }

    @Test(expected = IllegalArgumentException.class)
    public void rejectsQueryStrings() {
        SourceRegistry.resolveBaseUrl("http://192.168.3.2:18610/?a=1");
    }

    @Test
    public void completionOrderWinsAndFastFailureDoesNotBeatSlowerSuccess() {
        ExecutorService exec = Executors.newFixedThreadPool(2);
        try {
            List<String> candidates = Arrays.asList(
                    "http://192.168.3.2:18610/",
                    "http://fpsq.xyz:18610/"
            );
            String winner = SourceRegistry.raceFirstHealthy(
                    candidates,
                    Collections.emptySet(),
                    url -> {
                        if (url.contains("192.168.3.2")) {
                            return false; // Fast failure
                        }
                        try {
                            Thread.sleep(60);
                        } catch (InterruptedException ignored) {}
                        return true;
                    },
                    exec
            );
            assertEquals("http://fpsq.xyz:18610/", winner);
        } finally {
            exec.shutdownNow();
        }
    }

    @Test
    public void excludesRejectedOrigins() {
        ExecutorService exec = Executors.newFixedThreadPool(2);
        try {
            List<String> candidates = SourceRegistry.defaultCandidates();
            Set<String> rejected = new HashSet<>(Arrays.asList(
                    SourceRegistry.originKey("http://192.168.3.2:18610/"),
                    SourceRegistry.originKey("http://fpsq.xyz:18610/")
            ));
            String winner = SourceRegistry.raceFirstHealthy(candidates, rejected, u -> true, exec);
            assertNull(winner);
        } finally {
            exec.shutdownNow();
        }
    }

    @Test
    public void trustedOriginAndHealthContractChecks() {
        List<String> candidates = SourceRegistry.defaultCandidates();
        assertTrue(SourceRegistry.isTrustedOrigin("http://192.168.3.2:18610/api/overview", candidates));
        assertTrue(SourceRegistry.isTrustedOrigin("http://fpsq.xyz:18610/login", candidates));
        assertFalse(SourceRegistry.isTrustedOrigin("https://evil.example.com/", candidates));

        assertTrue(SourceRegistry.isHealthyResponse(200, "{\"ok\":true,\"service\":\"homeOs\",\"version\":\"1.26.12\"}"));
        assertFalse(SourceRegistry.isHealthyResponse(401, "{\"ok\":false}"));
        assertFalse(SourceRegistry.isHealthyResponse(200, "{\"ok\":true,\"service\":\"other\"}"));
    }
}
