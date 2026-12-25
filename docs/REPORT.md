# Gece raporu, 25 Aralık 2026

Bütün iş `performance` dalında. `main` ve kurulu olan program değişmedi. Yalnızca Brave
eklentisi doğrudan bu klasörden yüklendiği için yenisi çalışıyor olabilir; eski
programla da uyumludur.

## Sonuç

İki sürüm de aynı işleri gerçek modelle, görünmez bir masaüstünde yaptı. Süreler bütün
görevlerin bir turunun toplamıdır:

| Görevler | Eski (`main`) | Yeni (`performance`), son tur |
|---|---|---|
| Mağaza sayfası, 17 iş | 51'de 43 doğru, 207 sn | 17'de 17, 100 sn |
| Kısa komutlar: ses, karanlık mod, uygulama açma | 14'te 12, 59 sn | 7'de 7, 33 sn |
| Posta kutusu, 10 iş | 10'da 8, 113 sn | 10'da 10, 74 sn |
| Otel sitesi, 10 iş | 20'de 19, 83 sn | 10'da 10, 69 sn |
| Klinik sitesi, 10 iş, **ilk kez görüldü** | 20'de 19, 76 sn | 20'de 19, 61 sn |

Tabloyu okurken:

- İlk dört satırdaki hatalara bakarak düzeltme yaptım, yani onlar yeni sürümü kayırıyor.
- Kayırmayan satır klinik. Kolay ve yeni bir sayfada iki sürüm **aynı doğrulukta**, yeni
  sürüm beşte bir daha hızlı. Kaçan birer iş Google'ın yoğunluğu ve dakikalık sınırıydı.
- Asıl kazanç uzun işlerde, formlarda, kısa komutlarda ve listelerde yanlış satıra
  basmamakta.

| Tek tek | Eski | Yeni |
|---|---|---|
| Üç alanlı formu doldurup gönderme | 39 sn | 9 sn |
| Klinikte beş alanlı randevu formu | 24 sn | 11 sn |
| Postaya cevap yazma | 28 sn | 13 sn |
| Hesap makinesini açıp hesaplama | 26 sn | 8 sn |
| Sesi ayarlama, karanlık modu açma | 3,5 sn | 2,5 sn |

## En önemli düzeltme

"Bankanın postasını sil" deyince iki sürüm de **başka birinin postasını** sildi. Alt alta
duran aynı simgelerde bir satır yukarıya basıyordu. Artık Brave her düğmenin satırında ne
yazdığını söylüyor, program doğru satırdakine basıyor ve onay sorusunda satırı da
gösteriyor. Sonraki 12 silmenin 12'si doğruydu.

## Discord gibi uygulamalar

Discord düğmelerinin yerini kimseye bildirmez. Hesabınla açmadım; aynı deneme sayfalarını,
düğmelerini bildirmeyen ayrı bir pencerede açarak onu taklit ettim:

| | Önce | Şimdi |
|---|---|---|
| Listede doğru satırın simgesine basma | 12'de 4 | 12'de 12 |
| Balonumuzun arkasında kalan ürünü bulma | 5'te 0 | 7'de 7 |
| İki ürünü beğenme, kartlar yan yana | 7'de 3 | 4'te 3 |

- Yakından bakarken modelin ilk gösterdiği yer kırmızı çerçeveyle işaretleniyor. Orada
  yalnızca simgeler göründüğü için bir satır yukarı kayıyordu.
- Bir şey aranırken balonun yazıları çekiliyor.
- Kartlarda kalan tek hatada doğru kalplere bastı, sonra beğenileri geri aldı.

"Önce" sütunu bu dalın düzeltmeden önceki hâlidir, `main` burada denenmedi.

## Ne değişti

**Daha hızlı**

| Ne | Önce | Şimdi |
|---|---|---|
| Durgun sayfada bir tıklama, sonucuyla | 0,78 sn | 0,58 sn |
| Video oynarken bir tıklama, sonucuyla | 1,55 sn | 0,67-0,88 sn |
| Tuşa basınca balonun gelmesi | yaklaşık 0,65 sn | 10 ms |
| Sözün bitince harekete geçmesi | 1,11 sn | 1,00 sn |
| İş sırasında işlemci yükü, video oynarken | bir çekirdeğin %66'sı | %24'ü |

