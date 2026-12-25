import Clutter from 'gi://Clutter';
import Pango from 'gi://Pango';
import St from 'gi://St';

const PLACEHOLDERS = {
    listening: 'Dinliyorum',
    ready: 'Dinliyorum',
    working: 'Bakıyorum…',
    question: 'Onayını bekliyorum',
};

/** The small bar under the orb: what is going on now, or where to write. */
export class Pill {
    constructor({onActivate, onKeyPress, onMicrophone, onStop}) {
        this._entry = new St.Entry({
            styleClass: 'dickdive-entry',
            hintText: 'Ne yapayım?',
            canFocus: true,
        });
        this._entry.clutterText.connect('activate', onActivate);
        this._entry.clutterText.connect('key-press-event', (_text, event) => onKeyPress(event));
        this._microphone = new St.Button({
            styleClass: 'dickdive-microphone',
            iconName: 'audio-input-microphone-symbolic',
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

        this.actor = new St.BoxLayout({styleClass: 'dickdive-pill', xAlign: Clutter.ActorAlign.CENTER});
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
        const isEntry = kind === 'entry';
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
        this._stop.reactive = !aside;
    }
}
