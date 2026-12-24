import GLib from 'gi://GLib';
import St from 'gi://St';

import {pressKeys} from './keyboard.js';

const PASTE_DELAY_MS = 60;
const RESTORE_DELAY_MS = 600;
const TERMINALS = /terminal|ptyxis|console|kitty|alacritty|konsole|ghostty|wezterm/i;

/**
 * Types a text into the application in front by pasting it, which is the only
 * way that works for every letter and in every application. What was on the
 * clipboard before is put back.
 */
export function insertText(text) {
    const clipboard = St.Clipboard.get_default();
    clipboard.get_text(St.ClipboardType.CLIPBOARD, (_clipboard, previous) => {
        clipboard.set_text(St.ClipboardType.CLIPBOARD, text);
        later(PASTE_DELAY_MS, pressPaste);
        if (previous)
            later(RESTORE_DELAY_MS, () => clipboard.set_text(St.ClipboardType.CLIPBOARD, previous));
    });
}

function pressPaste() {
    const isTerminal = TERMINALS.test(global.display.focus_window?.get_wm_class() ?? '');
    pressKeys(isTerminal ? ['ctrl', 'shift', 'v'] : ['ctrl', 'v']);
}

function later(delay, action) {
    GLib.timeout_add(GLib.PRIORITY_DEFAULT, delay, () => {
        action();
        return GLib.SOURCE_REMOVE;
    });
}
