// Stands in for the model that watches the screen. It cannot see, so tests tell
// it where things are.
import { startSocketServer } from "./web-socket.mjs";

/**
 * `replies` maps a request to steps, which are done one after another. A step
 * is a call, a list of calls made at once, or null for ending the turn without
 * a word. Speech counts as the request "*" once it gets loud.
 */
export async function startFakeLive(replies) {
  const seen = { requests: [], outcomes: [], pictures: 0, sounds: 0, connections: 0, key: null };
  let calls = 0;

  const server = await startSocketServer(({ headers, send }) => {
    seen.connections++;
    seen.key = headers["x-goog-api-key"];
    let steps = [];
    let open = 0;
    let hasHeard = false;

    function goOn() {
      const step = steps.shift();
      if (step === null) return send({ serverContent: { turnComplete: true } });
      if (step === undefined) return;
      const functionCalls = [step].flat().map((call) => ({ id: `call-${++calls}`, ...call }));
      open = functionCalls.length;
      send({ toolCall: { functionCalls } });
    }

    function start(request) {
      seen.requests.push(request);
      steps = [...(replies[request] ?? steps)];
      goOn();
    }

    return ({ setup, clientContent, realtimeInput, toolResponse }) => {
      if (setup) return send({ setupComplete: {} });
      if (clientContent) {
        const { parts } = clientContent.turns[0];
        if (parts.some((part) => part.inlineData)) seen.pictures++;
        return start(parts.find((part) => part.text).text);
      }
      if (realtimeInput?.video) seen.pictures++;
      if (realtimeInput?.audio) {
        seen.sounds++;
        if (hasHeard || !isLoud(realtimeInput.audio.data)) return;
        hasHeard = true;
        send({ serverContent: { inputTranscription: { text: "Duyulan söz" } } });
        return start("*");
      }
      for (const { name, response, parts } of toolResponse?.functionResponses ?? []) {
        seen.outcomes.push({ name, ...response, hasPicture: Boolean(parts?.length) });
        if (--open === 0) goOn();
      }
    };
  });
  return { ...server, replies, seen };
}

function isLoud(data) {
  const samples = Buffer.from(data, "base64");
  for (let i = 0; i + 1 < samples.length; i += 2) if (Math.abs(samples.readInt16LE(i)) > 3000) return true;
  return false;
}

const call = (name, args) => ({ name, args });
/** Places are fractions of the screen. */
export const click = ({ x, y }, what) =>
  call("click", { x: Math.round(x * 1000), y: Math.round(y * 1000), what });
export const write = (text) => call("type_text", { text });
export const press = (keys, effect) => call("press_keys", { keys, effect });
export const openApp = (name) => call("open_app", { name });
export const finish = (answer) => call("finish", { answer });
