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
Ücretsiz sınır model başına dakikada 15 istek.

## Sonraki aşamalar

3. Brave'i yazıyla kontrol
4. Ses
5. Zor işleri zeki modele devretme, öğrenilen akışlar
