import Clutter from 'gi://Clutter';
import St from 'gi://St';

import {OrbEffect} from './orbEffect.js';

/** Includes the glow around it. */
export const ORB_SIZE = 124;
const APPEAR_MS = 320;
/** The voice is followed at once and let go of slowly. */
const RISE_MS = 45;
const FALL_MS = 220;
const COLOR_MS = 180;
const FLASH_MS = 260;
/** How much larger it gets when it nods. */
const NOD = 0.16;
/** Quieter than this is the room, not the person. */
const ROOM = 0.04;
/** How fast it moves by itself. */
const PACE = {listening: 1, ready: 1, working: 2.4, question: 1.3};

/**
 * The face of the assistant. It floats while it waits, hurries while it works,
 * waves with the voice of the person. Blue at rest, it is yellow while it works
 * and red while it waits for a yes or no. When something is done it nods.
 */
export class Orb {
    constructor() {
        this._effect = new OrbEffect();
        this.actor = new St.Widget({
            width: ORB_SIZE,
            height: ORB_SIZE,
            xAlign: Clutter.ActorAlign.CENTER,
            yAlign: Clutter.ActorAlign.START,
            // Without this it would slide down as the texts below get longer.
            yExpand: true,
        });
        this.actor.set_pivot_point(0.5, 0.5);
        this.actor.add_effect(this._effect);
        this._timeline = new Clutter.Timeline({actor: this.actor, duration: 1000, repeatCount: -1});
        this._timeline.connect('new-frame', () => this._move(this._timeline.get_delta()));
        this._kind = '';
        this._phase = 0;
        this._level = 0;
        this._busy = this._asking = this._flash = 0;
        this._loudness = 0;
    }

    show(kind) {
        if (kind === 'answer' || kind === 'done')
            this._loudness = 0;
        this._kind = kind;
        if (!this._timeline.is_playing())
            this._timeline.start();
    }

    /** How loud the person is, from 0 to 1. */
    hear(loudness) {
        this._loudness = Math.max(0, (loudness - ROOM) / (1 - ROOM)) ** 0.6;
    }

    /** Says without words that something is done. */
    nod() {
        this._flash = 1;
    }

    pop() {
        this.actor.set_scale(0.5, 0.5);
        this.actor.ease({
            scaleX: 1, scaleY: 1,
            duration: APPEAR_MS,
            mode: Clutter.AnimationMode.EASE_OUT_BACK,
        });
    }

    rest() {
        this._timeline.stop();
        this._loudness = this._level = this._flash = 0;
        this.actor.set_scale(1, 1);
    }

    _move(ms) {
        this._level = approach(this._level, this._loudness, ms, this._loudness > this._level ? RISE_MS : FALL_MS);
        this._busy = approach(this._busy, this._kind === 'working' ? 1 : 0, ms, COLOR_MS);
        this._asking = approach(this._asking, this._kind === 'question' ? 1 : 0, ms, COLOR_MS);
        if (this._flash)
            this._fade(ms);
        // Whoever turned animations off still sees that they are heard.
        if (St.Settings.get().enableAnimations)
            this._phase += ms / 1000 * ((PACE[this._kind] ?? 0.8) + 2 * this._level);
        this._effect.paintWith({
            phase: this._phase, level: this._level,
            busy: this._busy, asking: this._asking, flash: this._flash,
        });
    }

    /** Size and light go together, so it cannot stay large when something new begins. */
    _fade(ms) {
        const flash = approach(this._flash, 0, ms, FLASH_MS);
        this._flash = flash > 0.01 ? flash : 0;
        const nod = St.Settings.get().enableAnimations ? NOD * Math.sin(Math.PI * this._flash) : 0;
        this.actor.set_scale(1 + nod, 1 + nod);
    }
}

function approach(value, goal, ms, time) {
    return goal + (value - goal) * Math.exp(-ms / time);
}
