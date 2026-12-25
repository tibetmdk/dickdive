// Looks inside the test shell and plays the part of the person using it.
import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { until } from "./runner.mjs";

const run = promisify(execFile);
const EXTENSION = "Main.extensionManager.lookup('dickdive@tibetmdk.github.io').stateObj";

async function call(path, method, ...args) {
  const { stdout } = await run("busctl", [
    `--address=${process.env.DBUS_SESSION_BUS_ADDRESS}`,
    "--json=short", "call", "org.gnome.Shell", path, ...method, ...args,
  ]);
  return JSON.parse(stdout).data;
}

/** Evaluates code in the shell; `ext` is the running extension. */
export async function evaluate(code) {
  const script = `{ const ext = ${EXTENSION}; ${code} }`;
  const [ok, result] = await call("/org/gnome/Shell", ["org.gnome.Shell", "Eval"], "s", script);
  if (!ok) throw new Error(`Shell: ${result}`);
  return result ? JSON.parse(result) : undefined;
}

const DEVICES = `
  const {Clutter} = imports.gi;
  const seat = Clutter.get_default_backend().get_default_seat();
  globalThis.testKeyboard ??= seat.create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
  globalThis.testPointer ??= seat.create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
  const now = () => imports.gi.GLib.get_monotonic_time();`;

/** Presses keys together, e.g. press("Control_L", "Alt_L", "y"). */
export function press(...names) {
  return evaluate(`${DEVICES}
    const keys = ${JSON.stringify(names)}.map(name => Clutter['KEY_' + name]);
    for (const key of keys) testKeyboard.notify_keyval(now(), key, Clutter.KeyState.PRESSED);
    for (const key of keys.reverse()) testKeyboard.notify_keyval(now(), key, Clutter.KeyState.RELEASED);`);
}

const PILL = "ext._bubble._view._pill";

/** Whether the bubble waits for the person, with nothing going on. */
export const isResting = () => evaluate("ext._bubble.isVisible && ext._bubble._view._kind === 'rest'");
/** Presses a button in the bubble. It has to be there. */
async function pressButton(name) {
  await until(() => evaluate(`${PILL}.${name}.mapped`), `the button ${name}`);
  await evaluate(`${PILL}.${name}.emit('clicked', 1);`);
}
export const startListening = () => pressButton("_microphone");
/** Ends whatever goes on. The bubble stays. */
export async function stopEverything() {
  await pressButton("_stop");
  await until(isResting, "the bubble to rest");
}

export function movePointer(x, y) {
  return evaluate(`${DEVICES} testPointer.notify_absolute_motion(now(), ${x}, ${y});`);
}

/** Clicks like the person would. */
export function clickPointer(x, y) {
  return evaluate(`${DEVICES} testPointer.notify_absolute_motion(now(), ${x}, ${y});
    testPointer.notify_button(now(), Clutter.BUTTON_PRIMARY, Clutter.ButtonState.PRESSED);
    testPointer.notify_button(now(), Clutter.BUTTON_PRIMARY, Clutter.ButtonState.RELEASED);`);
}

export function screenshot(file) {
  return call("/org/gnome/Shell/Screenshot", ["org.gnome.Shell.Screenshot", "Screenshot"], "bbs", "false", "false", file);
}
