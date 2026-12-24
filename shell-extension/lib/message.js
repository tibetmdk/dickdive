import Clutter from 'gi://Clutter';
import Pango from 'gi://Pango';
import St from 'gi://St';

const RISE = 8;
const APPEAR_MS = 180;

/** Something that was said: by the person on the right, by the assistant on the left. */
export class Message {
    constructor(styleClass, side) {
        this._label = new St.Label();
        this._label.clutterText.set({
            lineWrap: true,
            lineWrapMode: Pango.WrapMode.WORD_CHAR,
            ellipsize: Pango.EllipsizeMode.NONE,
        });
        this.actor = new St.BoxLayout({
            styleClass: `dickdive-message ${styleClass}`,
            orientation: Clutter.Orientation.VERTICAL,
            xAlign: side,
            visible: false,
            trackHover: true,
        });
        this.actor.add_child(this._label);
    }

    get text() {
        return this.actor.visible ? this._label.text : '';
    }

    /** An empty text takes it away. */
    show(text) {
        const wasVisible = this.actor.visible;
        this.actor.visible = text !== '';
        this._label.text = text;
        if (wasVisible || !text)
            return;
        this.actor.set({opacity: 0, translationY: -RISE});
        this.actor.ease({
            opacity: 255,
            translationY: 0,
            duration: APPEAR_MS,
            mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
        });
    }
}
