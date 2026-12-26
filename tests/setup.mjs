// Somebody new: from the unpacked download to the bubble, on a home folder with
// nothing in it. Set SCREENSHOT=/some/prefix to see every page.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { runTests, until } from "./support/runner.mjs";
import { evaluate, isResting, press, screenshot } from "./support/shell.mjs";

const root = resolve(import.meta.dirname, "..");
const home = mkdtempSync(join(tmpdir(), "dickdive-home-"));
const config = join(home, ".config");
const data = join(home, ".local/share");
const binary = join(home, ".local/bin/dickdive");
const KEY = "AIza-right-key";

/** Both services: the right key opens them, everything else is refused. */
const asked = [];
const services = createServer(({ url, headers }, response) => {
  asked.push(url);
  const key = headers["x-goog-api-key"] ?? headers.authorization?.replace("Bearer ", "");
  response.writeHead(key === KEY ? 200 : 400).end("{}");
}).listen(0, "127.0.0.1");
await new Promise((ready) => services.once("listening", ready));
const address = `http://127.0.0.1:${services.address().port}`;

const bare = { ...process.env, HOME: home, XDG_CONFIG_HOME: config, XDG_DATA_HOME: data, XDG_STATE_HOME: join(home, ".local/state"), PATH: `${home}/fake:${process.env.PATH}` };
const env = { ...bare, DICKDIVE_MODEL_URL: address, DICKDIVE_JUDGE_URL: address };
const status = () => JSON.parse(execFileSync(binary, ["setup", "status"], { env }));

const WINDOW = "global.display.list_all_windows().find((w) => w.title === 'dickdive kurulumu')";
const isOpen = () => evaluate(`!!${WINDOW}`);
const shot = async (name) => {
  if (!process.env.SCREENSHOT) return;
  await evaluate("Main.messageTray.getSources().forEach((source) => source.destroy());");
  await sleep(500);
  await screenshot(`${process.env.SCREENSHOT}-${name}.png`);
};
/** The main button is the one that Enter presses. */
const goOn = async () => {
  await sleep(600);
  await evaluate(`Main.activateWindow(${WINDOW});`);
  await press("Return");
};
const paste = async (text) => {
  await sleep(600);
  await evaluate(`imports.gi.St.Clipboard.get_default().set_text(imports.gi.St.ClipboardType.CLIPBOARD, ${JSON.stringify(text)});`);
  await press("Control_L", "a");
  await press("Control_L", "v");
  await sleep(200);
};
/** Does something until it has worked. The window may still be on its way. */
const insist = async (work, hasWorked, what) => {
  for (let attempt = 0; attempt < 5; attempt++) {
    await work();
    if (await until(hasWorked, what, 20).catch(() => false)) return;
  }
  throw new Error(`Timed out waiting for ${what}`);
};
const enter = (key) => async () => {
  await paste(key);
  await goOn();
};
let host;

const tests = {
  "the download installs without a compiler": async () => {
    const download = join(home, "download");
    for (const folder of ["browser-extension", "shell-extension", "setup", "desktop", "scripts"]) {
      cpSync(join(root, folder), join(download, folder), { recursive: true });
    }
    mkdirSync(join(download, "bin"));
    for (const name of ["dickdive", "dickdive-voice"]) cpSync(join(root, "target/debug", name), join(download, "bin", name));
    execFileSync("ln", ["-s", "scripts/install.sh", join(download, "install.sh")]);
    const said = execFileSync(join(download, "install.sh"), { env, cwd: home }).toString();
    assert.match(said, /kurulum penceresi açılıyor/);
    // Nothing may lead back into the folder that was downloaded.
    rmSync(download, { recursive: true });
    await until(isOpen, "the window", 80);
    assert.ok(existsSync(join(data, "dickdive/brave/manifest.json")));
    assert.match(readFileSync(join(data, "applications/io.github.tibetmdk.Dickdive.desktop"), "utf8"), new RegExp(`Exec=${binary} setup`));
    const { gemini, jev, browser, dictation, desktop, running } = status();
    assert.deepEqual({ gemini, jev, browser, dictation, desktop, running }, { gemini: false, jev: false, browser: false, dictation: false, desktop: "ready", running: false });
    await shot("1-welcome");
  },
  "a wrong key is not kept": async () => {
    await goOn();
    await sleep(500);
    await shot("2-gemini");
    await insist(enter("AIza-wrong-key"), () => asked.some((url) => /\/models\/gemini/.test(url)), "the key to be tried");
    await shot("3-wrong");
    assert.equal(existsSync(join(config, "dickdive/gemini.key")), false);
  },
  "the right key is kept, and only for this person": async () => {
    const file = join(config, "dickdive/gemini.key");
    await insist(enter(` ${KEY}\n`), () => existsSync(file), "the key to be kept");
    assert.equal(readFileSync(file, "utf8").trim(), KEY);
    assert.equal(statSync(file).mode & 0o777, 0o600);
    await sleep(500);
    await shot("4-jev");
    await insist(enter(KEY), () => existsSync(join(config, "dickdive/jev.key")), "the second key");
    assert.ok(asked.includes("/v1/models"));
  },
  "the extension of Brave is noticed as soon as it is there": async () => {
    await sleep(500);
    await shot("5-brave");
    assert.equal(status().browser, false);
    // Brave starts this program.
    host = spawn(binary, ["browser-host"], { env, stdio: ["pipe", "ignore", "ignore"] });
    await until(() => status().browser, "the extension");
    await sleep(2000);
    await shot("6-connected");
  },
  "it ends with the bubble": async () => {
    // With these there is nothing to download.
    for (const name of ["whisper.bin", "voice-detector.bin"]) {
      mkdirSync(join(data, "dickdive/models"), { recursive: true });
      writeFileSync(join(data, "dickdive/models", name), "");
    }
    await until(() => status().dictation, "the models to be noticed");
    await sleep(2000);
    await insist(goOn, async () => !(await isOpen()), "the window to go");
    await until(isResting, "the bubble", 80);
    assert.equal(status().running, true);
    await shot("9-bubble");
    execFileSync(binary, ["ask", "çık"], { env });
  },
  "whoever has no key yet gets the setup instead of nothing": async () => {
    rmSync(join(config, "dickdive/gemini.key"));
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    execFileSync(binary, ["run"], { env: bare });
    await until(isOpen, "the window", 80);
    assert.equal(status().running, false);
    await evaluate(`${WINDOW}.delete(0);`);
    await until(async () => !(await isOpen()), "the window to go");
  },
  "it can be taken off again, and leaves the keys": async () => {
    host.kill();
    const said = execFileSync(join(root, "scripts/uninstall.sh"), { env, stdio: ["ignore", "pipe", "ignore"] }).toString();
    assert.match(said, /Anahtarların duruyor/);
    assert.equal(existsSync(binary), false);
    assert.equal(existsSync(join(data, "dickdive/setup")), false);
    assert.ok(existsSync(join(config, "dickdive/jev.key")));
  },
};

const passed = await runTests(tests).finally(() => {
  host?.kill();
  services.close();
  rmSync(home, { recursive: true, force: true, maxRetries: 5 });
});
process.exit(passed ? 0 : 1);
