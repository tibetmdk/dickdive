// Stands in for the Gemini API, so tests need no network, key or luck.
import { createServer } from "node:http";
import { once } from "node:events";
import { setTimeout as sleep } from "node:timers/promises";

/**
 * `replies` maps a request to the parts the model streams back, or to an HTTP
 * status. A part may be a function of the element list, to look up a number.
 * The request "*" stands for any other.
 * `turns` gives a different reply each time the model is asked again.
 */
export async function startFakeModel(replies) {
  const seen = [];
  const server = createServer(async (request, response) => {
    if (request.method === "GET") return response.end("{}");

    const { contents } = JSON.parse(Buffer.concat(await request.toArray()).toString());
    const { parts } = contents[0];
    const message = parts.find((part) => part.text).text;
    const hasImage = parts.some((part) => part.inlineData?.data.length > 1000);
    seen.push({ model: request.url.match(/models\/([^:]+)/)[1], message, hasImage });

    let reply = replies[message.split("İSTEK: ").at(-1)] ?? replies["*"];
    if (reply.turns) reply = reply.turns.shift();
    if (reply.slowFor && seen.at(-1).model.includes(reply.slowFor)) await sleep(4000);
    reply = reply.parts ?? reply;
    if (typeof reply === "number") return response.writeHead(reply).end("{}");
    if (reply.quota) return response.writeHead(429).end(JSON.stringify({ quotaId: reply.quota }));
    for (const part of reply) {
      const content = { parts: [typeof part === "function" ? part(message) : part] };
      response.write(`data: ${JSON.stringify({ candidates: [{ content }] })}\r\n\r\n`);
      await sleep(20);
    }
    response.end();
  }).listen(0, "127.0.0.1");
  await once(server, "listening");
  return { replies, url: `http://127.0.0.1:${server.address().port}`, seen, close: () => server.close() };
}

const refOf = (message, name) => Number(message.match(new RegExp(`^(\\d+) \\S+ ${name}( \\((ekran dışı|gizli)\\))?$`, "m"))?.[1] ?? 0);

const call = (name, args) => ({ functionCall: { name, args } });
const left = (done) => (done ? "" : "devamı var");
const onElement = (name, element, args) => (message) =>
  call(name, { ref: refOf(message, element), ...args });

export const turns = (...replies) => ({ turns: replies });
/** Answers late when the named model is asked, and at once for any other. */
export const slowly = (slowFor, ...parts) => ({ slowFor, parts });
export const say = (text) => ({ text });
export const click = (element, done = true) => onElement("click", element, { remaining: left(done) });
export const highlight = (element, note) => onElement("highlight", element, { note, remaining: "" });
export const type = (element, text, { submit = false, done = true } = {}) =>
  onElement("type", element, { text, submit, remaining: left(done) });
export const open = (url, done = true) => call("open", { url, remaining: left(done) });
export const scroll = (down, done = true) => call("scroll", { down, remaining: left(done) });
export const look = () => call("look", { remaining: left(false) });
/** Places are fractions of the page, as opposed to what the model sends. */
export const clickAt = (x, y, what) =>
  call("click_at", { point: [Math.round(y * 1000), Math.round(x * 1000)], what, remaining: "" });
export const back = () => call("back", { remaining: "" });
