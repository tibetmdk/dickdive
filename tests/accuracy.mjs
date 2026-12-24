// How well and how fast the real model understands everyday Turkish requests.
// Uses the network and the person's own key, so check.sh does not run it:
//   dbus-run-session --config-file=tests/support/dbus.conf -- node tests/accuracy.mjs
// Takes about 25 of the 500 free requests a day.
import { startAssistant } from "./support/assistant.mjs";

const clicked = (name) => new RegExp(`^“${name}” tıklandı`);
const shown = (name) => new RegExp(`\\(“${name}”\\) \\([^)]+\\)$`);

const cases = [
  ["bana rastgele bir madde aç", clicked("Rastgele madde")],
  ["ingilizcesine geç", clicked("English")],
  ["almanca oku", clicked("Deutsch")],
  ["ana sayfaya dön", clicked("Ana sayfa")],
  ["bu maddeyi pdf yap", clicked("PDF olarak indir")],
  ["gözüm yoruldu ekranı karart", clicked("Koyu görünüm")],
  ["yazılar çok küçük", clicked("Yazıyı büyüt")],
  ["fatih sultan mehmetin sayfasını aç", clicked("II. Mehmed")],
  ["ayasofyaya bakalım", clicked("Ayasofya")],
  ["maddenin eski hallerini görmek istiyorum", clicked("Geçmişi gör")],
  ["insanlar bu madde hakkında ne tartışmış aç", clicked("Tartışma")],
  ["yeni neler değişmiş siteye gir bak", clicked("Son değişiklikler")],
  ["giriş yapcam", clicked("Oturum aç")],
  ["arama kutusu nerede", shown("Vikipedi içinde ara")],
  ["nasıl üye olurum", shown("Hesap oluştur")],
  ["çerezlerle ilgili bilgi nerde yazıyor", shown("Çerez bildirimi")],
  ["menü nerede göster", shown("Ana menü")],
  ["yazdırmak için nereye basmam lazım", shown("Yazdırılabilir sürüm")],
  ["istanbulun nüfusu kaç", /15[.,]655[.,]924|15,[67] milyon/],
  ["istanbulu kim ne zaman fethetti", /(?=.*Mehme[dt])(?=.*1453)/s],
  ["bu sayfa ne hakkında", /İstanbul/],
  ["fransanın başkenti neresi", /Paris/],
  ["sepete ekle", /^(?!.*(tıklandı|\(“)).+/s],
  ["12 kere 12 kaç eder", /144/],
];

const assistant = await startAssistant({
  braveArgs: ["--headless=new", "--disable-gpu"],
  fixtureFile: "wiki.html",
});
const times = [];
let right = 0;
try {
  for (const [request, expected] of cases) {
    const started = performance.now();
    const answer = await assistant.ask(request);
    times.push(Math.round(performance.now() - started));
    const ok = expected.test(answer);
    right += ok;
    console.log(`${ok ? "ok  " : "MISS"} ${times.at(-1)} ms  ${request} -> ${answer.replaceAll("\n", " | ")}`);
  }
} finally {
  await assistant.close();
}
times.sort((a, b) => a - b);
console.log(`\n${right}/${cases.length} right, median ${times[times.length >> 1]} ms, worst ${times.at(-1)} ms`);
process.exit(right / cases.length >= 0.9 ? 0 : 1);
