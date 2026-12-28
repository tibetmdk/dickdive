// Whether what has a value of its own gets the right one: dialogs and sliders of
// applications, the settings of the computer, and what plays in Brave.
import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { delimiter, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { promisify } from "node:util";

import { startAssistant } from "./support/assistant.mjs";
import { click, findOnPage, finish, setMedia, setSlider, setSystem, startFakeLive } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, press, screenshot, startListening, stopEverything } from "./support/shell.mjs";

const [WIDTH, HEIGHT] = [1280, 720];
const onScreen = (x, y) => ({ x: x / WIDTH, y: y / HEIGHT });
const lastOutcome = () => live.seen.outcomes.at(-2);
const title = (page) => page.evaluate("document.title");
const volume = async () => (await promisify(execFile)("wpctl", ["get-volume", "@DEFAULT_AUDIO_SINK@"])).stdout.trim();

// Stands before the real one, and puts headphones on the person.
const shims = join(process.env.XDG_RUNTIME_DIR, "shims");
const headphones = join(shims, "headphones");
mkdirSync(shims);
writeFileSync(join(shims, "pw-dump"), `#!/bin/sh
[ -e "${headphones}" ] && exec cat "${headphones}"
PATH=\${PATH#*:} exec pw-dump "$@"
`, { mode: 0o755 });
process.env.PATH = `${shims}${delimiter}${process.env.PATH}`;
process.env.DICKDIVE_LIVE_MICROPHONE = new URL("support/fake-microphone.mjs", import.meta.url).pathname;
process.env.PCM16 = "1";
const HEADPHONES = JSON.stringify([
  { id: 1, metadata: [{ key: "default.audio.sink", value: { name: "airpods" } }] },
  { id: 2, info: { props: { "media.class": "Audio/Sink", "node.name": "airpods", "device.id": 3, "card.profile.device": 1 } } },
  { id: 3, info: { props: {}, params: { Route: [{ direction: "Output", device: 1, info: [1, "port.type", "headphones"] }] } } },
]);

/** Starts a dialog and waits for its window. Returns the window's place and what it says in the end. */
async function openDialog(...args) {
  const dialog = spawn("zenity", args, { env: { ...process.env, GSK_RENDERER: "cairo" }, stdio: ["ignore", "pipe", "ignore"] });
  let output = "";
  dialog.stdout.on("data", (data) => (output += data));
  const ended = once(dialog, "exit").then(([code]) => ({ code, output: output.trim() }));
  const area = await until(() => evaluate(`
    const w = global.display.focus_window;
    const f = w?.get_wm_class() === "zenity" ? w.get_frame_rect() : null;
    globalThis.area = f && [f.x, f.y, f.width, f.height]; globalThis.area`), "the dialog");
  await sleep(400);
  return { area, ended };
}

