#!/usr/bin/env node
// Plays speech.wav as if somebody were talking into the microphone, at the
// speed of speech, and is silent afterwards. PCM16=1 gives whole numbers instead
// of fractions. SPEAK_AGAIN is the number of seconds after which the same is said
// once more, again and again.
import { readFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";

const HEADER = 44;
const RATE = 16000;
const CHUNK = RATE / 20;

const file = readFileSync(new URL("speech.wav", import.meta.url)).subarray(HEADER);
const spoken = process.env.FAKE_SILENCE ? [] : new Int16Array(file.buffer.slice(file.byteOffset, file.byteOffset + file.length));
const again = RATE * Number(process.env.SPEAK_AGAIN ?? 0);
const started = performance.now();
process.stdout.on("error", () => process.exit());

for (let at = 0; ; at += CHUNK) {
  const from = again ? at % again : at;
  const chunk = process.env.PCM16
    ? Int16Array.from({ length: CHUNK }, (_, i) => spoken[from + i] ?? 0)
    : Float32Array.from({ length: CHUNK }, (_, i) => (spoken[from + i] ?? 0) / 32768);
  process.stdout.write(Buffer.from(chunk.buffer));
  await sleep(started + ((at + CHUNK) / RATE) * 1000 - performance.now());
}
