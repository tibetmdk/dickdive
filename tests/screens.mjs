// Two screens on the desk: which one is looked at, and where the keys go.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { CALCULATOR, closeCalculator, front, startDesk, title } from "./support/desk.mjs";
import { click, finish, openApp, otherScreen, press as keys } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate } from "./support/shell.mjs";

const { live, assistant, placeOf } = await startDesk();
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
    assert.match(live.seen.notes.find((note) => /other_screen/.test(note)), /ana ekranı var: .+\. Şu an görünmeyen: .+ \(sağda\)/);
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
    live.replies["hava nasıl"] = [otherScreen(), finish("Bilmiyorum.")];
    await ask("hava nasıl");
    assert.match(lastOutcome().error, /öteki ekrandan söz etmedi/);
    // The next request is about the main screen again.
    live.replies["bu ekran"] = [{ name: "wait", args: { seconds: 0.2 } }, click({ x: 0.5, y: 0.9 }, "boşluk"), finish("Bitti.")];
    await ask("bu ekran");
    assert.ok((await evaluate("global.get_pointer()"))[0] < 1280);
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
