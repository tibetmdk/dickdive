// The whole assistant with a real Brave window, inside a headless GNOME Shell.
// Set SCREENSHOT=/some/prefix to see what the person would see.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";
import { click, say, scroll, startFakeModel, turns } from "./support/fake-model.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, movePointer, press, screenshot } from "./support/shell.mjs";

const SHORTCUT = ["Control_L", "Alt_L", "space"];
const bubbleVisible = () => evaluate("ext._bubble.isVisible");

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
          if (!ext._bubble.isVisible) return;
          global.stage.disconnect(id);
          globalThis.openedAfter = (GLib.get_monotonic_time() - globalThis.pressedAt) / 1000;
      });
      globalThis.pressedAt = GLib.get_monotonic_time();`);
    // The clock starts before the key press is even sent, so this is an upper bound.
    await press(...SHORTCUT);
    const elapsed = await until(() => evaluate("globalThis.openedAfter"), "the bubble");
    assert.ok(elapsed < 100, `took ${elapsed} ms`);
    if (process.env.SCREENSHOT) {
      await sleep(300);
      await screenshot(`${process.env.SCREENSHOT}-entry.png`);
    }
    return `${Math.round(elapsed)} ms including the test's own overhead`;
  },
  "Escape closes the bubble": async () => {
    await press("Escape");
    await until(async () => !(await bubbleVisible()), "the bubble to close");
  },
  "a typed command reaches the page": async ({ page }) => {
    await press(...SHORTCUT);
    await until(bubbleVisible, "the bubble");
    await evaluate("ext._bubble._view.request = 'tıkla giriş yap';");
    await press("Return");
    await until(async () => (await page.evaluate("document.title")) === "Tıklandı: Giriş yap", "the click");
    await until(() => evaluate("ext._bubble._view.text.includes('tıklandı')"), "the answer");
    assert.equal(await evaluate("Main.modalCount"), 0);
  },
  "an answer from the model fills the bubble": async ({ ask }) => {
    await ask("anlat");
    await until(async () => (await evaluate("ext._bubble._view.text")) === words.join(""), "the answer");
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
  "a question can be answered with a button": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    await ask("mesajı yolla");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the buttons");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-question.png`);
    await evaluate("ext._bubble._view._replies.get_first_child().emit('clicked', 0);");
    await until(async () => (await page.evaluate("document.title")) === "Tıklandı: Gönder", "the click");
    await until(async () => !(await evaluate("ext._highlight._frame.visible")), "the frame to go");
  },
  "a spoken request is heard, shown and answered": async () => {
    await press("Control_L", "Alt_L", "v");
    const words = () => evaluate("ext._bubble._view.text");
    await until(async () => (await words()).includes("Güreşçi"), "the words", 80);
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-listening.png`);
    await until(async () => (await words()) === "Duydum.", "the answer", 80);
    assert.match(model.seen.at(-1).message, /İSTEK: Güreşçi arkadaşları da/);
  },
  "a spoken question can be answered aloud": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    // The recording is no yes or no, so it counts as a new request.
    const before = model.seen.length;
    model.replies["*"] = turns([click("Gönder")], [say("Peki.")]);
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble._view.text === 'Peki.'"), "the second answer", 200);
    assert.equal(model.seen.length - before, 2);
    assert.notEqual(await page.evaluate("document.title"), "Tıklandı: Gönder");
    model.replies["*"] = [say("Duydum.")];
  },
  "dictation is typed into the page": async ({ page }) => {
    await page.evaluate("document.querySelector('#mail').value = ''; document.querySelector('#mail').focus()");
    await until(async () => {
      await evaluate("Main.activateWindow(global.display.get_tab_list(0, null)[0]);");
      return page.evaluate("document.hasFocus()");
    }, "the page to have the keyboard");
    await press("Control_L", "Alt_L", "y");
    const typed = () => page.evaluate("document.querySelector('#mail').value");
    await until(async () => (await typed()).includes("saygılarını"), "the text", 90);
    await until(async () => !(await bubbleVisible()), "the bubble to go");
  },
  "Escape stops listening": async () => {
    await press("Control_L", "Alt_L", "v");
    await until(bubbleVisible, "the bubble");
    await until(() => evaluate("ext._stopKey._action !== 0"), "Escape to be taken");
    await press("Escape");
    await until(async () => !(await bubbleVisible()), "the bubble to go");
  },
  "the cursor glides to the element": async ({ ask }) => {
    await ask("göster giriş yap");
    await ask("tıkla giriş yap");
    await until(() => evaluate(`
      const f = ext._highlight._frame, c = ext._cursor._actor;
      c.visible && c.x > f.x && c.x < f.x + f.width && c.y > f.y && c.y < f.y + f.height`), "the cursor to arrive", 15);
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-cursor.png`);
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
    await until(() => evaluate("ext._bubble._view.text.includes('kapalı')"), "the notice");
    assert.equal(await evaluate("Main.modalCount"), 0);
  },
};

const words = ["Bu ", "sayfa ", "bir ", "deneme."];
const model = await startFakeModel({
  "*": [say("Duydum.")],
  "mesajı yolla": [click("Gönder")],
  "anlat": words.map(say),
  "bitmeyen iş": turns(...Array(20).fill([scroll(true, false)])),
});
process.env.DICKDIVE_MICROPHONE = new URL("support/fake-microphone.mjs", import.meta.url).pathname;
const assistant = await startAssistant({
  braveArgs: ["--ozone-platform=wayland"],
  model: model.url,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
