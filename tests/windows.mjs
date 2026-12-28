// What the model knows about the windows on the desk, and how it closes them.
import assert from "node:assert/strict";

import { bubble, CALCULATOR, front, startDesk } from "./support/desk.mjs";
import { click, closeApp, finish, openApp, press as keys } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate } from "./support/shell.mjs";

const { live, assistant } = await startDesk();
const isOpen = (window) => evaluate(`!!(${window})`);
const BRAVE = "global.display.list_all_windows().find((w) => /brave/i.test(w.get_wm_class()))";
const openCalculator = async ({ ask }) => {
  live.replies["hesap makinesini aç"] = [openApp("org.gnome.Calculator"), finish()];
  await ask("hesap makinesini aç");
  assert.match(await front(), /calculator/i);
};

const tests = {
  "the model is told what the windows are that it sees": async ({ ask }) => {
    await openCalculator({ ask });
    assert.match(live.seen.inPicture, /önde olan pencere: Calculator \(.+\)\./);
    live.replies["ne açık?"] = [finish("İkisi.")];
    await ask("ne açık?");
    assert.match(live.seen.notes.findLast((note) => /açık pencereler/.test(note)), /- Calculator \(.+\): önde\n- Brave.*: arkada/);
  },
  "what comes up from behind a closed window is not closed as well": async ({ ask }) => {
    if (!await isOpen(CALCULATOR)) await openCalculator({ ask });
    live.replies["hesap makinesini kapat"] = [closeApp("Calculator", "all"), closeApp("Brave", "all"), finish("Kapattım.")];
    const running = ask("hesap makinesini kapat");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    assert.match(await bubble(), /Brave kapatılsın mı\?/);
    assert.equal(await isOpen(CALCULATOR), false);
    assert.match(live.seen.outcomes.at(-1).done, /Calculator kapatıldı/);
    assert.match(live.seen.inPicture, /önde olan pencere: Brave/);
    await ask("hayır");
    await running;
    assert.ok(await isOpen(BRAVE), "Brave was closed");
  },
  "neither the cross in the corner nor keys close an application": async ({ ask }) => {
    const corner = await evaluate(`const f = ${BRAVE}.get_frame_rect(); globalThis.at = [f.x + f.width - 16, f.y + 16]; globalThis.at`);
    const place = { x: corner[0] / 1280, y: corner[1] / 720 };
    live.replies["Brave'i kapat"] = [click(place, "Kapat"), keys("alt+f4", "Brave'i kapatır"), finish("Kapatamadım.")];
    await ask("Brave'i kapat");
    const [cross, combination] = live.seen.outcomes.slice(-3);
    assert.match(cross.error, /close_app.+çarpısıydı: brave-browser/);
    assert.match(combination.error, /close_app/);
    assert.ok(await isOpen(BRAVE), "Brave was closed");
  },
  "an application that is not open is not taken for another one": async ({ ask }) => {
    live.replies["hesabı kapat"] = [closeApp("org.gnome.Calculator", "all"), finish("Açık değil.")];
    assert.equal(await ask("hesabı kapat"), "Açık değil.");
    assert.match(live.seen.outcomes.at(-2).error, /açık değil\. Açık olanlar: Brave/);
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
