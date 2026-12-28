import {activate, describeScreen, findApp, isInFront} from './apps.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const MOVING_MS = 2000;

/**
 * Takes a window of an application to a screen, and to the front there: the one
 * used last of those that are elsewhere. Without a screen it goes to the next one.
 * Ends when it has arrived, and returns the name of the application.
 */
export async function moveApp(name, connector) {
    const app = findApp(name);
    const windows = app.get_windows();
    if (!windows.length)
        throw new Error(`${app.get_name()} açık değil, önce open_app ile aç`);
    const {monitors} = Main.layoutManager;
    const index = connector
        ? monitors.findIndex((_monitor, at) => describeScreen(at).connector === connector)
        : (windows[0].get_monitor() + 1) % monitors.length;
    if (index < 0)
        throw new Error('o ekran bulunamadı');
    const window = windows.find((it) => it.get_monitor() !== index) ?? windows[0];
    Main.overview.hide();
    if (window.minimized)
        window.unminimize();
    // One that is only just being shown may be put back to where it was.
    const isThere = () => window.get_monitor() === index && isInFront(app);
    const bring = () => {
        if (window.get_monitor() !== index)
            window.move_to_monitor(index);
        return window;
    };
    if (!await activate(bring, isThere, MOVING_MS))
        throw new Error(`${app.get_name()} taşınamadı, penceresi yerinden oynamıyor`);
    return app.get_name();
}
