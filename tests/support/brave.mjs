// Starts a throwaway Brave with the extension and drives it over a pipe.
import { spawn } from "node:child_process";
import { once } from "node:events";

export async function startBrave({ profile, env, args = [] }) {
  const child = spawn(
    "brave-browser",
    [
      `--user-data-dir=${profile}`,
      "--remote-debugging-pipe",
      "--enable-unsafe-extension-debugging",
      "--no-first-run",
      "--mute-audio",
      ...args,
      "about:blank",
    ],
    { env, stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"] },
  );
  const send = commandPipe(child.stdio[3], child.stdio[4]);
  return {
    send,
    async close() {
      await Promise.all([once(child, "exit"), send("Browser.close").catch(() => {})]);
    },
  };
}

function commandPipe(input, output) {
  const pending = new Map();
  let nextId = 1;
  let buffer = "";

  output.setEncoding("utf8").on("data", (chunk) => {
    const messages = (buffer + chunk).split("\0");
    buffer = messages.pop();
    for (const { id, result, error } of messages.map((text) => JSON.parse(text))) {
      if (!pending.has(id)) continue;
      const { resolve, reject } = pending.get(id);
      pending.delete(id);
      error ? reject(new Error(error.message)) : resolve(result);
    }
  });

  return (method, params = {}, sessionId) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, { resolve, reject });
      input.write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    });
}
