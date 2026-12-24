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

  /** Connects to the first target of a type, such as the page. */
  async function attach(type) {
    const { targetInfos } = await send("Target.getTargets");
    const { targetId } = targetInfos.find((target) => target.type === type);
    const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
    return {
      navigate: (url) => send("Page.navigate", { url }, sessionId),
      setCookie: (cookie) => send("Network.setCookie", { path: "/", secure: true, ...cookie }, sessionId),
      async evaluate(expression) {
        const options = { expression, awaitPromise: true, returnByValue: true };
        return (await send("Runtime.evaluate", options, sessionId)).result.value;
      },
    };
  }

  return {
    send,
    attach,
    titles: async () => (await send("Target.getTargets")).targetInfos.map((target) => target.title),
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
