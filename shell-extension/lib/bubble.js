import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {BubbleView} from './bubbleView.js';
import {History} from './history.js';

const LETTERS_READ_PER_SECOND = 14;
const MIN_ANSWER_SECONDS = 6;
const QUESTION_SECONDS = 60;
const DONE_SECONDS = 1;

/**
 * The bubble at the top of the screen: takes a request, shows what is going on
 * and then the answer. This part decides what happens; the view draws it.
 */
export class Bubble {
    constructor({onOpen, onSubmit, onListen, onStop, onDismiss}) {
        this._onOpen = onOpen;
        this._onSubmit = onSubmit;
        this._onListen = onListen;
        this._onDismiss = onDismiss;
        this._grab = null;
        this._hideTimer = 0;
        this._history = new History();
        this._view = new BubbleView({
            onActivate: () => this._submit(this._view.request),
            onKeyPress: event => this._onKeyPress(event),
            onMicrophone: () => this._listen(),
            onReply: reply => this._submit(reply),
            onStop,
        });
    }

    get isVisible() {
        return this._view.isVisible;
    }

    toggle() {
        if (this._grab)
            this.dismiss();
        else
            this._open();
    }

    /** Everything of it, for leaving it out of pictures. */
    get actor() {
        return this._view.actor;
    }

    /** Where the orb is, which never stands still. */
    get orbArea() {
        return this._view.orbArea;
    }

    /** Where there is something to read. */
    get areas() {
        return this._view.areas;
    }

    /**
     * Shows what the person asked for and what the assistant says to it. `kind`
     * is what is going on: "listening", "working", "question", "answer", or
     * without words that something is "done". "ready" means that as well, and
     * that it goes on listening.
     */
    show(kind, asked, text) {
        // The person is typing the next request; do not disturb them.
        if (this._grab)
            return;
        this._cancelHide();
        this._view.show(kind, asked, text);
        if (kind === 'answer')
            this._hideAfter(Math.max(MIN_ANSWER_SECONDS, Math.ceil(text.length / LETTERS_READ_PER_SECOND)));
        else if (kind === 'done')
            this._hideAfter(DONE_SECONDS);
        else if (kind === 'question')
            this._hideAfter(QUESTION_SECONDS);
    }

    /** How loud the person is, from 0 to 1. */
    hear(loudness) {
        this._view.hear(loudness);
    }

    /** Lets the clicks of the assistant itself through. */
    stepAside(aside) {
        this._view.stepAside(aside);
    }

    dismiss() {
        this._cancelHide();
        this._release();
        this._view.hide();
        this._onDismiss();
    }

    destroy() {
        this._cancelHide();
        this._release();
        this._view.destroy();
    }

    _open() {
        this._cancelHide();
        this._history.rewind();
        this._view.request = '';
        this._view.show('entry', '', '');
        this._grab = Main.pushModal(this._view.actor, {actionMode: Shell.ActionMode.POPUP});
        this._view.focusEntry();
        this._onOpen();
    }

    _submit(request) {
        const text = request.trim();
        if (!text)
            return;
        // Give the keyboard back first, so the person can go on working.
        this._release();
        this._history.add(text);
        this.show('working', text, '');
        this._onSubmit(text);
    }

    _listen() {
        this._release();
        this._onListen();
    }

    _onKeyPress(event) {
        switch (event.get_key_symbol()) {
        case Clutter.KEY_Escape:
            this.dismiss();
            return Clutter.EVENT_STOP;
        case Clutter.KEY_Up:
            this._view.request = this._history.older(this._view.request);
            return Clutter.EVENT_STOP;
        case Clutter.KEY_Down:
            this._view.request = this._history.newer();
            return Clutter.EVENT_STOP;
        default:
            return Clutter.EVENT_PROPAGATE;
        }
    }

    _release() {
        if (!this._grab)
            return;
        Main.popModal(this._grab);
        this._grab = null;
    }

    _hideAfter(seconds) {
        this._hideTimer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, seconds, () => {
            // Somebody still reading keeps the pointer on it.
            if (this._view.isHovered)
                return GLib.SOURCE_CONTINUE;
            this._hideTimer = 0;
            this._view.hide();
            return GLib.SOURCE_REMOVE;
        });
    }

    _cancelHide() {
        if (this._hideTimer)
            GLib.source_remove(this._hideTimer);
        this._hideTimer = 0;
    }
}
