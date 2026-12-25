import GLib from 'gi://GLib';
import St from 'gi://St';

import {pressKeys} from './keyboard.js';

const PASTE_DELAY_MS = 60;
const RESTORE_DELAY_MS = 600;
const TERMINALS = /terminal|ptyxis|console|kitty|alacritty|konsole|ghostty|wezterm/i;

/** Until the clipboard is put back, and what goes there. */
let restoring = 0;
let before = null;

/**
 * Types a text into the application in front by pasting it, which is the only
 * way that works for every letter and in every application. What was on the
 * clipboard before is put back.
 */
export function insertText(text) {
    if (restoring) {
        // Still there is what was typed last, not what the person has copied.
        GLib.source_remove(restoring);
        paste(text);
        return;
    }
    St.Clipboard.get_default().get_text(St.ClipboardType.CLIPBOARD, (_clipboard, previous) => {
        before = previous;
        paste(text);
    });
}

function paste(text) {
    const clipboard = St.Clipboard.get_default();
    clipboard.set_text(St.ClipboardType.CLIPBOARD, text);
    later(PASTE_DELAY_MS, pressPaste);
    restoring = later(RESTORE_DELAY_MS, () => {
        restoring = 0;
        if (before)
            clipboard.set_text(St.ClipboardType.CLIPBOARD, before);
        before = null;
    });
}

function pressPaste() {
    const isTerminal = TERMINALS.test(global.display.focus_window?.get_wm_class() ?? '');
    pressKeys(isTerminal ? ['ctrl', 'shift', 'v'] : ['ctrl', 'v']);
}

function later(delay, action) {
    return GLib.timeout_add(GLib.PRIORITY_DEFAULT, delay, () => {
        action();
        return GLib.SOURCE_REMOVE;
    });
}
