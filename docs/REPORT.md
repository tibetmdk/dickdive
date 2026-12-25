# Gece raporu, 25 Aralık 2026

Bütün iş `performance` dalında. `main` ve kurulu olan program değişmedi. Yalnızca Brave
eklentisi doğrudan bu klasörden yüklendiği için yenisi çalışıyor olabilir; eski
programla da uyumludur.

## Sonuç

İki sürüm de aynı işleri gerçek modelle, görünmez bir masaüstünde yaptı:

| Görevler | Eski (`main`) | Yeni (`performance`) |
|---|---|---|
| Mağaza sayfası, 17 günlük iş, üçer tur | 43/51, tur başına 207 sn | 50/51, tur başına 129 sn |
| Kısa komutlar: ses, karanlık mod, uygulama açma | 12/14, 118 sn | 14/14, 60 sn |
| Posta kutusu, 10 iş | 8/10, 113 sn | 20/20, tur başına 99 sn |
| Otel sitesi, 10 iş, ikişer tur | 19/20, 166 sn | 20/20, 143 sn |

Tabloyu okurken:

- Mağaza ve posta görevlerindeki hatalara bakarak düzeltme yaptım, yani o satırlar yeni
  sürümü kayırıyor. Posta kutusunu ilk gördüğünde yeni sürüm 7/10 yapmıştı.
- Kayırmayan satır otel, çünkü o sayfa ilk kez görüldü. Oradaki fark küçük: kolay ve
  kısa sayfalarda iki sürüm birbirine yakın. Asıl kazanç uzun işlerde, kısa komutlarda
  ve yanlış yere basmamakta.
- Bütün sayfalar üst üste yapılan son turda 54 işin 53'ü doğruydu. Kaçan işte bir soruya
  cevap vermek yerine ürünü sepete ekledi. Nedeni bulunup düzeltildi; ardından 25 soru
  denemesinin 25'i doğru cevaplandı.

## En önemli düzeltme

"Bankanın postasını sil" deyince iki sürüm de **başka birinin postasını** sildi. Alt alta
duran aynı simgelerde bir satır yukarıya basıyordu. Artık Brave her düğmenin satırında ne
yazdığını söylüyor, program doğru satırdakine basıyor ve onay sorusunda satırı da
gösteriyor. Sonraki 11 silmenin 11'i doğruydu.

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
- Alana tıklamak, yazmak ve Enter'a basmak üç adımdı, artık tek adım.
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
- Satır bilgisi ve sayfada arama yalnızca Brave'de çalışıyor. Discord'da tahmin ve
  yakınlaştırma sürüyor.
- Uzun bir postaya cevap yazmak hâlâ 20-35 sn sürebiliyor.
- Google'ın ücretsiz sınırı dakikalık da işliyor, arka arkaya uzun işlerde dolabilir.
- Discord, Steam gibi uygulamalar ve gerçek sesin denenmedi.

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
