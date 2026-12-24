# Mimari

```
GNOME eklentisi  <-- D-Bus -->  çekirdek (Rust)  <-- Unix soketi -->  Brave eklentisi
balon, imleç,                   kararlar ve                           sayfayı okuma,
çizim, kısayol                  bağlantılar                           tıklama
```

## Parçalar

| Klasör | Görevi |
|---|---|
| `core/` | Komutları yürütür, iki eklentiyi birbirine bağlar |
| `browser-extension/` | Sayfadaki öğeleri listeler ve üzerlerinde işlem yapar |
| `shell-extension/` | Yalnızca gösterir: balon, imleç, çizim |
| `desktop/` | Uygulama menüsündeki simge ve başlatıcı |
| `scripts/` | Kurulum, kaldırma ve kontroller |
| `tests/` | Uçtan uca testler; ortak kısımlar `support/` içinde |

Çekirdeğin içi:

| Modül | Görevi |
|---|---|
| `browser/` | Brave eklentisiyle konuşur |
| `shell/` | GNOME eklentisiyle konuşur |
| `model/` | Yapay zekâya sorar; sağlayıcıya özgü her şey `gemini/` içinde |
| `command/` | İsteği anlar ve yerine getirir |

## Kararlar

- **Önce yapı, sonra piksel.** Öğeler sayfadan okunur. Ekran görüntüsü yalnızca
  model isterse alınır, çünkü fazladan bir tur ister.
- **Basit komutlar modele gitmez.** Kalan her şey modele sorulur; adımlar cevabın
  bitmesi beklenmeden, geldikçe uygulanır.
- **Bitmeyen işler tur tur yürür.** Her işlemde model geriye ne kaldığını söyler;
  bir şey kaldıysa sayfa durulunca yeniden okunur. Kalmadıysa ikinci kez sorulmaz.
- **Zorlanınca düşünür.** Bir adım başarısız olunca ya da iş uzayınca model daha
  uzun düşünür, basit istekler hızlı kalır.
- **Riskli işlemi program durdurur.** Onay kuralı modele bırakılmaz, çünkü
  model sayfadaki bir yazıya kanabilir.
- **Numaralar sayfaya bağlıdır.** Sayfa değiştiyse eski bir numarayla tıklanmaz.
- **Animasyon işi bekletmez.** Tıklama hemen yapılır, imleç arkadan yetişir.
- **Kabuk eklentisi ince kalır.** GNOME'un kendi sürecinde çalıştığı için orada
  ağ, dosya veya karar mantığı bulunmaz.
- **Kendiliğinden başlamaz.** Çekirdek yalnızca kullanıcı açınca çalışır.
- **Tarayıcıya ağ portu açılmaz.** Brave, çekirdeğe native messaging ile bağlanır;
  böylece web sayfaları çekirdeğe erişemez.
- **Ekrandaki yer iki kaynaktan bulunur.** Pencerenin yeri GNOME'dan, sayfanın
  yüksekliği Brave'den gelir. Sayfanın kendi bildirdiği pencere boyutu
  kullanılmaz, çünkü Brave bunu gizlilik için değiştirir.
