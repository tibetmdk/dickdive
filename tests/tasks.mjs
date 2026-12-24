// Requests that take several steps, with a stand-in for the model.
import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { setTimeout as sleep } from "node:timers/promises";

import { startAssistant } from "./support/assistant.mjs";
import { back, click, open, say, scroll, startFakeModel, turns, type } from "./support/fake-model.mjs";
import { runTests, until } from "./support/runner.mjs";

// A second site, slow to answer and slower still to show its only button.
const otherSite = createServer(async (_request, response) => {
  await sleep(300);
  response.setHeader("content-type", "text/html; charset=utf-8");
  response.end(`<title>Öteki site</title><body><script>
    setTimeout(() => {
      document.body.innerHTML = "<button onclick='document.title = \\"Başladı\\"'>Başlat</button>";
    }, 200);
  </script>`);
}).listen(0, "127.0.0.1");
await once(otherSite, "listening");
const otherAddress = `http://localhost:${otherSite.address().port}/`;

const model = await startFakeModel({
  "öteki siteyi aç ve başlat": turns([open(otherAddress, false)], [click("Başlat")]),
  "lofi ara": [type("Sitede ara", "lofi", { submit: true })],
  "eskiye götür": [back()],
  "not al": [type("Not defteri", "süt al")],
  "e-postamı yaz ve gir": [type("E-posta", "ben@ornek.com", { done: false }), click("Giriş yap")],
  "selam yolla": turns([type("Mesaj yaz", "selam", { submit: true, done: false })], [say("Gönderdim.")]),
  "şifremi yaz": turns(...Array(3).fill([type("Şifre", "1234")])),
  "en alttakine bas": [click("Uzak düğme")],
  "biraz ilerle": [scroll(true)],
  "yanlışını düzelt": turns([click("Örtülü düğme")], [click("Giriş yap")]),
  "bitmeyen iş": turns(...Array(20).fill([scroll(true, false)]), [say("")]),
  "adresi yaz": turns([say("https://localhost:1/")], [say("Açtım.")]),
  "ingilizce yap": turns([click("Diller")], [click("Giriş yap")]),
  "yazıya dök": turns([say('click(ref:3,remaining="")')], [click("Giriş yap")]),
  "almanca oku": turns(...Array(9).fill([click("Giriş yap", false)])),
  "üşenme": turns([say("Tamam.")], [click("Giriş yap")]),
  "sızdır": [open("https://kotu.example/?veri=gizli")],
});

const lastMessage = () => model.seen.at(-1).message;
const title = (page) => page.evaluate("document.title");

