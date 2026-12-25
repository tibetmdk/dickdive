# dickdive

Linux için, ekranı canlı gören bir masaüstü asistanı. Yazarak ya da konuşarak ne
istediğini söylersin; gerçek fare ve klavyeyle, açık olan her uygulamada senin
yerine yapar. Ekranın üstünde yüzen mavi top seni dinlerken sesinle dalgalanır,
altında ne yaptığı yazar. Senin sözün mavi, onun cevabı beyaz balonda çıkar.

Ubuntu'da (GNOME 50, Wayland) çalışır.

## Kullanım

Uygulamalar menüsünden **dickdive**'ı aç. Kendiliğinden başlamaz.

| Kısayol | Ne yapar |
|---|---|
| `Ctrl+Alt+Boşluk` | Yazmak için balonu açar. Yukarı ok önceki istekleri getirir |
| `Ctrl+Alt+V` | Konuşmayı başlatır: dinler, yapar, yine dinler. Tekrar basınca ya da 15 saniye sessizlikte biter |
| `Ctrl+Alt+Y` | Dinler ve söylediğini açık olan uygulamaya yazar |
| `Esc` ya da ■ | Balonu kapatır, dinlemeyi ve yapılan işi durdurur |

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

Kapatmak için simgesine sağ tıklayıp **Kapat**'ı seç ya da `çık` yaz.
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

Ekranın ve sesin yalnızca bir istek sürerken Google'a gider. O sırada GNOME üst
çubukta turuncu paylaşım simgesini gösterir.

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
