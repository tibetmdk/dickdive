// What the pages are made of.
import Adw from 'gi://Adw?version=1';
import Gdk from 'gi://Gdk?version=4.0';
import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk?version=4.0';

/** A heading, a sentence or two below it, and then the rest. */
export function page(title, text, ...children) {
    const box = new Gtk.Box({orientation: Gtk.Orientation.VERTICAL, spacing: 18});
    box.append(new Gtk.Label({label: title, cssClasses: ['title-1'], xalign: 0, wrap: true}));
    if (text)
        box.append(paragraph(text));
    children.forEach(child => box.append(child));
    return box;
}

export function paragraph(text, ...cssClasses) {
    return new Gtk.Label({label: text, xalign: 0, wrap: true, naturalWrapMode: Gtk.NaturalWrapMode.WORD, cssClasses});
}

export function note(text) {
    return paragraph(text, 'dim-label', 'caption');
}

/** Rows on a common card. */
export function card(...rows) {
    const list = new Gtk.ListBox({selectionMode: Gtk.SelectionMode.NONE, cssClasses: ['boxed-list']});
    for (const row of rows) {
        list.append(row);
        // There is nothing to do with the row itself, only with what is in it.
        row.focusable = row instanceof Adw.EntryRow;
        row.activatable = row.focusable;
    }
    return list;
}

/** Something to do, with its number and perhaps a button for it. */
export function step(number, title, subtitle, button = null) {
    const row = new Adw.ActionRow({title, subtitle, useMarkup: false});
    row.add_prefix(new Gtk.Label({label: `${number}`, cssClasses: ['step-number'], valign: Gtk.Align.CENTER}));
    if (button)
        row.add_suffix(button);
    return row;
}

/** Something that is either there or not. */
export class Fact {
    constructor(title, subtitle) {
        this.row = new Adw.ActionRow({title, subtitle, useMarkup: false});
        this._icon = new Gtk.Image();
        this.row.add_prefix(this._icon);
        this.show(false);
    }

    show(isThere, subtitle = null) {
        this._icon.iconName = isThere ? 'object-select-symbolic' : 'content-loading-symbolic';
        this._icon.cssClasses = isThere ? ['fact', 'success'] : ['fact', 'dim-label'];
        if (subtitle)
            this.row.subtitle = subtitle;
    }
}

export function linkButton(label, address) {
    const button = new Gtk.Button({label, valign: Gtk.Align.CENTER, tooltipText: address});
    button.connect('clicked', () => Gio.AppInfo.launch_default_for_uri(address, null));
    return button;
}

export function copyButton(label, text) {
    const button = new Gtk.Button({label, valign: Gtk.Align.CENTER, tooltipText: text});
    button.connect('clicked', () => {
        const type = Gdk.ContentProvider.new_for_value(text);
        button.get_clipboard().set_content(type);
        button.label = 'Kopyalandı';
    });
    return button;
}
