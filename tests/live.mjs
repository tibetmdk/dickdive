// Whole tasks on real sites with the real model. Like accuracy.mjs this needs
// the network and a key, and sites change, so check.sh does not run it. Set
// FIRST_VISIT=1 to also meet YouTube's cookie dialog:
//   dbus-run-session --config-file=tests/support/dbus.conf -- node tests/live.mjs
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";

// Each request goes on where the one before it left off.
const requests = [
  ["youtube'u aç, lofi ara, ilk videoyu başlat", /youtube\.com\/watch/],
  ["vikipedide istanbul maddesini aç", /tr\.wikipedia\.org\/wiki\/%C4%B0stanbul/],
  ["bunun ingilizcesine geç", /en\.wikipedia\.org\/wiki\/Istanbul/],
  ["geri dön", /tr\.wikipedia\.org\/wiki\/%C4%B0stanbul/],
  ["nüfusu kaç kişi", null, /15[.,]\d{3}[.,]\d{3}|15[.,]\d+ milyon/],
  ["peki ankara'nınki kaç", null, /5[.,]\d{3}[.,]\d{3}|5[.,]\d+ milyon|[56] milyon/],
  ["burada ankara'yı ara ve maddesini aç", /tr\.wikipedia\.org\/wiki\/Ankara/],
];

const assistant = await startAssistant({ braveArgs: ["--headless=new", "--disable-gpu", "--window-size=1280,800"] });
const currentAddress = () =>
  assistant.worker.evaluate(
    "chrome.tabs.query({ active: true, lastFocusedWindow: true }).then(([tab]) => tab.url)",
  );
assistant.worker = await assistant.worker();
if (!process.env.FIRST_VISIT) await assistant.page.setCookie({ domain: ".youtube.com", name: "SOCS", value: "CAI" });
let right = 0;
try {
  for (const [request, address, words] of requests) {
    const started = performance.now();
    const answer = await assistant.ask(request);
    const seconds = ((performance.now() - started) / 1000).toFixed(1);
    let url = await currentAddress();
    for (let wait = 0; address && !address.test(url) && wait < 20; wait++) {
      await sleep(200);
      url = await currentAddress();
    }
    const ok = (!address || address.test(url)) && (!words || words.test(answer));
    right += ok;
    console.log(`${ok ? "ok  " : "MISS"} ${seconds} s  ${request}\n       ${answer.replaceAll("\n", "\n       ")}\n       ${url}`);
  }
} finally {
  await assistant.close();
}
console.log(`\n${right}/${requests.length} right`);
process.exit(right === requests.length ? 0 : 1);
