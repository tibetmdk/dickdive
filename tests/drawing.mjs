// Frames around things, and pictures drawn with the real pointer.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { startDesk } from "./support/desk.mjs";
import { finish, showFrame, sketch } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, press } from "./support/shell.mjs";

const { live, assistant, placeOf } = await startDesk();
const lastOutcome = () => live.seen.outcomes.at(-2);
/** The frame keeps a little distance to what is in it. */
const PADDING = 8;
const frame = () => evaluate("const f = ext._highlight._frame; [f.visible, f.x, f.y, f.width, f.height]");

/** Sides around a middle, all in fractions of the screen. */
const around = ({ x, y }, width, height) => ({ left: x - width / 2, top: y - height / 2, right: x + width / 2, bottom: y + height / 2 });

/**
 * A canvas that remembers its strokes, as a drawing program would see them. Without
 * a pen nothing shows. It has to be on the screen before anything is drawn.
 */
const putCanvas = async (page, hasPen = true) => {
  await page.evaluate(`(() => {
  document.querySelector("#canvas")?.remove();
  document.body.insertAdjacentHTML("beforeend", '<canvas id="canvas" width="600" height="400" style="position:fixed;left:300px;top:150px;background:white;z-index:9"></canvas>');
  const canvas = document.querySelector("#canvas");
  globalThis.strokes = [];
  canvas.onpointerdown = ({ offsetX, offsetY }) => strokes.push([[offsetX, offsetY]]);
  const pen = canvas.getContext("2d");
  canvas.onpointermove = ({ buttons, offsetX, offsetY }) => {
    if (!buttons || !strokes.length) return;
    if (${hasPen}) {
      pen.beginPath();
      pen.moveTo(...strokes.at(-1).at(-1));
      pen.lineTo(offsetX, offsetY);
      pen.stroke();
    }
    strokes.at(-1).push([offsetX, offsetY]);
  };
})()`);
  await sleep(500);
};
const canvasSides = async (page) => around(await placeOf(page, "#canvas"), 600 / 1280, 400 / 720);
const isNear = ([x, y], [toX, toY], by = 3) => Math.hypot(x - toX, y - toY) <= by;

