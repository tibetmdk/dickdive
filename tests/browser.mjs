// Command line -> core -> browser host -> extension -> page, without a desktop.
import assert from "node:assert/strict";

import { startAssistant } from "./support/assistant.mjs";
import { startFakeModel } from "./support/fake-model.mjs";
import { runTests } from "./support/runner.mjs";

const title = (page) => page.evaluate("document.title");

const tests = {
  "lists visible elements only": async ({ ask }) => {
    const list = await ask("listele");
    for (const name of ["Giriş yap", "E-posta", "Şifre", "Gölge düğme"]) assert.ok(list.includes(name), name);
    for (const name of ["Gizli düğme", "Uzak düğme"]) assert.ok(!list.includes(name), name);
  },
  "clicks a button by name": async ({ ask, page }) => {
    assert.match(await ask("tıkla giris yap"), /tıklandı/);
    assert.equal(await title(page), "Tıklandı: Giriş yap");
  },
  "clicks inside a shadow root": async ({ ask, page }) => {
    assert.match(await ask("tıkla gölge"), /tıklandı/);
    assert.equal(await title(page), "Tıklandı: Gölge düğme");
  },
  "refuses a covered button": async ({ ask }) => {
    assert.match(await ask("tıkla örtülü"), /örtüyor/);
  },
  "refuses a disabled button": async ({ ask }) => {
    assert.match(await ask("tıkla kapalı"), /Olmadı/);
  },
  "is fast": async ({ ask }) => {
    const times = [];
    for (let run = 0; run < 30; run++) {
      times.push(Number((await ask("tıkla giriş yap")).match(/\((\d+) ms/)[1]));
    }
    times.sort((a, b) => a - b);
    assert.ok(times[15] < 100, `median ${times[15]} ms`);
    return `median ${times[15]} ms, worst ${times.at(-1)} ms`;
  },
};

const model = await startFakeModel({});
const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu"],
  model: model.url,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
