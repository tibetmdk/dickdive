import {describeScreen, findOpenApp, waitFor} from './apps.js';

const CLOSING_MS = 3000;

/**
 * Closes windows of an application the way its own button does, so that it can
 * still ask about what is not saved: all of them or only the one used last, and
 * with a connector only those on that screen. Ends when they are gone, and
 * returns the name of the application.
 */
export async function closeApp(name, connector, all) {
    const app = findOpenApp(name);
    const there = app.get_windows()
        .filter(window => !connector || describeScreen(window.get_monitor()).connector === connector);
    if (!there.length)
        throw new Error(`${app.get_name()} o ekranda açık değil`);
    const closed = all ? there : there.slice(0, 1);
    for (const window of closed)
        window.delete(global.display.get_current_time_roundtrip());
    if (!await waitFor(() => !app.get_windows().some(window => closed.includes(window)), CLOSING_MS))
        throw new Error(`${app.get_name()} kapanmadı, kaydedilmemiş bir şeyi soruyor olabilir. Görüntüye bak`);
    return app.get_name();
}
