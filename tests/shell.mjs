// The whole assistant with a real Brave window, inside a headless GNOME Shell.
// Set SCREENSHOT=/some/file.png to see what the person would see.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";
import { say, scroll, startFakeModel, turns } from "./support/fake-model.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, movePointer, press, screenshot } from "./support/shell.mjs";

const SHORTCUT = ["Control_L", "Alt_L", "space"];
const bubbleVisible = () => evaluate("ext._bubble._actor.visible");

/** Highlights a button, then asks the page what is really under that spot. */
async function assertHighlightsLogin({ ask, page }) {
  const hovers = async (x, y) => {
    await movePointer(0, 0);
    await movePointer(x, y);
    await sleep(50);
    return (await page.evaluate("document.querySelector('button:hover')?.id")) === "login";
  };
  // Repeated, because Brave may still be sliding in its own notices.
  await until(async () => {
    await ask("göster giriş yap");
    await sleep(100);
    const [x, y, width, height] = await evaluate(
      "const f = ext._highlight._frame; [f.x, f.y, f.width, f.height]",
    );
    return (
      (await hovers(x + 12, y + 12)) &&
      (await hovers(x + width - 12, y + height - 12)) &&
      !(await hovers(x + 2, y + 2))
    );
  }, "the highlight to match the button");
}

const tests = {
  "the shortcut opens the bubble quickly": async () => {
    await evaluate(`
      const {GLib} = imports.gi;
      globalThis.openedAfter = null;
      const id = global.stage.connect('after-paint', () => {
          if (!ext._bubble._actor.visible) return;
          global.stage.disconnect(id);
          globalThis.openedAfter = (GLib.get_monotonic_time() - globalThis.pressedAt) / 1000;
      });
      globalThis.pressedAt = GLib.get_monotonic_time();`);
    // The clock starts before the key press is even sent, so this is an upper bound.
    await press(...SHORTCUT);
    const elapsed = await until(() => evaluate("globalThis.openedAfter"), "the bubble");
    assert.ok(elapsed < 100, `took ${elapsed} ms`);
    return `${Math.round(elapsed)} ms including the test's own overhead`;
  },
  "Escape closes the bubble": async () => {
    await press("Escape");
    await until(async () => !(await bubbleVisible()), "the bubble to close");
  },
  "a typed command reaches the page": async ({ page }) => {
    await press(...SHORTCUT);
    await until(bubbleVisible, "the bubble");
    await evaluate("ext._bubble._entry.text = 'tıkla giriş yap';");
    await press("Return");
    await until(async () => (await page.evaluate("document.title")) === "Tıklandı: Giriş yap", "the click");
    await until(() => evaluate("ext._bubble._answer.text.includes('tıklandı')"), "the answer");
    assert.equal(await evaluate("Main.modalCount"), 0);
  },
  "an answer from the model fills the bubble": async ({ ask }) => {
    await ask("anlat");
    await until(async () => (await evaluate("ext._bubble._answer.text")) === words.join(""), "the answer");
  },
  "Escape stops the assistant, and only then is taken": async ({ ask, page }) => {
    const taken = () => evaluate("ext._stopKey._action !== 0");
    assert.equal(await taken(), false);
    const running = ask("bitmeyen iş");
    await until(taken, "the assistant to start working");
    await press("Escape");
    assert.equal(await running, "Durdum.");
    await until(async () => !(await taken()), "Escape to be given back");
    await page.evaluate("scrollTo(0, 0)");
  },
  "drawings land on the element": assertHighlightsLogin,
  "drawings land on the element when zoomed": async (assistant) => {
    const worker = await assistant.worker();
    await worker.evaluate(`chrome.tabs.query({ active: true }).then(([tab]) => chrome.tabs.setZoom(tab.id, 1.5))`);
    await assertHighlightsLogin(assistant);
  },
  "drawings land on the element in a maximized window": async (assistant) => {
    await evaluate("global.display.get_tab_list(0, null)[0].maximize();");
    await assertHighlightsLogin(assistant);
  },
  "the cursor glides to the element": async ({ ask }) => {
    await ask("tıkla giriş yap");
    await sleep(300);
    const inside = await evaluate(`
      const f = ext._highlight._frame, c = ext._cursor._actor;
      c.visible && c.x > f.x && c.x < f.x + f.width && c.y > f.y && c.y < f.y + f.height`);
    assert.ok(inside);
    if (process.env.SCREENSHOT) await screenshot(process.env.SCREENSHOT);
  },
  "the extension can be turned off and on again": async () => {
    await evaluate("ext.disable(); ext.enable(); ext.disable(); ext.enable();");
    await until(() => evaluate("ext._service.assistantRunning"), "the assistant to be noticed");
    await press(...SHORTCUT);
    await until(bubbleVisible, "the bubble");
    await press("Escape");
    await until(async () => !(await bubbleVisible()), "the bubble to close");
  },
  "quitting ends the assistant and the bubble says so": async ({ ask, coreExited }) => {
    assert.equal(await ask("çık"), "Kapandı");
    await coreExited;
    await until(async () => !(await evaluate("ext._service.assistantRunning")), "the shell to notice");
    await press(...SHORTCUT);
    await until(() => evaluate("ext._bubble._answer.text.includes('kapalı')"), "the notice");
    assert.equal(await evaluate("Main.modalCount"), 0);
  },
};

const words = ["Bu ", "sayfa ", "bir ", "deneme."];
const model = await startFakeModel({
  "anlat": words.map(say),
  "bitmeyen iş": turns(...Array(20).fill([scroll(true, false)])),
});
const assistant = await startAssistant({
  braveArgs: ["--ozone-platform=wayland"],
  model: model.url,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
