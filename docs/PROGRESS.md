# İlerleme

## 1. Görünen kısım (bitti)

- [x] Proje iskeleti
- [x] Brave eklentisi: sayfayı okuma ve tıklama
- [x] Çekirdek: eklentileri bağlama ve süre ölçümü
- [x] GNOME eklentisi: balon, imleç, çizim
- [x] Kurulum ve kaldırma betikleri
- [x] Uygulama menüsünden açma ve kapatma
- [x] Gerçek oturumda deneme

Test ortamında ölçülen süreler: balonun açılması 30 ms altı, küçük bir sayfada
adıyla bulup tıklama ortanca 2 ms.

Bilinen eksikler:

- Sayfa içindeki çerçeveler (iframe) okunmuyor.
- Brave'in kenar çubuğu soldaysa çizimler kayar.

## 2. Model (bitti)

- [x] Model seçimi: Gemini 3.5 Flash-Lite, yedeği 3.1 Flash-Lite
- [x] Normal cümleyle tıklama, gösterme ve soru cevaplama
- [x] Akan cevap ve riskli tıklamalarda onay
- [x] Türkçe 24 istekle ölçüm

Gerçek modelle ölçüm (24 Aralık 2026): 24 istekten 24'ü doğru, ortanca 0,56 sn,
en yavaşı 2,3 sn. Test sayfası küçük bir Vikipedi benzeri.
## 3. Çok adımlı işler (deneniyor)

- [x] Yazma, kaydırma, site açma, geri gitme
- [x] Yap, sonucu gör, devam et; `Esc` ile durdurma
- [x] Son dört isteği hatırlama
- [x] Zorlanınca daha uzun düşünme
- [ ] Gerçek oturumda deneme

Ölçümler (24 Aralık 2026, gerçek model):

- Tek adımlık 24 istek: 24 doğru, ortanca 0,8 sn.
- YouTube ve Vikipedi'de art arda 7 iş: dört denemede 5, 7, 6 ve 6 doğru.
- "youtube'u aç, lofi ara, ilk videoyu başlat": her seferinde başardı, 9-18 sn.
  Görünmez test tarayıcısında ekran kartı kapalı olduğu için sayfalar yavaş açılıyor.

Bilinen eksikler:

- Daha büyük Gemini modelleri ücretsiz katmanda çok yavaş ve dakikada 5 istekle sınırlı.
- Asistanın geçtiği sayfaları Brave'in kendi geri düğmesi atlayabilir.
- `tests/shell.mjs` çizim testleri bir kez nedeni bulunamadan takıldı.

## 4. Kaçırılan düğmeler ve göz (deneniyor)

- [x] Yalnızca fareyle görünen düğmeler (video durdurma, ses, tam ekran)
- [x] Yazısız simge düğmeleri
- [x] Gerektiğinde ekran görüntüsüne bakma ve gördüğüne tıklama
- [x] Sonuçsuz işlemi tekrarlamama
- [x] Ana model yavaşsa yedeğe de sorma
- [ ] Gerçek oturumda deneme

Gerçek modelle: "şarkıyı durdur", "devam ettir", "sesini kapat" ve dört görme
sorusu doğru çıktı. Toplu son ölçüm günlük sınır dolduğu için yapılamadı.

Ücretsiz sınır model başına dakikada 15, günde 500 istek (ana modelde ölçüldü).

## Sonraki aşamalar

5. Ses
6. Öğrenilen akışlar
7. Daha sık bakma ve Brave dışındaki uygulamalar (daha güçlü model gerekir)
