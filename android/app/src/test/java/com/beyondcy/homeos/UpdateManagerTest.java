package com.beyondcy.homeos;

import org.junit.Test;

import static org.junit.Assert.assertEquals;

public class UpdateManagerTest {
    @Test
    public void buildsSameOriginUpdateUrlsForLanAndPublic() {
        assertEquals(
                "http://192.168.3.2:18610/api/update/manifest/android",
                UpdateManager.buildManifestUrl("http://192.168.3.2:18610/")
        );
        assertEquals(
                "http://fpsq.xyz:18610/api/update/manifest/android",
                UpdateManager.buildManifestUrl("http://fpsq.xyz:18610/")
        );
        assertEquals(
                "http://192.168.3.2:18610/api/update/apk?version=1.26.12",
                UpdateManager.resolveDownloadUrl("http://192.168.3.2:18610/", "/api/update/apk?version=1.26.12")
        );
    }

    @Test(expected = IllegalArgumentException.class)
    public void rejectsPathTraversalAndExternalUrls() {
        UpdateManager.resolveDownloadUrl("http://fpsq.xyz:18610/", "https://evil.com/evil.apk");
    }

    @Test
    public void parsesManifestJson() {
        UpdateManager.UpdateManifest m = UpdateManager.parseManifestJson(
                "{\"version\":\"1.26.12\",\"version_code\":1026012,\"download_url\":\"/api/update/apk?version=1.26.12\",\"size\":12345,\"sha256\":\"ABCD\"}"
        );
        assertEquals("1.26.12", m.version);
        assertEquals(1026012, m.versionCode);
        assertEquals("abcd", m.sha256);
        assertEquals(12345L, m.size);
    }
}
