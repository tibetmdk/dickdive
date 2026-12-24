import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

import {insertText} from './dictation.js';
import {findWindow} from './windows.js';

const ASSISTANT = 'io.github.tibetmdk.Dickdive';
const OBJECT_PATH = '/io/github/tibetmdk/Dickdive/Overlay';

const INTERFACE = `
<node>
  <interface name="io.github.tibetmdk.Dickdive.Overlay">
    <method name="ShowBubble">
      <arg type="s" direction="in" name="kind"/>
      <arg type="s" direction="in" name="text"/>
      <arg type="d" direction="in" name="level"/>
    </method>
    <method name="HideBubble"/>
    <method name="InsertText">
      <arg type="s" direction="in" name="text"/>
    </method>
    <method name="SetBusy">
      <arg type="b" direction="in" name="busy"/>
    </method>
    <method name="MoveCursor">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
    </method>
    <method name="Highlight">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
      <arg type="d" direction="in" name="width"/>
      <arg type="d" direction="in" name="height"/>
      <arg type="s" direction="in" name="note"/>
    </method>
    <method name="ClearHighlight"/>
    <method name="FindWindow">
      <arg type="s" direction="in" name="wm_class"/>
      <arg type="d" direction="out" name="x"/>
      <arg type="d" direction="out" name="y"/>
      <arg type="d" direction="out" name="width"/>
      <arg type="d" direction="out" name="height"/>
    </method>
    <signal name="Opened"/>
    <signal name="Stopped"/>
    <signal name="Submitted">
      <arg type="s" name="text"/>
    </signal>
    <signal name="Spoken">
      <arg type="s" name="purpose"/>
    </signal>
  </interface>
</node>`;

/** The D-Bus door through which the assistant draws on the screen. */
export class OverlayService {
    constructor({bubble, cursor, highlight, stopKey}) {
        this._bubble = bubble;
        this._cursor = cursor;
        this._highlight = highlight;
        this._stopKey = stopKey;
        this._object = Gio.DBusExportedObject.wrapJSObject(INTERFACE, this);
        this._object.export(Gio.DBus.session, OBJECT_PATH);

        this.assistantRunning = false;
        this._watch = Gio.bus_watch_name(
            Gio.BusType.SESSION, ASSISTANT, Gio.BusNameWatcherFlags.NONE,
            () => (this.assistantRunning = true),
            () => {
                this.assistantRunning = false;
                this._stopKey.setActive(false);
            });
    }

    ShowBubble(kind, text, level) {
        this._bubble.show(kind, text, level);
    }

    HideBubble() {
        this._bubble.dismiss();
    }

    InsertText(text) {
        insertText(text);
    }

    SetBusy(busy) {
        this._stopKey.setActive(busy);
    }

    MoveCursor(x, y) {
        this._cursor.moveTo(x, y);
    }

    Highlight(x, y, width, height, note) {
        this._highlight.show({x, y, width, height}, note);
    }

    ClearHighlight() {
        this._highlight.hide();
    }

    FindWindow(wmClass) {
        const {x, y, width, height} = findWindow(wmClass);
        return [x, y, width, height];
    }

    /** Tells the assistant about something the person did. */
    emit(signal, ...texts) {
        const values = texts.length ? new GLib.Variant(`(${'s'.repeat(texts.length)})`, texts) : null;
        this._object.emit_signal(signal, values);
    }

    destroy() {
        Gio.bus_unwatch_name(this._watch);
        this._object.unexport();
    }
}
