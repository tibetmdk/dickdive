// The assistant working on the screen itself: the real pointer, the real
// keyboard and real windows, with a stand-in for the model that watches.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";
import { click, finish, openApp, otherScreen, press as keys, startFakeLive, write } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { clickPointer, evaluate, movePointer, press, screenshot } from "./support/shell.mjs";

/** Where the middle of an element is, as fractions of the screen. */
async function placeOf(page, selector) {
  const [x, y] = await page.evaluate(`(() => {
    const { x, y, width, height } = document.querySelector("${selector}").getBoundingClientRect();
    return [x + width / 2, y + height / 2];
  })()`);
  const [left, top, width, height] = await evaluate(`
    const w = global.display.get_tab_list(0, null)[0].get_frame_rect();
    const m = Main.layoutManager.monitors[global.display.get_tab_list(0, null)[0].get_monitor()];
    globalThis.at = [w.x - m.x, w.y + w.height - m.y, m.width, m.height]; globalThis.at`);
  // The page fills the bottom of the window.
  const worker = await assistant.worker();
  const pageHeight = await worker.evaluate("chrome.tabs.query({ active: true }).then(([tab]) => tab.height)");
  return { x: (left + x) / width, y: (top - pageHeight + y) / height };
}

const bubble = () => evaluate("ext._bubble._view.text");
const asked = () => evaluate("ext._bubble._view.asked");
const isWorking = () => evaluate("ext._stopKey._action !== 0");
const stopButton = () => evaluate(`
  const stop = ext._bubble._view._pill._stop;
  const [x, y] = stop.get_transformed_position();
  globalThis.at = [x + stop.width / 2, y + stop.height / 2]; globalThis.at`);
