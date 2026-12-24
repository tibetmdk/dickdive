import * as Main from 'resource:///org/gnome/shell/ui/main.js';

/** Puts an actor above all windows. Clicks pass through unless it is reactive. */
export function addToScreen(actor) {
    Main.layoutManager.addTopChrome(actor);
}

export function removeFromScreen(actor) {
    Main.layoutManager.removeChrome(actor);
    actor.destroy();
}
