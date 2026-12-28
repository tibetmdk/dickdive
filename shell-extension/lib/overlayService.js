import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

import {focusScreen, frontWindow, openApp, openWindows, runningApps, screens, workScreen} from './apps.js';
import {takeCloseup} from './closeup.js';
import {closeApp} from './closing.js';
import {insertText} from './dictation.js';
import {pressKeys} from './keyboard.js';
import {moveApp} from './moving.js';
import {lookAt} from './targets.js';
import {findWindow} from './windows.js';

const ASSISTANT = 'io.github.tibetmdk.Dickdive';
const FAILED = 'io.github.tibetmdk.Dickdive.Failed';
const OBJECT_PATH = '/io/github/tibetmdk/Dickdive/Overlay';

const INTERFACE = `
<node>
  <interface name="io.github.tibetmdk.Dickdive.Overlay">
    <method name="ShowBubble">
      <arg type="s" direction="in" name="kind"/>
      <arg type="s" direction="in" name="asked"/>
      <arg type="s" direction="in" name="text"/>
    </method>
    <method name="HearVoice">
      <arg type="d" direction="in" name="loudness"/>
    </method>
    <method name="OrbArea">
      <arg type="d" direction="out" name="x"/>
      <arg type="d" direction="out" name="y"/>
      <arg type="d" direction="out" name="width"/>
      <arg type="d" direction="out" name="height"/>
    </method>
    <method name="BubbleAreas">
      <arg type="a(dddd)" direction="out" name="areas"/>
    </method>
    <method name="HideBubble"/>
    <method name="InsertText">
      <arg type="s" direction="in" name="text"/>
    </method>
    <method name="SetBusy">
      <arg type="b" direction="in" name="busy"/>
    </method>
    <method name="Rest"/>
    <method name="Click">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
      <arg type="u" direction="in" name="button"/>
      <arg type="u" direction="in" name="times"/>
    </method>
    <method name="Point">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
    </method>
    <method name="Drag">
      <arg type="d" direction="in" name="from_x"/>
      <arg type="d" direction="in" name="from_y"/>
      <arg type="d" direction="in" name="to_x"/>
      <arg type="d" direction="in" name="to_y"/>
    </method>
    <method name="Trace">
      <arg type="aa(dd)" direction="in" name="strokes"/>
    </method>
    <method name="Scroll">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
      <arg type="b" direction="in" name="down"/>
      <arg type="u" direction="in" name="steps"/>
    </method>
    <method name="LookAt">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
      <arg type="s" direction="out" name="json"/>
    </method>
    <method name="Closeup">
      <arg type="d" direction="in" name="x"/>
      <arg type="d" direction="in" name="y"/>
      <arg type="d" direction="in" name="width"/>
      <arg type="d" direction="in" name="height"/>
      <arg type="ay" direction="out" name="png"/>
    </method>
    <method name="PressKeys">
      <arg type="as" direction="in" name="names"/>
    </method>
    <method name="OpenApp">
      <arg type="s" direction="in" name="name"/>
      <arg type="s" direction="out" name="opened"/>
    </method>
    <method name="MoveApp">
      <arg type="s" direction="in" name="name"/>
      <arg type="s" direction="in" name="connector"/>
      <arg type="s" direction="out" name="moved"/>
    </method>
    <method name="CloseApp">
      <arg type="s" direction="in" name="name"/>
      <arg type="s" direction="in" name="connector"/>
      <arg type="b" direction="in" name="all"/>
      <arg type="s" direction="out" name="closed"/>
    </method>
    <method name="Windows">
      <arg type="a(ssss)" direction="out" name="windows"/>
    </method>
    <method name="RunningApps">
      <arg type="as" direction="out" name="names"/>
    </method>
    <method name="FrontWindow">
      <arg type="s" direction="out" name="wm_class"/>
      <arg type="b" direction="out" name="wants_password"/>
    </method>
    <method name="WorkScreen">
      <arg type="s" direction="out" name="connector"/>
      <arg type="s" direction="out" name="title"/>
      <arg type="d" direction="out" name="x"/>
      <arg type="d" direction="out" name="y"/>
      <arg type="d" direction="out" name="width"/>
      <arg type="d" direction="out" name="height"/>
    </method>
    <method name="Screens">
      <arg type="a(ssdddd)" direction="out" name="screens"/>
    </method>
    <method name="FocusScreen">
      <arg type="s" direction="in" name="connector"/>
      <arg type="b" direction="out" name="is_there"/>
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
    constructor({bubble, hand, highlight, stopKey, presence}) {
        this._bubble = bubble;
        this._hand = hand;
        this._highlight = highlight;
        this._stopKey = stopKey;
        this._presence = presence;
        this._object = Gio.DBusExportedObject.wrapJSObject(INTERFACE, this);
        this._object.export(Gio.DBus.session, OBJECT_PATH);

        this._assistant = null;
        this._watch = Gio.bus_watch_name(
            Gio.BusType.SESSION, ASSISTANT, Gio.BusNameWatcherFlags.NONE,
            (_bus, _name, owner) => {
                this._assistant = owner;
                this._presence.setRunning(true);
                this._bubble.rest();
            },
            () => {
                this._assistant = null;
                this._stopKey.setActive(false);
                this._hand.rest();
                this._presence.setRunning(false);
                this._bubble.putAway();
            });
    }

    get assistantRunning() {
        return this._assistant !== null;
    }

    ShowBubble(kind, asked, text) {
        if (kind === 'rest')
            this._bubble.rest();
        else
            this._bubble.show(kind, asked, text);
    }

    HearVoice(loudness) {
        this._bubble.hear(loudness);
    }

    OrbArea() {
        const {x, y, width, height} = this._bubble.orbArea;
        return [x, y, width, height];
    }

    /** Everything of the bubble that can be read, for leaving it out of pictures. */
    BubbleAreas() {
        return this._bubble.areas.map(({x, y, width, height}) => [x, y, width, height]);
    }

    HideBubble() {
        this._bubble.dismiss();
    }

    InsertTextAsync([text], invocation) {
        this._serve(invocation, () => insertText(text));
    }

    /** The end of the work also ends whatever the hand is still doing. */
    SetBusy(busy) {
        this._stopKey.setActive(busy);
        if (!busy)
            this._hand.rest();
    }

    RestAsync(_args, invocation) {
        this._serve(invocation, () => this._hand.rest());
    }

    ClickAsync([x, y, button, times], invocation) {
        this._serve(invocation, () => this._hand.click(x, y, button, times));
    }

    PointAsync([x, y], invocation) {
        this._serve(invocation, () => this._hand.point(x, y));
    }

    DragAsync(places, invocation) {
        this._serve(invocation, () => this._hand.drag(...places));
    }

    TraceAsync([strokes], invocation) {
        this._serve(invocation, () => this._hand.trace(strokes));
    }

    ScrollAsync([x, y, down, steps], invocation) {
        this._serve(invocation, () => this._hand.scroll(x, y, down, steps));
    }

    LookAtAsync([x, y], invocation) {
        this._serve(invocation, () => {
            // The bubble is not what the assistant aims at.
            this._bubble.stepAside(true);
            try {
                return JSON.stringify(lookAt(x, y));
            } finally {
                this._bubble.stepAside(false);
            }
        }, 's');
    }

    CloseupAsync([x, y, width, height], invocation) {
        const ours = [this._bubble.actor, this._hand.ring];
        this._serve(invocation, () => takeCloseup(ours, x, y, width, height), 'ay');
    }

    PressKeysAsync([names], invocation) {
        this._serve(invocation, () => {
            this._stopKey.stepAside();
            pressKeys(names);
        });
    }

    OpenAppAsync([name], invocation) {
        this._serve(invocation, () => openApp(name), 's');
    }

    MoveAppAsync([name, connector], invocation) {
        this._serve(invocation, () => moveApp(name, connector), 's');
    }

    CloseAppAsync([name, connector, all], invocation) {
        this._serve(invocation, () => closeApp(name, connector, all), 's');
    }

    Windows() {
        return openWindows();
    }

    RunningApps() {
        return runningApps();
    }

    FrontWindow() {
        const {wmClass, wantsPassword} = frontWindow();
        return [wmClass, wantsPassword];
    }

    WorkScreen() {
        return listed(workScreen());
    }

    Screens() {
        return screens().map(listed);
    }

    FocusScreenAsync([connector], invocation) {
        this._serve(invocation, () => focusScreen(connector), 'b');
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

    /**
     * Does something only the assistant may ask for. Other programs can reach
     * this door as well, but must not get to use the mouse and the keyboard.
     */
    async _serve(invocation, work, signature = '') {
        try {
            if (invocation.get_sender() !== this._assistant)
                throw new Error('yalnızca dickdive isteyebilir');
            const result = await work();
            invocation.return_value(signature ? new GLib.Variant(`(${signature})`, [result]) : null);
        } catch (error) {
            invocation.return_dbus_error(FAILED, error.message);
        }
    }

    destroy() {
        // The screen is being locked, and nobody should be listened to then.
        this.emit('Stopped');
        Gio.bus_unwatch_name(this._watch);
        this._object.unexport();
    }
}

function listed({connector, title, x, y, width, height}) {
    return [connector, title, x, y, width, height];
}
