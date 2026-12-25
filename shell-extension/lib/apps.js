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
    // Some know an application by what the system calls it.
    const app = [`${name}.desktop`, ...Shell.AppSystem.search(name).flat()]
        .map(id => system.lookup_app(id))
        .find(found => found?.get_app_info().should_show());
    if (!app)
        throw new Error(`“${name}” adında bir uygulama yok, İngilizce adıyla dene. Açık olanlar: ${runningApps().join(', ')}`);
    Main.overview.hide();
    if (!app.get_windows().length)
        app.activate();
    if (!await bringToFront(app))
        throw new Error(`${app.get_name()} başlatıldı ama penceresi açılmadı`);
    return app.get_name();
}

function bringToFront(app) {
    const deadline = GLib.get_monotonic_time() + OPENING_MS * 1000;
    return new Promise(resolve => {
        GLib.timeout_add(GLib.PRIORITY_DEFAULT, CHECK_MS, () => {
            const isThere = isInFront(app);
            if (!isThere && GLib.get_monotonic_time() < deadline) {
                const [latest] = app.get_windows();
                // Without the time of right now, a click made earlier in another
                // window counts as newer, and this one is kept in the back.
                if (latest)
                    Main.activateWindow(latest, global.display.get_current_time_roundtrip());
                return GLib.SOURCE_CONTINUE;
            }
            resolve(isThere);
            return GLib.SOURCE_REMOVE;
        });
    });
}

/** Also true for a dialog of the application, whoever draws it. */
function isInFront(app) {
    const tracker = Shell.WindowTracker.get_default();
    for (let window = global.display.focus_window; window; window = window.get_transient_for()) {
        if (tracker.get_window_app(window) === app)
            return true;
    }
    return false;
}

/** The names of the applications with a window. */
export function runningApps() {
    return Shell.AppSystem.get_default().get_running().map(app => app.get_name());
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
    const {monitors, primaryIndex} = Main.layoutManager;
    return describeScreen(monitors[index] ? index : primaryIndex);
}

/** Every screen on the desk. */
export function screens() {
    return Main.layoutManager.monitors.map((_monitor, index) => describeScreen(index));
}

function describeScreen(index) {
    const {x, y, width, height} = Main.layoutManager.monitors[index];
    const connector = global.backend.get_monitor_manager().get_logical_monitors()
        .find(monitor => monitor.get_number() === index)
        ?.get_monitors()[0].get_connector() ?? '';
    return {connector, x, y, width, height};
}
