# dickdive

Linux için hızlı bir masaüstü asistanı. Yazarak ya da konuşarak ne istediğini
söylersin; Brave'de senin yerine tıklar, yazar, arar ve soruları cevaplar. Ne
yaptığını ekranın üstündeki balonda ve kendi imleciyle gösterir.

Ubuntu'da (GNOME 50, Wayland) çalışır.

## Kullanım

Uygulamalar menüsünden **dickdive**'ı aç. Kendiliğinden başlamaz.

| Kısayol | Ne yapar |
|---|---|
| `Ctrl+Alt+Boşluk` | Yazmak için balonu açar. Yukarı ok önceki istekleri getirir |
| `Ctrl+Alt+V` | Dinler ve söylediğini yapar. Susunca kendisi başlar |
| `Ctrl+Alt+Y` | Dinler ve söylediğini açık olan uygulamaya yazar |
| `Esc` | Balonu kapatır, dinlemeyi ve yapılan işi durdurur |

Normal cümleyle konuş:

- `youtube'dan lofi çal`, `şarkıyı durdur`, `sesi kapat`
- `github'da whisper.cpp ara`, ardından `ilk depoyu aç`
- `bu sayfa ne hakkında`, `arama kutusu nerede`, `bu resimde ne yazıyor`
- `geri dön`, `sekmeyi kapat`, `en alta in`

Aynı isteğe iki kez aynı şeyi yaptıysa üçüncüsünde düşünmeden yapar. Yanlış
öğrendiyse `yanlış` de, unutur.

Silme, gönderme, ödeme ve tanımadığı karmaşık adresleri açma öncesinde onay
ister. Şifre alanlarına hiç yazmaz.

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

İkisinden biri yeter, ikisi birlikte en iyisi:

- **Gemini**, hızlı cevaplar için.
  [Ücretsiz bir anahtar](https://aistudio.google.com/apikey) alıp
  `~/.config/dickdive/gemini.key` dosyasına koy.
- **Codex**, zor işler için ve Gemini'nin hakkı bitince. Kurulu ve giriş yapılmış
  olması yeter; ChatGPT aboneliğinin Codex hakkını kullanır.

### Gizlilik

Konuşman ve öğrendikleri bilgisayarından çıkmaz. Günlük komutlar da yapay zekâya
gitmez. Geri kalan isteklerde Google'a veya OpenAI'a şunlar gönderilir:

- sayfanın adresi (`?` sonrası hariç), başlığı, yazıları ve öğe adları
- son dört isteğin ve cevapları
- görüntü gerektiğinde sayfanın ekran görüntüsü; şifre veya kart alanı varsa
  alınmaz

Ücretsiz Gemini'de Google bu verileri ürünlerini geliştirmek için kullanabilir.
Özel sayfalarda kullanma.

## Geliştirme

`cargo run -p dickdive -- run` asistanı uçbirimde çalıştırır, `Ctrl+C` kapatır.
`./scripts/check.sh` bütün kontrolleri çalıştırır; görünmez bir GNOME ve geçici bir
Brave profili kullanır, açık masaüstüne dokunmaz.

- [Mimari](docs/ARCHITECTURE.md): parçalar ve kararların nedenleri
- [İlerleme](docs/PROGRESS.md): bitenler, ölçümler ve sıradakiler
