// The assistant as something that stays: in the dock while it runs, its bubble
// at rest in between, and listening for as long as the person wants.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { bubble, startDesk } from "./support/desk.mjs";
import { startFakeJudge } from "./support/fake-judge.mjs";
import { finish } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { clickPointer, evaluate, isResting, screenshot, startListening, stopEverything } from "./support/shell.mjs";

const SPEAK_AGAIN = 21;
process.env.SPEAK_AGAIN = SPEAK_AGAIN;
const judge = await startFakeJudge();
const { live, assistant } = await startDesk({ judge: judge.url });
const isShared = () => evaluate("!!Main.panel.statusArea.screenSharing?.visible");
/** What the dock knows about the assistant, or nothing. */
const icon = () => evaluate(`
  const find = (actor) => actor.app?.get_id() === 'io.github.tibetmdk.Dickdive.desktop' && 'windowsCount' in actor
    ? [actor] : actor.get_children().flatMap(find);
  const [icon] = find(Main.uiGroup);
  globalThis.dockIcon = icon;
  icon ? {isRunning: icon.running, hasDot: icon._dot.visible, isMapped: icon.mapped} : null`);
const clickIcon = async () => {
  const [x, y] = await evaluate(`
    const [x, y] = dockIcon.get_transformed_position();
    globalThis.at = [x + dockIcon.width / 2, y + dockIcon.height / 2]; globalThis.at`);
  await clickPointer(x, y);
};
const buttonAt = async (name) => {
  const [x, y] = await evaluate(`
    const button = ext._bubble._view._pill.${name};
    const [x, y] = button.get_transformed_position();
    globalThis.at = [x + button.width / 2, y + button.height / 2]; globalThis.at`);
  await clickPointer(x, y);
};

const tests = {
  "it waits when it is opened, and does not listen yet": async () => {
    await until(isResting, "the bubble");
    await sleep(500);
    assert.equal(live.seen.sounds, 0);
    assert.equal(await isShared(), false);
  },
  "the dock shows that it runs": async () => {
    await until(async () => (await icon())?.isRunning, "the icon");
    assert.deepEqual(await icon(), { isRunning: true, hasDot: true, isMapped: true });
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-dock.png`);
    // The model is told of windows only.
    assert.ok(!(await evaluate("imports.gi.Shell.AppSystem.get_default().get_running().every((app) => app.get_windows().length)")));
  },
  "its icon puts the bubble away and brings it back": async () => {
    await clickIcon();
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    await sleep(400);
    await clickIcon();
    await until(isResting, "the bubble");
  },
  "the microphone and the square turn listening on and off, and the bubble stays": async () => {
    live.replies["*"] = [finish("Duydum.")];
    await buttonAt("_microphone");
    await until(async () => (await bubble()) === "Duydum.", "the answer", 80);
    assert.ok(!live.seen.notes.some((note) => /dickdive/.test(note)), "it takes itself for an open application");
    // While nothing is done, Escape belongs to the applications.
    await until(() => evaluate("ext._stopKey._action === 0"), "Escape to be given back");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-listening.png`);
    await buttonAt("_stop");
    await until(isResting, "the bubble to rest");
    await until(async () => !(await isShared()), "the sharing sign to go");
    const { sounds } = live.seen;
    await sleep(400);
    assert.ok(live.seen.sounds - sounds < 2, "the microphone is still on");
    // The icon does not hide that somebody listens.
    await startListening();
    await icon();
    await clickIcon();
    await sleep(300);
    assert.ok(await evaluate("ext._bubble.isVisible"));
    await stopEverything();
  },
  "it dozes when nothing is said, and wakes up when somebody speaks": async ({ journal }) => {
    live.replies["*"] = [finish("Duydum.")];
    const { connections } = live.seen;
    await startListening();
    const started = performance.now();
    await until(isShared, "the sharing sign", 80);
    await until(async () => (await bubble()) === "Duydum.", "the answer", 80);
    await until(async () => !(await isShared()), "the screen to be left alone", 200);
    const dozed = Math.round((performance.now() - started) / 1000);
    assert.equal(await bubble(), "Dinliyorum");
    await sleep(300);
    // A fresh one, which knows what was done before.
    assert.ok(live.seen.connections > connections, "the model did not start afresh");
    assert.match(live.seen.notes.at(-1), /Sonuç: Duydum\./);
    const { pictures, sounds, requests: { length } } = live.seen;
    await sleep(1000);
    assert.equal(live.seen.pictures, pictures, "it still looks at the screen");
    assert.ok(live.seen.sounds - sounds > 10, "it does not hear any more");
    await until(() => live.seen.requests.length > length, "the next words", 120);
    await until(async () => (await bubble()) === "Duydum.", "the answer");
    // The real model waits until the person has finished, this one does not.
    await until(() => live.seen.pictures > pictures, "a look at the screen", 10);
    assert.ok(await isShared());
    await stopEverything();
    const log = readFileSync(join(journal, readdirSync(journal)[0], "log.txt"), "utf8");
    const [, awake] = log.match(/awake elapsed=(\S+)/);
    assert.ok(/^\d+(\.\d+)?ms$/.test(awake) && parseFloat(awake) < 500, `it took ${awake} to wake up`);
    return `after ${dozed} s, awake in ${Math.round(parseFloat(awake))} ms`;
  },
  "nobody is listened to behind a locked screen": async () => {
    await startListening();
    const { sounds } = live.seen;
    await until(() => live.seen.sounds > sounds, "the first sound", 80);
    await evaluate("ext.disable();");
    await sleep(300);
    const before = live.seen.sounds;
    await sleep(500);
    assert.ok(live.seen.sounds - before < 2, "the microphone is still on");
    await evaluate("ext.enable();");
    await until(isResting, "the bubble");
    await until(async () => (await icon())?.isRunning, "the icon");
  },
  "it is quit from the dock": async ({ coreExited }) => {
    const items = await evaluate(`
      dockIcon.popupMenu();
      dockIcon._menu._getMenuItems().filter((item) => item.actor.visible).map((item) => item.label?.text ?? '')`);
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-menu.png`);
    assert.ok(!items.some((label) => /New Window|Yeni Pencere/.test(label)), items.join(", "));
    await evaluate("dockIcon._menu._quitMenuItem.activate(imports.gi.Clutter.get_current_event());");
    await coreExited;
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    await until(async () => (await icon()) === null, "the icon to go");
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
