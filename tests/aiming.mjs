// Whether clicks land where they were meant, although the model only guesses:
// on pages, in applications, in the menus of the desktop, and where nobody
// tells what is there.
import assert from "node:assert/strict";
import { once } from "node:events";
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";
import { aim, click, clickSmall, finish, setSlider, startFakeLive } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate } from "./support/shell.mjs";

const [WIDTH, HEIGHT] = [1280, 720];
const onScreen = (x, y) => ({ x: x / WIDTH, y: y / HEIGHT });
const lastOutcome = () => live.seen.outcomes.at(-2);
const title = (page) => page.evaluate("document.title");

/** Where a place on the page is on the screen. The page fills the window's bottom. */
async function fromPage(x, y) {
  const [left, bottom] = await evaluate(`
    const f = global.display.get_tab_list(0, null).find((w) => /brave/i.test(w.get_wm_class())).get_frame_rect();
    globalThis.at = [f.x, f.y + f.height]; globalThis.at`);
  const worker = await assistant.worker();
  const height = await worker.evaluate("chrome.tabs.query({ active: true }).then(([tab]) => tab.height)");
  return [left + x, bottom - height + y];
}

/** Puts something into an otherwise empty corner of the page. */
const put = (page, html) => page.evaluate(`(() => {
  document.title = "Temiz";
  document.querySelector("#extra")?.remove();
  const box = document.createElement("div");
  box.id = "extra";
  box.style = "position: fixed; left: 500px; top: 250px; width: 420px; height: 200px; background: white; z-index: 9";
  // The page reports every click in its title, which would hide what was hit here.
  box.addEventListener("click", (event) => event.stopPropagation());
  box.innerHTML = ${JSON.stringify(html)};
  document.body.append(box);
})()`);

/** Something that tells nobody what is on it. Its left half gets dark when clicked. */
const putCanvas = async (page) => {
  await put(page, `<canvas width="420" height="200"></canvas>`);
  await page.evaluate(`document.querySelector("canvas").addEventListener("click", ({ target, offsetX, offsetY }) => {
    if (offsetX > 210) return;
    (globalThis.hits ??= []).push([offsetX, offsetY]);
    target.getContext("2d").fillRect(0, 0, 210, 200);
  })`);
  await page.evaluate("globalThis.hits = []");
};
/** Where it was hit, to the nearest ten pixels. */
const hits = async (page) => (await page.evaluate("globalThis.hits")).map((at) => at.map((value) => Math.round(value / 10) * 10));

/** Where a place is in the enlarged picture taken around another one. */
function inCloseup([aroundX, aroundY], [x, y]) {
  const side = WIDTH * 0.15;
  const start = (at, length) => Math.round(Math.min(Math.max(at - side / 2, 0), length - side));
  return { x: (x - start(aroundX, WIDTH)) / side, y: (y - start(aroundY, HEIGHT)) / side };
}

const small = (name, left) =>
  `<button aria-label="${name}" onclick="document.title = '${name}'"
    style="position: absolute; left: ${left}px; top: 20px; width: 16px; height: 16px; padding: 0"></button>`;

