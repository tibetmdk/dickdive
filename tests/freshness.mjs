// Brave goes on running the background part of the extension it once read. After
// an update the extension has to notice that and load itself again.
import assert from "node:assert/strict";
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { startBrave } from "./support/brave.mjs";
import { runTests, until } from "./support/runner.mjs";

const work = mkdtempSync(join(tmpdir(), "dickdive-test-"));
const extension = join(work, "extension");
cpSync(resolve(import.meta.dirname, "../browser-extension"), extension, { recursive: true });
// Without this, Brave lets go of an extension that loads itself again.
mkdirSync(join(work, "profile/Default"), { recursive: true });
writeFileSync(join(work, "profile/Default/Preferences"), JSON.stringify({ extensions: { ui: { developer_mode: true } } }));
const server = createServer((_, response) => {
  response.setHeader("content-type", "text/html; charset=utf-8");
  response.end("<title>Sayfa</title><button>Düğme</button>");
}).listen(0, "127.0.0.1");
const start = () => startBrave({ profile: join(work, "profile"), env: process.env, args: ["--headless=new", "--disable-gpu", "--disable-features=DisableLoadExtensionCommandLineSwitch", `--load-extension=${extension}`] });
const inWorker = async (brave, code) => (await brave.attach("service_worker")).evaluate(code);

const tests = {
  "an updated extension is running after Brave starts again": async () => {
    let brave = await start();
    try {
      await until(() => inWorker(brave, "chrome.storage.local.get('build').then(({ build }) => build)").catch(() => null), "the first start");
      await brave.close();
      appendFileSync(join(extension, "background/main.js"), "\nglobalThis.isUpdated = true;\n");
      brave = await start();
      const page = await until(() => brave.attach("page").catch(() => null), "a page");
      await page.navigate(`http://127.0.0.1:${server.address().port}/`);
      await until(() => inWorker(brave, "globalThis.isUpdated").catch(() => false), "the update");
      // Pages that were open while it was loaded again can still be asked.
      await inWorker(brave, "setTimeout(() => chrome.runtime.reload(), 50) && 0");
      await sleep(1000);
      const ask = `chrome.tabs.query({ url: "http://127.0.0.1/*" }).then(async ([{ id }]) => {
        const files = chrome.runtime.getManifest().content_scripts[0].js;
        const send = () => chrome.tabs.sendMessage(id, { action: "around", params: { x: 0, y: 0 } });
        const reply = await send().catch(() => chrome.scripting.executeScript({ target: { tabId: id }, files }).then(send));
        return reply.result.targets[0].name;
      })`;
      assert.equal(await until(() => inWorker(brave, ask).catch(() => null), "the open page"), "Düğme");
    } finally {
      await brave.close();
    }
  },
};

const passed = await runTests(tests).finally(() => {
  server.close();
  rmSync(work, { recursive: true, force: true, maxRetries: 5 });
});
process.exit(passed ? 0 : 1);
