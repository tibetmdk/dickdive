import GLib from 'gi://GLib';

import {Fact, card, copyButton, linkButton, note, page, step} from '../parts.js';

const FOLDER = GLib.build_filenamev([GLib.get_user_data_dir(), 'dickdive', 'brave']);

/** Brave lets nobody else install an extension from a folder, so the person does. */
export class BravePage {
    isOptional = true;
    isDone = false;

    constructor() {
        this._missing = card(step('!', 'Brave kurulu değil', 'Önce onu kur, sonra buraya dön', linkButton('Brave\'i indir', 'https://brave.com/linux/')));
        this._connected = new Fact('Eklenti bekleniyor', 'Yüklediğin an burada görünür');
        this._steps = card(
            step(1, 'Eklentiler sayfasını aç', 'Adresi kopyalayıp Brave\'in adres çubuğuna yapıştır', copyButton('Adresi kopyala', 'brave://extensions')),
            step(2, 'Geliştirici modunu aç', 'Sayfanın sağ üstündeki anahtar'),
            step(3, '“Paketlenmemiş öğe yükle”ye bas', 'Sol üstte çıkar (Load unpacked)'),
            step(4, 'Klasörü seç', 'Açılan pencerede Ctrl+L\'ye bas, yolu yapıştır, Enter\'a bas', copyButton('Yolu kopyala', FOLDER)));
        this.widget = page(
            'Brave eklentisi',
            'Eklenti, sayfadaki düğmelerin gerçek yerini ve adını söyler. Olmadan da çalışır, ama web sayfalarında daha çok ıskalar.',
            this._missing, this._steps, card(this._connected.row),
            note('Eklenti sayfaları yalnızca bu bilgisayardaki dickdive\'a anlatır.'));
    }

    get primary() {
        return {label: 'Devam', isReady: this.isDone};
    }

    update({brave, browser}) {
        this.isDone = browser;
        this._missing.visible = !brave;
        this._steps.sensitive = brave;
        this._connected.row.title = browser ? 'Eklenti bağlandı' : 'Eklenti bekleniyor';
        this._connected.show(browser, browser ? 'Brave ile konuşabiliyorum' : 'Yüklediğin an burada görünür');
    }
}