const tests = {
  "a click in an application finds its button": async ({ ask }) => {
    const { area: [x, y, width, height], ended } = await openDialog(
      "--question", "--text=Deneme", "--ok-label=Kaydet", "--cancel-label=Vazgeç", "--width=360");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-dialog.png`);
    // On the left button, but near the right one that is meant.
    const place = onScreen(x + width / 2 - 12, y + height - 45);
    live.replies["kaydet"] = [click(place, "Kaydet düğmesi"), finish("Kaydettim.")];
    await ask("kaydet");
    assert.equal((await ended).code, 0);
  },
  "a slider in an application goes to its value": async ({ ask }) => {
    const { area: [x, y, width], ended } = await openDialog("--scale", "--text=Parlaklık", "--value=30", "--ok-label=Tamam");
    const [middle, line] = [x + width / 2, y + 127];
    live.replies["parlaklık"] = [setSlider(onScreen(middle + 80, line + 20), "Parlaklık", 100), finish("Oldu.")];
    await ask("parlaklık");
    assert.equal(lastOutcome().done, "çubuk şimdi %100");
    await press("Tab");
    live.replies["tamam de"] = [click(onScreen(x + width - 60, y + 190), "Tamam"), finish("Oldu.")];
    await ask("tamam de");
    assert.deepEqual(await ended, { code: 0, output: "100" });
  },
  "system settings need no mouse": async ({ ask }) => {
    const set = async (request, setting, value) => {
      live.replies[request] = [setSystem(setting, value), finish("Tamam.")];
      await ask(request);
      return lastOutcome();
    };
    const setVolume = (value) => set("bilgisayarın sesini ayarla", "volume", value);
    assert.equal((await setVolume("40")).done, "Ses: %40");
    assert.equal((await setVolume("-15")).done, "Ses: %25");
    assert.equal((await setVolume("off")).done, "Ses: %25, kapalı");
    assert.equal((await setVolume("100")).done, "Ses: %100");
    assert.equal((await setVolume("+20")).done, "Ses: %100");
    assert.equal(await volume(), "Volume: 1.00");
    assert.equal((await set("karanlık modu aç", "dark_mode", "on")).done, "Karanlık mod: açık");
    assert.equal((await set("karanlık modu kapat", "dark_mode", "off")).done, "Karanlık mod: kapalı");
    assert.match((await set("karanlık modu ayarla", "dark_mode", "50")).error, /on ya da off/);
    // Nothing else is changed instead of what cannot be done.
    assert.match((await set("parlaklığı artır", "night_light", "on")).error, /“Gece ışığı” ayarını istemedi/);
  },
  "a video is controlled from another tab, and the computer left alone": async ({ ask }) => {
    const worker = await assistant.worker();
    const inMusic = (code) => worker.evaluate(`chrome.tabs.query({ title: "Müzik" }).then(([{ id }]) =>
      chrome.scripting.executeScript({ target: { tabId: id }, func: () => { const audio = document.querySelector("audio"); return ${code}; } })).then(([{ result }]) => result)`);
    await worker.evaluate(`chrome.tabs.create({ url: "${assistant.address}music.html", active: false }).then(() => 0)`);
    await until(() => inMusic("!audio.paused").catch(() => false), "the music");
    const before = await volume();
    const request = "müzik sekmesinin sesini kapat";
    live.replies[request] = [setSystem("volume", "0"), setMedia("mute", { tab: "Müzik" }), finish("Kapattım.")];
    await ask(request);
    assert.match(live.seen.outcomes.at(-3).error, /bilgisayarın sesini istemedi/);
    assert.equal(lastOutcome().done, "“Müzik” çalıyor, sessiz");
    assert.equal(await volume(), before);
    assert.equal(await inMusic("audio.muted"), true);
    live.replies["yarıya getir"] = [setMedia("volume", { percent: 50 }), finish("Tamam.")];
    await ask("yarıya getir");
    assert.equal(lastOutcome().done, "“Müzik” çalıyor, sesi %50");
    live.replies["olmayan"] = [setMedia("pause", { tab: "Olmayan" }), finish("Yok.")];
    await ask("olmayan");
    assert.match(lastOutcome().error, /adında bir sekme yok/);
    await worker.evaluate(`chrome.tabs.query({ title: "Müzik" }).then(([{ id }]) => chrome.tabs.remove(id)).then(() => 0)`);
  },
  "what plays goes on while the person speaks, when they wear headphones": async () => {
    const worker = await assistant.worker();
    const isMuted = () => worker.evaluate(`chrome.tabs.query({ title: "Müzik" }).then(([tab]) => tab.mutedInfo.muted)`);
    await worker.evaluate(`chrome.tabs.create({ url: "${assistant.address}music.html", active: false }).then(() => 0)`);
    await until(() => worker.evaluate(`chrome.tabs.query({ title: "Müzik" }).then((tabs) => tabs.length)`), "the music");
    // This Brave makes no sound at all, so it has to be told that one is heard.
    await worker.evaluate(`globalThis.realQuery = chrome.tabs.query.bind(chrome.tabs);
      chrome.tabs.query = ({ audible, ...rest }) => realQuery(audible ? { title: "Müzik", ...rest } : rest); 0`);
    // The microphone would hear a loudspeaker.
    await startListening();
    await until(isMuted, "the music to be silenced");
    await stopEverything();
    await until(async () => !(await isMuted()), "the music to go on");
    writeFileSync(headphones, HEADPHONES);
    try {
      const { sounds } = live.seen;
      await startListening();
      await until(() => live.seen.sounds > sounds + 20, "the microphone", 80);
      assert.equal(await isMuted(), false);
      await stopEverything();
      assert.equal(await isMuted(), false);
    } finally {
      rmSync(headphones);
      await worker.evaluate("chrome.tabs.query = realQuery; 0");
    }
    await worker.evaluate(`chrome.tabs.query({ title: "Müzik" }).then(([{ id }]) => chrome.tabs.remove(id)).then(() => 0)`);
  },
  "the volume slider of the desktop is told from the arrow beside it": async ({ ask }) => {
    await evaluate("Main.panel.statusArea.quickSettings.menu.open();");
    await sleep(600);
    const [x, y, width, height] = await until(() => evaluate(`
      const find = (a) => a.accessible_name === "Volume" && a.mapped ? a : a.get_children().map(find).find(Boolean);
      const slider = find(Main.panel.statusArea.quickSettings.menu.actor);
      const [left, top] = slider?.get_transformed_position() ?? [];
      globalThis.area = slider ? [left, top, slider.width, slider.height] : null; globalThis.area`), "the slider");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-volume.png`);
    // On the arrow, as it really happened.
    const place = onScreen(x + width + 22, y + height / 2);
    const reached = [];
    for (const percent of [30, 100, 65]) {
      live.replies["ses çubuğu"] = [setSlider(place, "ses çubuğu", percent), finish("Tamam.")];
      await ask("ses çubuğu");
      reached.push(Number((await volume()).split(" ")[1]) * 100);
      assert.ok(Math.abs(reached.at(-1) - percent) <= 3, `${reached.at(-1)} instead of ${percent}`);
    }
    await press("Escape");
    return `30, 100 and 65 became ${reached.join(", ")}`;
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
