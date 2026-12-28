// The assistant working on the screen itself: the real pointer, the real
// keyboard and real windows, with a stand-in for the model that watches.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { asked, bubble, closeCalculator, front, startDesk, title } from "./support/desk.mjs";
import { click, findOnPage, finish, openApp, scroll, press as keys, write } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { clickPointer, evaluate, movePointer, press, screenshot } from "./support/shell.mjs";

const { live, assistant, placeOf } = await startDesk();
const isWorking = () => evaluate("ext._stopKey._action !== 0");
const stopButton = () => evaluate(`
  const stop = ext._bubble._view._pill._stop;
  const [x, y] = stop.get_transformed_position();
  globalThis.at = [x + stop.width / 2, y + stop.height / 2]; globalThis.at`);
const lastOutcome = () => live.seen.outcomes.at(-2);
const mail = (page) => page.evaluate("document.querySelector('#mail').value");

const tests = {
  "a request is carried out with the real pointer": async ({ ask, page }) => {
    const place = await placeOf(page, "#login");
    live.replies["giriş yap"] = [click(place, "Giriş yap"), finish("Tıkladım.")];
    assert.equal(await ask("giriş yap"), "Tıkladım.");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    const [x, y] = await evaluate("global.get_pointer()");
    assert.ok(Math.abs(x - place.x * 1280) < 3 && Math.abs(y - place.y * 720) < 3, `pointer at ${x}, ${y}`);
    // Only a real pointer makes the page notice that it is there.
    assert.equal(await page.evaluate("document.querySelector('button:hover')?.id"), "login");
  },
  "the model sees the screen with the request and after each step": async () => {
    assert.ok(live.seen.pictures > 0);
    assert.deepEqual(live.seen.blind, []);
    assert.match(live.seen.requests[1], /^İstek: giriş yap\nŞimdiye kadar yaptıkların:\n1\. “Giriş yap” tıklandı, ekran değişti\nEkranın şimdiki hâli bu\. Önce/);
    assert.equal(live.seen.key, "test-key");
  },
  "the model sees what is behind our bubble, and the person the bubble": async ({ ask, page }) => {
    // Messages of the desktop come and go in the same place.
    await evaluate("Main.messageTray.getSources().forEach((source) => source.destroy());");
    await until(() => evaluate("!Main.messageTray._banner"), "the messages to go");
    // The bubble has to say something while the picture is taken.
    live.replies["öneriyi kapat"] = [{ name: "wait", args: { seconds: 0.3 } }, { name: "wait", args: { seconds: 2 } }];
    const running = ask("öneriyi kapat");
    await until(() => live.seen.requests.at(-1).startsWith("İstek: öneriyi kapat"), "the second picture");
    const areas = await evaluate("globalThis.areas = [...ext._bubble.areas, ext._bubble.orbArea]; areas");
    assert.equal(areas.length, 3);
    const seen = live.seen.picture;
    const shot = async (name) => {
      const file = join(tmpdir(), `dickdive-${process.pid}-${name}.png`);
      await screenshot(file);
      const picture = readFileSync(file, "base64");
      rmSync(file);
      return picture;
    };
    const withBubble = await shot("with");
    await press("Escape");
    await running;
    await evaluate("ext._bubble.putAway();");
    await until(async () => !(await evaluate("ext._bubble._view.actor.visible")), "the bubble to go", 100);
    const without = await shot("without");
    /** How much of these areas looks different, in parts of a hundred. Small, because letters are shrunk in their own way. */
    const difference = (one, other) => page.evaluate(`(async () => {
      const [a, b] = await Promise.all([${JSON.stringify(one)}, ${JSON.stringify(other)}].map(async (data) => {
        const image = await createImageBitmap(await (await fetch("data:image/png;base64," + data)).blob());
        const canvas = new OffscreenCanvas(256, 144).getContext("2d");
        canvas.imageSmoothingQuality = "high";
        canvas.drawImage(image, 0, 0, 256, 144);
        return canvas;
      }));
      return Math.max(...${JSON.stringify(areas)}.map(({ x, y, width, height }) => {
        const [one, other] = [a, b].map((it) => it.getImageData(x / 5, y / 5, width / 5, height / 5).data);
        let count = 0;
        for (let i = 0; i < one.length; i += 4) count += Math.abs(one[i] - other[i]) + Math.abs(one[i + 1] - other[i + 1]) + Math.abs(one[i + 2] - other[i + 2]) > 120;
        return (400 * count) / one.length;
      }));
    })()`);
    if (process.env.SCREENSHOT) writeFileSync(`${process.env.SCREENSHOT}-seen.jpg`, Buffer.from(seen, "base64"));
    const [toModel, toPerson] = [await difference(seen, without), await difference(withBubble, without)];
    assert.ok(toModel < 3, `${toModel}% of it looks different to the model`);
    assert.ok(toPerson > 20, "the person did not see the bubble");
    return `${toModel.toFixed(1)}% differs for the model, ${toPerson.toFixed(0)}% for the person`;
  },
  "what happened can be looked up later": async ({ journal }) => {
    const day = join(journal, readdirSync(journal)[0]);
    const log = readFileSync(join(day, "log.txt"), "utf8");
    for (const part of [/request text="giriş yap"/, /the model wants name="click" args=.*Giriş yap/, /chosen="Giriş yap"/, /told name="click"/, /reply reply=Answer\("Tıkladım\."\)/]) {
      assert.match(log, part);
    }
    const [, picture, note] = log.match(/asked picture="([^"]+)" note="([^"]+)" text="giriş yap"/);
    assert.match(note, /önde olan pencere: Brave/);
    assert.ok(statSync(join(day, picture)).size > 1000);
    assert.equal(statSync(day).mode & 0o777, 0o700);
  },
  "typing goes through the real keyboard, and not twice": async ({ ask, page }) => {
    const place = await placeOf(page, "#mail");
    live.replies["yaz"] = [
      click(place, "E-posta"), keys("ctrl+a", "metni seçip siler"), write("şöyle"), write("şöyle"), finish("Yazdım."),
    ];
    assert.equal(await ask("yaz"), "Yazdım.");
    assert.equal(await mail(page), "şöyle");
    assert.match(live.seen.outcomes.at(-2).error, /zaten yazıldı/);
  },
  "sending waits for the person, and no means no": async ({ ask, page }) => {
    const place = await placeOf(page, "[name=message]");
    // The harmless description must not help.
    live.replies["mesaj"] = [
      [click(place, "Mesaj yaz"), write("selam"), keys("enter", "arar")], finish("Vazgeçtim."),
    ];
    const running = ask("mesaj");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-watch-question.png`);
    await evaluate("ext._bubble._view._replies.get_last_child().emit('clicked', 0);");
    assert.equal(await running, "Vazgeçtim.");
    assert.doesNotMatch(await title(page), /Gönderildi/);
  },
  "sending goes through after a yes": async ({ ask, page }) => {
    live.replies["mesajı gönder"] = [keys("enter", "mesajı gönderir"), finish("Gönderdim.")];
    const running = ask("mesajı gönder");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question");
    await evaluate("ext._bubble._view._replies.get_first_child().emit('clicked', 0);");
    assert.equal(await running, "Gönderdim.");
    assert.equal(await title(page), "Gönderildi: selam");
  },
  "a button is judged by its own name as well": async ({ ask, page }) => {
    const place = await page.evaluate(`(() => {
      const button = [...document.querySelectorAll("button")].find((it) => it.textContent === "Gönder");
      button.id = "send";
    })()`).then(() => placeOf(page, "#send"));
    live.replies["mavi düğme"] = [click(place, "mavi düğme"), finish("Olmadı.")];
    const running = ask("mavi düğme");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question");
    await evaluate("ext._bubble._view._replies.get_last_child().emit('clicked', 0);");
    await running;
    assert.notEqual(await title(page), "Tıklandı: Gönder");
  },
  "the person has the mouse first": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    live.replies["giriş yap"] = [click(await placeOf(page, "#login"), "Giriş yap"), finish("Tıkladım.")];
    const running = ask("giriş yap");
    const until_ = performance.now() + 1500;
    for (let i = 0; performance.now() < until_; i++) await movePointer(700 + (i % 50), 500);
    assert.equal(await title(page), "Temiz");
    assert.equal(await running, "Tıkladım.");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
  },
  "Escape stops the work, but not when the assistant presses it": async ({ ask }) => {
    live.replies["kapat"] = [keys("escape", "menüyü kapatır"), finish("Kapattım.")];
    assert.equal(await ask("kapat"), "Kapattım.");
    live.replies["bekle"] = [{ name: "wait", args: { seconds: 10 } }];
    const running = ask("bekle");
    await until(isWorking, "the assistant to start working");
    await press("Escape");
    assert.equal(await running, "Durdum.");
  },
  "the button in the bubble stops the work, but only for the person": async ({ ask }) => {
    live.replies["uzun iş"] = [{ name: "wait", args: { seconds: 10 } }];
    const running = ask("uzun iş");
    await until(isWorking, "the assistant to start working");
    await until(async () => (await bubble()) === "Bekliyorum…", "the step to be shown");
    assert.equal(await asked(), "uzun iş");
    const [x, y] = await stopButton();
    await clickPointer(x, y);
    assert.equal(await running, "Durdum.");
    await movePointer(640, 600);
    await sleep(600);
    live.replies["altına"] = [click({ x: x / 1280, y: y / 720 }, "boş yer"), finish("Tıkladım.")];
    assert.equal(await ask("altına"), "Tıkladım.");
  },
  "the moving orb is no change of the screen": async ({ ask, page }) => {
    await page.evaluate("document.activeElement.blur()");
    // A new minute is a real change of the screen.
    await evaluate("Main.panel.statusArea.dateMenu.container.hide();");
    live.replies["izle"] = [{ name: "wait", args: { seconds: 7 } }, finish("Bitti.")];
    const running = ask("izle");
    await until(async () => (await bubble()) === "Bekliyorum…", "the step to be shown");
    await sleep(1500);
    const phase = () => evaluate("ext._bubble._view._orb._phase");
    const [{ pictures }, before] = [live.seen, await phase()];
    await sleep(2000);
    const after = live.seen.pictures;
    assert.equal(await bubble(), "Bekliyorum…", "the step ended too early to tell");
    assert.equal(after, pictures);
    assert.ok((await phase()) > before + 1, "the orb stands still");
    await running;
  },
  "something further down is found without scrolling around": async ({ ask, page }) => {
    await page.evaluate("scrollTo(0, 0)");
    live.replies["uzak düğme nerede"] = [findOnPage("UZAK dugme"), finish("Altta.")];
    await ask("uzak düğme nerede");
    const [, x, y] = lastOutcome().done.match(/^“UZAK dugme” bulundu, ekrana getirildi \(x (\d+), y (\d+)\)\. Sayfada yazan: “Uzak düğme”$/);
    const place = await placeOf(page, "#far");
    assert.ok(Math.hypot(x / 1000 - place.x, y / 1000 - place.y) < 0.02, `said ${x}, ${y}`);
    assert.ok((await page.evaluate("document.querySelector('#far').getBoundingClientRect().top")) < 720);
    live.replies["yok"] = [findOnPage("zürafa"), finish("Olmadı.")];
    await ask("yok");
    assert.match(lastOutcome().done, /^“zürafa” bu sayfada yazmıyor\. Sayfadaki düğme ve alanlar: Giriş yap, .*Uzak düğme/);
  },
  "the end of a page is noticed": async ({ ask, page }) => {
    await page.evaluate("scrollTo(0, document.body.scrollHeight)");
    const middle = { x: 0.5, y: 0.6 };
    live.replies["en alt"] = [scroll(middle, "down", 3), finish()];
    await ask("en alt");
    assert.match(lastOutcome().done, /sonuna gelindi/);
    live.replies["biraz yukarıya bak"] = [scroll(middle, "up", 3), finish()];
    await ask("biraz yukarıya bak");
    assert.equal(lastOutcome().done, "yapıldı");
    await page.evaluate("scrollTo(0, 0)");
  },
  "an application is only open once its window is there": async ({ ask }) => {
    live.replies["olmayan"] = [openApp("böyle bir uygulama yok"), finish("Olmadı.")];
    await ask("olmayan");
    assert.match(live.seen.outcomes.at(-2).error, /adında bir uygulama yok/);
  },
  "an open application comes to the front again": async ({ ask }) => {
    live.replies["hesap"] = [openApp("org.gnome.Calculator"), finish("Açtım.")];
    await ask("hesap");
    assert.match(await front(), /calculator/i);
    // Somebody who clicked there must not keep the other window in the back.
    await clickPointer(640, 300);
    live.replies["brave"] = [openApp("Brave"), finish("Açtım.")];
    await ask("brave");
    assert.equal(live.seen.outcomes.at(-2).error, undefined);
    assert.match(await front(), /brave/i);
    await closeCalculator();
  },
  "questions, answers and stops can be looked up as well": async ({ journal }) => {
    const log = readFileSync(join(journal, readdirSync(journal)[0], "log.txt"), "utf8");
    for (const part of [
      /the bubble says bubble=Question\(".*gönder/i, /taken for an answer words="/,
      /the question is settled answer=Yes/, /the question is settled answer=No/, /from the person input=Stopped/,
    ]) {
      assert.match(log, part);
    }
  },
  "a new request knows about the earlier ones": async ({ ask }) => {
    live.replies["bir daha"] = [finish("Peki.")];
    await ask("bir daha");
    const lines = live.seen.notes.at(-1).split("\n");
    assert.equal(lines.at(-1), "- İstek: brave | Sonuç: Açtım.");
    assert.equal(lines.length, 6);
  },
  "the screen is only shared during a request": async () => {
    await until(() => evaluate("!Main.panel.statusArea.screenSharing?.visible"), "the sharing sign to go");
    const { pictures } = live.seen;
    await sleep(1300);
    assert.equal(live.seen.pictures, pictures);
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
