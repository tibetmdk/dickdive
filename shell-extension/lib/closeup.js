import Gio from 'gi://Gio';
import Shell from 'gi://Shell';

/** A sharp picture of a part of the screen, as the bytes of a PNG. */
export function takeCloseup(...area) {
    const screenshot = new Shell.Screenshot();
    const stream = Gio.MemoryOutputStream.new_resizable();
    return new Promise((resolve, reject) => {
        screenshot.screenshot_area(...area.map(Math.round), stream, (_source, result) => {
            try {
                screenshot.screenshot_area_finish(result);
                stream.close(null);
                resolve(stream.steal_as_bytes().toArray());
            } catch (error) {
                reject(error);
            }
        });
    });
}
