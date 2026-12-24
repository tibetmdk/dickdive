# İlerleme

## Bitenler

- [x] **Canlı göz:** ekranı Gemini Live ile izleme, bütün uygulamalarda çalışma
- [x] **Gerçek imleç:** hareket, tıklama, sürükleme, kaydırma, klavye
- [x] **Balon:** sesle dalgalanan top, durdurma düğmesi, söz ve cevap ayrı yerde
- [x] **Konuşma:** dinle, yap, yine dinle; dikte bilgisayarda
- [x] **Onay:** gönderme, silme, ödeme ve terminal komutları için
- [x] **Hız:** her istek taze bağlantıyla başlar, öncekileri kısa nottan bilir
- [x] **İsabet:** model her adımda net görüntüyü bekler
- [x] **İki ekran:** iş hangi ekrandaysa orası izlenir
- [x] **Refleksler:** yazılan günlük istekler yapay zekâsız ve anında

## Gerçek oturumda denenecekler

- [x] Yeni imleç ve ekran izleme
- [ ] Yeni hız ve isabet
- [ ] Yeni balon ve topun sesi izlemesi
- [ ] Sesle onay verme
- [ ] Discord, VS Code, Steam gibi uygulamalar
- [ ] Ücretsiz hakkın gün içinde ne kadar yettiği

## Ölçümler

24 Aralık 2026, test ortamı, `gemini-4-live`, ücretsiz hesap:

| Ne | Süre |
|---|---|
| Bağlanma ve ekranı izlemeye başlama | yaklaşık 1 sn; balon açılınca önceden yapılır |
| İstekten ilk tıklamaya | 1,2-2 sn |
| Her ek adım | 1-2 sn |
| Söz bitince tıklama kararı | yaklaşık 1 sn |
| Hesap makinesini açıp hesaplama | 11,7 sn |
| Açık bir pencereye geçme | 4 sn |
| Vikipedi'den bir bilgi bulma | 6 sn |
| Tıklamadan sonra ekranın durulması | 0,37 sn; eski balonla 0,74 sn |
| Refleks ("şarkıyı durdur") | 10 ms civarı |

`gemini-3.8-live` adım başına daha hızlı ama hesap makinesinde döngüye girdi.

Yavaş bir adımın neyi beklediği kayıtta yazar: `model` yapay zekâ, `person` onay,
`work` fare ve klavye, `screen` ekranın durulması.

```bash
journalctl --user --since today | grep -E "doing|did it"
```

## Bilinen eksikler

- Art arda çok sayıda küçük düğmeye basılan işlerde bazen başa dönüp duruyor.
- Model bazen yapmadığı işe yaptım diyebilir. Pencere ve yazı denetimleri bunu
  azaltır, bitirmez.
- "Müzik durunca bana söyle" gibi beklemeli işleri yapamıyor.
- Şifre alanını Brave'de ve bunu bildiren uygulamalarda tanır, hepsinde değil.
- Oyunlar için uygun değil.
- Eski yolda Brave'in kenar çubuğu soldaysa çizimler kayar.

## Sırada

1. Gerçek kullanımda çıkan hatalar
2. Canlı yol yeterli bulunursa eski yolu kaldırmak
3. Uygulama açma ve geçme için refleksler
