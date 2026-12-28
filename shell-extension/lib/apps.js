import GLib from 'gi://GLib';
import IBus from 'gi://IBus';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const OPENING_MS = 10000;
const FOCUSING_MS = 1000;
const CHECK_MS = 50;

/**
 * Opens an application, or brings its window to the front. Ends when the window
 * is really there, and returns the name of the application.
 */
export async function openApp(name) {
    const app = findApp(name);
    Main.overview.hide();
    if (!app.get_windows().length)
        app.activate();
    if (!await bringToFront(app))
        throw new Error(`${app.get_name()} başlatıldı ama penceresi açılmadı`);
    return app.get_name();
}

export function findApp(name) {
    const system = Shell.AppSystem.get_default();
    // Some know an application by what the system calls it.
    const app = [`${name}.desktop`, ...Shell.AppSystem.search(name).flat()]
        .map(id => system.lookup_app(id))
        .find(found => found?.get_app_info().should_show());
    if (!app)
        throw new Error(`“${name}” adında bir uygulama yok, İngilizce adıyla dene. Açık olanlar: ${runningApps().join(', ')}`);
    return app;
}

/** The same, when it has a window. One that is open is meant rather than another. */
export function findOpenApp(name) {
    const wanted = name.toLowerCase();
    const isCalled = app => app.get_id() === `${name}.desktop` || app.get_name().toLowerCase().includes(wanted);
    const app = running().find(isCalled) ?? findApp(name);
    if (!app.get_windows().length)
        throw new Error(`${app.get_name()} açık değil. Açık olanlar: ${runningApps().join(', ')}. Kişi bunlardan birini kastediyor olabilir`);
    return app;
}

function bringToFront(app) {
    return activate(() => app.get_windows()[0], () => isInFront(app), OPENING_MS);
}

/** Tries until a window is in front, or it takes too long. */
export function activate(findWindow, isInFront, patience) {
    return waitFor(isInFront, patience, () => {
        const window = findWindow();
        // Without the time of right now, a click made earlier in another
        // window counts as newer, and this one is kept in the back.
        if (window)
            Main.activateWindow(window, global.display.get_current_time_roundtrip());
    });
}

/** Looks again and again until something is so. Says whether it was in time. */
export function waitFor(isSo, patience, help = () => {}) {
    const deadline = GLib.get_monotonic_time() + patience * 1000;
    return new Promise(resolve => {
        GLib.timeout_add(GLib.PRIORITY_DEFAULT, CHECK_MS, () => {
            const isDone = isSo();
            if (!isDone && GLib.get_monotonic_time() < deadline) {
                help();
                return GLib.SOURCE_CONTINUE;
            }
            resolve(isDone);
            return GLib.SOURCE_REMOVE;
        });
    });
}

/** Also true for a dialog of the application, whoever draws it. */
export function isInFront(app) {
    const tracker = Shell.WindowTracker.get_default();
    for (let window = global.display.focus_window; window; window = window.get_transient_for()) {
        if (tracker.get_window_app(window) === app)
            return true;
    }
    return false;
}

/** The names of the applications with a window. */
export function runningApps() {
    return running().map(app => app.get_name());
}

function running() {
    return Shell.AppSystem.get_default().get_running().filter(app => app.get_windows().length);
}

/** Name, purpose, screen and standing of every window, the one used last first. */
export function openWindows() {
    const tracker = Shell.WindowTracker.get_default();
    const covered = new Set();
    return global.display.get_tab_list(Meta.TabList.NORMAL, global.workspace_manager.get_active_workspace()).map(window => {
        const app = tracker.get_window_app(window);
        const {connector} = describeScreen(window.get_monitor());
        const standing = window.minimized ? 'minimized' : covered.has(connector) ? 'behind' : 'front';
        if (standing === 'front')
            covered.add(connector);
        return [app?.get_name() ?? window.get_title() ?? '', app?.get_description() ?? '', connector, standing];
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

/** The screen of the window in front. */
export function workScreen() {
    const index = global.display.focus_window?.get_monitor() ?? global.display.get_current_monitor();
    const {monitors, primaryIndex} = Main.layoutManager;
    return describeScreen(monitors[index] ? index : primaryIndex);
}

/** Every screen on the desk, the main one first. */
export function screens() {
    const {monitors, primaryIndex} = Main.layoutManager;
    const others = monitors.map((_monitor, index) => index).filter(index => index !== primaryIndex);
    return [primaryIndex, ...others].map(describeScreen);
}

/**
 * Gives the keyboard to the window used last on a screen, when it is with one on
 * another screen. Says whether the keys end up in the right place.
 */
export async function focusScreen(connector) {
    // Menus of the desktop take the keys themselves.
    const isElsewhere = () => !Main.modalCount && global.display.focus_window &&
        describeScreen(global.display.focus_window.get_monitor()).connector !== connector;
    if (!isElsewhere())
        return true;
    const workspace = global.workspace_manager.get_active_workspace();
    const window = global.display.get_tab_list(Meta.TabList.NORMAL, workspace)
        .find(it => !it.minimized && describeScreen(it.get_monitor()).connector === connector);
    return window ? activate(() => window, () => !isElsewhere(), FOCUSING_MS) : false;
}

export function describeScreen(index) {
    const {x, y, width, height} = Main.layoutManager.monitors[index];
    const monitor = global.backend.get_monitor_manager().get_logical_monitors()
        .find(it => it.get_number() === index)?.get_monitors()[0];
    const connector = monitor?.get_connector() ?? '';
    return {connector, title: monitor?.get_product() || connector, x, y, width, height};
}
