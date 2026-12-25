import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import {InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const APP_ID = 'io.github.tibetmdk.Dickdive.desktop';

/**
 * Shows the assistant in the dock for as long as it runs. The dock only knows
 * applications with a window, and the assistant has none: so it is added to the
 * running ones, and its icons get a dot and a way to quit. Should a later dock
 * look different inside, the icon still comes and goes, only without the dot.
 */
export class Presence {
    constructor({onActivate, onQuit}) {
        this._onActivate = onActivate;
        this._onQuit = onQuit;
        this._system = Shell.AppSystem.get_default();
        this._injections = new InjectionManager();
        this._app = null;
        this._icons = new Set();
        this._search = 0;
    }

    setRunning(isRunning) {
        if (isRunning === (this._app !== null))
            return;
        if (isRunning)
            this._appear();
        else
            this._leave();
    }

    destroy() {
        this.setRunning(false);
    }

    _appear() {
        this._app = this._system.lookup_app(APP_ID);
        if (!this._app)
            return;
        const app = this._app;
        const search = () => this._searchIcons();
        this._injections.overrideMethod(Shell.AppSystem.prototype, 'get_running', original => function () {
            const running = original.call(this);
            return running.includes(app) ? running : [...running, app];
        });
        Object.defineProperty(app, 'state', {configurable: true, get: () => Shell.AppState.RUNNING});
        app.can_open_new_window = () => false;
        // Every new icon begins with this.
        app.create_icon_texture = size => {
            search();
            return Shell.App.prototype.create_icon_texture.call(app, size);
        };
        this._system.emit('app-state-changed', app);
        search();
    }

    _leave() {
        if (this._search)
            GLib.source_remove(this._search);
        this._search = 0;
        this._injections.clear();
        for (const icon of this._icons)
            this._release(icon);
        this._icons.clear();
        const app = this._app;
        for (const name of ['state', 'can_open_new_window', 'create_icon_texture'])
            delete app[name];
        this._app = null;
        this._system.emit('app-state-changed', app);
    }

    /** An icon is only in its place a moment after it was made. */
    _searchIcons() {
        this._search ||= GLib.idle_add(GLib.PRIORITY_LOW, () => {
            this._search = 0;
            for (const icon of iconsOf(this._app, Main.uiGroup)) {
                if (!this._icons.has(icon))
                    this._mark(icon);
            }
            return GLib.SOURCE_REMOVE;
        });
    }

    _mark(icon) {
        this._icons.add(icon);
        icon.connect('destroy', () => this._icons.delete(icon));
        icon.activate = () => this._onActivate();
        icon.closeAllWindows = () => this._onQuit();
        // Otherwise it would count windows.
        icon._updateWindows = () => {};
        icon.windowsCount = 1;
        icon.running = true;
    }

    _release(icon) {
        for (const name of ['activate', 'closeAllWindows', '_updateWindows'])
            delete icon[name];
        icon.windowsCount = 0;
        icon.running = false;
    }
}

/** Only those of a dock, which count windows. */
function iconsOf(app, actor) {
    if (actor.app === app && 'windowsCount' in actor)
        return [actor];
    return actor.get_children().flatMap(child => iconsOf(app, child));
}
