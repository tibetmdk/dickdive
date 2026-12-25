// The assistant working on the screen itself: the real pointer, the real
// keyboard and real windows, with a stand-in for the model that watches.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { asked, bubble, startDesk, title } from "./support/desk.mjs";
import { click, findOnPage, finish, openApp, otherScreen, scroll, press as keys, write, writeInto } from "./support/fake-live.mjs";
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
  "the model does not get to read our own bubble": async ({ ask, page }) => {
    // The bubble has to say something while the picture is taken.
    live.replies["öneriyi kapat"] = [{ name: "wait", args: { seconds: 0.3 } }, { name: "wait", args: { seconds: 2 } }];
    const running = ask("öneriyi kapat");
    await until(() => live.seen.requests.at(-1).startsWith("İstek: öneriyi kapat"), "the second picture");
    const areas = await evaluate("globalThis.areas = ext._bubble.areas; areas");
    assert.equal(areas.length, 2);
    if (process.env.SCREENSHOT) writeFileSync(`${process.env.SCREENSHOT}-seen.jpg`, Buffer.from(live.seen.picture, "base64"));
    const others = await page.evaluate(`(async () => {
      const image = await createImageBitmap(await (await fetch("data:image/jpeg;base64,${live.seen.picture}")).blob());
      const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
      canvas.drawImage(image, 0, 0);
      const scale = image.width / 1280;
      return ${JSON.stringify(areas)}.map(({ x, y, width, height }) => {
        const { data } = canvas.getImageData(x * scale, y * scale, width * scale, height * scale);
        let others = 0;
        for (let i = 0; i < data.length; i += 4) others += Math.abs(data[i] - 73) + Math.abs(data[i + 1] - 157) + Math.abs(data[i + 2] - 232) > 40;
        return others;
      });
    })()`);
    assert.deepEqual(others, areas.map(() => 0));
    await press("Escape");
    await running;
  },
  "what happened can be looked up later": async ({ journal }) => {
    const day = join(journal, readdirSync(journal)[0]);
    const log = readFileSync(join(day, "log.txt"), "utf8");
    for (const part of [/request text="giriş yap"/, /the model wants name="click" args=.*Giriş yap/, /chosen="Giriş yap"/, /told name="click"/, /reply reply=Answer\("Tıkladım\."\)/]) {
      assert.match(log, part);
    }
    const [, picture] = log.match(/asked picture="(.+?)" text="giriş yap"/);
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
  "a field is filled in and sent with a single call": async ({ ask, page }) => {
    const field = await placeOf(page, "[name=q]");
    live.replies["kedi ara"] = [writeInto(field, "Sitede ara", "kedi", { enter: "aramayı başlatır" }), finish()];
    const before = live.seen.requests.length;
    await ask("kedi ara");
    await until(async () => /Sonuçlar: kedi/.test(await title(page)), "the search");
    // The request, and one look at what came of it.
    assert.equal(live.seen.requests.length, before + 2);
    assert.match(live.seen.requests.at(-1), /1\. “Sitede ara” alanına “kedi” yazıldı, enter'a basıldı/);
    const mailField = await placeOf(page, "#mail");
    live.replies["postayı değiştir"] = [writeInto(mailField, "E-posta", "yeni@b.c", { replace: true }), finish()];
    await ask("postayı değiştir");
    assert.equal(await mail(page), "yeni@b.c");
  },
  "the last step ends the request, unless something was asked": async ({ ask, page }) => {
    const last = (step) => ({ ...step, args: { ...step.args, last: true } });
    const login = last(click(await placeOf(page, "#login"), "Giriş yap"));
    // Nobody would call finish here.
    live.replies["girişe bas"] = [login];
    const before = live.seen.requests.length;
    const started = Date.now();
    await ask("girişe bas");
    assert.ok(Date.now() - started < 5000, "it waited for the model");
    assert.equal(live.seen.requests.length, before + 1);
    live.replies["girişe bas, videoyu aç"] = [login, finish("Video yok.")];
    assert.equal(await ask("girişe bas, videoyu aç"), "Video yok.", "there was more to do");
    live.replies["giriş yap, ne yazıyor"] = [login, finish("Hoş geldin.")];
    assert.equal(await ask("giriş yap, ne yazıyor"), "Hoş geldin.");
    // The orb has nodded, and is as large as before although work went on at once.
    await until(async () => (await evaluate("ext._bubble._view._orb.actor.scaleX")) === 1, "the orb to be its size again", 20);
    // Nothing is over when nothing has come of it.
    live.replies["boşluğa bas"] = [last(click({ x: 0.97, y: 0.6 }, "boşluk")), finish("Olmadı.")];
    assert.equal(await ask("boşluğa bas"), "Olmadı.");
  },
  "what appears on the page is told and remembered": async ({ ask, page }) => {
    await page.evaluate(`document.body.insertAdjacentHTML("afterbegin", '<p id="bill"><button onclick="this.after(\\'Tutar 612 TL\\')">Fatura</button></p>'); 0`);
    live.replies["fatura kaç lira"] = [click(await placeOf(page, "#bill button"), "Fatura"), finish("612 TL.")];
    await ask("fatura kaç lira");
    assert.match(live.seen.requests.at(-1), /1\. “Fatura” tıklandı, ekran(da küçük bir yer)? değişti\. Sayfada yeni yazan: “Tutar 612 TL”\n/);
    await page.evaluate("document.querySelector('#bill').remove(); 0");
  },
  "nothing is called done after a step in vain": async ({ ask, page }) => {
    // The page reports every other click in its title, and that can be seen.
    await page.evaluate(`document.body.insertAdjacentHTML("beforeend", '<div id="dead" style="position:fixed;right:0;bottom:0;width:300px;height:300px"></div>');
      document.querySelector("#dead").addEventListener("click", (event) => event.stopPropagation());`);
    const nowhere = click(await placeOf(page, "#dead"), "boşluk");
    // Closes whatever Brave has opened by itself.
    live.replies["boşluğa dokun"] = [nowhere, finish("Dokundum.")];
    await ask("boşluğa dokun");
    live.replies["olmayan düğmeye bas"] = [nowhere, finish(), finish("Öyle bir düğme yok.")];
    assert.equal(await ask("olmayan düğmeye bas"), "Öyle bir düğme yok.");
    assert.match(live.seen.requests.at(-1), /Son adımın ekranda bir şey değiştirmedi/);
    await page.evaluate("document.querySelector('#dead').remove(); 0");
  },
  "text is not lost when something covers its field": async ({ ask, page }) => {
    const field = await placeOf(page, "[name=q]");
    await page.evaluate(`document.body.insertAdjacentHTML("beforeend", '<div id="cookies" style="position:fixed;inset:0;background:#eee">Çerezler</div>'); 0`);
    live.replies["örtülü ara"] = [writeInto(field, "Sitede ara", "balık"), finish()];
    await ask("örtülü ara");
    assert.match(live.seen.outcomes.at(-2).error, /“Sitede ara” alanı seçilemedi/);
    await page.evaluate("document.querySelector('#cookies').remove(); 0");
    // It was never written, so nothing keeps it from being written now.
    live.replies["şimdi ara"] = [writeInto(field, "Sitede ara", "balık"), finish()];
    await ask("şimdi ara");
    assert.equal(await page.evaluate("document.querySelector('[name=q]').value"), "balık");
  },
  "passwords are never typed": async ({ ask, page }) => {
    live.replies["şifre"] = [click(await placeOf(page, "#password"), "Şifre"), write("tahmin"), finish("Yazamam.")];
    await ask("şifre");
    assert.equal(await page.evaluate("document.querySelector('#password').value"), "cok-gizli");
    assert.match(live.seen.outcomes.at(-2).error, /şifre/);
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
    live.replies["yok"] = [findOnPage("zürafa"), finish("Yok.")];
    await ask("yok");
    assert.match(lastOutcome().done, /^“zürafa” bu sayfada yazmıyor/);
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
    live.replies["olmayan"] = [openApp("böyle bir uygulama yok"), finish("Yok.")];
    await ask("olmayan");
    assert.match(live.seen.outcomes.at(-2).error, /adında bir uygulama yok/);
  },
  "an open application comes to the front again": async ({ ask }) => {
    const front = () => evaluate("global.display.focus_window?.get_wm_class() ?? ''");
    live.replies["hesap"] = [openApp("org.gnome.Calculator"), finish("Açtım.")];
    await ask("hesap");
    assert.match(await front(), /calculator/i);
    // Somebody who clicked there must not keep the other window in the back.
    await clickPointer(640, 300);
    live.replies["brave"] = [openApp("Brave"), finish("Açtım.")];
    await ask("brave");
    assert.equal(live.seen.outcomes.at(-2).error, undefined);
    assert.match(await front(), /brave/i);
    await evaluate("global.display.list_all_windows().find((w) => /calculator/i.test(w.get_wm_class())).delete(0);");
  },
  "the work is followed to another screen": async ({ ask, page }) => {
    const move = (monitor) => evaluate(`global.display.get_tab_list(0, null)[0].move_to_monitor(${monitor});`);
    await move(1);
    await sleep(400);
    const place = await placeOf(page, "#login");
    live.replies["öbür ekran"] = [click(place, "Giriş yap"), finish("Tıkladım")];
    await page.evaluate("document.title = 'Temiz'");
    assert.equal(await ask("öbür ekran"), "Tıkladım");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    await move(0);
    await sleep(400);
  },
  "a new request knows about the earlier ones": async ({ ask }) => {
    live.replies["bir daha"] = [finish("Peki.")];
    await ask("bir daha");
    const lines = live.seen.notes.at(-1).split("\n");
    assert.equal(lines.at(-1), "- İstek: öbür ekran | Sonuç: Tıkladım");
    assert.equal(lines.length, 6);
  },
  "the model can look at the other screen": async ({ ask }) => {
    assert.ok(live.seen.notes.some((note) => /other_screen/.test(note)));
    live.replies["öteki ekran"] = [otherScreen(), click({ x: 0.5, y: 0.5 }, "duvar kağıdı"), finish()];
    await ask("öteki ekran");
    const [x] = await evaluate("global.get_pointer()");
    assert.ok(x > 1280, `pointer at ${x}`);
    // The next request is about the screen in use again.
    live.replies["bu ekran"] = [{ name: "wait", args: { seconds: 0.2 } }, click({ x: 0.5, y: 0.9 }, "boşluk"), finish()];
    await ask("bu ekran");
    assert.ok((await evaluate("global.get_pointer()"))[0] < 1280);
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
