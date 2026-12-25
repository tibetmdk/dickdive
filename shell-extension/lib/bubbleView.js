import Clutter from 'gi://Clutter';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {addToScreen, removeFromScreen} from './layer.js';
import {Message} from './message.js';
import {ORB_SIZE, Orb} from './orb.js';
import {Pill, takesRequests} from './pill.js';

const WIDTH = 460;
/** The orb is drawn smaller than its square and rests on the pill. */
const PILL_TOP = 84;
const DROP = 14;
const APPEAR_MS = 150;
const LEAVE_MS = 180;

/**
 * Draws the bubble: the orb, the pill with what is going on, then what the
 * person said and what the assistant says. Knows how things look, but not what
 * they mean.
 */
export class BubbleView {
    constructor({onReply, onClickBeside, ...handlers}) {
        this._orb = new Orb();
        this._pill = new Pill(handlers);
        this._mine = new Message('dickdive-mine', Clutter.ActorAlign.END);
        this._theirs = new Message('dickdive-theirs', Clutter.ActorAlign.START);
        this._replies = makeReplies(onReply);
        this._theirs.actor.add_child(this._replies);

        const column = new St.BoxLayout({
            styleClass: 'dickdive-column',
            orientation: Clutter.Orientation.VERTICAL,
            xExpand: true,
        });
        const gap = new St.Widget({height: PILL_TOP});
        for (const child of [gap, this._pill.actor, this._mine.actor, this._theirs.actor])
            column.add_child(child);

        this.actor = new St.Widget({layoutManager: new Clutter.BinLayout(), width: WIDTH, visible: false});
        this.actor.add_child(column);
        this.actor.add_child(this._orb.actor);
        // While the person writes, every click comes here first.
        this.actor.connect('captured-event', (_actor, event) => {
            const isClick = event.type() === Clutter.EventType.BUTTON_PRESS;
            if (isClick && !this._pill.actor.contains(global.stage.get_event_actor(event)))
                onClickBeside();
            return Clutter.EVENT_PROPAGATE;
        });
        addToScreen(this.actor);
        this._kind = '';
        this._isLeaving = false;
    }

    get isVisible() {
        return this.actor.visible && !this._isLeaving;
    }

    /** Nothing is going on, whatever may still be there to read. */
    get isResting() {
        return takesRequests(this._kind);
    }

    get isHovered() {
        return this._theirs.actor.hover;
    }

    /** What is written into the pill. */
    get request() {
        return this._pill.request;
    }

    set request(text) {
        this._pill.request = text;
    }

    /** What the person asked for, as it is shown. */
    get asked() {
        return this._mine.text;
    }

    /** What the assistant says or does, as it is shown. */
    get text() {
        return this._theirs.text || this._pill.text;
    }

    /** Where the orb is, whether it is shown or not. */
    get orbArea() {
        const [x, y] = place();
        return {x: x + (WIDTH - ORB_SIZE) / 2, y, width: ORB_SIZE, height: ORB_SIZE};
    }

    /** Where the parts with text are. None while nothing is shown. */
    get areas() {
        return [this._pill, this._mine, this._theirs]
            .filter(({actor}) => actor.mapped)
            .map(({actor}) => {
                const {origin, size} = actor.get_transformed_extents();
                return {x: origin.x, y: origin.y, width: size.width, height: size.height};
            });
    }

    show(kind, asked, text) {
        this._kind = kind;
        const isStep = kind === 'working';
        this._pill.show(kind, isStep ? text : '');
        this._mine.show(asked);
        this._theirs.show(isStep ? '' : text);
        // While the assistant works, it can click through to what is behind.
        this._theirs.actor.reactive = ['answer', 'notice', 'question'].includes(kind);
        this._replies.visible = kind === 'question';
        this._orb.show(kind);
        if (kind === 'done' || kind === 'ready')
            this._orb.nod();
        this._appear();
    }

    nod() {
        this._orb.nod();
    }

    hear(loudness) {
        this._orb.hear(loudness);
    }

    stepAside(aside) {
        this._pill.stepAside(aside);
    }

    focusEntry() {
        this._pill.focus();
    }

    hide() {
        if (!this.isVisible)
            return;
        this._isLeaving = true;
        this.actor.ease({
            opacity: 0,
            translationY: -DROP,
            duration: LEAVE_MS,
            mode: Clutter.AnimationMode.EASE_IN_QUAD,
            onComplete: () => {
                this.actor.hide();
                this._orb.rest();
                this._isLeaving = false;
            },
        });
    }

    destroy() {
        this._orb.rest();
        removeFromScreen(this.actor);
    }

    _appear() {
        this.actor.set_position(...place());
        if (this.isVisible)
            return;
        this.actor.remove_all_transitions();
        this._isLeaving = false;
        this.actor.set({opacity: 0, translationY: -DROP});
        this.actor.show();
        this._orb.pop();
        this.actor.ease({
            opacity: 255,
            translationY: 0,
            duration: APPEAR_MS,
            mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
        });
    }
}

function place() {
    const {x, y, width} = Main.layoutManager.primaryMonitor;
    return [Math.round(x + (width - WIDTH) / 2), y + Main.panel.height];
}

function makeReplies(onReply) {
    const box = new St.BoxLayout({styleClass: 'dickdive-replies', visible: false});
    for (const [label, reply, look] of [['Evet', 'evet', 'yes'], ['Hayır', 'hayır', 'no']]) {
        const button = new St.Button({label, styleClass: `dickdive-reply dickdive-reply-${look}`});
        button.connect('clicked', () => onReply(reply));
        box.add_child(button);
    }
    return box;
}
