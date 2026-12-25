import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import Mtk from 'gi://Mtk';
import Shell from 'gi://Shell';

/**
 * A sharp picture of a part of the screen, as the bytes of a PNG. Our own
 * `actors` are not in it, although the person never sees them go: all of this
 * happens between two frames.
 */
export function takeCloseup(actors, ...area) {
    const [x, y, width, height] = area.map(Math.round);
    const rect = new Mtk.Rectangle({x, y, width, height});
    // Without room to paint in, an actor leaves no trace. Its opacity must not
    // be used for this, because that would end a fading that is under way.
    actors.forEach(actor => actor.set_clip(0, 0, 0, 0));
    let content;
    try {
        content = global.stage.paint_to_content(
            rect, 1, global.stage.get_color_state(), Clutter.PaintFlag.NO_CURSORS);
    } finally {
        actors.forEach(actor => actor.remove_clip());
    }
    return encode(content.get_texture());
}

function encode(texture) {
    const stream = Gio.MemoryOutputStream.new_resizable();
    return new Promise((resolve, reject) => {
        Shell.Screenshot.composite_to_stream(texture, 0, 0, -1, -1, 1, null, 0, 0, 1, stream, (_source, result) => {
            try {
                Shell.Screenshot.composite_to_stream_finish(result);
                stream.close(null);
                resolve(stream.steal_as_bytes().toArray());
            } catch (error) {
                reject(error);
            }
        });
    });
}
