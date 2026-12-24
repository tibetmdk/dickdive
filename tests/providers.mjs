// Which model gets asked: Gemini for speed, Codex for hard or failed requests.
import assert from "node:assert/strict";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { startAssistant } from "./support/assistant.mjs";
import { click, say, startFakeModel, turns } from "./support/fake-model.mjs";
import { runTests } from "./support/runner.mjs";

const log = join(tmpdir(), `dickdive-codex-${process.pid}.jsonl`);
process.env.FAKE_CODEX_LOG = log;
const asked = (method) =>
  (existsSync(log) ? readFileSync(log, "utf8").trim().split("\n") : [])
    .map((line) => JSON.parse(line))
    .filter((entry) => entry.method === method);

const gemini = await startFakeModel({
  "merhaba": [say("Ben Gemini.")],
  "kota bitti konuş": { quota: "GenerateRequestsPerDayPerProjectPerModel-FreeTier" },
  "önce yanlış": turns([click("Örtülü düğme")]),
});

const tests = {
  "asks Gemini first": async ({ ask }) => {
    assert.equal(await ask("merhaba"), "Ben Gemini.");
    assert.equal(asked("turn/start").length, 0);
  },
  "has Codex sort out a failed step": async ({ ask, page }) => {
    assert.match(await ask("önce yanlış"), /^“Giriş yap” tıklandı/);
    assert.equal(await page.evaluate("document.title"), "Tıklandı: Giriş yap");
    assert.match(asked("turn/start").at(-1).params.input.at(-1).text, /Başarısız/);
  },
  "falls back on Codex when the quota is used up": async ({ ask }) => {
    assert.equal(await ask("kota bitti konuş"), "Ben Codex.");
  },
  "gives Codex no way to act by itself": async () => {
    const { params, args } = asked("thread/start")[0];
    assert.equal(params.sandbox, "read-only");
    assert.equal(params.approvalPolicy, "never");
    for (const tool of ["shell_tool", "unified_exec", "plugins"]) assert.ok(args.includes(`features.${tool}=false`));
  },
};

const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu", "--window-size=1280,900"],
  model: gemini.url,
  codex: new URL("support/fake-codex.mjs", import.meta.url).pathname,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
rmSync(log, { force: true });
process.exit(passed ? 0 : 1);
