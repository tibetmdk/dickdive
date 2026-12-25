// What comes of a step: how text gets into its field, what the model is told
// about it, and when a request is over.
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

import { startDesk, title } from "./support/desk.mjs";
import { click, fillForm, findOnPage, finish, write, writeInto } from "./support/fake-live.mjs";
import { runTests, until } from "./support/runner.mjs";
import { evaluate } from "./support/shell.mjs";

const { live, assistant, placeOf } = await startDesk();
const lastOutcome = () => live.seen.outcomes.at(-2);
const mail = (page) => page.evaluate("document.querySelector('#mail').value");

const tests = {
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
    live.replies["girişe bas, videoyu aç"] = [login, finish("Video kapalı.")];
    assert.equal(await ask("girişe bas, videoyu aç"), "Video kapalı.", "there was more to do");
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
    live.replies["olmayan düğmeye bas"] = [nowhere, finish(), finish("O düğme kapalı.")];
    assert.equal(await ask("olmayan düğmeye bas"), "O düğme kapalı.");
    assert.match(live.seen.requests.at(-1), /Son adımın ekranda bir şey değiştirmedi/);
    await page.evaluate("document.querySelector('#dead').remove(); 0");
  },
  "what may be behind the bubble is looked at before giving up": async ({ ask, page }) => {
    const login = click(await placeOf(page, "#login"), "Giriş yap");
    await page.evaluate("document.title = 'Temiz'");
    live.replies["saklı düğmeye bas"] = [finish("Sayfada böyle bir düğme görünmüyor."), login, finish("Bastım.")];
    const running = ask("saklı düğmeye bas");
    await until(() => /altında kalan yer şimdi görünüyor/.test(live.seen.requests.at(-1)), "the second look");
    assert.equal(await evaluate("ext._bubble._view.asked"), "");
    assert.equal(await running, "Bastım.");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    // Once is enough.
    live.replies["olmayana bas"] = [finish("Öyle bir şey yok."), finish("Gerçekten yok.")];
    assert.equal(await ask("olmayana bas"), "Gerçekten yok.");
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
  "something is chosen from a list in one step": async ({ ask, page }) => {
    await page.evaluate(`document.body.insertAdjacentHTML("afterbegin", '<p id="topic"><select><option>Konu seçin</option><option>Sipariş</option><option>Kargo sorunu</option></select></p>');
      document.querySelector("#topic select").addEventListener("change", ({ target }) => (document.title = "Seçildi: " + target.value));`);
    const list = await placeOf(page, "#topic select");
    live.replies["konu kargo olsun"] = [writeInto(list, "Konu seçin açılır menüsü", "kargo"), finish()];
    await ask("konu kargo olsun");
    assert.equal(lastOutcome().done, "“Konu seçin açılır menüsü” listesinden “Kargo sorunu” seçildi");
    assert.equal(await title(page), "Seçildi: Kargo sorunu");
    live.replies["konu iade olsun"] = [writeInto(list, "Kargo sorunu", "iade"), finish("İade yok.")];
    await ask("konu iade olsun");
    assert.match(lastOutcome().error, /“iade” bu listede yok\. Seçenekler: Konu seçin, Sipariş, Kargo sorunu/);
    // Opened by a click, it is closed again before.
    live.replies["konu sipariş olsun"] = [click(list, "Kargo sorunu"), writeInto(list, "Kargo sorunu", "sipariş"), finish()];
    await ask("konu sipariş olsun");
    assert.equal(await title(page), "Seçildi: Sipariş");
    await page.evaluate("document.querySelector('#topic').remove(); 0");
  },
  "a whole form is filled in with one call": async ({ ask, page }) => {
    await page.evaluate(`document.body.insertAdjacentHTML("beforeend", '<form id="order" style="margin-top:900px"><label>Adınız <input id="who"></label><input id="city" placeholder="Şehir" value="Bursa"><select id="how"><option>Teslimat seçin</option><option>Kargo</option></select><textarea id="wish" placeholder="Notunuz" style="display:block;margin-top:900px"></textarea><input type="password" id="secret" placeholder="Parola"></form>');
      document.querySelector("#order").addEventListener("input", ({ target }) => (globalThis.inputs ??= []).push(target.id));`);
    const values = () => page.evaluate("['who', 'city', 'how', 'wish', 'secret'].map((id) => document.getElementById(id).value).join('|')");
    live.replies["siparişi doldur"] = [fillForm({ "Adınız": "Ayşe Kaya", "Şehir alanı": "İzmir", "Teslimat seçin": "kargo", Notunuz: "Kapıya bırakın" }), finish()];
    await ask("siparişi doldur");
    assert.equal(await values(), "Ayşe Kaya|İzmir|Kargo|Kapıya bırakın|");
    assert.equal(await page.evaluate("[...new Set(globalThis.inputs)].join()"), "who,city,how,wish", "the page has to notice");
    assert.match(live.seen.requests.at(-1), /1\. dolduruldu, “Adınız”: Ayşe Kaya, “Şehir alanı”: İzmir, “Teslimat seçin”: Kargo, “Notunuz”: Kapıya bırakın/);
    live.replies["yanlış doldur"] = [fillForm({ "Adınız": "Can", Meslek: "Aşçı" }), finish("Olmadı.")];
    await ask("yanlış doldur");
    assert.match(lastOutcome().error, /“Meslek” adında bir alan yok\. Alanlar: .*Notunuz.*\. Doldurulanlar: “Adınız”: Can/);
    live.replies["parolayı yaz"] = [fillForm({ Parola: "gizli" }), finish("Yazamam.")];
    await ask("parolayı yaz");
    assert.match(lastOutcome().error, /kişi kendisi yazmalı/);
    await page.evaluate("document.querySelector('#order').remove(); scrollTo(0, 0); 0");
  },
  "texts typed right after each other leave the clipboard alone": async ({ page }) => {
    await page.evaluate("const q = document.querySelector('[name=q]'); q.value = ''; q.focus(); 0");
    const clipboard = "imports.gi.St.Clipboard.get_default()"; const kind = "imports.gi.St.ClipboardType.CLIPBOARD";
    await evaluate(`${clipboard}.set_text(${kind}, "kişinin metni");
      import(ext.dir.get_child("lib/dictation.js").get_uri()).then((it) => (globalThis.dictation = it));`);
    await until(() => evaluate("Boolean(globalThis.dictation)"), "the module");
    // The second comes just before the clipboard is put back after the first.
    await evaluate("dictation.insertText('bir '); globalThis.second = setTimeout(() => dictation.insertText('iki'), 570);");
    await until(async () => (await page.evaluate("document.querySelector('[name=q]').value")) === "bir iki", "both texts", 20);
    await sleep(900);
    await evaluate(`${clipboard}.get_text(${kind}, (_, text) => (globalThis.kept = text));`);
    await until(() => evaluate("Boolean(globalThis.kept)"), "the clipboard");
    assert.equal(await evaluate("globalThis.kept"), "kişinin metni");
  },
  "a field behind a bar is uncovered, and found by its name": async ({ ask, page }) => {
    await page.evaluate(`document.body.insertAdjacentHTML("beforeend", '<textarea id="letter" placeholder="Mektubunuz" style="display:block;margin:900px 0"></textarea><div id="bar" style="position:fixed;left:0;right:0;bottom:0;height:120px;background:#ccc">Çerezler</div>');
      const { bottom } = document.querySelector("#letter").getBoundingClientRect(); scrollBy(0, bottom - innerHeight + 30); 0`);
    const letter = await placeOf(page, "#letter");
    live.replies["mektup yaz"] = [writeInto(letter, "Mektubunuz alanı", "Merhaba"), finish()];
    await ask("mektup yaz");
    assert.equal(await page.evaluate("document.querySelector('#letter').value"), "Merhaba");
    await page.evaluate("scrollTo(0, 0); 0");
    live.replies["mektup nerede"] = [findOnPage("mektubunuz"), finish("Altta.")];
    await ask("mektup nerede");
    assert.match(lastOutcome().done, /^“mektubunuz” bulundu, ekrana getirildi/);
    await page.evaluate("document.querySelector('#letter').remove(); document.querySelector('#bar').remove(); scrollTo(0, 0); 0");
  },
  "passwords are never typed": async ({ ask, page }) => {
    live.replies["şifre"] = [click(await placeOf(page, "#password"), "Şifre"), write("tahmin"), finish("Yazamam.")];
    await ask("şifre");
    assert.equal(await page.evaluate("document.querySelector('#password').value"), "cok-gizli");
    assert.match(live.seen.outcomes.at(-2).error, /şifre/);
  },
};

const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
