import Clutter from 'gi://Clutter';
import St from 'gi://St';

const SIZE = 22;
const BREATH_MS = 650;
const FOLLOW_MS = 90;

/**
 * The dot at the start of the bubble. It breathes while the assistant works and
 * grows with the voice while it listens.
 */
export class Orb {
    constructor() {
        this.actor = new St.Widget({
            styleClass: 'dickdive-orb',
            width: SIZE,
            height: SIZE,
            yAlign: Clutter.ActorAlign.CENTER,
        });
        this.actor.set_pivot_point(0.5, 0.5);
        this._kind = '';
    }

    show(kind, level) {
        if (kind !== this._kind) {
            this._kind = kind;
            this.actor.styleClass = `dickdive-orb dickdive-orb-${kind}`;
            this.rest();
            if (kind === 'working')
                this._breathe();
        }
        if (kind === 'listening')
            this._follow(level);
    }

    rest() {
        this.actor.remove_all_transitions();
        this.actor.set_scale(1, 1);
    }

    _follow(level) {
        const scale = 0.55 + 0.75 * level;
        this.actor.ease({
            scaleX: scale, scaleY: scale,
            duration: FOLLOW_MS,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
        });
    }

    // Repeated by the shell itself. Starting the next breath when one ends would
    // never return where animations are off, because then each ends at once.
    _breathe() {
        this.actor.ease({
            scaleX: 0.6, scaleY: 0.6,
            duration: BREATH_MS,
            mode: Clutter.AnimationMode.EASE_IN_OUT_SINE,
            repeatCount: -1,
            autoReverse: true,
        });
    }
}
