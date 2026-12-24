#!/usr/bin/env node
// Stands in for `codex app-server`. Answers every question the same way, and
// writes down what it was asked in the file named by FAKE_CODEX_LOG.
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";

const send = (message) => process.stdout.write(`${JSON.stringify(message)}\n`);
let threads = 0;

createInterface({ input: process.stdin }).on("line", (line) => {
  const { id, method, params } = JSON.parse(line);
  appendFileSync(process.env.FAKE_CODEX_LOG, `${JSON.stringify({ method, params, args: process.argv.slice(2) })}\n`);
  if (method === "initialize") send({ id, result: {} });
  if (method === "thread/start") send({ id, result: { thread: { id: `thread-${++threads}` } } });
  if (method === "turn/interrupt") send({ id, result: {} });
  if (method !== "turn/start") return;

  const { threadId, input } = params;
  send({ id, result: { turn: { id: "turn" } } });
  // Whatever this asks for has to be declined, without disturbing the answer.
  send({ id: 900, method: "item/commandExecution/requestApproval", params: { threadId } });
  const { text } = input.at(-1);
  const login = text.match(/^(\d+) button Giriş yap$/m)?.[1];
  const answer = text.endsWith("konuş")
    ? ["Ben ", "Codex."]
    : [`{"name":"click","args":{"ref":${login},`, `"remaining":""}}\n`];
  for (const delta of answer) send({ method: "item/agentMessage/delta", params: { threadId, delta } });
  send({ method: "turn/completed", params: { threadId, turn: { status: "completed" } } });
});
