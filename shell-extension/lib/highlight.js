import Clutter from 'gi://Clutter';
import St from 'gi://St';

import {addToScreen, removeFromScreen} from './layer.js';

const PADDING = 8;
const APPEAR_MS = 160;
const LINGER_MS = 6000;
const FADE_MS = 300;

/** Draws a frame with a note around something on the screen. */
export class Highlight {
    constructor() {
        this._frame = new St.Widget({styleClass: 'dickdive-frame', visible: false, reactive: false});
        this._note = new St.Label({styleClass: 'dickdive-note', visible: false, reactive: false});
        addToScreen(this._frame);
        addToScreen(this._note);
    }

    show({x, y, width, height}, note) {
        this._frame.set_position(x - PADDING, y - PADDING);
        this._frame.set_size(width + 2 * PADDING, height + 2 * PADDING);
        this._note.text = note;
        this._note.set_position(x - PADDING, y + height + 2 * PADDING);
        this._appear(this._frame);
        if (note)
            this._appear(this._note);
        else
            this._note.hide();
    }

    hide() {
        for (const actor of [this._frame, this._note]) {
            actor.remove_all_transitions();
            actor.hide();
        }
    }

    destroy() {
        removeFromScreen(this._frame);
        removeFromScreen(this._note);
    }

    _appear(actor) {
        actor.remove_all_transitions();
        actor.opacity = 0;
        actor.show();
        actor.ease({
            opacity: 255,
            duration: APPEAR_MS,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            onComplete: () => actor.ease({
                opacity: 0,
                delay: LINGER_MS,
                duration: FADE_MS,
                onComplete: () => actor.hide(),
            }),
        });
    }
}
