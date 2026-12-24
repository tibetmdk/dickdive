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

/**
 * `model` is the address of a stand-in model. Without it the real one is used,
 * with the person's own key.
 */
export async function startAssistant({ braveArgs, model, fixtureFile = "fixture.html" }) {
  const work = mkdtempSync(join(tmpdir(), "dickdive-test-"));
  const config = join(work, "config");
  const env = { ...process.env, XDG_RUNTIME_DIR: work, XDG_CONFIG_HOME: config };
  const key = model ? "test-key" : readFileSync(join(homedir(), ".config/dickdive/gemini.key"));
  mkdirSync(join(config, "dickdive"), { recursive: true });
  writeFileSync(join(config, "dickdive/gemini.key"), key, { mode: 0o600 });
  if (model) env.DICKDIVE_MODEL_URL = model;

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
    const connected = async () => /^(link|button) /m.test(await ask("listele"));
    await until(connected, "the extension to connect");
    return { ask, page, address, coreExited, titles: brave.titles, worker: () => brave.attach("service_worker"), close };
  } catch (error) {
    await close();
    throw error;
  }
}
