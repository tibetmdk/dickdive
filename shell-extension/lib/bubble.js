import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Pango from 'gi://Pango';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {addToScreen, removeFromScreen} from './layer.js';

const WIDTH = 460;
const TOP_MARGIN = 12;
const LETTERS_READ_PER_SECOND = 14;
const MIN_ANSWER_SECONDS = 6;

/** The bubble at the top of the screen: takes a command, then shows the answer. */
export class Bubble {
    constructor({onOpen, onSubmit, onDismiss}) {
        this._onOpen = onOpen;
        this._onSubmit = onSubmit;
        this._onDismiss = onDismiss;
        this._grab = null;
        this._hideTimer = 0;

        this._actor = new St.BoxLayout({
            styleClass: 'dickdive-bubble',
            orientation: Clutter.Orientation.VERTICAL,
            width: WIDTH,
            visible: false,
            reactive: false,
        });
        this._entry = new St.Entry({styleClass: 'dickdive-entry', hintText: 'Ne yapayım?', canFocus: true});
        this._answer = new St.Label({styleClass: 'dickdive-answer', visible: false});
        this._answer.clutterText.set({lineWrap: true, lineWrapMode: Pango.WrapMode.WORD_CHAR});
        this._actor.add_child(this._entry);
        this._actor.add_child(this._answer);
        addToScreen(this._actor);

        this._entry.clutterText.connect('activate', () => this._submit());
        this._entry.clutterText.connect('key-press-event', (_text, event) => this._onKeyPress(event));
    }

    toggle() {
        if (this._grab)
            this.dismiss();
        else
            this._open();
    }

    showAnswer(text) {
        this._answer.text = text;
        this._answer.show();
        if (!this._grab)
            this._entry.hide();
        this._place();
        this._actor.show();
        this._hideLater();
    }

    dismiss() {
        this._cancelHide();
        this._release();
        this._actor.hide();
        this._onDismiss();
    }

    destroy() {
        this._cancelHide();
        this._release();
        removeFromScreen(this._actor);
    }

    _open() {
        this._cancelHide();
        this._answer.hide();
        this._entry.text = '';
        this._entry.show();
        this._place();
        this._actor.show();
        this._grab = Main.pushModal(this._actor, {actionMode: Shell.ActionMode.POPUP});
        this._entry.grab_key_focus();
        this._onOpen();
    }

    _submit() {
        const text = this._entry.text.trim();
        if (!text)
            return;
        // Give the keyboard back first, so the person can go on working.
        this._release();
        this.showAnswer('…');
        this._onSubmit(text);
    }

    _onKeyPress(event) {
        if (event.get_key_symbol() !== Clutter.KEY_Escape)
            return Clutter.EVENT_PROPAGATE;
        this.dismiss();
        return Clutter.EVENT_STOP;
    }

    _place() {
        const {x, y, width} = Main.layoutManager.primaryMonitor;
        const top = y + Main.panel.height + TOP_MARGIN;
        this._actor.set_position(Math.round(x + (width - this._actor.width) / 2), top);
    }

    _release() {
        if (!this._grab)
            return;
        Main.popModal(this._grab);
        this._grab = null;
    }

    _hideLater() {
        this._cancelHide();
        const seconds = Math.max(MIN_ANSWER_SECONDS, Math.ceil(this._answer.text.length / LETTERS_READ_PER_SECOND));
        this._hideTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, seconds, () => {
            this._hideTimer = 0;
            if (!this._grab)
                this._actor.hide();
            return GLib.SOURCE_REMOVE;
        });
    }

    _cancelHide() {
        if (this._hideTimer)
            GLib.source_remove(this._hideTimer);
        this._hideTimer = 0;
    }
}
