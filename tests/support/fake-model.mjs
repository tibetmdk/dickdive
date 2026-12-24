// Stands in for the Gemini API, so tests need no network, key or luck.
import { createServer } from "node:http";
import { once } from "node:events";
import { setTimeout as sleep } from "node:timers/promises";

/**
 * `replies` maps a request to the parts the model streams back, or to an HTTP
 * status. A part may be a function of the element list, to look up a number.
 */
export async function startFakeModel(replies) {
  const seen = [];
  const server = createServer(async (request, response) => {
    if (request.method === "GET") return response.end("{}");

    const { contents } = JSON.parse(Buffer.concat(await request.toArray()).toString());
    const message = contents[0].parts[0].text;
    seen.push({ model: request.url.match(/models\/([^:]+)/)[1], message });

    const reply = replies[message.split("İSTEK: ")[1]];
    if (typeof reply === "number") return response.writeHead(reply).end("{}");
    for (const part of reply) {
      const content = { parts: [typeof part === "function" ? part(message) : part] };
      response.write(`data: ${JSON.stringify({ candidates: [{ content }] })}\r\n\r\n`);
      await sleep(20);
    }
    response.end();
  }).listen(0, "127.0.0.1");
  await once(server, "listening");
  return { url: `http://127.0.0.1:${server.address().port}`, seen, close: () => server.close() };
}

const refOf = (message, name) => Number(message.match(new RegExp(`^(\\d+) \\S+ ${name}$`, "m"))[1]);

export const say = (text) => ({ text });
export const click = (name) => (message) => ({
  functionCall: { name: "click", args: { ref: refOf(message, name) } },
});
export const highlight = (name, note) => (message) => ({
  functionCall: { name: "highlight", args: { ref: refOf(message, name), note } },
});
