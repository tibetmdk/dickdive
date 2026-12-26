<p align="center">
  <img src="docs/images/orb.svg" width="112" alt="">
</p>

<h1 align="center">dickdive</h1>

<p align="center">
  Linux masaüstünü konuşarak kullan.
</p>

<p align="center">
  <a href="https://github.com/tibetmdk/dickdive/releases/latest"><b>İndir</b></a>
  &nbsp;·&nbsp;
  <a href="#kurulum">Kurulum</a>
  &nbsp;·&nbsp;
  <a href="docs/KULLANIM.md">Kullanım</a>
</p>

<p align="center">
  <img src="docs/images/roket.gif" width="840" alt="Balona “Buraya bir roket çiz” yazılıyor, fare tuvale roketi çiziyor">
</p>

<p align="center">
  <sub>Gerçek hızında. İstekten bitmiş çizime 5 saniye.</sub>
</p>

Ne istediğini söylersin, dickdive ekranına bakar ve işi senin faren ve klavyenle yapar.
Uygulamaların buna hazırlanmış olması gerekmez: gördüğü düğmeye basar, gördüğü kutuya
yazar.

Ekranın üstünde küçük bir balon olarak durur. İş bitince parlar, uzun uzun anlatmaz.

<br>

## Uygulamadan uygulamaya

<img align="right" src="docs/images/hesap.png" width="330" alt="Hesap makinesi açılmış, 27 çarpı 14 işleminin sonucu 378 yazıyor">

> Hesap makinesini aç, 27 çarpı 14 yap

Uygulamayı bulur, açar, işlemi yazar. Aynı cümlede birkaç iş isteyebilirsin; sırayla
yapar.

Tarayıcıda da böyledir. Sayfada arar, form doldurur, sekmeler arasında gezer, müziği
arka plandaki sekmeden durdurur.

Bir şeyi yapmasını değil de yerini göstermesini istersen, ekranda çerçeve içine alır.

<br clear="right">

## Önce sorar

<img align="left" src="docs/images/onay.png" width="430" alt="Balon kırmızı, “Elektrik faturası postası silinir. Yapılsın mı?” diye soruyor">

Silmeden, göndermeden, ödeme yapmadan önce durur. Neye basacağını ve hangi satırda
olduğunu söyler.

“Evet” dersen yapar, “hayır” dersen vazgeçer. “Hayır, önce şunu yap” dersen onu yapar.

Yanlış yola girdiyse “dur” demen yeter. Balondaki kare de aynı işi görür.

<br clear="left">

## Kime söylediğini ayırt eder

Mikrofonu bir kez açarsın, sen kapatana kadar dinler. Arada odadakine laf atabilir,
telefona cevap verebilirsin; ona söylemediğini anlayıp karışmaz. Nadiren yanılır, o zaman
“dur” dersin.

Bu ayrımı Jev adında ikinci bir servis yapar ve onun anahtarı isteğe bağlıdır. Eklemezsen
dickdive yine çalışır, yalnızca 15 saniye sessizlikte dinlemeyi bırakır.

<br>

## Kurulum

Ubuntu 26.04 (GNOME 50) ve [Brave](https://brave.com/linux/) gerekir.

```sh
curl -LO https://github.com/tibetmdk/dickdive/releases/latest/download/dickdive-linux-x86_64.tar.gz
tar xf dickdive-linux-x86_64.tar.gz
./dickdive-1.0.0/install.sh
```

<img align="right" src="docs/images/kurulum.png" width="360" alt="Kurulum penceresinin Gemini anahtarı adımı">

Kalanını açılan pencere anlatır:

1. **Gemini anahtarı.** Google'dan ücretsiz alınır. Yapıştırınca denenir, yanlışsa
   nedenini söyler.
2. **Brave eklentisi.** Bağlandığı an pencerede görünür.
3. **Yeni oturum.** Oturumu bir kez kapatıp açarsın.

Birkaç dakika sürer. Yönetici parolası istemez ve bilgisayar açılınca kendiliğinden
başlamaz.

<br clear="right">

## Neler nereye gider

dickdive'ın kendi sunucusu yoktur. Bilgisayarın, senin anahtarınla doğrudan şu servislere
bağlanır:

| | Ne gider | Ne zaman |
|---|---|---|
| **Google Gemini** | Mikrofonun sesi | Mikrofon açıkken, hep |
| | Ana ekranının görüntüsü | Konuşurken ve iş yapılırken |
| **TypeSafe Jev**, eklediysen | Sözlerin yazısı, yapılan adımlar, düğme adları | Konuşurken ve iş yapılırken |

Ana ekranında o an ne görünüyorsa gider, bildirimler de. Ücretsiz Gemini hesabında Google
bunları ürünlerini geliştirmek için kullanabilir; özel bir şey açıkken kullanma. Ekran
paylaşılırken GNOME üst çubukta turuncu bir simge gösterir.

Dikte yalnızca bilgisayarında çalışır. Yapılanların kaydı da bilgisayarında kalır ve 7 gün
sonra silinir.

## Ne tutar

Uygulama ücretsizdir. Gemini'nin ücretsiz hakkıyla başlayabilirsin; sınırı dolarsa bir süre
beklemen gerekir. Ücretli hesap için kaba üst sınırlar, Aralık 2026 fiyatlarıyla:

| Kullanım | Ayda en çok |
|---|---|
| Günde 100 adım | yaklaşık $60 |
| Günde 4 saat açık mikrofon | yaklaşık $36 |
| Jev, günde 3.000 söz | yaklaşık $1,5 |

## Yapamadıkları

- Şimdilik yalnızca Türkçe anlar ve yalnızca GNOME 50'de çalışır.
- Çok küçük ya da adı görünmeyen düğmelerde bazen ıskalar. Fark ederse yeniden dener.
- Excalidraw gibi, her şekilden önce araç seçtiren uygulamalarda çizemez.
- Oyun oynayamaz.
- Şifre alanlarına yazmaz, onu sana bırakır.

## Geliştirmek istersen

Çekirdek Rust, masaüstü ve tarayıcı tarafı JavaScript. Kaynaktan kurmak için depoyu indirip
`./scripts/install.sh` çalıştır; Rust, `cmake` ve `clang` gerekir.

[Mimari](docs/ARCHITECTURE.md) kararların nedenlerini, [İlerleme](docs/PROGRESS.md) ölçümleri
ve bilinen eksikleri anlatır. `./scripts/check.sh` bütün kontrolleri görünmez bir masaüstünde
çalıştırır, açık olan masaüstüne dokunmaz.
