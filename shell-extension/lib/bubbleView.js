import Clutter from 'gi://Clutter';
import Pango from 'gi://Pango';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {addToScreen, removeFromScreen} from './layer.js';
import {Orb} from './orb.js';

const WIDTH = 520;
const TOP_MARGIN = 14;
const DROP = 14;
const APPEAR_MS = 150;
const LEAVE_MS = 180;

/** Draws the bubble. Knows how things look, but not what they mean. */
export class BubbleView {
    constructor({onActivate, onKeyPress, onMicrophone, onReply}) {
        this._orb = new Orb();
        this._entry = new St.Entry({
            styleClass: 'dickdive-entry',
            hintText: 'Ne yapayım?',
            canFocus: true,
            xExpand: true,
        });
        this._entry.clutterText.connect('activate', onActivate);
        this._entry.clutterText.connect('key-press-event', (_text, event) => onKeyPress(event));
        this._text = new St.Label({
            styleClass: 'dickdive-text',
            xExpand: true,
            yAlign: Clutter.ActorAlign.CENTER,
        });
        this._text.clutterText.set({
            lineWrap: true,
            lineWrapMode: Pango.WrapMode.WORD_CHAR,
            ellipsize: Pango.EllipsizeMode.NONE,
        });
        this._microphone = new St.Button({
            styleClass: 'dickdive-microphone',
            iconName: 'audio-input-microphone-symbolic',
            yAlign: Clutter.ActorAlign.CENTER,
        });
        this._microphone.connect('clicked', onMicrophone);

        const row = new St.BoxLayout({styleClass: 'dickdive-row', xExpand: true});
        for (const child of [this._orb.actor, this._entry, this._text, this._microphone])
            row.add_child(child);
        this._replies = makeReplies(onReply);

        this.actor = new St.BoxLayout({
            styleClass: 'dickdive-bubble',
            orientation: Clutter.Orientation.VERTICAL,
            width: WIDTH,
            visible: false,
            trackHover: true,
        });
        this.actor.add_child(row);
        this.actor.add_child(this._replies);
        addToScreen(this.actor);
        this._isLeaving = false;
    }

    get isVisible() {
        return this.actor.visible && !this._isLeaving;
    }

    get isHovered() {
        return this.actor.hover;
    }

    get request() {
        return this._entry.text;
    }

    set request(text) {
        this._entry.text = text;
        this._entry.clutterText.set_cursor_position(-1);
    }

    /** What is shown now, for tests and for screen readers. */
    get text() {
        return this._text.text;
    }

    show(kind, text, level = 0) {
        const isEntry = kind === 'entry';
        this._entry.visible = isEntry;
        this._microphone.visible = isEntry;
        this._text.visible = !isEntry;
        this._replies.visible = kind === 'question';
        // While the assistant works, it can click through to what is behind.
        this.actor.reactive = !['working', 'listening'].includes(kind);
        if (isEntry)
            this.request = text;
        else
            this._text.text = text || PLACEHOLDERS[kind] || '';
        this._orb.show(kind, level);
        this._appear();
    }

    focusEntry() {
        this._entry.grab_key_focus();
    }

    hide() {
        if (!this.isVisible)
            return;
        this._isLeaving = true;
        this._orb.show('', 0);
        this.actor.ease({
            opacity: 0,
            translationY: -DROP,
            duration: LEAVE_MS,
            mode: Clutter.AnimationMode.EASE_IN_QUAD,
            onComplete: () => {
                this.actor.hide();
                this._isLeaving = false;
            },
        });
    }

    destroy() {
        this._orb.rest();
        removeFromScreen(this.actor);
    }

    _appear() {
        const {x, y, width} = Main.layoutManager.primaryMonitor;
        this.actor.set_position(
            Math.round(x + (width - WIDTH) / 2), y + Main.panel.height + TOP_MARGIN);
        if (this.isVisible)
            return;
        this.actor.remove_all_transitions();
        this._isLeaving = false;
        this.actor.set({opacity: 0, translationY: -DROP});
        this.actor.show();
        this.actor.ease({
            opacity: 255,
            translationY: 0,
            duration: APPEAR_MS,
            mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
        });
    }
}

const PLACEHOLDERS = {
    listening: 'Dinliyorum…',
    working: 'Bakıyorum…',
};

function makeReplies(onReply) {
    const box = new St.BoxLayout({styleClass: 'dickdive-replies', visible: false});
    for (const [label, reply] of [['Evet', 'evet'], ['Hayır', 'hayır']]) {
        const button = new St.Button({label, styleClass: `dickdive-reply dickdive-reply-${reply === 'evet' ? 'yes' : 'no'}`});
        button.connect('clicked', () => onReply(reply));
        box.add_child(button);
    }
    return box;
}
