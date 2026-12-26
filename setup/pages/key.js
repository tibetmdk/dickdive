import Adw from 'gi://Adw?version=1';

import {card, linkButton, note, page, paragraph, step} from '../parts.js';

/** Takes the key of a service. The main button first checks it, and then goes on. */
class KeyPage {
    constructor(program, onChange, service, {title, text, address, steps, notes}) {
        this._program = program;
        this._onChange = onChange;
        this._service = service;
        this.isDone = false;

        this._entry = new Adw.PasswordEntryRow({title: 'Anahtarı buraya yapıştır'});
        this._entry.connect('changed', () => {
            this._problem.visible = false;
            onChange();
        });
        this._entry.connect('entry-activated', () => this._entry.get_root().defaultWidget.activate());
        this._problem = paragraph('', 'error');
        this._problem.visible = false;
        this._saved = paragraph('Anahtar kayıtlı ve çalışıyor. Değiştirmek istersen yenisini yapıştır.', 'success');
        this._saved.visible = false;

        const [first, ...rest] = steps;
        this.widget = page(
            title, text,
            card(step(1, ...first, linkButton('Aç', address)), ...rest.map((texts, at) => step(at + 2, ...texts))),
            card(this._entry), this._problem, this._saved, note(notes));
    }

    get primary() {
        const hasText = this._entry.text.trim() !== '';
        if (this.isDone && !hasText)
            return {label: 'Devam'};
        return {
            label: 'Denetle ve kaydet',
            busyLabel: 'Denetleniyor…',
            isReady: hasText,
            run: () => this._check(),
        };
    }

    update(status) {
        this.isDone = status[this._service];
        this._saved.visible = this.isDone && !this._problem.visible;
    }

    focus() {
        this._entry.grab_focus();
    }

    async _check() {
        const {ok, reason} = await this._program.takeKey(this._service, this._entry.text);
        this._problem.label = reason ?? '';
        this._problem.visible = !ok;
        this._saved.visible = false;
        if (ok) {
            this.isDone = true;
            this._entry.text = '';
        }
        this._onChange();
        return ok;
    }
}

export class GeminiPage extends KeyPage {
    constructor(program, onChange) {
        super(program, onChange, 'gemini', {
            title: 'Gemini anahtarı',
            text: 'dickdive ekranını Google\'ın Gemini modeliyle görür ve seni onunla duyar. Bunun için sana ait bir anahtar gerekir.',
            address: 'https://aistudio.google.com/apikey',
            steps: [
                ['Google AI Studio\'yu aç', 'Google hesabınla giriş yap'],
                ['Anahtar oluştur', '“API anahtarı oluştur” (Create API key) düğmesine bas'],
                ['Kopyala', 'Çıkan uzun kodu kopyalayıp aşağıya yapıştır'],
            ],
            notes: 'Başlamak için kart bilgisi gerekmez. Ücretsiz kullanımda Google, gönderilenleri ürünlerini geliştirmek için kullanabilir; ücretli hesapta kullanmaz. Anahtar yalnızca bu bilgisayarda durur.',
        });
    }
}

export class JevPage extends KeyPage {
    isOptional = true;

    constructor(program, onChange) {
        super(program, onChange, 'jev', {
            title: 'Jev anahtarı',
            text: 'Mikrofon açıkken yanındakiyle de konuşursun. Jev, sözün dickdive\'a mı başkasına mı söylendiğini ayırt eder. Olmadan da çalışır, ama 15 saniye sessizlikte dinlemeyi bırakır.',
            address: 'https://console.typesafe.ai/keys',
            steps: [
                ['TypeSafe konsolunu aç', 'Hesap aç ya da giriş yap'],
                ['Anahtar oluştur', 'Ücretlidir; ayda bir iki dolar tutması beklenir'],
                ['Kopyala', 'Anahtarı kopyalayıp aşağıya yapıştır'],
            ],
            notes: 'Jev\'e yalnızca sözlerin yazısı, yapılan adımlar ve düğme adları gider. Ses ve ekran görüntüsü gitmez.',
        });
    }
}
