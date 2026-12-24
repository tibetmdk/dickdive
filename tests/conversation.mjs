// Requests that go to the model, answered here by a stand-in.
import assert from "node:assert/strict";

import { startAssistant } from "./support/assistant.mjs";
import { click, highlight, say, slowly, startFakeModel } from "./support/fake-model.mjs";
import { runTests, until } from "./support/runner.mjs";

const title = (page) => page.evaluate("document.title");

const model = await startFakeModel({
  "beni içeri al": [click("Giriş yap")],
  "nereye yazacağım": [highlight("E-posta", "Adresini buraya yaz")],
  "bu ne sayfası": [say("Bu bir "), say("deneme sayfası.")],
  "mesajı yolla": [click("Gönder"), click("Giriş yap")],
  "olmayan şey": [{ functionCall: { name: "click", args: { ref: 9999 } } }],
  "ağırdan al": slowly("3.5", say("Yetiştim.")),
  "günlük": { quota: "GenerateRequestsPerDayPerProjectPerModel-FreeTier" },
  "yoğun": 503,
  "anahtar bozuk": 403,
});

const tests = {
  "clicks what the model picks": async ({ ask, page }) => {
    assert.match(await ask("beni içeri al"), /“Giriş yap” tıklandı/);
    assert.equal(await title(page), "Tıklandı: Giriş yap");
  },
  "learns what it was told twice": async ({ ask, page }) => {
    await ask("beni içeri al");
    const before = model.seen.length;
    await page.evaluate("document.title = 'Temiz'");
    assert.match(await ask("Beni içeri al!"), /“Giriş yap” tıklandı/);
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    assert.equal(model.seen.length, before);
  },
  "forgets it when told that it was wrong": async ({ ask }) => {
    assert.match(await ask("yanlış"), /Unuttum/);
    const before = model.seen.length;
    await ask("beni içeri al");
    assert.equal(model.seen.length, before + 1);
  },
  "shows where something is": async ({ ask }) => {
    assert.match(await ask("nereye yazacağım"), /^Adresini buraya yaz \(“E-posta”\) \(\d+ ms\)$/);
  },
  "joins a streamed answer": async ({ ask }) => {
    assert.equal(await ask("bu ne sayfası"), "Bu bir deneme sayfası.");
  },
  "never sends what is typed into fields": async () => {
    const sent = model.seen.at(-1).message;
    assert.ok(sent.includes("Şifre"));
    for (const secret of ["cok-gizli", "a@b.c"]) assert.ok(!sent.includes(secret), secret);
  },
  "asks before a risky click and stops there": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    assert.match(await ask("mesajı yolla"), /“Gönder” tıklansın mı\? “evet”/);
    assert.equal(await title(page), "Temiz");
    assert.match(await ask("hayır"), /yapmıyorum/);
    assert.match(await ask("evet"), /onay bekleyen/);
    assert.equal(await title(page), "Temiz");
  },
  "clicks once approved": async ({ ask, page }) => {
    await ask("mesajı yolla");
    assert.match(await ask("evet"), /“Gönder” tıklandı/);
    assert.equal(await title(page), "Tıklandı: Gönder");
  },
  "an approval does not survive a page change": async ({ ask, page }) => {
    await ask("mesajı yolla");
    await page.evaluate("location.reload()");
    await until(async () => (await ask("listele")).includes("Gönder"), "the page to load again");
    assert.match(await ask("evet"), /sayfa bu arada değişti/);
    assert.equal(await title(page), "Deneme sayfası");
  },
  "refuses an element that does not exist": async ({ ask }) => {
    assert.match(await ask("olmayan şey"), /9999 numaralı öğe yok/);
  },
  "asks the backup when the main model is slow": async ({ ask }) => {
    const started = performance.now();
    assert.equal(await ask("ağırdan al"), "Yetiştim.");
    const elapsed = Math.round(performance.now() - started);
    assert.ok(elapsed < 2000, `${elapsed} ms`);
    return `${elapsed} ms instead of 4000`;
  },
  "tries the second model, then explains": async ({ ask }) => {
    assert.match(await ask("yoğun"), /çok yoğun/);
    const [first, second] = model.seen.slice(-2);
    assert.notEqual(first.model, second.model);
    assert.match(await ask("anahtar bozuk"), /anahtarı kabul edilmedi/);
  },
  "leaves a model that is out of quota alone": async ({ ask }) => {
    assert.match(await ask("günlük"), /yarın yenilenir/);
    const before = model.seen.length;
    assert.match(await ask("bu ne sayfası"), /yarın yenilenir/);
    assert.equal(model.seen.length, before);
  },
};

const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu"],
  model: model.url,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
