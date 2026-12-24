# dickdive

Linux için hızlı bir masaüstü asistanı. Yazarak ya da konuşarak komut verirsin;
cevap ekranın üstündeki balonda çıkar, asistan kendi imleciyle tıklar ve ekrana
çizim yapar.

İlk sürüm Ubuntu (GNOME, Wayland) üzerinde yalnızca Brave'i kontrol eder.

## Kurulum

Rust ve Brave gerekir.

```sh
./scripts/install.sh
```

Betik son iki adımı ekrana yazar: Brave eklentisini yüklemek ve oturumu yeniden
açmak. Kaldırmak için `./scripts/uninstall.sh`.

### Yapay zekâ anahtarı

[Google AI Studio](https://aistudio.google.com/apikey)'dan bir Gemini anahtarı al
ve `~/.config/dickdive/gemini.key` dosyasına koy. Ücretsiz katman yeterli.

Sayfanın adresi, başlığı, yazıları ve öğe adları Google'a gönderilir. Alanlara
yazdıkların ve adresin `?` sonrası gönderilmez. Ücretsiz katmanda Google bu
verileri ürünlerini geliştirmek için kullanabilir; özel sayfalarda kullanma.

## Kullanım

Uygulamalar menüsünden **dickdive**'ı aç. Kendiliğinden başlamaz. Kapatmak için
simgesine sağ tıklayıp **Kapat**'ı seç ya da balona `çık` yaz.

`Ctrl+Alt+Boşluk` balonu açar, `Esc` kapatır.

Ne istediğini normal cümleyle yaz:

- `bana rastgele bir madde aç`
- `arama kutusu nerede`
- `bu sayfa ne hakkında`

Silme, gönderme ve ödeme gibi tıklamalardan önce onay ister; `evet` ya da
`hayır` yaz. Şu komutlar yapay zekâya gitmeden anında çalışır:

| Komut | Ne yapar |
|---|---|
| `tıkla Giriş yap` | Adı geçen öğeye tıklar |
| `göster Sepet` | Öğeyi ekranda çerçeve içine alır |
| `listele` | Ekrandaki öğeleri sıralar |
| `çık` | Asistanı kapatır |

Hepsi uçbirimden de çalışır: `dickdive ask bu sayfa ne hakkında`

## Geliştirme

`cargo run -- run` asistanı derleyip uçbirimde çalıştırır, `Ctrl+C` kapatır.

`./scripts/check.sh` bütün kontrolleri çalıştırır. Testler görünmez bir GNOME ve
geçici bir Brave profili kullanır, açık masaüstüne dokunmaz. Gerçek modeli
`tests/accuracy.mjs` ölçer.

## Belgeler

- [Mimari](docs/ARCHITECTURE.md): parçalar ve aralarındaki sınırlar
- [İlerleme](docs/PROGRESS.md): biten işler ve sıradakiler
