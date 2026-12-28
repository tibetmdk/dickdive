import Clutter from 'gi://Clutter';
import Meta from 'gi://Meta';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Slider} from 'resource:///org/gnome/shell/ui/slider.js';

/** What is further away than this is not what was aimed at. */
const REACH = 130;
const MOST_LETTERS = 80;

/** The menus of applications are windows of their own, without a way to look inside. */
const LOOKED_INTO = [Meta.WindowType.NORMAL, Meta.WindowType.DIALOG, Meta.WindowType.MODAL_DIALOG];

/**
 * Tells what is at a place on the screen: either the window there, or what can
 * be operated around it in the menus and panels of GNOME itself.
 */
export function lookAt(x, y) {
    const actor = global.stage.get_actor_at_pos(Clutter.PickMode.REACTIVE, x, y);
    const window = windowOf(actor);
    if (window)
        return {window: describeWindow(window)};
    const layer = layerOf(actor);
    return layer ? {targets: [...operable(layer)].filter(({area}) => distance(area, x, y) <= REACH)} : {};
}

function windowOf(actor) {
    for (let it = actor; it; it = it.get_parent()) {
        if (it instanceof Meta.WindowActor)
            return it.metaWindow;
    }
    return null;
}

function describeWindow(window) {
    const {x, y, width, height} = window.get_frame_rect();
    return {
        class: window.get_wm_class()?.toLowerCase() ?? '',
        pid: window.get_pid(),
        area: {x, y, width, height},
        dialog: window.get_window_type() !== Meta.WindowType.NORMAL,
        opaque: !LOOKED_INTO.includes(window.get_window_type()),
    };
}

/** The whole menu, panel or overview that an actor is a part of. */
function layerOf(actor) {
    for (let it = actor; it; it = it.get_parent()) {
        if (it.get_parent() === Main.layoutManager.uiGroup)
            return it;
    }
    return null;
}

function* operable(actor) {
    if (!actor.mapped || !actor.opacity)
        return;
    if (actor.reactive && (actor.canFocus || actor instanceof St.Button)) {
        const {origin, size} = actor.get_transformed_extents();
        const target = {
            name: nameOf(actor),
            area: {x: origin.x, y: origin.y, width: size.width, height: size.height},
        };
        // The handle does not reach the very ends.
        if (actor instanceof Slider)
            target.track = {value: actor.value / (actor.maximumValue || 1), inset: actor._handleRadius ?? 0};
        yield target;
    }
    for (const child of actor.get_children())
        yield* operable(child);
}

function nameOf(actor) {
    const name = actor.accessibleName || actor.labelActor?.text || [...textsIn(actor)].join(' ');
    return name.slice(0, MOST_LETTERS);
}

function* textsIn(actor) {
    if (actor instanceof St.Label && actor.visible)
        yield actor.text;
    for (const child of actor.get_children())
        yield* textsIn(child);
}

function distance({x, y, width, height}, atX, atY) {
    return Math.hypot(
        Math.max(x - atX, 0, atX - x - width),
        Math.max(y - atY, 0, atY - y - height));
}
