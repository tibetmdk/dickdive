// Stands in for the model that watches the screen. It cannot see, so tests tell
// it where things are.
import { startSocketServer } from "./web-socket.mjs";

/**
 * `replies` maps a request to steps, which are done one after another. A step
 * is a call, a list of calls made at once, or null for ending the turn without
 * a word. Speech counts as the request "*" once it gets loud. `say` makes the
 * model hear further words, and `act` makes it do something out of turn.
 */
export async function startFakeLive(replies) {
  const seen = { requests: [], outcomes: [], pictures: 0, picture: null, sounds: 0, notes: [], glimpses: [], blind: [], inPicture: null, key: null, setup: null, connections: 0 };
  // How long the model thinks before each step, and how long it takes to connect.
  const handle = { delay: 0, opening: 0 };
  let say;
  let act;
  let drop;
  let calls = 0;

  const server = await startSocketServer(({ headers, send, close }) => {
    seen.connections++;
    drop = close;
    say = (text) => send({ serverContent: { inputTranscription: { text } } });
    act = (call) => send({ toolCall: { functionCalls: [{ id: `extra-${++calls}`, ...call }] } });
    seen.key = headers["x-goog-api-key"];
    let steps = [];
    let hasHeard = false;

    function goOn() {
      const step = steps.shift();
      if (step === null) return send({ serverContent: { turnComplete: true } });
      if (step === undefined) return;
      if (step.aloud) return send({ serverContent: { outputTranscription: { text: step.aloud }, turnComplete: true } });
      const functionCalls = [step].flat().map((call) => ({ id: `call-${++calls}`, ...call }));
      setTimeout(() => {
        send({ toolCall: { functionCalls } });
        // Like the real one, which ends its turn a little after its call.
        setTimeout(() => send({ serverContent: { turnComplete: true } }), 60);
      }, handle.delay);
    }

    function start(request) {
      seen.requests.push(request);
      steps = [...(replies[request] ?? steps)];
      goOn();
    }

    return ({ setup, clientContent, realtimeInput, toolResponse }) => {
      if (setup) {
        if (handle.refusal) return close(handle.refusal);
        seen.setup = setup;
        return setTimeout(() => send({ setupComplete: {} }), handle.opening);
      }
      if (clientContent) {
        const { parts } = clientContent.turns[0];
        // Something to know, not something to do.
        if (!clientContent.turnComplete) {
          if (parts[1]?.inlineData) seen.glimpses.push(parts[1].inlineData.data);
          return seen.notes.push(parts[0].text);
        }
        // Whatever it was about to say comes to an end.
        send({ serverContent: { interrupted: true } });
        const [request, note] = parts.filter((part) => part.text).map((part) => part.text);
        seen.inPicture = note;
        const picture = parts.find((part) => part.inlineData)?.inlineData.data;
        if (picture) {
          seen.pictures++;
          seen.picture = picture;
        } else seen.blind.push(request);
        return start(request);
      }
      if (realtimeInput?.video) seen.pictures++;
      if (realtimeInput?.audio) {
        seen.sounds++;
        seen.firstSound ??= Buffer.from(realtimeInput.audio.data, "base64");
        if (hasHeard || !isLoud(realtimeInput.audio.data)) return;
        hasHeard = true;
        say("Duyulan söz");
        return start("*");
      }
      // The next step comes once the picture of this one is there.
      for (const { name, response } of toolResponse?.functionResponses ?? []) {
        seen.outcomes.push({ name, ...response });
      }
    };
  });
  return Object.assign(handle, server, { replies, seen, say: (text) => say(text), act: (call) => act(call), drop: () => drop() });
}

function isLoud(data) {
  const samples = Buffer.from(data, "base64");
  for (let i = 0; i + 1 < samples.length; i += 2) if (Math.abs(samples.readInt16LE(i)) > 3000) return true;
  return false;
}

const call = (name, args) => ({ name, args });
/** Places are fractions of the screen. */
/** Several fields of a page, by their names. */
export const fillForm = (fields) =>
  call("fill_form", { fields: Object.entries(fields).map(([what, text]) => ({ what, text })) });
/** Only said, without calling anything. */
export const aloud = (text) => ({ aloud: text });
export const click = ({ x, y }, what, effect) =>
  call("click", { x: Math.round(x * 1000), y: Math.round(y * 1000), what, effect });
/** A target too small to hit by guessing. */
export const clickSmall = (place, what) => {
  const { args } = click(place, what);
  return call("click", { ...args, small: true });
};
/** Where the target is in the enlarged picture. */
export const aim = ({ x, y }) => call("aim", { x: Math.round(x * 1000), y: Math.round(y * 1000) });
export const setSlider = ({ x, y }, what, percent) =>
  call("set_slider", { x: Math.round(x * 1000), y: Math.round(y * 1000), what, percent });
export const setSystem = (setting, value) => call("set_system", { setting, value });
export const setMedia = (action, args) => call("set_media", { action, ...args });
export const write = (text) => call("type_text", { text });
/** Clicks into a field first. `more` may have `replace` and `enter`. */
export const writeInto = ({ x, y }, what, text, more) =>
  call("type_text", { text, x: Math.round(x * 1000), y: Math.round(y * 1000), what, ...more });
export const press = (keys, effect) => call("press_keys", { keys, effect });
export const openApp = (name) => call("open_app", { name });
/** `to` is main, left, right or other. */
export const moveApp = (name, to) => call("move_app", { name, to });
/** `which` is all, front, main, left or right. */
export const closeApp = (name, which) => call("close_app", { name, which });
export const findOnPage = (words) => call("find_on_page", { words });
export const scroll = ({ x, y }, direction, steps) => call("scroll", { x: Math.round(x * 1000), y: Math.round(y * 1000), direction, steps });
const inThousandths = (sides) => Object.fromEntries(Object.entries(sides).map(([side, at]) => [side, Math.round(at * 1000)]));
/** `sides` are left, top, right and bottom. */
export const showFrame = (sides, what, note) => call("show_frame", { ...inThousandths(sides), what, note });
/** `parts` maps names to SVG paths on a square of 1000. */
export const sketch = (sides, what, parts) =>
  call("sketch", { ...inThousandths(sides), what, parts: Object.entries(parts).map(([name, path]) => ({ name, path })) });
/** `to` is main, left, right or other. */
export const otherScreen = (to) => call("other_screen", { to });
export const finish = (answer) => call("finish", { answer });
