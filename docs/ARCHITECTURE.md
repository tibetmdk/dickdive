# Mimari

```
GNOME eklentisi  <-- D-Bus -->  çekirdek  <-- Unix soketi -->  Brave eklentisi
balon, imleç,                   kararlar                       sayfayı okuma,
çizim, kısayol                    |   |                        tıklama, yazma
                                  |   +-- Gemini, Codex
                                  +------ ses programı
```

| Klasör | Görevi |
|---|---|
| `core/` | İsteği anlar, yerine getirir, parçaları bağlar |
| `voice/` | Konuşmayı yazıya çevirir; yalnızca gerektiğinde çalışır |
| `browser-extension/` | Sayfayı okur ve üzerinde işlem yapar |
| `shell-extension/` | Gösterir ve kısayolları yakalar |
| `desktop/`, `scripts/` | Menü simgesi, kurulum ve kontroller |
| `tests/` | Uçtan uca testler; ortak kısımlar `support/` içinde |

Çekirdeğin modülleri:

| Modül | Görevi |
|---|---|
| `command/` | İstekler: refleksler, alışkanlıklar, çok adımlı işler, onay, ses |
| `model/` | Yapay zekâ. Kime sorulacağını `router.rs` seçer |
| `browser/`, `shell/` | İki eklentiyle konuşur |
| `voice.rs` | Ses programını başlatır ve dinler |

## Bir istek nasıl işlenir

1. **Komut:** `tıkla`, `göster`, `evet`, `dur` gibi sözler doğrudan çalışır.
2. **Refleks:** "şarkıyı durdur", "youtube'dan lofi çal" gibi günlük istekler
   kalıbından tanınır. Yapay zekâya gitmez, kota harcamaz.
3. **Alışkanlık:** Model aynı isteğe aynı sitede iki kez aynı cevabı verdiyse
   üçüncüsünde sorulmaz. "İlk", "bu" gibi anlamı değişen istekler ve onay gerektiren
   işlemler öğrenilmez.
4. **Model:** Geri kalan her şey sayfanın içeriğiyle birlikte modele sorulur.
   Gemini hızlı olduğu için önce ona. Gemini susarsa, hakkı biterse ya da bir adım
   başarısız olursa Codex'e.

Model her işlemde geriye ne kaldığını söyler. Bir şey kaldıysa sayfa durulunca
yeniden okunur ve sorulur, kalmadıysa iş biter.

## Kararlar

**Hız**

- Öğeler sayfadan okunur, ekran görüntüsü yalnızca model isterse alınır.
- Adımlar, cevabın bitmesi beklenmeden geldikçe uygulanır.
- İmleç yalnızca gösteridir; tıklama onu beklemez.
- Boş sayfa modele sorulmaz, dolması beklenir. Sonuçsuz işlem tekrarlanmaz.

**Güvenlik**

- Onay kuralını program uygular, model değil: model sayfadaki bir yazıya kanabilir.
- Öğe numaraları sayfaya bağlıdır. Sayfa değiştiyse eski numarayla tıklanmaz.
- Codex'in araçları kapalıdır; dosyalara ve komutlara erişemez, yalnızca cevap verir.
- Brave çekirdeğe native messaging ile bağlanır, web sayfaları ulaşamaz.

**Hafiflik**

- Hiçbir şey kendiliğinden başlamaz.
- Ses ayrı bir programdır: 1 GB'tan fazla ekran kartı belleği ister ve üç dakika
  kullanılmayınca kapanıp hepsini geri verir.
- GNOME eklentisinde karar mantığı yoktur, çünkü oradaki hata masaüstünü dondurur.

**Ekrandaki yer**

- Pencerenin yeri GNOME'dan, sayfanın yüksekliği Brave'in eklenti arayüzünden gelir.
  Sayfanın bildirdiği boyut kullanılmaz; Brave onu gizlilik için değiştirir.

## Neden AGY yok

Antigravity'nin şartları, programı başka bir aracın arkasında model olarak
kullanmayı yasaklıyor ve hesabın askıya alınabileceğini söylüyor.
