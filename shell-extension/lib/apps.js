import GLib from 'gi://GLib';
import IBus from 'gi://IBus';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const OPENING_MS = 10000;
const CHECK_MS = 50;

/**
 * Opens an application, or brings its window to the front. Ends when the window
 * is really there, and returns the name of the application.
 */
export async function openApp(name) {
    const system = Shell.AppSystem.get_default();
    const app = Shell.AppSystem.search(name).flat()
        .map(id => system.lookup_app(id))
        .find(found => found?.get_app_info().should_show());
    if (!app)
        throw new Error(`“${name}” adında bir uygulama yok, İngilizce adıyla dene`);
    Main.overview.hide();
    app.activate();
    if (!await inFront(app))
        throw new Error(`${app.get_name()} başlatıldı ama penceresi açılmadı`);
    return app.get_name();
}

function inFront(app) {
    const tracker = Shell.WindowTracker.get_default();
    const deadline = GLib.get_monotonic_time() + OPENING_MS * 1000;
    return new Promise(resolve => {
        GLib.timeout_add(GLib.PRIORITY_DEFAULT, CHECK_MS, () => {
            const isThere = tracker.focus_app === app;
            if (!isThere && GLib.get_monotonic_time() < deadline)
                return GLib.SOURCE_CONTINUE;
            resolve(isThere);
            return GLib.SOURCE_REMOVE;
        });
    });
}

/** What the keyboard is talking to right now. The class is empty for nothing. */
export function frontWindow() {
    const shell = Main.overview.visible ? 'gnome-shell' : '';
    return {
        wmClass: shell || (global.display.focus_window?.get_wm_class() ?? ''),
        // Applications tell the input method what kind of field they are in.
        wantsPassword: Main.inputMethod._purpose === IBus.InputPurpose.PASSWORD,
    };
}

/** The screen the person works on: that of the window in front. */
export function workScreen() {
    const index = global.display.focus_window?.get_monitor() ?? global.display.get_current_monitor();
    const {x, y, width, height} = Main.layoutManager.monitors[index] ?? Main.layoutManager.primaryMonitor;
    const connector = global.backend.get_monitor_manager().get_logical_monitors()
        .find(monitor => monitor.get_number() === index)
        ?.get_monitors()[0].get_connector() ?? '';
    return {connector, x, y, width, height};
}