const tests = {
  "a click beside a small button goes to the one that was meant": async ({ ask, page }) => {
    await put(page, small("Geri", 100) + small("Ayarlar", 122) + small("Profil", 144));
    // Right on the wrong neighbour.
    const place = onScreen(...(await fromPage(500 + 111, 250 + 30)));
    live.replies["ayarları aç"] = [click(place, "Ayarlar simgesi"), finish("Açtım.")];
    await ask("ayarları aç");
    assert.equal(await title(page), "Ayarlar");
  },
  "a button with a risky name is asked about, however the model got there": async ({ ask, page }) => {
    await put(page, small("Hesabı sil", 100));
    const place = onScreen(...(await fromPage(500 + 96, 250 + 28)));
    live.replies["kapat şunu"] = [click(place, "küçük kare"), finish("Vazgeçtim.")];
    const running = ask("kapat şunu");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question");
    await evaluate("ext._bubble._view._replies.get_last_child().emit('clicked', 0);");
    await running;
    assert.equal(await title(page), "Temiz");
  },
  "a slider on a page goes to its value": async ({ ask, page }) => {
    await put(page, `<input type="range" aria-label="Ses" min="0" max="200" value="20" style="position: absolute; left: 60px; top: 40px; width: 240px">
      <button aria-label="Aygıtlar" onclick="document.title = 'Yanlış'" style="position: absolute; left: 304px; top: 36px">&gt;</button>`);
    const value = () => page.evaluate("Number(document.querySelector('#extra input').value) / 2");
    // The model takes the arrow beside it for the end of the slider.
    const place = onScreen(...(await fromPage(500 + 312, 250 + 48)));
    const reached = [];
    for (const percent of [100, 0, 35]) {
      live.replies["ses"] = [setSlider(place, "ses çubuğu", percent), finish("Tamam.")];
      await ask("ses");
      reached.push(await value());
      assert.ok(Math.abs(reached.at(-1) - percent) <= 2, `${reached.at(-1)} instead of ${percent}`);
    }
    assert.equal(await title(page), "Temiz");
    return `100, 0 and 35 became ${reached.join(", ")}`;
  },
  "where nobody tells what is there, a closer look helps": async ({ ask, page }) => {
    await putCanvas(page);
    const [x, y] = await fromPage(500 + 200, 250 + 100);
    // 20 pixels off. The enlarged picture shows the surroundings.
    const guess = [x + 20, y - 12];
    live.replies["noktaya bas"] = [clickSmall(onScreen(...guess), "nokta"), aim(inCloseup(guess, [x, y])), finish("Bastım.")];
    await ask("noktaya bas");
    assert.deepEqual(await hits(page), [[200, 100]]);
    assert.match(live.seen.requests.at(-2), /Aranan: nokta/);
    // Nothing to complain about, and large things are clicked right away.
    assert.equal(lastOutcome().done, "“nokta” tıklandı, ekran değişti");
    live.replies["alana bas"] = [click(onScreen(x, y), "alan"), finish("Bastım.")];
    const before = live.seen.requests.length;
    await ask("alana bas");
    assert.equal(live.seen.requests.length, before + 2);
  },
  "a small button by another name is looked at more closely": async ({ ask, page }) => {
    await put(page, small("Türkçe diline çevir", 100) + small("Bu yorumu beğen", 140));
    // On the wrong one, and in another language, as it really happened.
    const [guess, target] = [await fromPage(500 + 108, 250 + 28), await fromPage(500 + 148, 250 + 28)];
    live.replies["beğen"] = [clickSmall(onScreen(...guess), "Like comment"), aim(inCloseup(guess, target)), finish("Beğendim.")];
    await ask("beğen");
    assert.equal(await title(page), "Bu yorumu beğen");
  },
  "among buttons of the same name the one in the right row is pressed": async ({ ask, page }) => {
    const letter = (who, about, sign) => `<div style="height:40px"><span style="display:inline-block;width:300px">${who} <b>${about}</b></span>
      <button ${sign} style="width:24px;height:24px;padding:0" onclick="document.title = 'Silindi: ${who}'">🗑</button></div>`;
    const answered = async () => {
      await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
      const question = await evaluate("ext._bubble._view.text");
      await evaluate("ext._bubble._view._replies.get_first_child().emit('clicked', 0);");
      return question;
    };
    const first = await fromPage(500 + 316, 250 + 14);
    const effect = "Banka postası silinir";
    // The page tells what the sign means, so it is found at once.
    await put(page, letter("Zeynep", "Buluşma", 'title="Sil"') + letter("Banka", "Kampanya", 'title="Sil"'));
    live.replies["banka postasını sil"] = [click(onScreen(...first), "Sil", effect), finish()];
    let running = ask("banka postasını sil");
    assert.match(await answered(), /Banka postası silinir\. Yapılsın mı\?.*\nBulunduğu yer: Banka Kampanya$/);
    await running;
    assert.equal(await title(page), "Silindi: Banka");
    // Nothing but signs, and the model takes the wrong one in the enlarged picture.
    await put(page, letter("Zeynep", "Buluşma", "") + letter("Banka", "Kampanya", ""));
    const small = clickSmall(onScreen(...first), "çöp kutusu");
    small.args.effect = effect;
    live.replies["bankanınkini sil"] = [small, aim(inCloseup(first, first)), finish()];
    running = ask("bankanınkini sil");
    assert.match(await answered(), /Bulunduğu yer: Banka Kampanya$/);
    await running;
    assert.equal(await title(page), "Silindi: Banka");
  },
  "a button is known by its very name and by its sign, wherever it is": async ({ ask, page }) => {
    const button = (text, left, top, title = "") => `<button title="${title}" onclick="document.title = 'Basıldı: ${text}'" style="position:absolute;left:${left}px;top:${top}px;height:28px">${text}</button>`;
    // The model remembers the name, but not the place.
    await put(page, button("Sepete ekle", 10, 10) + button("Listeye ekle", 300, 150));
    const wrong = onScreen(...(await fromPage(500 + 40, 250 + 24)));
    live.replies["listeye koy"] = [click(wrong, "Listeye ekle"), finish("Koydum.")];
    await ask("listeye koy");
    assert.equal(await title(page), "Basıldı: Listeye ekle");
    // The page calls it by its title, the model by what it looks like.
    await put(page, button("⋮", 10, 10, "Diğer") + button("⚙", 60, 10, "Tercihler"));
    const beside = onScreen(...(await fromPage(500 + 20, 250 + 24)));
    live.replies["ayarları aç"] = [clickSmall(beside, "ayarlar simgesi"), finish("Açtım.")];
    await ask("ayarları aç");
    assert.equal(await title(page), "Basıldı: ⚙");
  },
  "a button further down the page is brought into view and pressed": async ({ ask, page }) => {
    await put(page, "");
    await page.evaluate("scrollTo(0, 0)");
    const place = onScreen(...(await fromPage(500 + 40, 250 + 24)));
    live.replies["uzağa bas"] = [click(place, "Uzak düğme"), finish("Bastım.")];
    await ask("uzağa bas");
    assert.equal(await title(page), "Tıklandı: Uzak düğme");
    await page.evaluate("scrollTo(0, 0)");
  },
  "clicking the same thing again and again is stopped": async ({ ask, page }) => {
    await putCanvas(page);
    const place = onScreen(...(await fromPage(500 + 100, 250 + 100)));
    live.replies["öneriyi kapat"] = [...Array.from({ length: 3 }, () => click(place, "çarpı")), finish("Kapattım.")];
    await ask("öneriyi kapat");
    assert.match(lastOutcome().error, /zaten 2 kez tıklandı/);
    assert.equal((await hits(page)).length, 2);
  },
  "a click without any effect is noticed and corrected": async ({ ask, page }) => {
    await putCanvas(page);
    // Only its left half does something.
    const [target, beside] = [await fromPage(500 + 180, 250 + 100), await fromPage(500 + 240, 250 + 100)];
    live.replies["ıska"] = [
      clickSmall(onScreen(...beside), "nokta"), aim(inCloseup(beside, beside)), aim(inCloseup(beside, target)), finish("Bastım."),
    ];
    await ask("ıska");
    assert.match(live.seen.requests.at(-2), /büyük ihtimalle ıskalandı/);
    assert.deepEqual(await hits(page), [[180, 100]]);
    assert.equal(lastOutcome().done, "“nokta” tıklandı, ekran değişti");
    // The second time in vain is the last one.
    live.replies["hep ıska"] = [
      clickSmall(onScreen(...beside), "leke"), aim(inCloseup(beside, beside)), aim(inCloseup(beside, beside)), finish("Yapamadım."),
    ];
    await ask("hep ıska");
    assert.match(lastOutcome().error, /2 kez tıklandı/);
    assert.equal((await hits(page)).length, 1);
  },
  "a small button that was hit is not hit again": async ({ ask, page }) => {
    // A thumb that fills up under the pointer, and nothing else changes.
    await put(page, `<canvas width="420" height="200"></canvas>`);
    await page.evaluate(`(() => {
      const canvas = document.querySelector("canvas"), pen = canvas.getContext("2d");
      globalThis.liked = false;
      const draw = () => { pen.clearRect(190, 90, 20, 20); pen.strokeRect(194, 94, 12, 12); if (liked) pen.fillRect(194, 94, 12, 12); };
      canvas.addEventListener("click", () => { liked = !liked; draw(); });
      draw();
    })()`);
    const place = await fromPage(500 + 200, 250 + 100);
    live.replies["beğen bunu"] = [clickSmall(onScreen(...place), "beğen"), aim(inCloseup(place, place)), finish()];
    await ask("beğen bunu");
    assert.equal(lastOutcome().done, "“beğen” tıklandı, görünüşü değişti");
    assert.equal(await page.evaluate("liked"), true);
  },
  "a menu that opens late is not closed again": async ({ ask, page }) => {
    await put(page, `<canvas width="420" height="200"></canvas>`);
    await page.evaluate(`(() => {
      const canvas = document.querySelector("canvas"), pen = canvas.getContext("2d");
      globalThis.clicked = 0;
      canvas.addEventListener("click", () => { clicked++; setTimeout(() => pen.fillRect(100, 20, 200, 160), 1500); });
    })()`);
    const place = onScreen(...(await fromPage(500 + 50, 250 + 100)));
    live.replies["menüyü aç"] = [click(place, "üç nokta"), click(place, "üç nokta"), finish()];
    // The menu comes while the model still thinks about the picture without it.
    live.delay = 1900;
    await ask("menüyü aç").finally(() => (live.delay = 0));
    assert.match(lastOutcome().error, /ekran değişti/);
    assert.equal(await page.evaluate("clicked"), 1);
  },
  "a video neither holds up a step nor hides a miss": async ({ ask, page }) => {
    await put(page, `<canvas width="420" height="200"></canvas>`);
    await page.evaluate(`(() => {
      const pen = document.querySelector("canvas").getContext("2d");
      let frame = 0;
      const timer = setInterval(() => {
        if (!pen.canvas.isConnected) return clearInterval(timer);
        frame++;
        for (let x = 0; x < 210; x += 30) for (let y = 0; y < 200; y += 40) {
          pen.fillStyle = "hsl(" + ((x + y + frame * 40) % 360) + " 70% " + (10 + Math.random() * 80) + "%)";
          pen.fillRect(x, y, 30, 40);
        }
      }, 40);
    })()`);
    await sleep(1500);
    const beside = await fromPage(500 + 330, 250 + 100);
    live.replies["videonun yanı"] = [{ name: "wait", args: { seconds: 1.3 } }, clickSmall(onScreen(...beside), "nokta"), aim(inCloseup(beside, beside)), finish("Olmadı.")];
    const started = performance.now();
    await ask("videonun yanı");
    const took = performance.now() - started;
    assert.match(lastOutcome().done, /ekranda bir şey değişmedi/);
    assert.ok(took < 3000, `${took} ms`);
    // On the video itself nothing can be told, so nothing is claimed.
    // It has to be watched for a moment first, which the real model always does.
    live.replies["videoya bas"] = [{ name: "wait", args: { seconds: 1.3 } }, click(onScreen(...(await fromPage(500 + 100, 250 + 100))), "video"), finish()];
    await ask("videoya bas");
    assert.equal(lastOutcome().done, "“video” tıklandı");
  },
  "a place in another window is not clicked": async ({ ask, page }) => {
    await put(page, "");
    // Between the tabs of Brave, which tell nobody where they are, and the panel above.
    const guess = [700, 48];
    live.replies["boşluğa bas"] = [
      clickSmall(onScreen(...guess), "boşluk"), aim(inCloseup(guess, [640, 12])),
      aim(inCloseup(guess, guess)), finish("Bastım."),
    ];
    await ask("boşluğa bas");
    assert.equal(live.seen.requests.filter((text) => /penceresinin dışında/.test(text)).length, 1);
    assert.equal(await evaluate("Main.panel.statusArea.dateMenu.menu.isOpen"), false);
  },
};

const live = await startFakeLive({});
const assistant = await startAssistant({ braveArgs: ["--ozone-platform=wayland", "--autoplay-policy=no-user-gesture-required"], live: live.url });
await until(async () => {
  await evaluate("const [w] = global.display.get_tab_list(0, null); w?.maximize(); if (w) Main.activateWindow(w);");
  return assistant.page.evaluate("document.hasFocus()");
}, "the window to be in front");
await sleep(400);
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
