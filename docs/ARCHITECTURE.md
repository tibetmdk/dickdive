# Mimari

```
GNOME eklentisi  <-- D-Bus -->  çekirdek  <-- Unix soketi -->  Brave eklentisi
balon, çizim, kısayol,          kararlar                       sayfa bilgisi,
gerçek fare ve klavye             |   |                        sekmeler, müzik
                                  |   +-- Gemini Live: ekran ve ses
                                  +------ dikte programı
```

| Klasör | Görevi |
|---|---|
| `core/` | İsteği anlar, yerine getirir, parçaları bağlar |
| `voice/` | Dikteyi bilgisayarda yazıya çevirir; yalnızca gerektiğinde çalışır |
| `browser-extension/` | Sayfayı okur ve üzerinde işlem yapar |
| `shell-extension/` | Gösterir, kısayolları yakalar, fareyi ve klavyeyi kullanır |
| `desktop/`, `scripts/` | Menü simgesi, kurulum ve kontroller |
| `tests/` | Uçtan uca testler; ortak kısımlar `support/` içinde |

Çekirdeğin modülleri:

| Modül | Görevi |
|---|---|
| `command/` | İstekler. Canlı oturum `watch.rs`, yapılan işler `doer.rs`, onay kuralları `caution.rs` |
| `live/` | Ekranı izleyen modelle bağlantı ve ona verilen araçlar |
| `senses/` | Ekran görüntüsü ve mikrofon |
| `model/` | Canlı bağlantı yokken kullanılan eski yol |
| `browser/`, `shell/` | İki eklentiyle konuşur |
| `voice.rs` | Ses programını başlatır ve dinler |

## Bir istek nasıl işlenir

1. **Komut:** `evet`, `dur`, `çık` gibi sözler doğrudan çalışır.
2. **Refleks:** "şarkıyı durdur", "youtube'dan lofi çal" gibi yazılan günlük
   istekler kalıbından tanınır ve yapay zekâya gitmez.
3. **Canlı oturum:** Geri kalan her şey ve bütün konuşmalar. Ekran görüntüsü
   istekle birlikte gider, model tek adım söyler, adım yapılır, yeni görüntü
   sonuçla birlikte döner. Model `finish` deyince biter.
4. **Eski yol:** Canlı bağlantı kurulamazsa istek Brave sayfasının içeriğiyle
   Gemini'ye ya da Codex'e sorulur. Yalnızca Brave'de çalışır, imleci kullanmaz.

## Kararlar

**Gerçek imleç**

- Wayland'de tek imleç vardır ve sanal bir fareyle oynatılır. Gösterilen neyse
  tıklayan odur; ayrıca çizilmiş bir imleç yoktur.
- Kişi fareyi oynatırsa el durur, fare yarım saniye kıpırdamayınca yeniden dener.

**Görmek**

- Görüntü, işlemin sonucunun içinde gönderilir. Ayrı gönderildiğinde model yeni
  görüntüyü 5 denemenin 5'inde kaçırdı, sonucun içinde 6'da 6 gördü.
- Bir işlemden sonra ekranın durulması beklenir, en çok 1,2 saniye.
- Penceresi gelmeyen uygulama açılmış sayılmaz. Modelin sesli söylediği değil,
  yalnızca `finish` ile verdiği cevap gösterilir.
- Çalışılan pencere hangi ekrandaysa o izlenir.

**Güvenlik**

- Onay kuralını program uygular, model değil: model sayfadaki bir yazıya kanabilir.
- Düğmenin adı Brave'e de sorulur; modelin zararsız bir ad vermesi yetmez.
- Enter mesaj gönderebilir, komut çalıştırabilir. Arama kutusu ve adres çubuğu
  gibi bilinen yerler dışında sorulur.
- Fareyi ve klavyeyi eklentiden yalnızca dickdive isteyebilir.
- Codex'in araçları kapalıdır; dosyalara ve komutlara erişemez, yalnızca cevap verir.
- Brave çekirdeğe native messaging ile bağlanır, web sayfaları ulaşamaz.

**Hafiflik**

- Hiçbir şey kendiliğinden başlamaz.
- Dikte ayrı bir programdır: 1 GB'tan fazla ekran kartı belleği ister ve üç dakika
  kullanılmayınca kapanıp hepsini geri verir.
- GNOME eklentisinde karar mantığı yoktur, çünkü oradaki hata masaüstünü dondurur.

## Neden AGY yok

Antigravity'nin şartları, programı başka bir aracın arkasında model olarak
kullanmayı yasaklıyor ve hesabın askıya alınabileceğini söylüyor.
