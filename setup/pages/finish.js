import Adw from 'gi://Adw?version=1';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk?version=4.0';

import {card, note, page, paragraph} from '../parts.js';

const EXTENSION = 'dickdive@tibetmdk.github.io';

const TEXTS = {
    ready: ['Her şey hazır', 'Balon ekranın üstüne gelir ve seni bekler. Mikrofona bas ya da yaz. İlk deneme için:'],
    waiting: ['Son bir adım kaldı', 'Masaüstü yeni eklentiyi ancak yeni bir oturumda görür. Açık işlerini kaydet, oturumu kapatıp yeniden gir. Sonra uygulamalar menüsünden dickdive\'ı aç.'],
    off: ['Eklenti kapalı', 'Balonu çizen ve fareyi kullanan eklenti GNOME\'da kapatılmış.'],
    unfit: ['Bu masaüstünde çalışmıyor', 'dickdive şimdilik yalnızca GNOME 50 ile, yani Ubuntu 26.04 ile çalışır.'],
};
const EXAMPLES = ['Hesap makinesini aç, 27 çarpı 14 yap', 'YouTube\'dan sakin bir şeyler çal', 'Bu ekranda ne yazıyor?'];

/** Either everything is there, or it takes a new login. */
export class FinishPage {
    constructor(program, onEnd) {
        this._program = program;
        this._onEnd = onEnd;
        this._state = 'waiting';
        this._isRunning = false;
        this._hasModel = false;
        this._title = new Gtk.Label({cssClasses: ['title-1'], xalign: 0, wrap: true});
        this._text = paragraph('');
        this._examples = card(...EXAMPLES.map(title => new Adw.ActionRow({title, useMarkup: false})));
        this._warning = paragraph('Gemini anahtarı olmadan çalışmaz. Geri dönüp ekle.', 'error');
        this.widget = page('', '', this._title, this._text, this._examples, this._warning,
            note('Bu pencereyi yeniden açmak için dock\'taki simgeye sağ tıklayıp Kurulum\'u seç.'));
        this.widget.remove(this.widget.get_first_child());
    }

    get primary() {
        const actions = {
            ready: {label: 'dickdive\'ı aç', run: () => this._start()},
            waiting: {label: 'Oturumu kapat', run: () => this._logOut()},
            off: {label: 'Eklentiyi aç', run: () => this._enable()},
            unfit: {label: 'Kapat', run: () => this._onEnd()},
        };
        return {isReady: this._hasModel || this._state === 'unfit', ...actions[this._state]};
    }

    update({desktop, running, gemini}) {
        this._state = desktop in TEXTS ? desktop : 'waiting';
        this._isRunning = running;
        this._hasModel = gemini;
        [this._title.label, this._text.label] = TEXTS[this._state];
        this._examples.visible = this._state === 'ready';
        this._warning.visible = !gemini;
    }

    async _start() {
        await this._program.start(this._isRunning);
        this._onEnd();
        return false;
    }

    /** The desktop itself asks once more. */
    _logOut() {
        Gio.Subprocess.new(['gnome-session-quit', '--logout'], Gio.SubprocessFlags.NONE);
        return false;
    }

    _enable() {
        Gio.DBus.session.call_sync(
            'org.gnome.Shell', '/org/gnome/Shell', 'org.gnome.Shell.Extensions', 'EnableExtension',
            new GLib.Variant('(s)', [EXTENSION]), null, Gio.DBusCallFlags.NONE, -1, null);
        return false;
    }
}
