import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {Bubble} from './lib/bubble.js';
import {Hand} from './lib/hand.js';
import {Highlight} from './lib/highlight.js';
import {forgetKeyboard, prepareKeyboard} from './lib/keyboard.js';
import {OverlayService} from './lib/overlayService.js';
import {StopKey} from './lib/stopKey.js';

export default class DickdiveExtension extends Extension {
    enable() {
        prepareKeyboard();
        this._hand = new Hand(isActing => this._bubble.stepAside(isActing));
        this._highlight = new Highlight();
        this._stopKey = new StopKey(() => this._service.emit('Stopped'));
        this._bubble = new Bubble({
            onOpen: () => this._service.emit('Opened'),
            onSubmit: request => this._service.emit('Submitted', request),
            onListen: () => this._service.emit('Spoken', 'request'),
            onStop: () => this._service.emit('Stopped'),
            onDismiss: () => this._highlight.hide(),
        });
        this._service = new OverlayService({
            bubble: this._bubble,
            hand: this._hand,
            highlight: this._highlight,
            stopKey: this._stopKey,
        });

        this._shortcuts = {
            'toggle-bubble': () => this._bubble.toggle(),
            'speak': () => this._service.emit('Spoken', 'request'),
            'dictate': () => this._service.emit('Spoken', 'dictation'),
        };
        const settings = this.getSettings();
        for (const [name, action] of Object.entries(this._shortcuts)) {
            Main.wm.addKeybinding(
                name, settings,
                Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, Shell.ActionMode.NORMAL,
                () => this._whenRunning(action));
        }
    }

    disable() {
        for (const name of Object.keys(this._shortcuts))
            Main.wm.removeKeybinding(name);
        for (const part of [this._service, this._stopKey, this._hand, this._bubble, this._highlight])
            part.destroy();
        forgetKeyboard();
        this._service = this._stopKey = this._bubble = this._highlight = this._hand = null;
    }

    _whenRunning(action) {
        if (this._service.assistantRunning)
            action();
        else
            this._bubble.show('answer', '', 'dickdive kapalı. Uygulamalar menüsünden açabilirsin.');
    }
}
