// What comes of a step: how text gets into its field, what the model is told
// about it, and when a request is over.
import assert from "node:assert/strict";

import { startDesk, title } from "./support/desk.mjs";
import { click, findOnPage, finish, write, writeInto } from "./support/fake-live.mjs";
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