const title = (page) => page.evaluate("document.title");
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
    assert.match(live.seen.requests[1], /^İstek: giriş yap\nSon adım: click “Giriş yap”: .+\nEkranın şimdiki hâli bu\. Önce/);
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
    live.replies["öbür ekran"] = [click(place, "Giriş yap"), finish("Tıkladım <ctrl94>thought")];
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
  "a silent model is asked to go on": async ({ ask }) => {
    const before = live.seen.requests.length;
    live.replies["sus"] = [null, finish("Bitti.")];
    assert.equal(await ask("sus"), "Bitti.");
    assert.match(live.seen.requests[before + 1], /finish/);
  },
  "speech is heard, carried out, and listened to again": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    live.replies["*"] = [click(await placeOf(page, "#login"), "Giriş yap"), finish("Tıkladım.")];
    await press("Control_L", "Alt_L", "v");
    await until(async () => (await title(page)) === "Tıklandı: Giriş yap", "the click", 80);
    await until(async () => (await bubble()) === "Tıkladım.", "the answer");
    assert.equal(await asked(), "Duyulan söz");
    live.say("Başka söz");
    await until(async () => (await asked()) === "Başka söz", "the new words");
    assert.equal(await bubble(), "Dinliyorum");
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    const { sounds } = live.seen;
    await sleep(300);
    assert.ok(live.seen.sounds - sounds < 2, "the microphone is still on");
  },
  "a lost connection is made again, and the work goes on": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    const goOn = (step) => `İstek: uzun iş\n${step}Ekranın şimdiki hâli bu. Bağlantı koptu ve yeniden kuruldu, isteğin bir kısmı yapılmış olabilir. Görüntüye bak: olduysa finish'i çağır, olmadıysa kaldığın yerden devam et.`;
    const place = await placeOf(page, "#login");
    // Lost while the model thinks: it is asked again.
    live.delay = 1500;
    live.replies["uzun iş"] = [click(place, "Giriş yap"), finish()];
    live.replies[goOn("")] = [click(place, "Giriş yap"), finish("Kaldığım yerden bitirdim.")];
    const { connections } = live.seen;
    let running = ask("uzun iş");
    await until(() => live.seen.requests.at(-1) === "uzun iş", "the request");
    live.drop();
    assert.equal(await running, "Kaldığım yerden bitirdim.");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    assert.ok(live.seen.connections > connections);
    // Lost while something is being done: the new model hears how that went.
    live.delay = 0;
    live.replies["uzun iş"] = [{ name: "wait", args: { seconds: 1.5 } }];
    const answers = live.seen.outcomes.length;
    running = ask("uzun iş");
    await sleep(700);
    live.drop();
    await until(() => /^İstek: uzun iş\nSon adım: wait/.test(live.seen.requests.at(-1)), "the new model to be told", 60);
    live.act(finish("Bitti."));
    assert.equal(await running, "Bitti.");
    assert.deepEqual(live.seen.outcomes.slice(answers).map(({ name }) => name), ["finish"]);
  },
  "the used up allowance is told plainly": async ({ ask }) => {
    live.refusal = "You exceeded your current quota, please check your plan and billing details.";
    // Those opened ahead before are still good, so they are used up first.
    for (let i = 0; i < 3 && !/sınırı doldu/.test(await ask("bir şey yap")); i++);
    assert.match(await ask("bir şey yap"), /dakikalık ücretsiz sınırı doldu/);
    live.refusal = null;
  },
  "words said while the connection is made are not lost": async () => {
    live.replies["*"] = [finish("Duydum.")];
    live.opening = 1500;
    const { sounds } = live.seen;
    const started = performance.now();
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble.isVisible"), "the bubble");
    const shown = performance.now() - started;
    await until(() => live.seen.sounds > sounds, "the first sound", 80);
    const waited = performance.now() - started;
    await sleep(150);
    // A twentieth of a second each, most of them from before.
    const heard = (live.seen.sounds - sounds) * 50;
    assert.ok(shown < 500, `the bubble came after ${shown} ms`);
    assert.ok(heard > (waited - 600) * 0.8, `${heard} ms of sound after ${waited} ms`);
    await until(async () => (await bubble()) === "Duydum.", "the answer", 80);
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    // Pressed again before it is connected, it ends.
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble.isVisible"), "the bubble");
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    live.opening = 0;
    return `the bubble after ${Math.round(shown)} ms`;
  },
  "a question can be answered aloud": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    const field = await placeOf(page, "[name=message]");
    live.replies["*"] = [
      [click(field, "Mesaj yaz"), keys("enter", "mesajı gönderir")], finish("Gönderdim."),
    ];
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    live.say("Ev");
    live.say("et.");
    await until(async () => /Gönderildi/.test(await title(page)), "the message to be sent");
    await until(async () => (await bubble()) === "Gönderdim.", "the answer");
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
  },
  "a yes in other words is enough, whatever the model makes of it": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    const field = await placeOf(page, "[name=message]");
    live.replies["*"] = [[click(field, "Mesaj yaz"), write("selam"), keys("enter", "mesajı gönderir")], finish()];
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    await until(() => evaluate("ext._bubble._view._orb._asking > 0.9"), "the orb to turn red");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-watch-red.png`);
    live.say("Evet, gönder.");
    live.act(finish("İşlem tamamlandı."));
    await until(async () => /Gönderildi/.test(await title(page)), "the message to be sent");
    assert.equal(live.seen.outcomes.findLast(({ name }) => name === "finish").error, "kişi programın sorusunu cevaplıyordu, bunu yapma");
  },
  "work turns the orb yellow, and it ends without a word": async ({ page }) => {
    // Still in the conversation of the test before.
    await until(() => evaluate("ext._bubble._view._orb._kind === 'ready'"), "the end of the work");
    assert.equal(await bubble(), "Dinliyorum");
    await until(() => evaluate("ext._bubble._view._orb._busy < 0.05 && ext._bubble._view._orb._asking < 0.05"), "the orb to be blue");
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    live.replies["bekle"] = [{ name: "wait", args: { seconds: 1 } }, finish()];
    const running = assistant.ask("bekle");
    await until(() => evaluate("ext._bubble._view._orb._busy > 0.9"), "the orb to turn yellow");
    if (process.env.SCREENSHOT) await screenshot(`${process.env.SCREENSHOT}-watch-yellow.png`);
    assert.equal(await running, "Tamam");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go by itself");
  },
  "throwing somebody out is told in full, and a no can say what is wanted instead": async ({ page }) => {
    await page.evaluate(`(() => {
      document.title = "Temiz";
      const button = document.createElement("button");
      button.id = "throw"; button.textContent = "At";
      document.querySelector("main").prepend(button);
    })()`);
    const at = click(await placeOf(page, "#throw"), "At");
    const told = { ...at, args: { ...at.args, effect: "Kedi sunucudan atılır" } };
    live.replies["*"] = [at, told, finish("Atmadım.")];
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    assert.match(live.seen.outcomes.at(-1).error, /effect alanına/);
    assert.equal(await bubble(), "Kedi sunucudan atılır. Yapılsın mı? (“At” düğmesi)");
    live.say("Hayır hayır hayır hayır hayır. Konuşmadan at sadece.");
    await until(async () => (await bubble()) === "Atmadım.", "the answer");
    assert.match(live.seen.outcomes.at(-2).error, /bunun yerine şunu istedi: “.*Konuşmadan at sadece/);
    assert.match(live.seen.requests.at(-1), /^İstek: Duyulan söz .*Konuşmadan at sadece/);
    assert.equal(await title(page), "Temiz");
    await page.evaluate("document.querySelector('#throw').remove()");
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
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
  "a request for several things is checked before it ends": async ({ ask }) => {
    live.replies["bütün pencereleri kapat"] = [{ name: "wait", args: { seconds: 0.2 } }, finish(), finish()];
    assert.equal(await ask("bütün pencereleri kapat"), "Tamam");
    assert.match(live.seen.requests.at(-1), /Şu an açık uygulamalar: .*Brave.*Tek tek bak/s);
    assert.deepEqual(live.seen.setup.inputAudioTranscription.languageCodes, ["tr-TR"]);
    assert.ok(live.seen.setup.inputAudioTranscription.customVocabulary.some((name) => /Brave Web/.test(name)));
  },
  "no is a no, also aloud": async ({ page }) => {
    await page.evaluate("document.title = 'Temiz'");
    const field = await placeOf(page, "[name=message]");
    live.replies["*"] = [[click(field, "Mesaj yaz"), keys("enter", "mesajı gönderir")], finish("Göndermedim.")];
    await press("Control_L", "Alt_L", "v");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    live.say("Yok, gönderme.");
    await until(async () => (await bubble()) === "Göndermedim.", "the answer");
    assert.doesNotMatch(await title(page), /Gönderildi/);
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
  },
  "the screen is only shared during a request": async () => {
    await until(() => evaluate("!Main.panel.statusArea.screenSharing?.visible"), "the sharing sign to go");
    const { pictures } = live.seen;
    await sleep(1300);
    assert.equal(live.seen.pictures, pictures);
  },
};

const live = await startFakeLive({});
process.env.DICKDIVE_LIVE_MICROPHONE = new URL("support/fake-microphone.mjs", import.meta.url).pathname;
process.env.PCM16 = "1";
const assistant = await startAssistant({ braveArgs: ["--ozone-platform=wayland"], live: live.url });
await until(async () => {
  await evaluate("const [w] = global.display.get_tab_list(0, null); w?.maximize(); if (w) Main.activateWindow(w);");
  return assistant.page.evaluate("document.hasFocus()");
}, "the window to be in front");
await sleep(400);
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
