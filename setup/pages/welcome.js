import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk?version=4.0';

import {Fact, card, page} from '../parts.js';

const ORB = Gio.File.new_for_uri(import.meta.url).get_parent().resolve_relative_path('../orb.svg').get_path();

/** What is about to come, and what of it is there already. */
export class WelcomePage {
    primary = {label: 'Başlayalım'};

    constructor() {
        this._gemini = new Fact('Gemini anahtarı', 'Ücretsiz alınır, yaklaşık iki dakika sürer');
        this._jev = new Fact('Jev anahtarı', 'İsteğe bağlı. Kiminle konuştuğunu ayırt eder');
        this._browser = new Fact('Brave eklentisi', 'Web sayfalarında doğru düğmeyi bulmasını sağlar');
        this._dictation = new Fact('Dikte', 'İsteğe bağlı. Söylediğini yazıya döker');
        this._desktop = new Fact('Yeni oturum', 'Oturumu bir kez kapatıp açman gerekir');
        const facts = [this._gemini, this._jev, this._browser, this._dictation, this._desktop];
        this.widget = page(
            'dickdive\'a hoş geldin',
            'Ne istediğini söyle ya da yaz, gerçek fare ve klavyeyle senin yerine yapsın. Önce birkaç şeyi hazırlayalım; hepsi beş dakika kadar sürer.',
            card(...facts.map(fact => fact.row)));
        this.widget.prepend(new Gtk.Picture({file: Gio.File.new_for_path(ORB), heightRequest: 96, canShrink: true, halign: Gtk.Align.START}));
    }

    update({gemini, jev, browser, dictation, desktop}) {
        this._gemini.show(gemini);
        this._jev.show(jev);
        this._browser.show(browser);
        this._dictation.show(dictation);
        this._desktop.show(desktop === 'ready');
    }
}
