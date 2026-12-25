// The invisible desk that the live tests work on: Brave in front, a stand-in for
// the model, and one for the microphone.
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./assistant.mjs";
import { startFakeLive } from "./fake-live.mjs";
import { until } from "./runner.mjs";
import { evaluate } from "./shell.mjs";

/** `judge` is the address of a stand-in for the judge, which is left out otherwise. */
export async function startDesk({ judge } = {}) {
  process.env.DICKDIVE_LIVE_MICROPHONE = new URL("fake-microphone.mjs", import.meta.url).pathname;
  process.env.PCM16 = "1";
  const live = await startFakeLive({});
  const assistant = await startAssistant({ braveArgs: ["--ozone-platform=wayland"], live: live.url, judge });
  await until(async () => {
    await evaluate("const [w] = global.display.get_tab_list(0, null); w?.maximize(); if (w) Main.activateWindow(w);");
    return assistant.page.evaluate("document.hasFocus()");
  }, "the window to be in front");
  await sleep(400);

  // The answer to the first question of the test may still be there to read.
  await evaluate("ext._bubble.dismiss();");

  /** Where the middle of an element is, as fractions of the screen. */
  async function placeOf(page, selector) {
    const [x, y] = await page.evaluate(`(() => {
      const { x, y, width, height } = document.querySelector("${selector}").getBoundingClientRect();
      return [x + width / 2, y + height / 2];
    })()`);
    const [left, top, width, height] = await evaluate(`
      const w = global.display.get_tab_list(0, null)[0].get_frame_rect();
      const m = Main.layoutManager.monitors[global.display.get_tab_list(0, null)[0].get_monitor()];
      globalThis.at = [w.x - m.x, w.y + w.height - m.y, m.width, m.height]; globalThis.at`);
    // The page fills the bottom of the window.
    const worker = await assistant.worker();
    const pageHeight = await worker.evaluate("chrome.tabs.query({ active: true }).then(([tab]) => tab.height)");
    return { x: (left + x) / width, y: (top - pageHeight + y) / height };
  }
  return { live, assistant, placeOf };
}

export const bubble = () => evaluate("ext._bubble._view.text");
export const asked = () => evaluate("ext._bubble._view.asked");
export const title = (page) => page.evaluate("document.title");
export const front = () => evaluate("global.display.focus_window?.get_wm_class() ?? ''");
export const CALCULATOR = "global.display.list_all_windows().find((w) => /calculator/i.test(w.get_wm_class()))";
export const closeCalculator = async () => {
  await evaluate(`${CALCULATOR}.delete(0);`);
  await until(() => evaluate("!imports.gi.Shell.AppSystem.get_default().get_running().some((app) => /Calculator/.test(app.get_id()))"), "the calculator to go");
};
