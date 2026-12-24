import Clutter from 'gi://Clutter';
import St from 'gi://St';

import {addToScreen, removeFromScreen} from './layer.js';

const SIZE = 28;
const GLIDE_MS = 180;
const LINGER_MS = 2500;
const FADE_MS = 250;

/** The assistant's own cursor. It is a picture; the real pointer never moves. */
export class Cursor {
    constructor() {
        this._actor = new St.DrawingArea({width: SIZE, height: SIZE, visible: false, reactive: false});
        this._actor.connect('repaint', area => paintArrow(area));
        addToScreen(this._actor);
    }

    moveTo(x, y) {
        this._actor.remove_all_transitions();
        if (!this._actor.visible) {
            const [pointerX, pointerY] = global.get_pointer();
            this._actor.set_position(pointerX, pointerY);
            this._actor.show();
        }
        this._actor.set({opacity: 255, scaleX: 1, scaleY: 1});
        this._actor.ease({
            x, y,
            duration: GLIDE_MS,
            mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
            onComplete: () => this._press(),
        });
    }

    hide() {
        this._actor.remove_all_transitions();
        this._actor.hide();
    }

    destroy() {
        removeFromScreen(this._actor);
    }

    _press() {
        this._actor.set({scaleX: 0.75, scaleY: 0.75});
        this._actor.ease({
            scaleX: 1, scaleY: 1,
            duration: GLIDE_MS,
            mode: Clutter.AnimationMode.EASE_OUT_BACK,
            onComplete: () => this._fade(),
        });
    }

    _fade() {
        this._actor.ease({
            opacity: 0,
            delay: LINGER_MS,
            duration: FADE_MS,
            onComplete: () => this._actor.hide(),
        });
    }
}

function paintArrow(area) {
    const context = area.get_context();
    context.scale(SIZE / 28, SIZE / 28);
    context.moveTo(2, 2);
    context.lineTo(9, 24);
    context.lineTo(13.5, 14.5);
    context.lineTo(23, 10);
    context.closePath();
    context.setSourceRGBA(0.42, 0.36, 1, 1);
    context.fillPreserve();
    context.setSourceRGBA(1, 1, 1, 1);
    context.setLineWidth(2);
    context.stroke();
    context.$dispose();
}
