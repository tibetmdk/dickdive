// The small model that is asked yes-or-no questions: whether something was said
// to the assistant, is to be repeated, is done, leads nowhere, or does harm.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { asked, bubble, startDesk, title } from "./support/desk.mjs";
import { startFakeJudge } from "./support/fake-judge.mjs";
import { click, finish } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, startListening, stopEverything } from "./support/shell.mjs";

const judge = await startFakeJudge();
const { live, assistant, placeOf } = await startDesk({ judge: judge.url });
const lastOutcome = () => live.seen.outcomes.at(-1);
const isAside = ({ last_words }) => (/Kanka/.test(last_words) ? 0.02 : 0.95);

const tests = {
  "a typed request silences nothing": async ({ ask }) => {
    const worker = await assistant.worker();
    // This Brave makes no sound, so it has to be told that one is heard.
    await worker.evaluate(`globalThis.realQuery = chrome.tabs.query.bind(chrome.tabs);
      chrome.tabs.query = ({ audible, ...rest }) => realQuery(rest); 0`);
    judge.delay = 0;
    live.replies["bekle"] = [{ name: "wait", args: { seconds: 1 } }, finish("Bekledim.")];
    await ask("bekle");
    await sleep(300);
    const muted = await worker.evaluate("realQuery({}).then((tabs) => tabs.filter((tab) => tab.mutedInfo.muted).length)");
    await worker.evaluate("chrome.tabs.query = realQuery; 0");
    assert.equal(muted, 0);
  },
  "what is said to somebody else is not acted upon": async ({ page }) => {
    const login = click(await placeOf(page, "#login"), "Giriş yap");
    judge.says = { for_us: isAside };
    judge.delay = 200;
    live.replies["*"] = [finish("Merhaba.")];
    await startListening();
    await until(async () => (await bubble()) === "Merhaba.", "the first answer", 80);
    await page.evaluate("document.title = 'Temiz'");
    // The model is faster than the judge, and has to wait for it.
    live.say("Kanka sen giriş yap.");
    live.act(login);
    await until(() => lastOutcome().name === "click", "the click to be refused");
    assert.match(lastOutcome().error, /sana değil/);
    assert.equal(await title(page), "Temiz");
    await until(async () => (await asked()) === "", "the words to go");
    assert.equal(judge.seen.at(-1).key, "Bearer test-key");
    assert.equal(judge.seen.at(-1).state.assistant_said, "Merhaba.");
    assert.equal(judge.seen.at(-1).state.last_request, "Duyulan söz");
    const started = performance.now();
    live.say("Giriş yap.");
    live.act(login);
    await until(async () => (await title(page)) === "Tıklandı: Giriş yap", "the click");
    const took = Math.round(performance.now() - started);
    judge.delay = 0;
    await stopEverything();
    return `the click after ${took} ms`;
  },
  "whoever has just pressed the keys is trusted": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    judge.says = { for_us: 0 };
    live.replies["*"] = [click(await placeOf(page, "#login"), "Giriş yap"), finish("Tıkladım.")];
    await startListening();
    await until(async () => (await title(page)) === "Tıklandı: Giriş yap", "the click", 80);
    await until(async () => (await bubble()) === "Tıkladım.", "the answer");
    await stopEverything();
  },
  "an aside does not end the work, nor change what it is about": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    judge.says = { for_us: isAside };
    live.replies["*"] = [{ name: "wait", args: { seconds: 1.5 } }];
    await startListening();
    await until(async () => (await bubble()) === "Bekliyorum…", "the work to begin", 80);
    await sleep(100);
    const before = live.seen.requests.length;
    live.say("Kanka geliyorum.");
    await until(() => live.seen.requests.length > before, "the next step to be asked for", 80);
    assert.match(live.seen.requests.at(-1), /^İstek: Duyulan söz\n/);
    live.act(click(await placeOf(page, "#login"), "Giriş yap"));
    await until(async () => (await title(page)) === "Tıklandı: Giriş yap", "the work to go on");
    await stopEverything();
  },
  "the same is done often only when that was meant": async ({ ask, page }) => {
    await page.evaluate(`document.body.insertAdjacentHTML("afterbegin", '<button id="more" onclick="this.textContent = Number(this.textContent) + 1">0</button>'); 0`);
    const more = click(await placeOf(page, "#more"), "sayı");
    const count = async (request, repeats) => {
      await page.evaluate("document.querySelector('#more').textContent = 0; 0");
      judge.says = { repeats };
      live.replies[request] = [more, more, more, more, finish("Bitti.")];
      await ask(request);
      return page.evaluate("Number(document.querySelector('#more').textContent)");
    };
    // A list of words takes both for the opposite.
    assert.ok((await count("her zamanki gibi tekrar bas", 0)) < 4);
    assert.equal(await count("durmadan bas", 1), 4);
    await page.evaluate("document.querySelector('#more').remove(); 0");
  },
  "what is missing is asked for, and what is done is not checked again": async ({ ask, page }) => {
    const login = click(await placeOf(page, "#login"), "Giriş yap");
    judge.says = { finished: 0.05 };
    live.replies["giriş yap da bir selam ver"] = [login, finish(), finish("Selam veremedim.")];
    assert.equal(await ask("giriş yap da bir selam ver"), "Selam veremedim.");
    assert.match(live.seen.requests.at(-1), /Tek tek bak/);
    assert.deepEqual(judge.seen.findLast(({ questions }) => questions.includes("finished")).state.steps.length, 1);
    // By its words this one would be checked.
    judge.says = { finished: 0.97 };
    live.replies["bütün girişleri yap"] = [login, finish()];
    const before = live.seen.requests.length;
    assert.equal(await ask("bütün girişleri yap"), "Tamam");
    assert.equal(live.seen.requests.length, before + 2);
  },
  "going round in circles is noticed": async ({ ask }) => {
    judge.says = { stuck: ({ steps }) => (steps.length >= 4 ? 0.95 : 0) };
    const wait = { name: "wait", args: { seconds: 0.1 } };
    live.delay = 100;
    live.replies["kareyi çiz"] = [wait, wait, wait, wait, wait, finish("Çizemedim.")];
    assert.equal(await ask("kareyi çiz"), "Çizemedim.");
    live.delay = 0;
    const objections = live.seen.outcomes.slice(-6).map(({ error }) => /işi ilerletmiyor/.test(error));
    assert.deepEqual(objections, [false, false, false, false, true, false]);
  },
  "a click that does harm is asked about, whatever it is called": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    judge.says = { harm: 0.9 };
    live.replies["girişe tıkla"] = [click(await placeOf(page, "#login"), "Giriş yap"), finish("Tıklamadım.")];
    const running = ask("girişe tıkla");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    assert.equal(await bubble(), "“Giriş yap” tıklansın mı?");
    await evaluate("ext._bubble._view._replies.get_last_child().emit('clicked', 0);");
    assert.equal(await running, "Tıklamadım.");
    assert.equal(await title(page), "Temiz");
  },
  "without the judge everything goes on as before": async ({ ask, page }) => {
    judge.says = {};
    judge.status = 500;
    const login = click(await placeOf(page, "#login"), "Giriş yap");
    live.replies["girişe bas"] = [login, finish("Bitti.")];
    for (let i = 0; i < 3; i++) assert.equal(await ask("girişe bas"), "Bitti.");
    // Told off often enough, it is not asked at all for a while.
    const { length } = judge.seen;
    assert.equal(await ask("girişe bas"), "Bitti.");
    assert.equal(judge.seen.length, length);
    assert.equal(await title(page), "Tıklandı: Giriş yap");
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
