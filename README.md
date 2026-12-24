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

## Kullanım

Uygulamalar menüsünden **dickdive**'ı aç. Kendiliğinden başlamaz. Kapatmak için
simgesine sağ tıklayıp **Kapat**'ı seç ya da balona `çık` yaz.

`Ctrl+Alt+Boşluk` balonu açar, `Esc` kapatır.

| Komut | Ne yapar |
|---|---|
| `tıkla Giriş yap` | Adı geçen öğeye tıklar |
| `göster Sepet` | Öğeyi ekranda çerçeve içine alır |
| `listele` | Ekrandaki öğeleri sıralar |
| `çık` | Asistanı kapatır |

Aynı komutlar uçbirimden de çalışır: `dickdive ask tıkla Giriş yap`

## Geliştirme

`cargo run -- run` asistanı derleyip uçbirimde çalıştırır, `Ctrl+C` kapatır.

`./scripts/check.sh` bütün kontrolleri çalıştırır. Testler görünmez bir GNOME ve
geçici bir Brave profili kullanır, açık masaüstüne dokunmaz.

## Belgeler

- [Mimari](docs/ARCHITECTURE.md): parçalar ve aralarındaki sınırlar
- [İlerleme](docs/PROGRESS.md): biten işler ve sıradakiler
