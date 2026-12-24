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

## Kararlar

- **Önce yapı, sonra piksel.** Öğeler sayfadan okunur; ekran görüntüsü son çaredir.
- **Animasyon işi bekletmez.** Tıklama hemen yapılır, imleç arkadan yetişir.
- **Kabuk eklentisi ince kalır.** GNOME'un kendi sürecinde çalıştığı için orada
  ağ, dosya veya karar mantığı bulunmaz.
- **Kendiliğinden başlamaz.** Çekirdek yalnızca kullanıcı açınca çalışır.
- **Tarayıcıya ağ portu açılmaz.** Brave, çekirdeğe native messaging ile bağlanır;
  böylece web sayfaları çekirdeğe erişemez.
- **Ekrandaki yer iki kaynaktan bulunur.** Pencerenin yeri GNOME'dan, sayfanın
  yüksekliği Brave'den gelir. Sayfanın kendi bildirdiği pencere boyutu
  kullanılmaz, çünkü Brave bunu gizlilik için değiştirir.
