import Clutter from 'gi://Clutter';
import St from 'gi://St';

import {addToScreen, removeFromScreen} from './layer.js';

const SIZE = 44;
const PULSE_MS = 220;
const LINGER_MS = 1200;
const FADE_MS = 250;

/**
 * A ring around the real pointer while the assistant works it, so that it is
 * clear whose move it was. It goes where the pointer is and nowhere else.
 */
export class Halo {
    constructor() {
        this._ring = new St.Widget({
            styleClass: 'dickdive-halo', width: SIZE, height: SIZE, visible: false, reactive: false,
        });
        this._ring.set_pivot_point(0.5, 0.5);
        addToScreen(this._ring);
    }

    get actor() {
        return this._ring;
    }

    show() {
        this._ring.remove_all_transitions();
        this._ring.set({opacity: 255, scaleX: 1, scaleY: 1, visible: true});
        this.follow();
        this._ring.ease({
            opacity: 0,
            delay: LINGER_MS,
            duration: FADE_MS,
            onComplete: () => this._ring.hide(),
        });
    }

    follow() {
        if (!this._ring.visible)
            return;
        const [x, y] = global.get_pointer();
        this._ring.set_position(x - SIZE / 2, y - SIZE / 2);
    }

    /** Shown at the moment the button really goes down. */
    pulse() {
        this.show();
        this._ring.set({scaleX: 0.5, scaleY: 0.5});
        this._ring.ease({
            scaleX: 1, scaleY: 1,
            duration: PULSE_MS,
            mode: Clutter.AnimationMode.EASE_OUT_BACK,
        });
    }

    hide() {
        this._ring.remove_all_transitions();
        this._ring.hide();
    }

    destroy() {
        removeFromScreen(this._ring);
    }
}
