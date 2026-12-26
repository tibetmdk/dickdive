# Kullanım

Uygulamalar menüsünden **dickdive**'ı aç. Balon ekranın üstüne gelir ve bekler, simgesi
çalıştığı sürece dock'ta durur.

| Ne yaparsan | Ne olur |
|---|---|
| Mikrofona bas | Dinler, yapar, yine dinler. Sen durdurana kadar sürer |
| ■ düğmesine ya da iş sırasında `Esc`'ye bas | İş ve dinleme durur, balon yerinde kalır |
| Balona tıklayıp yaz | İsteğini yapar. Yukarı ok önceki istekleri getirir |
| `Ctrl+Alt+Y` | Söylediğini açık olan uygulamaya yazar. Dikte kuruluysa çalışır |
| Dock simgesine tıkla | Boştaki balonu gizler, bir daha tıklayınca getirir |
| Dock simgesine sağ tıkla | **Kurulum** ve **Çık** buradadır |

## Ne söyleyebilirsin

- `hesap makinesini aç ve 27 çarpı 14 hesapla`
- `wikipedia'da Ankara maddesini aç`, ardından `tarihçe bölümüne in`
- `bu ekranda ne var`, `ses ayarı nerede, göster`
- `youtube'dan lofi çal`, `şarkıyı durdur`, `geri dön`, `sekmeyi kapat`
- `sesi yarıya indir`, `karanlık modu aç`

## Topun renkleri

| Renk | Anlamı |
|---|---|
| Mavi | Bekliyor ya da dinliyor. Sesinle dalgalanır |
| Sarı | Çalışıyor |
| Kırmızı | Onayını bekliyor |

İş bitince top parlar, ayrıca haber vermez.

## Bilmen gerekenler

- Fare tektir ve önce senindir: sen oynatırken bekler. Çalışırken imlecin çevresinde mavi
  bir halka olur.
- İki ekranın varsa yalnızca ana ekrana bakar. Ötekine ancak sen ondan söz edince ya da
  açtığı uygulama oradaysa geçer.
- 15 saniye sessizlikte ekrana bakmayı bırakır, konuşunca yeniden bakar.
- Ekranı kilitlersen dinlemeyi bırakır.
- Silme, gönderme, ödeme, birini atma ya da engelleme ve tanımadığı karmaşık adresleri açma
  öncesinde onay ister. İstemediğin bir şeyi kaydedecekse ya da sekme kapatacaksa da sorar.
- Uçbirimden de çalışır: `dickdive ask bu sayfa ne hakkında`

## Bir sorun olursa

- **Balon gelmiyor:** Kurulumdan sonra oturumu bir kez kapatıp aç.
- **Web sayfalarında ıskalıyor:** Dock simgesine sağ tıkla, **Kurulum**'da Brave adımının
  bağlı göründüğüne bak.
- **“Ücretsiz sınır doldu” diyor:** Gemini'nin dakikalık hakkı bitmiştir, bir dakika bekle.
- **Ne olduğunu görmek için:** Her günün kaydı `~/.local/state/dickdive/journal` içindedir.
  Ekran görüntüleri de içerir; birine göndermeden önce bak.

## Kaldırmak

İndirdiğin klasörde `./scripts/uninstall.sh`. Anahtarların `~/.config/dickdive` içinde
kalır, betik nasıl silineceğini söyler. Eklentiyi Brave'den ayrıca kaldırırsın.
