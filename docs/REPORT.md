# Gece raporu, 25 Aralık 2026

Bütün iş `performance` dalında. `main` ve kurulu olan program değişmedi. Yalnızca Brave
eklentisi doğrudan bu klasörden yüklendiği için yenisi çalışıyor olabilir; eski
programla da uyumludur.

## Sonuç

Aynı 17 günlük görev, gerçek modelle, iki sürümde üçer kez yapıldı:

| | Eski (`main`) | Yeni (`performance`) |
|---|---|---|
| Doğru biten görev | 51'de 43 | 51'de 50 |
| 17 görevin toplam süresi | 207 sn | 129 sn |

Fark uzun işlerden geliyor. Tek tıklama ya da tek soru gibi kısa işler eskisi kadar
sürüyor:

| Görev | Eski | Yeni |
|---|---|---|
| Sayfanın altındaki bir bilgiyi bulma | 3'te 1, 31 sn | 3'te 3, 4 sn |
| Bülten kutusunu bulup işaretleme | 3'te 0, 25 sn | 3'te 3, 10 sn |
| İki ürünü beğenip sepeti açma | 3'te 1, 23 sn | 3'te 3, 11 sn |
| Hesap makinesini açıp hesaplama | 3'te 3, 26 sn | 3'te 3, 8 sn |
| Form doldurup gönderme | 3'te 3, 39 sn | 3'te 2, 30 sn |
| Çerez uyarısını kapatma | 3'te 3, 4 sn | 3'te 3, 4 sn |

Eski sürüm formu iki kez doğru gönderdi ama 45 saniyelik sınıra kadar bitiremedi. Yeni
sürümün kaçırdığı tek form için son bir düzeltme yapıldı; ardından 4 denemenin 4'ü tuttu.
Dalın son hâliyle bir tur daha yapıldı: 17'de 17, 107 sn.

Hataları bu görevlere bakarak düzelttim, yani sonuç yeni sürümü biraz kayırıyor. Asıl
sınav senin günlük kullanımın.

## Ne değişti

**Daha hızlı**

| Ne | Önce | Şimdi |
|---|---|---|
| Durgun sayfada bir tıklama, sonucuyla | 0,78 sn | 0,58 sn |
| Video oynarken bir tıklama, sonucuyla | 1,55 sn | 0,67-0,88 sn |
| Sözün bitince harekete geçmesi | 1,11 sn | 1,00 sn |
| Tuşa basınca balonun gelmesi | bağlanınca, yaklaşık 0,65 sn | hemen, 10 ms |

- Oynayan videoların ve kendi topumuzun hareketi artık beklenmiyor.
- Mikrofon tuşa bastığın an açılıyor. Bağlanırken söylediklerin kaybolmuyor.
- Bir alana tıklamak, yazmak ve Enter'a basmak üç adımdı, artık tek adım.
- Sayfada görünmeyen bir şeyi kaydıra kaydıra değil, tek adımda buluyor.

**Daha az hata**

- Her adımda model o ana kadar yaptıklarının listesini görüyor. Önceden uzun işlerde
  başa dönüp formu ikinci kez doldurabiliyordu.
- Onayladığın bir iş aynı istekte ikinci kez yapılmadan önce durduruluyor. Beğeniyi
  yanlışlıkla geri alması böyle engelleniyor.
- Programın modele verdiği yanlış bir bilgi düzeltildi: bir kez basılmışken "iki kez
  basıldı" diyordu, model de yeniden basıp işi bozuyordu.
- Enter göndermek yerine yeni satır açtıysa bunu fark ediyor.
- Adı olmayan bir yazı kutusuna tıklamak artık onay istemiyor.
- Yazılacak alanı çerez çubuğu gibi bir şey örtüyorsa yazı boşa gitmiyor, model uyarılıyor.
- Video oynarken ıskalanan tıklama da fark ediliyor.
- Adı söylenmeyen sistem ayarına dokunmuyor. Bilgisayarın sesini kendi kendine kısması
  böyle engelleniyor.
- Sayfanın sonuna gelince bunu biliyor ve boşuna kaydırmıyor.
- Açılmayan bir uygulamayı tekrar tekrar açmaya çalışmıyor.
- Yarım ya da bozuk gelen cevap yeniden isteniyor.

**Daha dayanıklı**

- Bağlantı iş sırasında koparsa kendisi yeniden bağlanıp kaldığı yerden sürdürüyor.
- Ücretsiz hak dolunca sessizce eski, zayıf yola geçmiyor; bunu açıkça söylüyor.

## Denenip vazgeçilenler

Bunların hepsi gerçek modelle ölçüldü:

| Deneme | Neden olmadı |
|---|---|
| Daha küçük ya da az ayrıntılı görüntü | 0,1 sn kazandırdı, küçük yazıları kaçırdı |
| Her adımda yeni görüntü yerine canlı akışa güvenmek | 12 tıklamanın 12'si ıskaladı |
| Modelin "düşünme" ayarını açmak | 9 saniyede cevap gelmedi |
| Konuşma bitişini 0,3 sn'ye indirmek | Nefes arasında cümleyi böldü |
| Modele iki aracı aynı anda çağırtmak | Yanlış yere yazdı; onun yerine araçlar birleştirildi |
| Aranan söz yoksa "başka yere bak" demek | Olmayan ürünü 45 saniye aradı |

## Bilinen sınırlar

- Adım süresinin çoğu, yaklaşık 1 saniyesi, modelin kendi düşünme süresi. Bunu biz
  kısaltamıyoruz, yalnızca adım sayısını azaltabiliyoruz.
- Google'ın ücretsiz sınırı dakikalık da işliyor. Arka arkaya uzun işlerde dolabilir,
  bir dakika sonra açılıyor.
- Discord'un düğmeleri hâlâ yerini bildirmiyor, orada tahmin ve yakınlaştırma çalışıyor.
- Denemeler görünmez bir masaüstünde, uydurma bir mağaza sayfasında yapıldı. Discord,
  Steam gibi uygulamalar ve gerçek sesin bu gece denenmedi.
- Sayfada arama yalnızca Brave'de çalışıyor.

Bu gece yapılan denemeler Gemini'deki ücretsiz hakkından yedi.

## Nasıl denersin

```sh
cd ~/Desktop/dickdive
git switch performance
./scripts/install.sh
```

Sonra dickdive'ı kapatıp yeniden aç. Oturumu 25 Aralık 05.40'tan sonra bir kez kapatıp
açtıysan yeniden açman gerekmez; açmadıysan topun yeni renkleri için bir kez gerekir.

Beğenmezsen aynı şeyi `git switch main` ile yap. Beğenirsen söyle, `main`e birleştirelim.
