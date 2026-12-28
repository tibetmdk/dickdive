// Two screens on the desk: which one is looked at, and where the keys go.
import assert from "node:assert/strict";
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { delimiter, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { bubble, CALCULATOR, closeCalculator, front, startDesk, title } from "./support/desk.mjs";
import { click, finish, moveApp, openApp, otherScreen, press as keys } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, startListening, stopEverything } from "./support/shell.mjs";

// Stands before the real one, and lets a stream go on without a picture.
const shims = join(process.env.XDG_RUNTIME_DIR, "shims");
const fault = join(shims, "fault");
mkdirSync(shims);
writeFileSync(join(shims, "gst-launch-1.0"), `#!/bin/sh
fault=$(cat "${fault}" 2>/dev/null)
case "$fault $*" in
  "silent "*pipewiresrc*) exec sleep 60 ;;
  "blind "*pipewiresrc*) exec sleep 60 ;;
  "blind "*) exit 1 ;;
esac
PATH=\${PATH#*:} exec gst-launch-1.0 "$@"
`, { mode: 0o755 });
process.env.PATH = `${shims}${delimiter}${process.env.PATH}`;

const { live, assistant, placeOf } = await startDesk();
/** What the assistant wrote down so far. */
const journal = () => readFileSync(join(assistant.journal, readdirSync(assistant.journal)[0], "log.txt"), "utf8");
const screenOfCalculator = () => evaluate(`${CALCULATOR}.get_monitor()`);
const lastOutcome = () => live.seen.outcomes.at(-2);
const focusSecond = async () => {
  await evaluate(`Main.activateWindow(${CALCULATOR});`);
  await until(async () => /calculator/i.test(await front()), "the other window to be in front");
};
/** Has the person work with something on the second screen. */
const openOnSecond = async () => {
  await evaluate("imports.gi.Shell.AppSystem.get_default().lookup_app('org.gnome.Calculator.desktop').activate();");
  await until(() => evaluate(`!!${CALCULATOR}`), "the calculator");
  // A window that has not been shown yet is put back to where it was.
  await until(async () => {
    await evaluate(`${CALCULATOR}.move_to_monitor(1);`);
    await sleep(300);
    return evaluate(`${CALCULATOR}.get_monitor() === 1`);
  }, "the calculator to be on the second screen");
  await focusSecond();
};

