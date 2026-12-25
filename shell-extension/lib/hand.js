import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';

import {Halo} from './halo.js';

const FASTEST_GLIDE_MS = 90;
const SLOWEST_GLIDE_MS = 320;
const MS_PER_PIXEL = 0.35;
/** The device works on its own thread, so the pointer arrives a little later. */
const ARRIVAL_MS = 24;
const PRESS_MS = 35;
const BETWEEN_CLICKS_MS = 70;
/** Applications look for the pointer once per picture. Any sooner, they miss a corner. */
const STROKE_STEP_MS = 20;
/** How long the person has to leave the mouse alone before it is taken. */
const STILL_MS = 500;
const MAX_WAIT_MS = 8000;
const TOLERANCE = 3;

/**
 * Works the real pointer. There is only one on the screen, and the person has
 * it whenever they move the mouse: the assistant waits until they are done.
 */
export class Hand {
    /** `onActing` hears when the pointer is on its way to do something, and when it is done. */
    constructor(onActing) {
        this._onActing = onActing;
        const seat = Clutter.get_default_backend().get_default_seat();
        this._pointer = seat.create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
        this._halo = new Halo();
        this._heldButton = 0;
        this._timers = new Map();
        this._isMoving = false;
        this._personMovedAt = -Infinity;
        this._tracker = global.backend.get_cursor_tracker();
        this._watch = this._tracker.connect('position-invalidated', () => this._onMoved());
    }

    click(x, y, button, times) {
        return this._act(async () => {
            await this._reach(x, y);
            for (let i = 0; i < times; i++) {
                if (i)
                    await this._sleep(BETWEEN_CLICKS_MS);
                this._halo.pulse();
                this._press(button);
                await this._sleep(PRESS_MS);
                this._release();
            }
        });
    }

    /** Goes there and shows a click, while the application presses the button itself. */
    point(x, y) {
        return this._act(async () => {
            await this._reach(x, y);
            this._halo.pulse();
        });
    }

    drag(fromX, fromY, toX, toY) {
        return this._act(async () => {
            await this._reach(fromX, fromY);
            this._press(Clutter.BUTTON_PRIMARY);
            await this._sleep(PRESS_MS);
            await this._glide(toX, toY);
            await this._sleep(PRESS_MS);
        });
    }

    /** Draws strokes, each of them a list of places. */
    trace(strokes) {
        return this._act(async () => {
            for (const [start, ...rest] of strokes) {
                await this._reach(...start);
                this._press(Clutter.BUTTON_PRIMARY);
                await this._sleep(PRESS_MS);
                await this._follow(rest);
                this._release();
                await this._sleep(PRESS_MS);
            }
        });
    }

    scroll(x, y, down, steps) {
        return this._act(async () => {
            await this._reach(x, y);
            const direction = down ? Clutter.ScrollDirection.DOWN : Clutter.ScrollDirection.UP;
            for (let i = 0; i < steps; i++) {
                this._pointer.notify_discrete_scroll(now(), direction, Clutter.ScrollSource.WHEEL);
                await this._sleep(PRESS_MS);
            }
        });
    }

    /** Lets go of everything at once. What was going on fails. */
    rest() {
        for (const [timer, reject] of this._timers) {
            GLib.source_remove(timer);
            reject(new Error('durduruldu'));
        }
        this._timers.clear();
        this._isMoving = false;
        this._release();
        this._halo.hide();
    }

    /** Takes the ring off the screen, so that a picture shows what is in it. */
    hideRing() {
        this._halo.hide();
    }

    destroy() {
        this.rest();
        this._tracker.disconnect(this._watch);
        this._halo.destroy();
    }

    async _act(work) {
        try {
            await work();
        } finally {
            this._release();
            this._onActing(false);
        }
    }

    /** Moves to a place, and starts again when the person moves the mouse. */
    async _reach(x, y) {
        const deadline = nowMs() + MAX_WAIT_MS;
        while (nowMs() < deadline) {
            const stillFor = nowMs() - this._personMovedAt;
            if (stillFor < STILL_MS) {
                this._onActing(false);
                await this._sleep(STILL_MS - stillFor);
                continue;
            }
            this._onActing(true);
            await this._glide(x, y);
            if (isAt(x, y))
                return;
            this._personMovedAt = nowMs();
        }
        throw new Error('kişi fareyi kullanıyor');
    }

    async _glide(x, y) {
        const [startX, startY] = global.get_pointer();
        const distance = Math.hypot(x - startX, y - startY);
        const duration = Math.min(SLOWEST_GLIDE_MS, Math.max(FASTEST_GLIDE_MS, distance * MS_PER_PIXEL));
        const startedAt = nowMs();
        this._isMoving = true;
        this._halo.show();
        try {
            for (let done = 0; done < 1;) {
                await this._sleep(8);
                done = Math.min(1, (nowMs() - startedAt) / duration);
                const eased = 1 - (1 - done) ** 3;
                this._pointer.notify_absolute_motion(
                    now(), startX + (x - startX) * eased, startY + (y - startY) * eased);
            }
            await this._sleep(ARRIVAL_MS);
        } finally {
            this._isMoving = false;
        }
    }

    /** Goes from place to place at an even pace. */
    async _follow(places) {
        this._isMoving = true;
        try {
            for (const [x, y] of places) {
                this._pointer.notify_absolute_motion(now(), x, y);
                await this._sleep(STROKE_STEP_MS);
            }
            await this._sleep(ARRIVAL_MS);
        } finally {
            this._isMoving = false;
        }
    }

    _onMoved() {
        this._halo.follow();
        if (!this._isMoving)
            this._personMovedAt = nowMs();
    }

    _press(button) {
        this._heldButton = button;
        this._pointer.notify_button(now(), button, Clutter.ButtonState.PRESSED);
    }

    _release() {
        if (this._heldButton)
            this._pointer.notify_button(now(), this._heldButton, Clutter.ButtonState.RELEASED);
        this._heldButton = 0;
    }

    _sleep(ms) {
        return new Promise((resolve, reject) => {
            const timer = GLib.timeout_add(GLib.PRIORITY_HIGH, ms, () => {
                this._timers.delete(timer);
                resolve();
                return GLib.SOURCE_REMOVE;
            });
            this._timers.set(timer, reject);
        });
    }
}

function isAt(x, y) {
    const [actualX, actualY] = global.get_pointer();
    return Math.abs(actualX - x) <= TOLERANCE && Math.abs(actualY - y) <= TOLERANCE;
}

function now() {
    return GLib.get_monotonic_time();
}

function nowMs() {
    return now() / 1000;
}
