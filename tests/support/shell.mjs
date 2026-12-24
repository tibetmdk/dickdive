// Looks inside the test shell and plays the part of the person using it.
import { execFile } from "node:child_process";
import { promisify } from "node:util";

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

/** Presses keys together, e.g. press("Control_L", "Alt_L", "space"). */
export function press(...names) {
  return evaluate(`${DEVICES}
    const keys = ${JSON.stringify(names)}.map(name => Clutter['KEY_' + name]);
    for (const key of keys) testKeyboard.notify_keyval(now(), key, Clutter.KeyState.PRESSED);
    for (const key of keys.reverse()) testKeyboard.notify_keyval(now(), key, Clutter.KeyState.RELEASED);`);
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