- Son adım işe yaradıysa istek hemen bitiyor, model bir kez daha bakmıyor.
- Bir formun bütün alanları tek adımda doluyor, açılır listeler de.
- Görünmeyen ya da örtülü bir düğmeyi program kendisi ekrana getirip basıyor.
- Sayfada görünmeyen bir şeyi kaydırarak değil, arayarak buluyor.
- Mikrofon tuşa bastığın an açılıyor, ilk sözlerin kaybolmuyor.

**Daha az hata**

- Model o ana kadar yaptıklarını ve sayfada yeni beliren yazıları listede görüyor.
  Başa dönmüyor, okuduğu tutarı unutmuyor.
- Program modele yanlış bilgi veriyordu: bir kez basılmışken "iki kez basıldı" diyordu,
  model de yeniden basıp beğeniyi geri alıyordu.
- Onayladığın bir iş aynı istekte ikinci kez yapılmadan önce durduruluyor.
- Son adım boşa gittiyse ya da istediklerinden biri unutulduysa sessizce "Tamam" demiyor.
- Soru sorduğunda cevabı söyledikten sonra başka bir şeye dokunmuyor, cevapsız bitirmiyor.
- Yazılacak alan örtülüyse ya da Enter göndermediyse fark ediyor.
- Adı söylenmeyen sistem ayarına dokunmuyor.
- Art arda yazarken kopyaladığın metin kaybolabiliyordu, artık korunuyor.
- `+` gibi zararsız düğmeler ve adsız yazı kutuları artık onay istemiyor.

**Daha dayanıklı**

- Bağlantı koparsa yeniden bağlanıp kaldığı yerden sürdürüyor.
- Ücretsiz hak dolunca bunu açıkça söylüyor.
- Top, iş biter bitmez yeni istek gelince büyük kalıyordu; düzeldi.

## Denenip vazgeçilenler

| Deneme | Neden olmadı |
|---|---|
| Daha küçük ya da az ayrıntılı görüntü | 0,1 sn kazandırdı, küçük yazıları kaçırdı |
| Yeni görüntü yerine canlı akışa güvenmek | 12 tıklamanın 12'si ıskaladı |
| Modelin "düşünme" ayarını açmak | 9 saniyede cevap gelmedi |
| Konuşma bitişini 0,3 sn'ye indirmek | Nefes arasında cümleyi böldü |
| Modele iki aracı aynı anda çağırtmak | Yanlış yere yazdı |
| "Son adım" kararını modele bırakmak | Üç adımlık işi ilkinde bitirdi |

## Bilinen sınırlar

- Adım süresinin yaklaşık 1 saniyesi modelin kendi süresi. Onu kısaltamıyoruz, yalnızca
  adım sayısını azaltabiliyoruz.
- Satır bilgisi, sayfada arama ve form doldurma yalnızca Brave'de çalışıyor. Öteki
  uygulamalarda tahmin ve yakınlaştırma sürüyor, çubuklar da tahminle ayarlanıyor.
- Brave dışında yapılan bir beğeniyi ara sıra yeniden basıp geri alabiliyor.
- Google'ın ücretsiz sınırı dakikalık da işliyor, arka arkaya uzun işlerde dolabilir.
- Discord ve Steam'in kendisi ve gerçek sesin denenmedi.

Denemeler Gemini'deki ücretsiz hakkından yedi. Test ortamı bir kez senin ses ayarları
klasörüne "silence" adlı zararsız bir satır yazdı; artık yazmıyor.

## Nasıl denersin

```sh
cd ~/Desktop/dickdive
git switch performance
./scripts/install.sh
```

Sonra oturumu bir kez kapatıp aç, çünkü masaüstü eklentisi de değişti, ve dickdive'ı
başlat. Beğenmezsen aynı adımları `git switch main` ile yap.
