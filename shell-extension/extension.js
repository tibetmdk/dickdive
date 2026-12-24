import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {Bubble} from './lib/bubble.js';
import {Cursor} from './lib/cursor.js';
import {Highlight} from './lib/highlight.js';
import {OverlayService} from './lib/overlayService.js';
import {StopKey} from './lib/stopKey.js';

const SHORTCUT = 'toggle-bubble';

export default class DickdiveExtension extends Extension {
    enable() {
        this._cursor = new Cursor();
        this._highlight = new Highlight();
        this._stopKey = new StopKey(() => this._service.emitStopped());
        this._bubble = new Bubble({
            onOpen: () => this._service.emitOpened(),
            onSubmit: text => this._service.emitSubmitted(text),
            onDismiss: () => this._clearScreen(),
        });
        this._service = new OverlayService({
            bubble: this._bubble,
            cursor: this._cursor,
            highlight: this._highlight,
            stopKey: this._stopKey,
        });

        Main.wm.addKeybinding(
            SHORTCUT, this.getSettings(),
            Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, Shell.ActionMode.NORMAL,
            () => this._onShortcut());
    }

    disable() {
        Main.wm.removeKeybinding(SHORTCUT);
        for (const part of [this._service, this._stopKey, this._bubble, this._highlight, this._cursor])
            part.destroy();
        this._service = this._stopKey = this._bubble = this._highlight = this._cursor = null;
    }

    _onShortcut() {
        if (this._service.assistantRunning)
            this._bubble.toggle();
        else
            this._bubble.showAnswer('dickdive kapalı. Uygulamalar menüsünden açabilirsin.');
    }

    _clearScreen() {
        this._highlight.hide();
        this._cursor.hide();
    }
}
