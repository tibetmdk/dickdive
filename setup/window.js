import Adw from 'gi://Adw?version=1';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import Gtk from 'gi://Gtk?version=4.0';

import {BravePage} from './pages/brave.js';
import {DictationPage} from './pages/dictation.js';
import {FinishPage} from './pages/finish.js';
import {GeminiPage, JevPage} from './pages/key.js';
import {WelcomePage} from './pages/welcome.js';

const LOOK_AGAIN_MS = 1500;

/**
 * One page after the other. A page has a `widget`, takes the state of things in
 * `update`, and tells with `primary` what its main button does: `run` returns
 * whether to go on. One with `isOptional` can be skipped until it `isDone`.
 */
export const SetupWindow = GObject.registerClass(
class SetupWindow extends Adw.ApplicationWindow {
    _init(application, program) {
        super._init({application, title: 'dickdive kurulumu', defaultWidth: 640, defaultHeight: 660});
        this._program = program;
        this._status = null;
        const changed = () => this._show();
        this._pages = [
            new WelcomePage(),
            new GeminiPage(program, changed),
            new JevPage(program, changed),
            new BravePage(),
            new DictationPage(changed),
            new FinishPage(program, () => this.close()),
        ];
        this._at = 0;
        this._isBusy = false;
        this.set_content(this._build());
        this._show();
        this._look();
        const look = GLib.timeout_add(GLib.PRIORITY_DEFAULT, LOOK_AGAIN_MS, () => {
            this._look();
            return GLib.SOURCE_CONTINUE;
        });
        this.connect('close-request', () => {
            GLib.source_remove(look);
            return false;
        });
    }

    get _page() {
        return this._pages[this._at];
    }

    _build() {
        this._stack = new Gtk.Stack({
            transitionType: Gtk.StackTransitionType.SLIDE_LEFT_RIGHT,
            vexpand: true,
        });
        this._pages.forEach((page, at) => {
            const clamp = new Adw.Clamp({child: page.widget, maximumSize: 540, marginTop: 24, marginBottom: 24, marginStart: 24, marginEnd: 24});
            this._stack.add_named(new Gtk.ScrolledWindow({child: clamp, hscrollbarPolicy: Gtk.PolicyType.NEVER}), `${at}`);
        });

        this._where = new Adw.WindowTitle({title: 'dickdive'});
        this._back = new Gtk.Button({label: 'Geri', cssClasses: ['flat']});
        this._back.connect('clicked', () => this._go(-1));
        this._skip = new Gtk.Button({label: 'Şimdilik geç', cssClasses: ['flat'], hexpand: true, halign: Gtk.Align.END});
        this._skip.connect('clicked', () => this._go(1));
        this._primary = new Gtk.Button({cssClasses: ['suggested-action', 'pill']});
        this._primary.connect('clicked', () => this._run());

        const bar = new Gtk.Box({spacing: 12, marginTop: 12, marginBottom: 18, marginStart: 24, marginEnd: 24});
        [this._back, this._skip, this._primary].forEach(button => bar.append(button));

        const view = new Adw.ToolbarView({content: this._stack, bottomBarStyle: Adw.ToolbarStyle.FLAT});
        view.add_top_bar(new Adw.HeaderBar({titleWidget: this._where}));
        view.add_bottom_bar(bar);
        return view;
    }

    _go(by) {
        this._at = Math.min(Math.max(this._at + by, 0), this._pages.length - 1);
        this._stack.visibleChildName = `${this._at}`;
        this._show();
        this._focus();
    }

    /** Enter presses the main button, unless there is something to write first. */
    _focus() {
        if (this._page.focus)
            this._page.focus();
        else
            this._primary.grab_focus();
    }

    async _run() {
        const {run} = this._page.primary;
        this._isBusy = true;
        this._show();
        try {
            if (await run?.() ?? true)
                this._go(1);
        } finally {
            this._isBusy = false;
            this._show();
        }
        this._look();
    }

    /** Things also change outside of this window, like the extension of Brave. */
    async _look() {
        try {
            this._status = await this._program.status();
        } catch (error) {
            logError(error);
            return;
        }
        this._pages.forEach(page => page.update?.(this._status));
        this._show();
    }

    _show() {
        const {primary, isOptional = false, isDone = false} = this._page;
        const steps = this._pages.length - 1;
        this._where.subtitle = this._at ? `Adım ${this._at} / ${steps}` : '';
        this._back.visible = this._at > 0;
        this._skip.visible = isOptional && !isDone;
        this._primary.label = this._isBusy ? primary.busyLabel ?? primary.label : primary.label;
        const wasReady = this._primary.sensitive;
        this._primary.sensitive = !this._isBusy && (primary.isReady ?? true);
        if (!wasReady && this._primary.sensitive && !this._page.focus)
            this._primary.grab_focus();
        this._primary.hexpand = false;
        // Keeps the main button on the right when there is nothing to skip.
        this._back.hexpand = !this._skip.visible;
        this._back.halign = Gtk.Align.START;
        this._primary.halign = Gtk.Align.END;
        if (!this._back.visible && !this._skip.visible)
            this._primary.hexpand = true;
        this.defaultWidget = this._primary;
    }
});
