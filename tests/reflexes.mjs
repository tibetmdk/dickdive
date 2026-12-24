// Everyday requests that work at once, without asking any model.
import assert from "node:assert/strict";

import { startAssistant } from "./support/assistant.mjs";
import { startFakeModel } from "./support/fake-model.mjs";
import { runTests, until } from "./support/runner.mjs";

const model = await startFakeModel({});
const audio = (page, what) => page.evaluate(`document.querySelector("audio").${what}`);

const tests = {
  "pauses, resumes and mutes": async ({ ask, page }) => {
    await until(async () => !(await audio(page, "paused")), "the music");
    assert.equal(await ask("Şarkıyı durdur."), "Durduruldu");
    assert.equal(await audio(page, "paused"), true);
    assert.equal(await ask("devam ettir"), "Devam ediyor");
    assert.equal(await audio(page, "paused"), false);
    await ask("sesini kapat");
    assert.equal(await audio(page, "muted"), true);
    await ask("sesi aç");
    assert.equal(await audio(page, "muted"), false);
  },
  "scrolls": async ({ ask, page }) => {
    await ask("aşağı in");
    assert.ok((await page.evaluate("scrollY")) > 100);
    await ask("en üste çık");
    assert.equal(await page.evaluate("scrollY"), 0);
    await ask("en alta in");
    assert.ok((await page.evaluate("scrollY")) > 2000);
  },
  "controls music from another tab": async ({ ask, page }) => {
    await ask("devam ettir");
    assert.equal(await ask("yeni sekme aç"), "Yeni sekme açıldı");
    assert.equal(await ask("müziği durdur"), "Durduruldu");
    assert.equal(await audio(page, "paused"), true);
    assert.equal(await ask("sekmeyi kapat"), "Sekme kapatıldı");
  },
  "is instant and asks no model": async ({ ask }) => {
    const times = [];
    for (let run = 0; run < 20; run++) {
      const started = performance.now();
      await ask(run % 2 ? "devam ettir" : "şarkıyı durdur");
      times.push(performance.now() - started);
    }
    assert.equal(model.seen.length, 0);
    const median = times.sort((a, b) => a - b)[10];
    assert.ok(median < 50, `${median} ms`);
    return `median ${median.toFixed(0)} ms including starting the command line`;
  },
};

const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu", "--autoplay-policy=no-user-gesture-required"],
  model: model.url,
  fixtureFile: "music.html",
  isReady: (list) => list !== "Olmadı: Brave bağlı değil",
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