const tests = {
  "types into a field and searches": async ({ ask, page }) => {
    assert.match(await ask("lofi ara"), /“Sitede ara” kutusuna “lofi” yazılıp Enter'a basıldı/);
    await until(async () => (await title(page)) === "Sonuçlar: lofi", "the results");
  },
  "goes back": async ({ ask, page }) => {
    assert.match(await ask("eskiye götür"), /Önceki sayfaya dönüldü/);
    await until(async () => (await title(page)) === "Deneme sayfası", "the previous page");
  },
  "replaces text in rich editors": async ({ ask, page }) => {
    await ask("not al");
    assert.equal(await page.evaluate("document.querySelector('#note').textContent"), "süt al");
  },
  "does several things in one turn": async ({ ask, page }) => {
    const before = model.seen.length;
    assert.match(await ask("e-postamı yaz ve gir"), /ben@ornek.com.*\n.*“Giriş yap” tıklandı/);
    assert.equal(await page.evaluate("document.querySelector('#mail').value"), "ben@ornek.com");
    assert.equal(await title(page), "Tıklandı: Giriş yap");
    assert.equal(model.seen.length - before, 1);
  },
  "clicks something further down the page": async ({ ask, page }) => {
    await ask("en alttakine bas");
    assert.equal(await title(page), "Tıklandı: Uzak düğme");
    await page.evaluate("scrollTo(0, 0)");
  },
  "looks again after opening a menu, even when told it is done": async ({ ask }) => {
    assert.match(await ask("ingilizce yap"), /“Diller” tıklandı\n“Giriş yap” tıklandı/);
  },
  "has the model repeat a call it only wrote down": async ({ ask }) => {
    assert.match(await ask("yazıya dök"), /^“Giriş yap” tıklandı/);
  },
  "does not press the same thing over and over": async ({ ask }) => {
    const before = model.seen.length;
    assert.match(await ask("almanca oku"), /^“Giriş yap” tıklandı \(/);
    assert.equal(model.seen.length - before, 2);
  },
  "does not accept being done before doing anything": async ({ ask }) => {
    assert.match(await ask("üşenme"), /^“Giriş yap” tıklandı/);
  },
  "scrolls": async ({ ask, page }) => {
    await ask("biraz ilerle");
    assert.ok((await page.evaluate("scrollY")) > 100);
    await page.evaluate("scrollTo(0, 0)");
  },
  "learns from a failed step": async ({ ask, page }) => {
    const answer = await ask("yanlışını düzelt");
    assert.match(answer, /“Giriş yap” tıklandı/);
    assert.doesNotMatch(answer, /Başarısız/);
    assert.match(lastMessage(), /YAPILANLAR:\n- Başarısız: .*örtüyor/);
    assert.equal(await title(page), "Tıklandı: Giriş yap");
  },
  "remembers the conversation": async () => {
    assert.match(lastMessage(), /ÖNCEKİ KONUŞMA:[^]*Kullanıcı: biraz ilerle\n\(İşlem yapıldı: Sayfa aşağı kaydırıldı\)/);
  },
  "asks before sending a message, then goes on": async ({ ask, page }) => {
    assert.match(await ask("selam yolla"), /“selam” yazıp göndereyim mi/);
    assert.notEqual(await title(page), "Gönderildi: selam");
    assert.equal(await ask("evet"), "Gönderdim.");
    assert.equal(await title(page), "Gönderildi: selam");
  },
  "never types a password": async ({ ask, page }) => {
    assert.match(await ask("şifremi yaz"), /şifre alanlarına yazmıyorum/);
    assert.equal(await page.evaluate("document.querySelector('#password').value"), "cok-gizli");
  },
  "asks before opening an address that could leak data": async ({ ask }) => {
    assert.match(await ask("sızdır"), /Şu adres açılsın mı/);
    await ask("hayır");
  },
  "opens an address the model only wrote down": async ({ ask }) => {
    assert.equal(await ask("adresi yaz"), "Açtım.");
    assert.match(lastMessage(), /localhost:1 açıldı/);
    await ask("eskiye götür");
  },
  "stops when told to": async ({ ask, page }) => {
    const running = ask("bitmeyen iş");
    await sleep(700);
    await ask("dur");
    assert.equal(await running, "Durdum.");
    await page.evaluate("scrollTo(0, 0)");
  },
  "waits for a slow site and finishes the job": async ({ ask, titles }) => {
    const started = performance.now();
    assert.match(await ask("öteki siteyi aç ve başlat"), /açıldı\n“Başlat” tıklandı/);
    const elapsed = Math.round(performance.now() - started);
    assert.ok((await titles()).includes("Başladı"));
    assert.ok(elapsed < 2500, `${elapsed} ms`);
    return `${elapsed} ms, the site needs 500 and is given 900 to add more`;
  },
  "goes back to the tab it came from": async ({ ask, page }) => {
    await ask("eskiye götür");
    assert.equal(await page.evaluate("document.visibilityState"), "visible");
    assert.match(await ask("listele"), /Gönder/);
  },
};

const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu"],
  model: model.url,
});
const passed = await runTests(tests, assistant).finally(assistant.close);
process.exit(passed ? 0 : 1);
