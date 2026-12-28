# İlerleme

## Bitenler

- [x] **Canlı göz:** ekranı Gemini Live ile izleme, bütün uygulamalarda çalışma
- [x] **Gerçek imleç:** hareket, tıklama, sürükleme, kaydırma, klavye
- [x] **Balon:** sesle dalgalanan top, durdurma düğmesi, söz ve cevap ayrı yerde
- [x] **Konuşma:** kişi durdurana kadar dinle, yap, yine dinle; dikte bilgisayarda
- [x] **Hep orada:** balon yerinde bekler, dock'ta görünür ve oradan kapanır
- [x] **Onay:** gönderme, silme, ödeme ve terminal komutları için
- [x] **Hız:** her istek taze bağlantıyla başlar, öncekileri kısa nottan bilir
- [x] **İsabet:** model her adımda net görüntüyü bekler
- [x] **Nişan:** sistem ayarları faresiz, düğmeler gerçek yerinden, küçük hedefler büyütülerek
- [x] **Kayıt:** her adım ve modelin gördüğü görüntü 7 gün saklanır
- [x] **İki ekran:** hep ana ekran izlenir, ötekine yalnızca istenince geçilir
- [x] **Doğru satır:** aynı adlı düğmelerden istenen satırdakine basılır
- [x] **Formlar:** bütün alanlar ve listeler tek adımda doldurulur
- [x] **Erken bitiş:** son adım işe yaradıysa model bir daha bakmaz
- [x] **Dayanıklılık:** kopan bağlantı yenilenir, onaylanan iş iki kez yapılmaz
- [x] **Sayfada arama:** görünmeyen bilgiye kaydırmadan gidilir
- [x] **Çizim:** resim tek adımda, gerçek fareyle uygulamanın tuvaline çizilir
- [x] **Gösterme:** çerçeve hedefin kendi kenarlarına oturur
- [x] **Sesli durdurma:** "dur" deyince iş o an kesilir
- [x] **Görünmez balon:** model balonu değil, arkasındaki ekranı görür
- [x] **Kurulum:** hazır paket, adım adım pencere, anahtar denetimi
- [x] **Jev:** başkasına söylenen söz, tekrar, eksik iş, takılma ve riskli düğme kararları
- [x] **Refleksler:** yazılan günlük istekler yapay zekâsız ve anında

## Gerçek oturumda denenecekler

- [x] Yeni imleç ve ekran izleme
- [ ] Yeni hız ve isabet
- [ ] Yeni balon ve topun sesi izlemesi
- [ ] Yeni nişan alma; kayıtta `found it` satırındaki `off` kaç piksel düzelttiğidir
- [ ] Balonun modelden gizlenmesi, sesli "dur" ve döngü freni
- [ ] Kurulum, başka bir bilgisayarda ve gerçek bir oturum kapatıp açmayla
- [ ] Uzun süre açık dinleme; kayıtta `dozing` ve `awake` satırları
- [ ] Dock simgesi, noktası ve **Çık**
- [ ] Jev kararları; kayıtta `judged` satırında sayılar, `said to somebody else` ve `stuck` satırları
- [ ] Türkçe duyma, ana ekranda kalma ve atma/engelleme onayı
- [ ] Konuşarak onay, sessiz bitirme ve topun renkleri
- [ ] Iskalama denetimi; kayıtta `nothing changed` ve `another window` satırları
- [ ] Brave'de mıknatıs; 25 Aralık'a kadar eski eklenti yüzünden hiç çalışmamıştı
- [ ] Discord, VS Code, Steam gibi uygulamalar
- [ ] Çizim ve yeni çerçeve; kayıtta `framing` satırında `known` boşsa yer modelin tahminidir
- [ ] Açılan sayfayı bekleme; kayıtta `the page is there` ve `scrolled the page to it` satırları
- [x] Pencereyi öteki ekrana taşıma
- [x] "Sol ekranımda ne var" ve "iki ekranımı da görüyor musun"
- [x] Kulaklıkla dinlerken videonun susmaması
- [ ] Pencereleri tanıma ve adıyla kapatma; kayıtta `Şu an açık pencereler` ve `close_app`
- [ ] Sol ekranın görüntüsü; kayıtta `taking pictures instead` yayının yine sustuğunu gösterir
- [ ] Ücretsiz hakkın gün içinde ne kadar yettiği

## Ölçümler

24-25 Aralık 2026, test ortamı, `gemini-4-live`, ücretsiz hesap:

