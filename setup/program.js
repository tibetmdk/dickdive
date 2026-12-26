import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

Gio._promisify(Gio.Subprocess.prototype, 'communicate_utf8_async');
Gio._promisify(Gio.Subprocess.prototype, 'wait_check_async');

const RESTART_MS = 400;

/** The assistant itself, which knows how things stand and keeps the keys. */
export class Program {
    constructor(binary) {
        this._binary = binary;
    }

    /** What is there and what is missing, see `core/src/setup/status.rs`. */
    status() {
        return this._ask(['setup', 'status']);
    }

    /**
     * Tries a key and keeps it when it works: `{ok, reason}`. It goes over a pipe,
     * because others can read the arguments of a program.
     */
    takeKey(service, key) {
        return this._ask(['setup', 'key', service], key);
    }

    /** Opens the assistant, or opens it anew so that it sees the new keys. */
    async start(isRunning) {
        if (isRunning) {
            await this._run(['ask', 'çık']).catch(() => {});
            await new Promise(resolve => GLib.timeout_add(GLib.PRIORITY_DEFAULT, RESTART_MS, () => {
                resolve();
                return GLib.SOURCE_REMOVE;
            }));
        }
        Gio.Subprocess.new([this._binary, 'run'], Gio.SubprocessFlags.NONE);
    }

    async _ask(args, input = null) {
        return JSON.parse(await this._run(args, input));
    }

    async _run(args, input = null) {
        const flags = Gio.SubprocessFlags.STDIN_PIPE | Gio.SubprocessFlags.STDOUT_PIPE;
        const process = Gio.Subprocess.new([this._binary, ...args], flags);
        const [output] = await process.communicate_utf8_async(input, null);
        if (!process.get_successful())
            throw new Error('dickdive çalıştırılamadı');
        return output;
    }
}