const tests = {
  "it stays with the main screen, wherever the person has clicked": async ({ ask, page }) => {
    const place = await placeOf(page, "#login");
    await openOnSecond();
    await page.evaluate("document.title = 'Temiz'");
    live.replies["giriş yap"] = [click(place, "Giriş yap"), finish("Tıkladım")];
    await ask("giriş yap");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    // What is typed must not end up in the chat on the other screen either.
    await focusSecond();
    live.replies["yaz"] = [keys("tab", "sonraki alana geçer"), finish("Yazdım")];
    await ask("yaz");
    assert.equal(lastOutcome().error, undefined);
    assert.match(await front(), /brave/i);
    assert.match(live.seen.notes.find((note) => /other_screen/.test(note)), /2 ekranı var, soldan sağa: sol ekran \(.+, ana ekran\), sağ ekran \(.+\)\./);
  },
  "it goes along to the screen of an application it opens": async ({ ask }) => {
    live.replies["hesaba geç"] = [openApp("org.gnome.Calculator"), click({ x: 0.9, y: 0.9 }, "boşluk"), finish("Geçtim")];
    await ask("hesaba geç");
    assert.match(live.seen.outcomes.at(-3).done, /açıldı\. Görüntü artık .+ ekranından geliyor/);
    assert.ok((await evaluate("global.get_pointer()"))[0] > 1280);
    // The next one begins on the main screen again.
    live.replies["buraya bas"] = [click({ x: 0.5, y: 0.95 }, "boşluk"), finish("Tıkladım")];
    await ask("buraya bas");
    assert.ok((await evaluate("global.get_pointer()"))[0] < 1280);
    await closeCalculator();
  },
  "the model can look at the other screen": async ({ ask }) => {
    assert.ok(live.seen.notes.some((note) => /other_screen/.test(note)));
    live.replies["öteki ekran"] = [otherScreen(), click({ x: 0.5, y: 0.5 }, "duvar kağıdı"), finish("Bitti.")];
    await ask("öteki ekran");
    const [x] = await evaluate("global.get_pointer()");
    assert.ok(x > 1280, `pointer at ${x}`);
    // It was shown before the model asked for it.
    assert.match(live.seen.outcomes.at(-3).done, /zaten bu ekran görünüyor: sağ ekran/);
    live.replies["hava nasıl"] = [otherScreen(), finish("Bilmiyorum.")];
    await ask("hava nasıl");
    assert.match(lastOutcome().error, /öteki ekrandan söz etmedi/);
    // The next request is about the main screen again.
    live.replies["bu ekran"] = [{ name: "wait", args: { seconds: 0.2 } }, click({ x: 0.5, y: 0.9 }, "boşluk"), finish("Bitti.")];
    await ask("bu ekran");
    assert.ok((await evaluate("global.get_pointer()"))[0] < 1280);
  },
  "a window goes to the screen that was asked for": async ({ ask, page }) => {
    await openOnSecond();
    // Another window has the keyboard, and must stay where it is.
    await evaluate("Main.activateWindow(global.display.list_all_windows().find((w) => /brave/i.test(w.get_wm_class())));");
    live.replies["hesabı ana ekranıma taşır mısın"] = [moveApp("org.gnome.Calculator", "main"), finish()];
    await ask("hesabı ana ekranıma taşır mısın");
    assert.match(lastOutcome().done, /taşındı: sol ekran \(.+, ana ekran\)$/);
    assert.equal(await screenOfCalculator(), 0);
    live.replies["öbürüne taşı"] = [moveApp("org.gnome.Calculator", "other"), finish()];
    await ask("öbürüne taşı");
    assert.match(lastOutcome().done, /taşındı: sağ ekran .+\. Görüntü artık .+ ekranından geliyor/);
    assert.equal(await screenOfCalculator(), 1);
    live.replies["sola al"] = [moveApp("org.gnome.Calculator", "left"), finish()];
    await ask("sola al");
    assert.equal(await screenOfCalculator(), 0);
    assert.equal(await page.evaluate("document.hidden"), false);
    await closeCalculator();
    live.replies["kapalıyı taşı"] = [moveApp("org.gnome.Calculator", "other"), finish("Açık değil.")];
    await ask("kapalıyı taşı");
    assert.match(lastOutcome().error, /açık değil\. Açık olanlar: /);
  },
  "of two windows the one that is not there yet is moved": async ({ ask }) => {
    await openOnSecond();
    const APP = "imports.gi.Shell.AppSystem.get_default().lookup_app('org.gnome.Calculator.desktop')";
    const places = () => evaluate(`globalThis.at = ${APP}.get_windows().map((w) => w.get_monitor()).sort(); globalThis.at`);
    await evaluate(`${APP}.open_new_window(-1);`);
    await until(async () => (await places()).length === 2, "the second calculator");
    // The one used last is on the main screen already.
    await until(async () => {
      await evaluate(`${APP}.get_windows()[0].move_to_monitor(0); ${APP}.get_windows()[1].move_to_monitor(1);`);
      await sleep(300);
      return (await places()).join() === "0,1";
    }, "one window on each screen");
    live.replies["öbür hesabı da buraya taşı"] = [moveApp("org.gnome.Calculator", "main"), finish()];
    await ask("öbür hesabı da buraya taşı");
    assert.ok((await places()).every((screen) => screen === 0), "one stayed on the other screen");
    await evaluate(`${APP}.get_windows().forEach((w) => w.delete(0));`);
    await until(async () => (await places()).length === 0, "the calculators to go");
  },
  "what is said about another screen is only taken once that was shown": async () => {
    const answer = "Sağ ekranda bir hesap makinesi var.";
    live.replies["Sağ ekranda ne var?"] = [finish(answer)];
    await startListening();
    await until(() => live.seen.requests.at(-1) === "*", "the microphone", 80);
    live.act(finish("Tamam."));
    await until(async () => (await bubble()) === "Tamam.", "the first answer");
    const before = live.seen.picture;
    live.say("Sağ ekranda ne var?");
    // As it really happened: it told what is on the screen that it saw.
    live.act(finish("Sağ ekranda bir video oynuyor."));
    await until(async () => (await bubble()) === answer, "the answer about the right screen");
    assert.match(live.seen.outcomes.at(-2).error, /başka bir ekrandan söz etti/);
    assert.match(live.seen.notes.at(-1), /Görüntü artık oradan geliyor: sağ ekran \(/);
    assert.notEqual(live.seen.picture, before);
    await stopEverything();
  },
  "asked about both screens, the model sees both": async ({ ask }) => {
    live.replies["iki ekranımı da görüyor musun?"] = [finish("Evet, ikisini de.")];
    const { length } = live.seen.glimpses;
    assert.equal(await ask("iki ekranımı da görüyor musun?"), "Evet, ikisini de.");
    assert.equal(live.seen.glimpses.length, length + 1);
    assert.ok(live.seen.glimpses.at(-1).length > 1000 && live.seen.glimpses.at(-1) !== live.seen.picture);
    assert.match(live.seen.notes.at(-2), /öteki ekranının şimdiki hâli: sağ ekran \(/);
    assert.match(live.seen.notes.at(-1), /canlı görüntü şu ekrandan: sol ekran \(.+, ana ekran\)/);
  },
  "putting a window away does not take the work to another screen": async ({ ask }) => {
    await openOnSecond();
    await evaluate("Main.activateWindow(global.display.list_all_windows().find((w) => /brave/i.test(w.get_wm_class())));");
    live.replies["uygulamayı küçült"] = [keys("super+h", "küçültür"), finish()];
    await ask("uygulamayı küçült");
    assert.doesNotMatch(lastOutcome().done, /Görüntü artık/);
    await evaluate("Main.activateWindow(global.display.list_all_windows().find((w) => /brave/i.test(w.get_wm_class())));");
    await closeCalculator();
  },
  "a screen whose stream shows nothing is seen all the same": async ({ ask }) => {
    live.replies["monitöre bak"] = [{ name: "wait", args: { seconds: 0.2 } }, otherScreen("right"), finish("Baktım.")];
    // Only the second one: the first is already being watched by then.
    const running = ask("monitöre bak");
    await until(() => live.seen.requests.at(-1) === "monitöre bak", "the request");
    writeFileSync(fault, "silent");
    const before = live.seen.picture;
    const started = Date.now();
    await running.finally(() => rmSync(fault));
    const took = Date.now() - started;
    assert.match(journal(), /the stream shows nothing, taking pictures instead/);
    assert.match(lastOutcome().done, /öteki ekran gösteriliyor/);
    assert.ok(live.seen.picture.length > 1000 && live.seen.picture !== before);
    assert.ok(took < 3500, `it took ${took} ms`);
    return `${took} ms`;
  },
  "a screen that cannot be shown is not said to be seen": async ({ ask }) => {
    live.replies["monitörde ne var"] = [{ name: "wait", args: { seconds: 0.2 } }, otherScreen("right"), click({ x: 0.5, y: 0.95 }, "boşluk"), finish("Göremiyorum.")];
    const running = ask("monitörde ne var");
    await until(() => live.seen.requests.at(-1) === "monitörde ne var", "the request");
    writeFileSync(fault, "blind");
    await running.finally(() => rmSync(fault));
    assert.match(live.seen.outcomes.at(-3).done, /AMA .+ ekranı gösterilemiyor: görüntü hâlâ .+ ekranından geliyor/);
    assert.ok((await evaluate("global.get_pointer()"))[0] < 1280, "it clicked where it cannot see");
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
