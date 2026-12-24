import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';

const NAMES = {
    ctrl: 'Control_L', control: 'Control_L', alt: 'Alt_L', shift: 'Shift_L',
    super: 'Super_L', win: 'Super_L', meta: 'Super_L',
    enter: 'Return', return: 'Return', esc: 'Escape', escape: 'Escape', tab: 'Tab',
    space: 'space', backspace: 'BackSpace', delete: 'Delete', del: 'Delete', insert: 'Insert',
    raisevolume: 'AudioRaiseVolume', lowervolume: 'AudioLowerVolume', play: 'AudioPlay', prev: 'AudioPrev',
    up: 'Up', down: 'Down', left: 'Left', right: 'Right',
    volumeup: 'AudioRaiseVolume', volumedown: 'AudioLowerVolume', mute: 'AudioMute',
    playpause: 'AudioPlay', next: 'AudioNext', previous: 'AudioPrev',
    home: 'Home', end: 'End', pageup: 'Page_Up', pagedown: 'Page_Down',
};

let keyboard = null;

/** Applications miss the first keys of a new device, so it is made ahead. */
export function prepareKeyboard() {
    keyboard = Clutter.get_default_backend().get_default_seat()
        .create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
}

/** Presses keys together, given by name: ["ctrl", "l"]. */
export function pressKeys(names) {
    const keys = names.map(toKey);
    const send = (key, state) => keyboard.notify_keyval(GLib.get_monotonic_time(), key, state);
    for (const key of keys)
        send(key, Clutter.KeyState.PRESSED);
    for (const key of keys.reverse())
        send(key, Clutter.KeyState.RELEASED);
}

/** Gives the device back. */
export function forgetKeyboard() {
    keyboard = null;
}

function toKey(name) {
    // Some know the keys for sound by their full names.
    const lower = name.toLowerCase().replace(/^xf86audio/, '');
    const known = NAMES[lower] ?? (/^f\d{1,2}$/.test(lower) ? lower.toUpperCase() : null);
    const key = known
        ? Clutter[`KEY_${known}`]
        : name.length === 1 && Clutter.unicode_to_keysym(lower.codePointAt(0));
    if (!key)
        throw new Error(`“${name}” bir tuş değil, metinse type_text ile yaz`);
    return key;
}
