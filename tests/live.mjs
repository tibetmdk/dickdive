// Whole tasks on real sites with the real model. Like accuracy.mjs this needs
// the network and a key, and sites change, so check.sh does not run it. Set
// FIRST_VISIT=1 to also meet YouTube's cookie dialog:
//   dbus-run-session --config-file=tests/support/dbus.conf -- node tests/live.mjs [video] [sight] [reading] [elsewhere]
// Takes about 40 of the 500 free requests a day.
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";

const video = (state) => `(() => { const video = document.querySelector("video"); return ${state}; })()`;

// Each request goes on where the one before it left off. `address` and `answer`
// are patterns to match, `state` is an expression that has to hold on the page.
const journeys = {
  video: [
    { ask: "youtube'u aç, lofi ara, ilk videoyu başlat", address: /youtube\.com\/watch/, pause: 5000 },
    { ask: "şarkıyı durdur", state: video("video.paused") },
    { ask: "devam ettir", state: video("!video.paused") },
    { ask: "Barış Manço çal", address: /youtube\.com\/watch/, pause: 3000 },
    { ask: "sesini kapat", state: video("video.muted || video.volume === 0") },
  ],
  sight: [
    { open: "gallery.html", ask: "kırmızı daireye tıkla", state: "document.title === 'Tıklandı: kırmızı daire'" },
    { ask: "resimde ne yazıyor", answer: /[İi]nd[İi]r[İi]m 1 ocak/i },
    { ask: "kaç tane yeşil şekil var", answer: /\b2\b|iki/i },
    { ask: "kare ve yeşil olanı seç", state: "document.title === 'Tıklandı: yeşil kare'" },
  ],
  reading: [
    { ask: "vikipedide istanbul maddesini aç", address: /tr\.wikipedia\.org\/wiki\/%C4%B0stanbul/ },
    { ask: "bunun ingilizcesine geç", address: /en\.wikipedia\.org\/wiki\/Istanbul/ },
    { ask: "geri dön", address: /tr\.wikipedia\.org\/wiki\/%C4%B0stanbul/ },
    { ask: "nüfusu kaç kişi", answer: /15[.,]\d{3}[.,]\d{3}|15[.,]\d+ milyon/ },
    { ask: "peki ankara'nınki kaç", answer: /5[.,]\d{3}[.,]\d{3}|5[.,]\d+ milyon|[56] milyon/ },
    { ask: "burada ankara'yı ara ve maddesini aç", address: /tr\.wikipedia\.org\/wiki\/Ankara/ },
  ],
  elsewhere: [
    { ask: "github'da whisper.cpp ara", address: /github\.com\/search/, pause: 2500 },
    { ask: "ilk depoyu aç", address: /github\.com\/[\w.-]+\/whisper/i, pause: 2000 },
    { ask: "bu projenin lisansı ne", answer: /MIT/ },
    { ask: "issues sekmesine geç", address: /\/issues/, pause: 2000 },
    { ask: "hacker news'i aç", address: /news\.ycombinator\.com/ },
    { ask: "en çok puan alan haberi söyle", answer: /\d+/ },
    { ask: "ilk haberin yorumlarını aç", address: /item\?id=/ },
    { ask: "duckduckgo'da istanbul hava durumu ara", address: /duckduckgo\.com\/\?.*q=/, pause: 2500 },
    { ask: "ilk sonucu aç", address: /^(?!.*duckduckgo\.com)/ },
  ],
};
const chosen = process.argv.slice(2);
const steps = (chosen.length ? chosen : Object.keys(journeys)).flatMap((name) => journeys[name]);

const assistant = await startAssistant({
  braveArgs: [
    "--headless=new", "--disable-gpu", "--window-size=1280,800",
    "--autoplay-policy=no-user-gesture-required",
  ],
});
const worker = await assistant.worker();
if (!process.env.FIRST_VISIT) {
  await assistant.page.setCookie({ domain: ".youtube.com", name: "SOCS", value: "CAI" });
}

const ACTIVE_TAB = "chrome.tabs.query({ active: true, lastFocusedWindow: true }).then(([tab]) => tab)";
const currentAddress = async () => (await worker.evaluate(ACTIVE_TAB)).url;
const evaluate = (code) =>
  worker.evaluate(`${ACTIVE_TAB}.then((tab) => chrome.scripting.executeScript({
    target: { tabId: tab.id }, func: () => ${code},
  })).then(([{ result }]) => result)`);

async function holds({ address, answer, state }, said) {
  if (answer) return answer.test(said);
  for (let attempt = 0; attempt < 15; attempt++) {
    const reached = address ? address.test(await currentAddress()) : await evaluate(state).catch(() => false);
    if (reached) return true;
    await sleep(200);
  }
  return false;
}

let right = 0;
try {
  for (const step of steps) {
    if (step.open) {
      await worker.evaluate(`${ACTIVE_TAB}.then((tab) => chrome.tabs.update(tab.id, { url: "${assistant.address}${step.open}" }))`);
      await sleep(800);
    }
    const started = performance.now();
    const said = await assistant.ask(step.ask);
    const seconds = ((performance.now() - started) / 1000).toFixed(1);
    const ok = await holds(step, said);
    right += ok;
    // A person watches for a moment before asking for the next thing.
    await sleep(step.pause ?? 1000);
    console.log(`${ok ? "ok  " : "MISS"} ${seconds} s  ${step.ask}\n       ${said.replaceAll("\n", "\n       ")}`);
  }
} finally {
  await assistant.close();
}
console.log(`\n${right}/${steps.length} right`);
process.exit(right === steps.length ? 0 : 1);
