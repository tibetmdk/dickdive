# dickdive

Linux için, ekranı canlı gören bir masaüstü asistanı. Yazarak ya da konuşarak ne
istediğini söylersin; gerçek fare ve klavyeyle, açık olan her uygulamada senin
yerine yapar. Ekranın üstünde yüzen mavi top seni dinlerken sesinle dalgalanır,
altında ne yaptığı yazar. Senin sözün mavi, onun cevabı beyaz balonda çıkar.

Ubuntu'da (GNOME 50, Wayland) çalışır.

## Kullanım

Uygulamalar menüsünden **dickdive**'ı aç; kendiliğinden başlamaz. Balon ekranın üstüne
gelir ve bekler, simgesi de çalıştığı sürece dock'ta durur.

| Ne yaparsan | Ne olur |
|---|---|
| Mikrofona bas | Dinler, yapar, yine dinler. Sen durdurana kadar sürer |
| ■ düğmesine ya da iş sırasında `Esc`'ye bas | İş ve dinleme durur, balon yerinde kalır |
| Balona tıklayıp yaz | İsteğini yapar. Yukarı ok önceki istekleri getirir |
| Dock simgesine tıkla | Boştaki balonu gizler, bir daha tıklayınca getirir |
| Dock simgesine sağ tıkla, **Çık** | Uygulamayı kapatır |

Yanındakine ya da telefonda söylediklerine karışmaz (Jev anahtarı gerekir; yoksa 15
saniye sessizlikte dinlemeyi bırakır). Ekran kilitlenince de dinlemeyi bırakır.

`Ctrl+Alt+Y` dikte eder: söylediğini açık olan uygulamaya yazar.

Normal cümleyle konuş:

- `hesap makinesini aç ve 27 çarpı 14 hesapla`
- `wikipedia'da Ankara maddesini aç`, ardından `tarihçe bölümüne in`
- `bu ekranda ne var`, `ses ayarı nerede, göster`
- `JS Paint'i aç ve roket çiz`
- `youtube'dan lofi çal`, `şarkıyı durdur`, `geri dön`, `sekmeyi kapat`

Fare tektir ve önce senindir: sen oynatırken asistan bekler. Çalışırken imlecin
çevresinde mavi bir halka olur.

Top beklerken mavi, çalışırken sarıdır; iş bitince parlayıp maviye döner, ayrıca
haber vermez. Kırmızıysa onayını bekliyordur: "evet" ya da "hayır" diyebilir veya
düğmelere basabilirsin. "Hayır, önce şunu yap" dersen onu yapar. Yazarak verdiğin isteklerde mikrofon kapalıdır.

Silme, gönderme, ödeme, birini atma ya da engelleme ve tanımadığı karmaşık adresleri açma öncesinde onay
ister. İstemediğin bir şeyi kaydedecekse ya da sekme kapatacaksa da sorar.
Tanıdığı şifre alanlarına yazmaz.

Uçbirimden de çalışır: `dickdive ask bu sayfa ne hakkında`

## Kurulum

Rust, Brave ve ses için Nvidia'nın `nvcc` derleyicisi gerekir. `nvcc` yoksa ses
işlemcide, yavaş çalışır.

```sh
./scripts/install.sh
```

İlk kurulum birkaç dakika sürer ve 575 MB'lık ses modelini indirir. Betik son
adımları ekrana yazar. Kaldırmak için: `./scripts/uninstall.sh`

### Yapay zekâ

- **Gemini** ekranı izler ve seni dinler.
  [Ücretsiz bir anahtar](https://aistudio.google.com/apikey) alıp
  `~/.config/dickdive/gemini.key` dosyasına koy.
- **Codex** isteğe bağlıdır. Canlı bağlantı kurulamazsa Brave'deki işleri Gemini
  ile birlikte eski yöntemle yapar; ChatGPT aboneliğinin Codex hakkını kullanır.

- **Jev** isteğe bağlıdır. Sözün asistana mı söylendiğine, işin bitip bitmediğine ve bir
  düğmenin riskli olup olmadığına karar verir. [Anahtarı](https://console.typesafe.ai/keys)
  `~/.config/dickdive/jev.key` dosyasına koy; yoksa bu kararlar basit kurallarla verilir.

### Gizlilik

Mikrofonu açtığında, sen durdurana kadar duyulan **bütün ses** Google'a gider. Ekranın
yalnızca konuşurken ve iş yapılırken gider: 15 saniye sessizlikte durur, sen konuşunca
yeniden başlar. O sırada GNOME üst çubukta turuncu paylaşım simgesini gösterir.

- Ana ekranında görünen **her şey** gönderilir, bildirimler de. Öteki ekran yalnızca
  oraya geçilirse gönderilir.
- Jev kuruluysa konuşma açıkken duyulan sözlerin yazısı, isteklerin, yapılan adımlar ve
  tıklanan düğmelerin adları TypeSafe'e gider. Ses ve görüntü gitmez.
- Ücretsiz Gemini'de Google bunları ürünlerini geliştirmek için kullanır. Özel
  bir şey açıkken kullanma.
- Hatalar sonradan bulunabilsin diye istekler, cevaplar, yazılanlar ve modele
  giden görüntüler `~/.local/state/dickdive/journal` klasöründe saklanır. Bu
  kayıt bilgisayarından çıkmaz ve 7 gün sonra silinir. İstediğin an
  silebilirsin.
- Dikte (`Ctrl+Alt+Y`) ve günlük komutların yazıyla verileni bilgisayarından
  çıkmaz.

## Geliştirme

`cargo run -p dickdive -- run` asistanı uçbirimde çalıştırır, `Ctrl+C` kapatır.
`./scripts/check.sh` bütün kontrolleri çalıştırır; görünmez bir GNOME ve geçici bir
Brave profili kullanır, açık masaüstüne dokunmaz.

- [Mimari](docs/ARCHITECTURE.md): parçalar ve kararların nedenleri
- [İlerleme](docs/PROGRESS.md): bitenler, ölçümler ve sıradakiler
- [Gece raporu](docs/REPORT.md): 25 Aralık'taki hızlandırma, önce ve sonra