| Ne | Süre |
|---|---|
| Bağlanma ve ekranı izlemeye başlama | yaklaşık 1 sn; balon açılınca önceden yapılır |
| İstekten ilk tıklamaya | 1,2-2 sn |
| Her ek adım | 1-2 sn |
| Söz bitince tıklama kararı | yaklaşık 1 sn |
| Hesap makinesini açıp hesaplama | 8 sn; önce 12-26 sn |
| Açık bir pencereye geçme | 4 sn |
| Vikipedi'den bir bilgi bulma | 6 sn |
| Durgun sayfada bir tıklama, sonucuyla | 0,58 sn; önce 0,78 sn |
| Video oynarken bir tıklama, sonucuyla | 0,67-0,88 sn; önce 1,55 sn |
| Mikrofona basınca balonun dinlemeye geçmesi | yaklaşık 15 ms |
| Uyuklarken konuşunca ekrana yeniden bakma | yaklaşık 70 ms |
| Sesi ayarlama, karanlık modu açma | 2 sn; önce 3,5 sn |
| İş sırasında işlemci yükü, video oynarken | bir çekirdeğin %24'ü; önce %66'sı |
| Küçük hedefe yakınlaştırarak tıklama | yaklaşık 1,2 sn fazladan |
| Üç alanlı formu doldurup gönderme | 9 sn; önce 39 sn |
| Refleks ("şarkıyı durdur") | 10 ms civarı |
| Açık JS Paint'te roket, ev ya da kedi yüzü çizme | 6-9 sn |

`gemini-3.8-live` adım başına daha hızlı ama hesap makinesinde döngüye girdi.

Yavaş bir adımın neyi beklediği kayıtta yazar: `model` yapay zekâ, `person` onay,
`work` fare ve klavye, `screen` ekranın durulması.

```bash
less ~/.local/state/dickdive/journal/$(date +%F)/log.txt
```

`asked` ve `shown` satırlarındaki `picture` modelin o an gördüğü görüntüdür.
`around the place` mıknatısın çevrede ne bulduğunu ve neyi seçtiğini söyler.

Yakınlaştırma 1920x1080 ekranda, 10 piksellik kutularda denendi: doğru bölgeye
bakılan 5 hedefin 5'i de vuruldu (en çok 1 piksel sapma). 3 hedefte kutunun 9
piksellik harfi okunamadı ve yanlış yere basmak yerine "yok" dendi.

Çerçeve, gerçek kullanımdan kalan 9 görüntüde denendi: önce 9'da 1, şimdi 9'da 8'i
hedefin üstünde. Kalan birinde fiyatın yanındaki düğme çerçevelendi.

Jev (`jev-1.16.0`), 26 Aralık 2026, elle yazılmış Türkçe cümleler, cevap ortanca 0,2 sn:

| Soru | Doğru |
|---|---|
| Bana mı söylendi | 72'de 67; asistana söylenen 36 sözün hiçbiri kaçmadı |
| Defalarca mı isteniyor | 22'de 21; kaçan "on kez" kuralla yakalanıyor |
| Hepsi bitti mi | 15'te 15 |
| Takıldı mı | 12'de 12 |
| Riskli düğme mi | 23'te 22; boş alarm yok, kaçan "Repoyu arşivle" |

Bunlar yazıyla ölçüldü. Gerçek konuşmada yanlış duyulan sözler sonucu düşürür.

## Bilinen eksikler

- Jev "sesini biraz kıs, annem uyuyor" ve "ekranımı görüyor musun" gibi, asistana da
  söylenebilecek sözleri asistana sanıyor.
- Brave'in sekme çubuğu düğmelerinin yerini bildirmez; sekmenin sesi `set_media` ile
  yönetilir, öteki işlerde tahmin kullanılır.
- Ücretsiz hak dakikada da sınırlıdır; arka arkaya uzun işlerde dolabilir ve bir dakika
  beklemek gerekir.
- Uygulamaların açılır menüleri düğmelerinin yerini söylemez; orada tahmin ve
  yakınlaştırma kullanılır.
- Discord ve benzerleri düğmelerinin yerini bildirmez.
- Kısa ve gürültülü sözleri ara sıra yanlış duyar: "geri aç" yerine "garaç".
- Model bazen yapmadığı işe yaptım diyebilir. Pencere ve yazı denetimleri bunu
  azaltır, bitirmez.
- "Müzik durunca bana söyle" gibi beklemeli işleri yapamıyor.
- Şifre alanını Brave'de ve bunu bildiren uygulamalarda tanır, hepsinde değil.
- Çizimler basit çizgi resimlerdir: boyamaz, parçaları bazen üst üste bindirir ve tuvali
  doldurmaz.
- Ekranın üstüne yalnızca çerçeve koyar, resim çizmez.
- Excalidraw gibi her şekil için araç seçtiren uygulamalarda çizemiyor: seçili araç
  kalem değilse çizgiler boşa gider.
- Oyunlar için uygun değil.
- Eski yolda Brave'in kenar çubuğu soldaysa çizimler kayar.

## Sırada

1. Gerçek kullanımda çıkan hatalar
2. Aynı çizimi uygulama yerine ekranın üstüne yapabilmek
3. Canlı yol yeterli bulunursa eski yolu kaldırmak
4. Uygulama açma ve geçme için refleksler
