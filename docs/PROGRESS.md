# İlerleme

## Bitenler

- [x] **Görünen kısım:** balon, kendi imleci, çerçeve ve notlar
- [x] **Brave:** tıklama, yazma, kaydırma, sekmeler, gizli ve yazısız düğmeler
- [x] **Yapay zekâ:** Gemini ile hızlı cevaplar, Codex ile zor işler
- [x] **Çok adımlı işler:** yap, sonucu gör, devam et; son dört isteği hatırla
- [x] **Göz:** gerektiğinde ekran görüntüsüne bakma ve gördüğüne tıklama
- [x] **Refleksler:** günlük istekler yapay zekâsız ve anında
- [x] **Alışkanlıklar:** iki kez aynı yapılan işi üçüncüsünde sormadan yapma

## Gerçek oturumda denenecekler

- [ ] Sesle istek ve dikte
- [ ] Konuşurken müziğin susması
- [ ] Yeni balon
- [ ] Alışkanlıklar

## Ölçümler

24 Aralık 2026, test ortamı:

| Ne | Süre |
|---|---|
| Balonun açılması | 30 ms altı |
| Refleks ("şarkıyı durdur") | 10 ms civarı |
| "lofi çal", video açılana kadar | 1-2,5 sn |
| Gemini ile tek adımlık istek | ortanca 0,6-0,8 sn, ara sıra 6 sn |
| Codex (Terra, düşük) ile tek adımlık istek | 2-3 sn |
| Codex ile görsel istek | 3-4 sn |
| Cümle bitince yazıya dökülmesi | yaklaşık 0,9 sn |

Doğruluk:

- Gemini, Vikipedi benzeri sayfada tek adımlık istekler: 24/24
- Codex, Vikipedi'de art arda işler: 6/6; GitHub, Hacker News, DuckDuckGo: 8/9
- Türkçe konuşma tanıma, 40 FLEURS kaydı: %8,4 kelime hatası

Sınırlar: Gemini 3.5 Flash-Lite dakikada 15, günde 500 istek.

## Bilinen eksikler

- Sayfaya gömülü çerçevelerin (iframe) içi okunmuyor.
- Brave'in kenar çubuğu soldaysa çizimler kayar.
- Asistanın geçtiği sayfaları Brave'in kendi geri düğmesi atlayabilir. `geri dön`
  bundan etkilenmez.
- Codex bazen müzik açmayı reddediyor. Refleksler bu yüzden modele sormadan çalar.
- Codex bağlantısı deneysel bir arayüz kullanıyor, bir güncellemede bozulabilir.

## Sırada

1. Gömülü çerçeveler
2. Çok adımlı işleri de öğrenmek
3. Brave dışındaki uygulamalar ve ekrana daha sık bakma (daha güçlü model gerekir)