const tests = {
  "a frame goes around the thing itself, not where it was guessed": async ({ ask, page }) => {
    const place = await placeOf(page, "#login");
    const [width, height] = await page.evaluate("(({ width, height }) => [width, height])(document.querySelector('#login').getBoundingClientRect())");
    const guess = around({ x: place.x + 0.02, y: place.y + 0.02 }, 0.1, 0.05);
    live.replies["giriş nerede"] = [showFrame(guess, "Giriş yap", "Burada"), finish()];
    await ask("giriş nerede");
    const [isVisible, ...area] = await until(async () => (await frame())[0] && frame(), "the frame");
    assert.ok(isVisible);
    const expected = [place.x * 1280 - width / 2 - PADDING, place.y * 720 - height / 2 - PADDING, width + 2 * PADDING, height + 2 * PADDING];
    area.forEach((value, at) => assert.ok(Math.abs(value - expected[at]) < 2, `${area} instead of ${expected}`));
  },
  "a frame around something nobody knows stays where it was wanted": async ({ ask }) => {
    live.replies["resim nerede"] = [showFrame({ left: 0.5, top: 0.6, right: 0.7, bottom: 0.8 }, "gün batımı", "Burada"), finish()];
    await ask("resim nerede");
    const wanted = [640 - PADDING, 432 - PADDING, 256 + 2 * PADDING, 144 + 2 * PADDING];
    await until(async () => (await frame()).slice(1).every((value, at) => Math.abs(value - wanted[at]) < 2), "the frame");
  },
  "a picture is drawn part by part with a single call": async ({ ask, page }) => {
    await putCanvas(page);
    const parts = { "gövde": "M400 300 L600 300 L600 700 L400 700 Z", "pencere": "M450 450 A50 50 0 1 1 550 450 A50 50 0 1 1 450 450" };
    live.replies["roket çiz"] = [sketch(await canvasSides(page), "roket", parts), finish()];
    const started = Date.now();
    await ask("roket çiz");
    const took = Date.now() - started;
    assert.equal(live.seen.outcomes.find(({ name }) => name === "sketch").done, "roket çizildi: gövde, pencere");
    const [body, porthole, ...others] = await page.evaluate("strokes");
    assert.equal(others.length, 0);
    // The square of 1000 is 400 pixels high here, and in the middle of 600.
    for (const corner of [[260, 120], [340, 120], [340, 280], [260, 280]])
      assert.ok(body.some((at) => isNear(at, corner)), `the corner ${corner} is missing: ${JSON.stringify(body)}`);
    assert.ok(isNear(body[0], body.at(-1)), "it is not closed");
    assert.ok(porthole.length > 8 && porthole.every((at) => Math.abs(Math.hypot(at[0] - 300, at[1] - 180) - 20) < 3), JSON.stringify(porthole));
    return `${took} ms`;
  },
  "a small and thin drawing is noticed as well": async ({ ask, page }) => {
    await putCanvas(page);
    live.replies["yıldız çiz"] = [sketch(await canvasSides(page), "yıldız", { "yıldız": "M360 450 L370 480 L400 480 L375 500 L385 530 L360 510 L335 530 L345 500 L320 480 L350 480 Z" }), finish()];
    await ask("yıldız çiz");
    assert.deepEqual(lastOutcome(), { name: "sketch", done: "yıldız çizildi: yıldız" });
  },
  "lines beside those drawn a moment ago are noticed": async ({ ask, page }) => {
    await putCanvas(page);
    const sides = await canvasSides(page);
    const square = (at) => sketch(sides, "kare", { "kare": `M${at} ${at} h60 v60 h-60 Z` });
    live.replies["kareler çiz"] = [square(300), square(310), square(320), square(330), finish("Bitti.")];
    await ask("kareler çiz");
    assert.deepEqual(live.seen.outcomes.slice(-5, -1).map(({ done }) => done), Array(4).fill("kare çizildi: kare"));
  },
  "the model is told when no line has appeared": async ({ ask, page }) => {
    await putCanvas(page, false);
    live.replies["ev çiz"] = [sketch(await canvasSides(page), "ev", { "gövde": "M300 300 H700 V700 H300 Z" }), finish("Tuval yüklenmedi.")];
    assert.equal(await ask("ev çiz"), "Tuval yüklenmedi.");
    assert.match(lastOutcome().error, /hiçbir çizgi belirmedi/);
  },
  "nothing is drawn beyond the window": async ({ ask, page }) => {
    await putCanvas(page);
    live.replies["her yere çiz"] = [sketch({ left: 0.2, top: 0, right: 0.8, bottom: 0.8 }, "çizgi", { "çizgi": "M0 0 L1000 1000" }), finish("Olmadı.")];
    await ask("her yere çiz");
    assert.match(lastOutcome().error, /pencerenin dışına taşıyor/);
    assert.deepEqual(await page.evaluate("strokes"), []);
  },
  "Escape lifts the pen at once": async ({ ask, page }) => {
    await putCanvas(page);
    const zigzag = `M0 0 ${Array.from({ length: 40 }, (_, at) => `L${at % 2 ? 0 : 1000} ${at * 25}`).join(" ")}`;
    live.replies["karala"] = [sketch(await canvasSides(page), "karalama", { "çizgi": zigzag }), finish()];
    const running = ask("karala");
    await until(async () => (await page.evaluate("strokes.at(-1)?.length ?? 0")) > 5, "the drawing to begin");
    await press("Escape");
    assert.equal(await running, "Durdum.");
    const drawn = await page.evaluate("strokes.at(-1).length");
    await sleep(300);
    assert.ok(Math.abs((await page.evaluate("strokes.at(-1).length")) - drawn) <= 1, "it went on");
    assert.equal(await evaluate("ext._hand._heldButton"), 0);
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
