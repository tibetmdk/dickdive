import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk?version=4.0';

import {note, page, paragraph} from '../parts.js';

const FOLDER = GLib.build_filenamev([GLib.get_user_data_dir(), 'dickdive', 'models']);
const SCRIPT = Gio.File.new_for_uri(import.meta.url).get_parent().resolve_relative_path('../voice-models.sh').get_path();
const TOTAL_MB = 575;
const LOOK_AGAIN_MS = 300;

/** Fetches the models that turn speech into text on this computer. */
export class DictationPage {
    isOptional = true;
    isDone = false;

    constructor(onChange) {
        this._onChange = onChange;
        this._progress = new Gtk.ProgressBar({showText: true, visible: false});
        this._problem = paragraph('', 'error');
        this._problem.visible = false;
        this._saved = paragraph('Dikte hazır.', 'success');
        this._saved.visible = false;
        this.widget = page(
            'Dikte',
            'Ctrl+Alt+Y\'ye basıp konuş, söylediklerin açık olan uygulamaya yazılsın. Bu bilgisayarda çalışır, sesin dışarı çıkmaz.',
            this._progress, this._problem, this._saved,
            note(`${TOTAL_MB} MB'lık ses modeli iner. İndirme sürerken bu pencereyi kapatma. Bunu sonra da yapabilirsin: dock'taki simgeye sağ tıkla, Kurulum'u seç.`));
    }

    get primary() {
        return this.isDone
            ? {label: 'Devam'}
            : {label: 'İndir', busyLabel: 'İndiriliyor…', run: () => this._fetch()};
    }

    update({dictation}) {
        this.isDone = dictation;
        this._saved.visible = dictation;
    }

    async _fetch() {
        this._problem.visible = false;
        this._progress.visible = true;
        const look = GLib.timeout_add(GLib.PRIORITY_DEFAULT, LOOK_AGAIN_MS, () => {
            const megabytes = sizeOf(FOLDER) / 1e6;
            this._progress.fraction = Math.min(megabytes / TOTAL_MB, 1);
            this._progress.text = `${Math.round(megabytes)} / ${TOTAL_MB} MB`;
            return GLib.SOURCE_CONTINUE;
        });
        try {
            const process = Gio.Subprocess.new(['bash', SCRIPT, FOLDER], Gio.SubprocessFlags.STDOUT_SILENCE | Gio.SubprocessFlags.STDERR_SILENCE);
            await process.wait_check_async(null);
            this.isDone = true;
        } catch {
            this._problem.label = 'İndirilemedi. İnternet bağlantını ve boş yeri denetleyip yeniden dene; kaldığı dosyadan sürer.';
            this._problem.visible = true;
        } finally {
            GLib.source_remove(look);
            this._progress.visible = false;
            this._onChange();
        }
        return this.isDone;
    }
}

function sizeOf(folder) {
    try {
        const files = Gio.File.new_for_path(folder).enumerate_children('standard::size', Gio.FileQueryInfoFlags.NONE, null);
        return [...files].reduce((sum, info) => sum + info.get_size(), 0);
    } catch {
        return 0;
    }
}
