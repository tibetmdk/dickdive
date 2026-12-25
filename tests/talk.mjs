// Speaking with the assistant: what is said while it connects, a yes or no to a
// question, and what happens when the connection or the answer is broken.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { asked, bubble, startDesk, title } from "./support/desk.mjs";
import { aloud, click, finish, press as keys, write, writeInto } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate, press, screenshot } from "./support/shell.mjs";

const { live, assistant, placeOf } = await startDesk();

const tests = {
  "an answer that comes in pieces is asked for again": async ({ ask }) => {
    live.replies["kaçta kapanıyor"] = [finish("Hafta içi 1<ctrl94>thought"), finish("18.45'te kapanıyor.")];
    assert.equal(await ask("kaçta kapanıyor"), "18.45'te kapanıyor.");
    // It is not asked for forever.
    live.replies["yine bozuk"] = [finish("Bir<ctrl94>x"), finish("İki<ctrl94>y")];
    assert.equal(await ask("yine bozuk"), "İki");
  },
  "a question is answered, aloud or not, and nothing else is done": async ({ ask, page }) => {
    const harm = click(await placeOf(page, "#login"), "Giriş yap");
    await page.evaluate("document.title = 'Temiz'");
    live.replies["en pahalısı hangisi?"] = [aloud("En pahalısı 899 TL ile saat."), harm, finish()];
    assert.equal(await ask("en pahalısı hangisi?"), "En pahalısı 899 TL ile saat.");
    // Told that it is not done yet, it is told as well what that was.
    live.replies["zile bas"] = [aloud("Ne yapmamı istersiniz?")];
    const running = ask("zile bas");
    await until(() => /^İstek: zile bas\n[^]*Yapılamıyorsa nedenini/.test(live.seen.requests.at(-1)), "the reminder");
    live.act(finish("Zil kapalı."));
    assert.equal(await running, "Zil kapalı.");
    // What it is up to is no answer, and neither is nothing.
    live.replies["en ucuzu hangisi?"] = [aloud("Listeye bakıyorum."), finish(), finish("Kalem.")];
    assert.equal(await ask("en ucuzu hangisi?"), "Kalem.");
    assert.equal(await title(page), "Temiz");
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
  "a spoken stop ends the work at once, whatever the model still wants": async ({ page }) => {
    const place = await placeOf(page, "#login");
    live.replies["*"] = [{ name: "wait", args: { seconds: 10 } }];
    await press("Control_L", "Alt_L", "v");
    await until(async () => (await bubble()) === "Bekliyorum…", "the work to begin", 80);
    await page.evaluate("document.title = 'Temiz'");
    const started = performance.now();
    live.say("Dur.");
    await until(async () => (await bubble()) === "Durdum.", "the stop");
    const took = Math.round(performance.now() - started);
    live.act(click(place, "Giriş yap"));
    await until(() => live.seen.outcomes.at(-1).name === "click", "the click to be refused");
    assert.match(live.seen.outcomes.at(-1).error, /kişi durdurdu/);
    assert.equal(await title(page), "Temiz");
    // It still listens, and does what is asked for next.
    live.say("Giriş yap.");
    live.act(click(place, "Giriş yap"));
    await until(async () => (await title(page)) === "Tıklandı: Giriş yap", "the click");
    await press("Control_L", "Alt_L", "v");
    await until(async () => !(await evaluate("ext._bubble.isVisible")), "the bubble to go");
    return `${took} ms`;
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
    const before = live.seen.outcomes.length;
    let running = ask("uzun iş");
    await until(() => live.seen.requests.at(-1) === "uzun iş", "the request");
    live.drop();
    assert.equal(await running, "Kaldığım yerden bitirdim.");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    assert.ok(live.seen.connections > connections);
    // The answer is shown a moment before the model hears that it was.
    await until(() => live.seen.outcomes.length === before + 2, "the end of the first one");
    // Lost while something is being done: the new model hears how that went.
    live.delay = 0;
    live.replies["uzun iş"] = [{ name: "wait", args: { seconds: 1.5 } }];
    const answers = live.seen.outcomes.length;
    running = ask("uzun iş");
    await sleep(700);
    live.drop();
    await until(() => /^İstek: uzun iş\nŞimdiye kadar yaptıkların:\n1\. beklendi/.test(live.seen.requests.at(-1)), "the new model to be told", 60);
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
  "what was approved and done is not done again": async ({ ask, page }) => {
    await page.evaluate("document.title = 'Temiz'");
    const fill = [click(await placeOf(page, "[name=message]"), "Mesaj yaz"), write("selam"), keys("enter", "mesajı gönderir")];
    // The field is empty again, so the model takes the message for not sent.
    live.replies["selam yolla"] = [...fill, keys("tab", "geçer"), ...fill, finish("Gönderilmiş.")];
    const running = ask("selam yolla");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    await evaluate("ext._bubble._view._replies.get_first_child().emit('clicked', 0);");
    await until(async () => /Gönderildi/.test(await title(page)), "the message to be sent");
    await page.evaluate("document.title = 'Temiz'");
    assert.equal(await running, "Gönderilmiş.");
    assert.match(live.seen.outcomes.at(-2).error, /zaten onayladı ve yapıldı/);
    assert.doesNotMatch(await title(page), /Gönderildi/);
  },
  "Enter that only begins a new line is not taken for sent": async ({ ask, page }) => {
    await page.evaluate(`document.body.insertAdjacentHTML("afterbegin", '<textarea id="letter"></textarea>'); 0`);
    const letter = await placeOf(page, "#letter");
    live.replies["mektubu gönder"] = [writeInto(letter, "Mektup", "Paketim gelmedi.", { enter: "mektubu gönderir" }), finish()];
    const running = ask("mektubu gönder");
    await until(() => evaluate("ext._bubble._view._replies.visible"), "the question", 80);
    await evaluate("ext._bubble._view._replies.get_first_child().emit('clicked', 0);");
    await running;
    assert.match(live.seen.outcomes.at(-2).done, /yazı hâlâ kutuda/);
    assert.doesNotMatch(live.seen.outcomes.at(-2).done, /Onaylanan iş yapıldı/);
    await page.evaluate("document.querySelector('#letter').remove(); 0");
  },
  "hearts in a list are not taken for the same one": async ({ ask, page }) => {
    await page.evaluate(`(() => {
      document.body.insertAdjacentHTML("afterbegin", '<p id="hearts"><button>♡</button><button style="margin-left:300px">♡</button></p>');
      for (const heart of document.querySelectorAll("#hearts button")) heart.onclick = () => (heart.textContent = heart.textContent === "♡" ? "♥" : "♡");
    })()`);
    const hearts = ["#hearts button:first-child", "#hearts button:last-child"];
    const [first, second] = [await placeOf(page, hearts[0]), await placeOf(page, hearts[1])];
    live.replies["ikisini de beğen"] = [click(first, "kalp", "Lamba beğenilir"), click(second, "kalp", "Kalem beğenilir")];
    // The model does not trust its eyes and wants the last one again.
    live.replies["ikisini de beğen"].push(live.replies["ikisini de beğen"][1], finish());
    const running = ask("ikisini de beğen");
    for (const thing of [/Lamba/, /Kalem/]) {
      await until(async () => thing.test(await evaluate("ext._bubble._view.text")), "the question", 80);
      await evaluate("ext._bubble._view._replies.get_first_child().emit('clicked', 0);");
    }
    await running;
    assert.equal(await page.evaluate("document.querySelector('#hearts').textContent"), "♥♥");
    assert.match(live.seen.outcomes.at(-2).error, /yapılanı geri alabilir/);
    // What each was for is told, because they look the same.
    assert.match(live.seen.requests.at(-1), /1\. “kalp” tıklandı \(Lamba beğenilir\).+yineleme.+\n2\. “kalp” tıklandı \(Kalem beğenilir\)/);
    await page.evaluate("document.querySelector('#hearts').remove(); 0");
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
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
