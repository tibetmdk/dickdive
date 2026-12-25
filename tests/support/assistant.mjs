// Starts the core and a throwaway Brave showing the fixture page.
import { execFile, execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { homedir, tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { promisify } from "node:util";

import { startBrave } from "./brave.mjs";
import { until } from "./runner.mjs";

const root = resolve(import.meta.dirname, "../..");
const binary = join(root, "target/debug/dickdive");

const hasElements = (list) => /^(link|button) /m.test(list);

/**
 * `model` is the address of a stand-in for Gemini and `codex` the path of one
 * for Codex. Without `model` the real ones are used, with the person's own
 * accounts; ONLY=gemini or ONLY=codex then leaves the other one out.
 * `live` is the address of a stand-in for the model that watches the screen,
 * or "real". Without it the screen is not watched. `judge` is that of a stand-in
 * for the judge.
 */
export async function startAssistant({ braveArgs, model, codex, live, judge, fixtureFile = "fixture.html", isReady = hasElements }) {
  const work = mkdtempSync(join(tmpdir(), "dickdive-test-"));
  const config = join(work, "config");
  const env = { ...process.env, XDG_RUNTIME_DIR: work, XDG_CONFIG_HOME: config, XDG_STATE_HOME: join(work, "state") };
  // The speech models are large, so the installed ones are used.
  env.XDG_DATA_HOME = join(homedir(), ".local/share");
  const only = process.env.ONLY;
  if (model || only !== "codex") {
    const isReal = live ? live === "real" : !model;
    const key = !isReal ? "test-key" : readFileSync(join(homedir(), ".config/dickdive/gemini.key"));
    mkdirSync(join(config, "dickdive"), { recursive: true });
    writeFileSync(join(config, "dickdive/gemini.key"), key, { mode: 0o600 });
  }
  if (judge) {
    writeFileSync(join(config, "dickdive/jev.key"), "test-key", { mode: 0o600 });
    env.DICKDIVE_JUDGE_URL = judge;
  }
  if (codex) env.DICKDIVE_CODEX = codex;
  else if (model || only === "gemini") env.DICKDIVE_CODEX = "/nonexistent";
  // An address nobody listens at keeps the older way out of the way.
  env.DICKDIVE_MODEL_URL = model ?? (live ? "http://127.0.0.1:9" : "");
  if (!env.DICKDIVE_MODEL_URL) delete env.DICKDIVE_MODEL_URL;
  if (live) {
    env.DICKDIVE_LIVE_URL = live === "real" ? "wss://generativelanguage.googleapis.com" : live;
    env.PIPEWIRE_RUNTIME_DIR = process.env.XDG_RUNTIME_DIR;
  }

  // Brave looks for native messaging hosts here even when the profile is elsewhere.
  const braveConfig = join(config, "BraveSoftware/Brave-Browser");
  execFileSync(join(root, "scripts/browser-host-manifest.sh"), [binary, braveConfig]);

  const server = createServer((request, response) => {
    const name = basename(new URL(request.url, "http://localhost").pathname) || fixtureFile;
    const file = join(import.meta.dirname, name);
    if (!name.endsWith(".html") || !existsSync(file)) return response.writeHead(404).end();
    response.setHeader("content-type", "text/html; charset=utf-8");
    response.end(readFileSync(file));
  }).listen(0, "127.0.0.1");
  const core = spawn(binary, ["run"], { env, stdio: ["ignore", "ignore", process.env.DEBUG ? "inherit" : "ignore"] });
  const coreExited = once(core, "exit");
  const brave = await startBrave({ profile: join(work, "profile"), env, args: braveArgs });

  const ask = async (text) =>
    (await promisify(execFile)(binary, ["ask", text], { env })).stdout.trim();

  async function close() {
    await brave.close();
    core.kill();
    server.close();
    rmSync(work, { recursive: true, force: true, maxRetries: 5 });
  }

  try {
    await brave.send("Extensions.loadUnpacked", { path: join(root, "browser-extension") });
    const page = await brave.attach("page");
    const address = `http://127.0.0.1:${server.address().port}/`;
    await page.navigate(address);
    await until(async () => isReady(await ask("listele")), "the extension to connect");
    return { ask, page, address, journal: join(work, "state/dickdive/journal"), coreExited, titles: brave.titles, worker: () => brave.attach("service_worker"), close };
  } catch (error) {
    await close();
    throw error;
  }
}
