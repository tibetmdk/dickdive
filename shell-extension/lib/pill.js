import Clutter from 'gi://Clutter';
import Pango from 'gi://Pango';
import St from 'gi://St';

const PLACEHOLDERS = {
    listening: 'Dinliyorum',
    ready: 'Dinliyorum',
    working: 'Bakıyorum…',
    question: 'Onayını bekliyorum',
};

/** Whether the person can write or press the microphone then. */
export function takesRequests(kind) {
    return ['rest', 'answer', 'done'].includes(kind);
}

/** The small bar under the orb: what is going on now, or where to write. */
export class Pill {
    /** `onEntry` is called when the person wants to write, `onApproach` before that. */
    constructor({onActivate, onKeyPress, onMicrophone, onStop, onEntry, onApproach}) {
        this._entry = new St.Entry({
            styleClass: 'dickdive-entry',
            hintText: 'Yaz ya da mikrofona bas',
            canFocus: true,
        });
        this._entry.clutterText.connect('activate', onActivate);
        this._entry.clutterText.connect('key-press-event', (_text, event) => onKeyPress(event));
        this._entry.clutterText.connect('key-focus-in', onEntry);
        this._microphone = new St.Button({
            styleClass: 'dickdive-microphone',
            iconName: 'audio-input-microphone-symbolic',
            accessibleName: 'Dinle',
            yAlign: Clutter.ActorAlign.CENTER,
        });
        this._microphone.connect('clicked', onMicrophone);
        this._status = new St.Label({styleClass: 'dickdive-status', yAlign: Clutter.ActorAlign.CENTER});
        this._status.clutterText.ellipsize = Pango.EllipsizeMode.END;
        this._stop = new St.Button({
            styleClass: 'dickdive-stop',
            accessibleName: 'Durdur',
            child: new St.Widget({styleClass: 'dickdive-stop-square'}),
            yAlign: Clutter.ActorAlign.CENTER,
        });
        this._stop.connect('clicked', onStop);

        this.actor = new St.BoxLayout({
            styleClass: 'dickdive-pill',
            xAlign: Clutter.ActorAlign.CENTER,
            reactive: true,
            trackHover: true,
        });
        this.actor.connect('notify::hover', () => {
            if (this.actor.hover && this._entry.visible)
                onApproach();
        });
        for (const child of [this._entry, this._microphone, this._status, this._stop])
            this.actor.add_child(child);
    }

    get request() {
        return this._entry.text;
    }

    set request(text) {
        this._entry.text = text;
        this._entry.clutterText.set_cursor_position(-1);
    }

    get text() {
        return this._status.text;
    }

    show(kind, step) {
        const isEntry = takesRequests(kind);
        this._entry.visible = this._microphone.visible = isEntry;
        this._status.visible = !isEntry;
        this._stop.visible = ['listening', 'ready', 'working'].includes(kind);
        this._status.text = step || PLACEHOLDERS[kind] || '';
        this.actor.visible = isEntry || this._status.text !== '';
    }

    focus() {
        this._entry.grab_key_focus();
    }

    /** Whether clicks go through to what is behind the button. */
    stepAside(aside) {
        for (const part of [this.actor, this._entry, this._entry.clutterText, this._microphone, this._stop])
            part.reactive = !aside;
    }
}
