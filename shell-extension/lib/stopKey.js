import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

/** How long keys pressed by the assistant take to get through. */
const PASSING_MS = 80;

/**
 * Takes over Escape while the assistant is working. The rest of the time the
 * key belongs to the applications.
 */
export class StopKey {
    constructor(onStop) {
        this._action = Meta.KeyBindingAction.NONE;
        this._isWanted = false;
        this._return = 0;
        this._handler = global.display.connect('accelerator-activated', (_display, action) => {
            if (action === this._action)
                onStop();
        });
    }

    setActive(active) {
        this._isWanted = active;
        if (!this._return)
            this._update();
    }

    /** Lets the assistant itself press Escape without stopping anything. */
    stepAside() {
        if (this._return)
            GLib.source_remove(this._return);
        this._return = GLib.timeout_add(GLib.PRIORITY_DEFAULT, PASSING_MS, () => {
            this._return = 0;
            this._update();
            return GLib.SOURCE_REMOVE;
        });
        this._release();
    }

    destroy() {
        if (this._return)
            GLib.source_remove(this._return);
        this._release();
        global.display.disconnect(this._handler);
    }

    _update() {
        if (this._isWanted)
            this._take();
        else
            this._release();
    }

    _take() {
        if (this._action !== Meta.KeyBindingAction.NONE)
            return;
        this._action = global.display.grab_accelerator('Escape', Meta.KeyBindingFlags.NONE);
        this._allow(Shell.ActionMode.NORMAL);
    }

    _release() {
        if (this._action === Meta.KeyBindingAction.NONE)
            return;
        this._allow(Shell.ActionMode.NONE);
        global.display.ungrab_accelerator(this._action);
        this._action = Meta.KeyBindingAction.NONE;
    }

    _allow(mode) {
        Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._action), mode);
    }
}
