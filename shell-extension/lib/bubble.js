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
 * and then the answer. In between it rests there, with a place to write and a
 * microphone, until the person puts it away. This part decides what happens; the
 * view draws it.
 */
export class Bubble {
    constructor({onOpen, onSubmit, onListen, onStop, onDismiss}) {
        this._onOpen = onOpen;
        this._onSubmit = onSubmit;
        this._onListen = onListen;
        this._onDismiss = onDismiss;
        this._grab = null;
        this._timer = 0;
        /** Whether it stays when there is nothing to show. */
        this._isWanted = false;
        this._history = new History();
        this._view = new BubbleView({
            onActivate: () => this._submit(this._view.request),
            onKeyPress: event => this._onKeyPress(event),
            onMicrophone: () => this._listen(),
            onReply: reply => this._submit(reply),
            onStop,
            onEntry: () => this._type(),
            onApproach: onOpen,
            onClickBeside: () => this._release(),
        });
    }

    get isVisible() {
        return this._view.isVisible;
    }

    /** Puts it away, or brings it back. What is going on is not hidden. */
    toggle() {
        if (!this.isVisible)
            this.rest();
        else if (this._view.isResting)
            this.putAway();
        else
            this._view.nod();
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
     * that it goes on listening. A "notice" comes while the assistant is off.
     */
    show(kind, asked, text) {
        // The person is typing the next request; do not disturb them.
        if (this._grab)
            return;
        this._cancelTimer();
        this._view.show(kind, asked, text);
        const readingTime = Math.max(MIN_ANSWER_SECONDS, Math.ceil(text.length / LETTERS_READ_PER_SECOND));
        if (kind === 'answer' || kind === 'notice')
            this._after(readingTime, () => this._settle());
        else if (kind === 'done')
            this._after(DONE_SECONDS, () => this._settle());
        else if (kind === 'question')
            this._after(QUESTION_SECONDS, () => this._settle());
        else if (kind === 'listening' && text)
            this._after(readingTime, () => this._view.show('listening', '', ''));
    }

    /** Waits for the person, unless something is going on already. */
    rest() {
        this._isWanted = true;
        if (!this.isVisible)
            this._view.show('rest', '', '');
    }

    putAway() {
        this._isWanted = false;
        this._cancelTimer();
        this._release();
        this._view.hide();
    }

    /** How loud the person is, from 0 to 1. */
    hear(loudness) {
        this._view.hear(loudness);
    }

    /** Lets the clicks of the assistant itself through. */
    stepAside(aside) {
        this._view.stepAside(aside);
    }

    /** What was going on is over. */
    dismiss() {
        this._release();
        this._settle();
        this._onDismiss();
    }

    destroy() {
        this._cancelTimer();
        this._release();
        this._view.destroy();
    }

    _settle() {
        this._cancelTimer();
        if (this._isWanted)
            this._view.show('rest', '', '');
        else
            this._view.hide();
    }

    /** Takes the keyboard for as long as the person writes. */
    _type() {
        if (this._grab)
            return;
        this._cancelTimer();
        this._history.rewind();
        // Whatever has the keyboard now gets it back in the end, which must not be us.
        global.stage.set_key_focus(null);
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
        this._view.request = '';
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
            this._release();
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

    _after(seconds, action) {
        this._timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, seconds, () => {
            // Somebody still reading keeps the pointer on it.
            if (this._view.isHovered)
                return GLib.SOURCE_CONTINUE;
            this._timer = 0;
            action();
            return GLib.SOURCE_REMOVE;
        });
    }

    _cancelTimer() {
        if (this._timer)
            GLib.source_remove(this._timer);
        this._timer = 0;
    }
}
