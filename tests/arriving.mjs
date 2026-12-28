// Steps that lead to another page: the model only sees it once it is there, and
// does not click a second time on what has opened it.
import assert from "node:assert/strict";

import { startDesk, title } from "./support/desk.mjs";
import { click, finish } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";

const { live, assistant, placeOf } = await startDesk();
const player = (page) => page.evaluate("document.querySelector('#player')?.textContent ?? ''");
const openVideos = async ({ page, address }) => {
  await page.navigate(`${address}player.html`);
  await until(() => page.evaluate("!!document.querySelector('#glasses')"), "the videos");
};

const tests = {
  "a page is there before the model sees it": async ({ ask, page, address }) => {
    await openVideos({ page, address });
    const glasses = click(await placeOf(page, "#glasses"), "Gözlük videosu");
    live.replies["gözlük olan videoyu açar mısın?"] = [glasses, finish()];
    const before = live.seen.requests.length;
    const started = Date.now();
    // Asked politely it is no question, so there is nothing to answer.
    assert.equal(await ask("gözlük olan videoyu açar mısın?"), "Tamam");
    const took = Date.now() - started;
    assert.equal(live.seen.requests.length, before + 2);
    assert.match(live.seen.requests.at(-1), /Sayfada yeni yazan: “Oynuyor”/);
    assert.equal(await player(page), "Oynuyor");
    return `${took} ms, of which the page took 900`;
  },
  "what has opened a page is not clicked again right away": async ({ ask, page, address }) => {
    await openVideos({ page, address });
    const glasses = click(await placeOf(page, "#glasses"), "Gözlük videosu");
    live.replies["gözlük videosunu aç"] = [glasses, glasses, finish()];
    await ask("gözlük videosunu aç");
    assert.match(live.seen.outcomes.at(-2).error, /buna az önce tıkladın/);
    assert.equal(await player(page), "Oynuyor");
    // Whoever insists may be right.
    await openVideos({ page, address });
    live.replies["gözlük videosuna gir"] = [glasses, glasses, glasses, finish()];
    await ask("gözlük videosuna gir");
    assert.equal(await player(page), "Durdu");
  },
  "a link to another page is followed to its end": async ({ ask, page, address }) => {
    await openVideos({ page, address });
    live.replies["başka sayfaya geç"] = [click(await placeOf(page, "#away"), "Başka sayfa"), finish()];
    await ask("başka sayfaya geç");
    assert.equal(await title(page), "Deneme sayfası");
    assert.match(live.seen.requests.at(-1), /Sayfada yeni yazan: “Deneme sayfası”/);
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
