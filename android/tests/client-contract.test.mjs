import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const appGradle = fs.readFileSync(path.join(root, 'app/build.gradle'), 'utf8');
const manifest = fs.readFileSync(path.join(root, 'app/src/main/AndroidManifest.xml'), 'utf8');
const netSec = fs.readFileSync(path.join(root, 'app/src/main/res/xml/network_security_config.xml'), 'utf8');
const mainActivity = fs.readFileSync(path.join(root, 'app/src/main/java/com/beyondcy/homeos/MainActivity.java'), 'utf8');

test('Android package identity, v1+v2 signing, and VERSION linkage', () => {
  assert.match(appGradle, /applicationId\s+"com\.beyondcy\.homeos"/);
  assert.match(appGradle, /v1SigningEnabled\s+true/);
  assert.match(appGradle, /v2SigningEnabled\s+true/);
  assert.match(appGradle, /\.\.\/VERSION/);
});

test('Manifest uses mipmap icons, FileProvider, and does not swallow uiMode', () => {
  assert.match(manifest, /android:icon="@mipmap\/ic_launcher"/);
  assert.match(manifest, /android:roundIcon="@mipmap\/ic_launcher_round"/);
  assert.match(manifest, /REQUEST_INSTALL_PACKAGES/);
  assert.match(manifest, /androidx\.core\.content\.FileProvider/);
  assert.doesNotMatch(manifest, /configChanges="[^"]*uiMode/);
});

test('Network security config denies cleartext by default and allows only 192.168.3.2 & fpsq.xyz', () => {
  assert.match(netSec, /cleartextTrafficPermitted="false"/);
  assert.match(netSec, /<domain[^>]*>192\.168\.3\.2<\/domain>/);
  assert.match(netSec, /<domain[^>]*>fpsq\.xyz<\/domain>/);
});

test('MainActivity avoids stopLoading and switching toasts during runtime probing', () => {
  assert.doesNotMatch(mainActivity, /stopLoading\s*\(/);
  assert.doesNotMatch(mainActivity, /Toast\.makeText/);
  assert.match(mainActivity, /onShowFileChooser/);
  assert.match(mainActivity, /setAllowFileAccess\(false\)/);
});

test('All mipmap PNG icons exist across mdpi..xxxhdpi', () => {
  for (const d of ['mdpi', 'hdpi', 'xhdpi', 'xxhdpi', 'xxxhdpi']) {
    assert.ok(fs.existsSync(path.join(root, `app/src/main/res/mipmap-${d}/ic_launcher.png`)));
    assert.ok(fs.existsSync(path.join(root, `app/src/main/res/mipmap-${d}/ic_launcher_round.png`)));
  }
  assert.ok(fs.existsSync(path.join(root, 'app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml')));
});
