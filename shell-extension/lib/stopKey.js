import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

/**
 * Takes over Escape while the assistant is working. The rest of the time the
 * key belongs to the applications.
 */
export class StopKey {
    constructor(onStop) {
        this._action = Meta.KeyBindingAction.NONE;
        this._handler = global.display.connect('accelerator-activated', (_display, action) => {
            if (action === this._action)
                onStop();
        });
    }

    setActive(active) {
        if (active === (this._action !== Meta.KeyBindingAction.NONE))
            return;
        if (active) {
            this._action = global.display.grab_accelerator('Escape', Meta.KeyBindingFlags.NONE);
            this._allow(Shell.ActionMode.NORMAL);
        } else {
            this._allow(Shell.ActionMode.NONE);
            global.display.ungrab_accelerator(this._action);
            this._action = Meta.KeyBindingAction.NONE;
        }
    }

    destroy() {
        this.setActive(false);
        global.display.disconnect(this._handler);
    }

    _allow(mode) {
        Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._action), mode);
    }
}
