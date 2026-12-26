// The window that leads through the setup. Started by `dickdive setup`, which gives
// the path of the program itself.
import Adw from 'gi://Adw?version=1';
import Gdk from 'gi://Gdk?version=4.0';
import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk?version=4.0';
import System from 'system';

import {Program} from './program.js';
import {SetupWindow} from './window.js';

const [binary = 'dickdive'] = System.programArgs;
const app = new Adw.Application({applicationId: 'io.github.tibetmdk.Dickdive.Setup'});

app.connect('startup', () => {
    const style = new Gtk.CssProvider();
    style.load_from_file(Gio.File.new_for_uri(import.meta.url).get_parent().get_child('style.css'));
    Gtk.StyleContext.add_provider_for_display(
        Gdk.Display.get_default(), style, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION);
});
app.connect('activate', () => {
    const window = app.activeWindow ?? new SetupWindow(app, new Program(binary));
    window.present();
});

await app.runAsync([]);
