// Finding what cannot be read: hidden controls, bare icons and pictures.
import assert from "node:assert/strict";

import { startAssistant } from "./support/assistant.mjs";
import { click, clickAt, look, say, startFakeModel, turns } from "./support/fake-model.mjs";
import { runTests, until } from "./support/runner.mjs";

const model = await startFakeModel({
  "şarkıyı durdur": [click("Duraklat")],
  "çöpe at": [click("simge: trash delete")],
  "burayı anlat": turns([look()], [say("Göremedim.")]),
  "soldakine bas": turns([look()], [clickAt(150 / 1280, 150 / 720, "kırmızı daire")]),
  "kırmızıya bas": [clickAt(150 / 1280, 150 / 720, "kırmızı daire")],
  "sil düğmesine bas": turns([look()], [clickAt(0.5, 0.2, "sil düğmesi")]),
});

const title = (page) => page.evaluate("document.title");
const last = () => model.seen.at(-1);

const tests = {
  "uses controls that only show under the pointer": async ({ ask, page }) => {
    assert.doesNotMatch(await ask("listele"), /Duraklat/);
    assert.match(await ask("şarkıyı durdur"), /“Duraklat” tıklandı/);
    assert.equal(await title(page), "Durdu");
  },
  "names a bare icon, and asks if it sounds risky": async ({ ask }) => {
    assert.match(await ask("çöpe at"), /“simge: trash delete” tıklansın mı/);
    await ask("hayır");
  },
  "sends no picture of a page with a password field": async ({ ask }) => {
    assert.equal(await ask("burayı anlat"), "Göremedim.");
    assert.equal(last().hasImage, false);
    assert.match(last().message, /Görüntü alınamadı: sayfada şifre/);
  },
  "looks only when asked to, then clicks what it saw": async ({ ask, page, address }) => {
    await page.navigate(`${address}gallery.html`);
    await until(async () => (await title(page)) === "Galeri", "the gallery");
    const before = model.seen.length;
    assert.match(await ask("soldakine bas"), /^“kırmızı daire” tıklandı/);
    assert.deepEqual(model.seen.slice(before).map(({ hasImage }) => hasImage), [false, true]);
    assert.equal(await title(page), "Tıklandı: kırmızı daire");
  },
  "looks right away when the request is about looks": async ({ ask, page }) => {
    const before = model.seen.length;
    assert.match(await ask("kırmızıya bas"), /^“kırmızı daire” tıklandı/);
    assert.deepEqual(model.seen.slice(before).map(({ hasImage }) => hasImage), [true]);
    assert.equal(await title(page), "Tıklandı: kırmızı daire");
  },
  "asks before a risky click in a picture": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    assert.match(await ask("sil düğmesine bas"), /“sil düğmesi” tıklansın mı/);
    assert.equal(await title(page), "Temiz");
    assert.match(await ask("evet"), /“sil düğmesi” tıklandı/);
    assert.match(await title(page), /^Tıklandı/);
  },
};

const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu", "--window-size=1280,720", "--hide-scrollbars"],
  model: model.url,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
