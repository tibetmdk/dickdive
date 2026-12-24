// End-to-end test: command line -> core -> browser host -> extension -> page.
// Run it through scripts/check.sh, which builds the core and isolates D-Bus.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { startBrave } from "./brave.mjs";

const root = resolve(import.meta.dirname, "../..");
const binary = join(root, "target/debug/dickdive");
const work = mkdtempSync(join(tmpdir(), "dickdive-test-"));
const config = join(work, "config");
const env = { ...process.env, XDG_RUNTIME_DIR: work, XDG_CONFIG_HOME: config };

const ask = (text) => execFileSync(binary, ["ask", text], { env, encoding: "utf8" }).trim();

async function until(check, what) {
  for (let attempt = 0; attempt < 60; attempt++) {
    const value = await check();
    if (value) return value;
    await sleep(100);
  }
  throw new Error(`Timed out waiting for ${what}`);
}

const tests = {
  "lists visible elements only": async () => {
    const list = ask("listele");
    for (const name of ["Giriş yap", "E-posta", "Şifre", "Gölge düğme"]) assert.match(list, new RegExp(name));
    for (const name of ["Gizli düğme", "Uzak düğme"]) assert.doesNotMatch(list, new RegExp(name));
  },
  "clicks a button by name": async ({ title }) => {
    assert.match(ask("tıkla giris yap"), /tıklandı/);
    assert.equal(await title(), "Tıklandı: Giriş yap");
  },
  "clicks inside a shadow root": async ({ title }) => {
    assert.match(ask("tıkla gölge"), /tıklandı/);
    assert.equal(await title(), "Tıklandı: Gölge düğme");
  },
  "refuses a covered button": async () => {
    assert.match(ask("tıkla örtülü"), /Olmadı/);
  },
  "refuses a disabled button": async () => {
    assert.match(ask("tıkla kapalı"), /Olmadı/);
  },
  "is fast": async () => {
    const times = Array.from({ length: 30 }, () => Number(ask("tıkla giriş yap").match(/\((\d+) ms/)[1]));
    times.sort((a, b) => a - b);
    console.log(`     median ${times[15]} ms, worst ${times[29]} ms`);
    assert.ok(times[15] < 100);
  },
};

// Brave looks for native messaging hosts here even when the profile is elsewhere.
const braveConfig = join(config, "BraveSoftware/Brave-Browser");
execFileSync(join(root, "scripts/browser-host-manifest.sh"), [binary, braveConfig]);

const fixture = readFileSync(join(import.meta.dirname, "fixture.html"));
const server = createServer((_request, response) => response.end(fixture)).listen(0, "127.0.0.1");
const core = spawn(binary, ["run"], { env, stdio: "ignore" });
const brave = await startBrave({
  profile: join(work, "profile"),
  env,
  args: ["--headless=new", "--disable-gpu"],
});
let failed = 0;
try {
  await brave.send("Extensions.loadUnpacked", { path: join(root, "browser-extension") });
  const { targetInfos } = await brave.send("Target.getTargets");
  const { targetId } = targetInfos.find((target) => target.type === "page");
  const { sessionId } = await brave.send("Target.attachToTarget", { targetId, flatten: true });
  await brave.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/` }, sessionId);
  const title = async () =>
    (await brave.send("Runtime.evaluate", { expression: "document.title" }, sessionId)).result.value;
  await until(() => ask("listele").includes("Giriş yap"), "the extension to connect");

  for (const [name, test] of Object.entries(tests)) {
    try {
      await test({ title });
      console.log(`ok   ${name}`);
    } catch (error) {
      failed++;
      console.log(`FAIL ${name}: ${error.message}`);
    }
  }
} finally {
  await brave.close();
  core.kill();
  server.close();
  rmSync(work, { recursive: true, force: true, maxRetries: 5 });
}
process.exit(failed ? 1 : 0);
