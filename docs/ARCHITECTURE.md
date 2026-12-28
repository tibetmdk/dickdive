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
| `setup/` | Kurulum penceresi |
| `browser-extension/` | Sayfayı okur ve üzerinde işlem yapar |
| `shell-extension/` | Gösterir, dock'ta durur, fareyi ve klavyeyi kullanır |
| `desktop/`, `scripts/` | Menü simgesi, kurulum ve kontroller |
| `tests/` | Uçtan uca testler; ortak kısımlar `support/` içinde |

Çekirdeğin modülleri:

| Modül | Görevi |
|---|---|
| `command/` | İstekler. Canlı oturum `watch.rs`, sıradaki işler `queue.rs`, yapılışları `doer.rs`, konuşma `talk.rs`, önceki istekler `notes.rs`, yapılan adımlar `progress.rs`, onay `asking.rs` ve kuralları `caution.rs` |
| `live/` | Ekranı izleyen modelle bağlantı ve ona verilen araçlar |
| `judge/` | Evet-hayır sorularını Jev'e sorar; olmasa da her şey çalışır |
| `setup/` | Neyin eksik olduğunu söyler, anahtarları deneyip saklar |
| `aim/` | Hedefin gerçek yerini bulur: masaüstünün menüleri, sayfalar, uygulamalar |
| `system.rs` | Ses, karanlık mod gibi ayarları menü açmadan değiştirir |
| `senses/` | Ekran görüntüsü, iki görüntünün farkı, ekranın durulması ve mikrofon |
| `model/` | Canlı bağlantı yokken kullanılan eski yol |
| `browser/`, `shell/` | İki eklentiyle konuşur |
| `voice.rs` | Ses programını başlatır ve dinler |
| `journal.rs` | Olan biteni ve modelin gördüğü görüntüleri sonradan bakmak için saklar |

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

**Nişan almak**

Model yeri küçültülmüş bir görüntüden tahmin eder. Her tıklamada sırayla:

1. Sistem ayarı (`set_system`) ya da çalan bir video, müzik (`set_media`) ise fare
   kullanılmaz.
2. Hedefin yerini bilen varsa ona sorulur. GNOME menüleri ve Brave sayfaları kesin
   yer verir. Ad uyuyorsa yandaki doğru düğmeye gidilir.
3. Kimse bilmiyorsa ve hedef küçükse o bölgenin büyütülmüş görüntüsü modele
   gösterilir, tıklama ondan sonra yapılır.

Model arada bir şaşar, bu yüzden son iki yol denetlenir:

- Büyütülmüş görüntüde gösterdiği yer başka bir pencereye düşüyorsa basılmaz, bir kez
  daha sorulur.
- Yeri tahmin edilen her tıklamanın öncesi ve sonrası karşılaştırılır (`missed.rs`, 5 ms).
  İmlecin çevresi, balon ve oynayan videolar sayılmaz. Küçük hedefte bir şey
  değişmediyse imlecin altına da bakılır: beğeni düğmesi yalnızca orada değişir, yeniden
  basmak onu geri alır. Orada da değişiklik yoksa model yeniden yakından bakar; ikinci
  kez de olmazsa bırakır.
- Büyütülmüş görüntüde modelin ilk gösterdiği yer kırmızı çerçeveyle işaretlenir
  (`cover.rs`). Orada yalnızca simgeler görünür, isimler görünmez; işaretsizken model bir
  satır yukarıya kayıyordu. Düğmelerini bildirmeyen bir uygulamada doğru satır 12'de
  4'ten 12'ye çıktı.
- Büyütülmüş görüntü karedir. Geniş görüntüde model bazen yüksekliği, resim kareymiş
  gibi sayıp yukarı kaydı.

Adlar ve satırlar:

- Adı birebir tutan tek bir düğme varsa uzakta da olsa ona gidilir; Brave görünen
  sayfanın tamamına bakar. Model adı doğru, yeri yanlış hatırlayabiliyor.
- O adda tek bir düğme sayfada var ama görünmüyorsa ya da örtülüyse sayfa ona kaydırılır,
  sonra basılır. Aşağıda kalan yeni düğmelerin adları her adımda modele söylenir.
- Aynı addan çok varsa satırına bakılır (`rows.rs`). Brave her düğmenin satırında ne
  yazdığını söyler, modelin "Banka postası silinir" sözüne uyan satır seçilir.
  Büyütülmüş görüntüde yalnızca simgeler göründüğü için bir satır yukarıdaki silinmişti.
- Program simgelerin adını bilir (`signs.rs`): "kalp" ♡, "üç nokta" ⋮ demektir.
- Küçük bir düğmenin adı uymuyorsa mıknatıs karar vermez, yakından bakılır. Model
  "Like" derken sayfada "beğen" yazabilir, yandaki düğme de başka bir şey olabilir.
- Uygulamaların bildirdiği yerler 24 piksele kadar kayıktır, "burada ne var"
  sorusuna da aynı kayık yerlerle cevap verirler. Bu yüzden düğmeye uygulamanın
  kendisi basar, imleç yalnızca gösterir. Aynı addan iki tane varsa basmaz.
- Çubuklarda ulaşılan değer geri okunur, tutmadıysa bir kez düzeltilir.
- Onay, tahmin edilene değil gerçekten tıklanacak olana göre sorulur.

**Göstermek ve çizmek**

- `show_frame` yeri dört kenarıyla alır. Eskiden bir nokta ve boyut istenirdi: model
  noktayı öğenin ortası diye verir, program sol üst köşe sayardı. Çerçeve bu yüzden hep
  kendi yarısı kadar sağa ve aşağıya kayıyordu.
- Çerçevelenen şeyin adını Brave ya da GNOME biliyorsa onun gerçek kenarları kullanılır
  (`Finder::area_of`). Uygulamaların bildirdiği yerler kayık olduğu için onlara sorulmaz.
- `sketch` bütün resmi tek çağrıda, SVG yollarından oluşan parçalar olarak alır
  (`drawing.rs`). Tek tek `drag` ile hem yavaştı hem de roket ok gibi çıkıyordu.
- Model 1000x1000'lik bir karede çizer. Kare, tuvalin ortasına oranı bozulmadan
  yerleştirilir; böylece daire daire kalır ve sonradan eklenen parça yerini bulur.
- El her noktada 20 ms durur. Uygulamalar fareye karede bir baktığı için daha hızlısı
  köşeleri yuvarlar.
- Alanın dört köşesi ve ortası aynı pencerede değilse çizilmez; yoksa fare tuttuğu şeyi
  sürüklerdi.
- Çizimden sonra ekranda çizgi belirmediyse modele çizilmediği söylenir. Buna halkasız
  bir görüntüde bakılır: küçük bir çizim imlecin çevresindeki halkanın altında kalıyordu. JS Paint
  yüklenmemişken boş sayfaya çizip "Tamam" demişti.

**Görmek**

- Her adımdan sonra sonuç sessizce (`SILENT`), görüntü hemen ardından yeni bir
  istek olarak gider. 20 tıklamada isabet: böyle 20, görüntü sonucun içindeyken
  11, sonuç sessiz değilken 15; ikincisinde görüntü bulanık, üçüncüsünde model
  görüntüyü beklemiyor.
- Model yaklaşık son on görüntüyü hatırlar, çünkü her görüntü adımı yavaşlatır.
  Uzun işte istek ve o ana kadar yapılanlar unutulmasın diye her görüntüyle yeniden
  yazılır (`progress.rs`). Yoksa model başa dönüp formu bir daha dolduruyordu.
- Bir işlemden sonra ekranın durulması beklenir, en çok 1,2 saniye. İşlemden önceki son
  saniyede sürekli değişen yerler video sayılır ve beklenmez (`motion.rs`). Eskiden video
  oynarken her adım bu sınırı sonuna kadar bekliyordu.
- Sayfada görünmeyen bir şey kaydırarak değil `find_on_page` ile aranır. Program sayfayı
  sözün olduğu yere getirir, yanında yazanı ve ekrandaki yerini söyler.
  Bulamazsa sayfadaki düğmelerin adlarını verir: "Cevapla" sayfada "Yanıtla" olabilir.
- Tıklama başka bir sayfaya götürdüyse yüklenmesi beklenir (`arriving.rs`). Yarım
  yüklenmiş YouTube'da model eski videoyu görüp yeniden tıklamış, açılan video durmuştu.
  Aynı şeye hemen ikinci tıklama bu yüzden bir kez sorgulanır.
- Her tıklamadan sonra sayfada yeni beliren yazı adım listesine eklenir (`news.rs`).
  Model tutarı görüntüden okuyup iki adım sonra unutuyordu.
- Kaydırma sona geldiyse ya da yukarı aşağı gidip geliniyorsa söylenir (`scrolls.rs`).
- Ekranda saniyede yaklaşık 11 kare izlenir. Sınırı GNOME koyar; sonradan atmak her
  karenin kopyalanmasını önlemiyordu. GNOME sınıra takılan son kareyi, ekranda başka bir
  şey oynamadıkça göndermez. Bu yüzden sınır yalnızca topun olduğu ekranda vardır.
- Penceresi gelmeyen uygulama açılmış sayılmaz. Bir iş yapılırken
  modelin sesli söylediği değil, yalnızca `finish` ile verdiği cevap gösterilir.
- Her istek GNOME'un birincil ekranında başlar (`screens.rs`). Eskiden klavye hangi
  penceredeyse onun ekranı izlenirdi: Discord'a bir kez tıklamak yetiyor, model
  öndeki ekranı değil onu anlatıyordu.
- Program ekranların soldan sağa dizilişini bilir ve modele baştan söyler (`desk.rs`).
- İstekte "sol ekran" ya da "öteki monitör" geçiyorsa o ekranı program gösterir
  (`looking.rs`). Modele bırakılınca sol ekranı sorana ana ekranı anlatmıştı. O ekranı
  görmeden verdiği cevap ve attığı adım geçersiz sayılır.
- "İki ekranım" denince canlı görüntü yerinde kalır, ötekinin resmi bir kez eklenir.
- Açtırılan uygulama ya da tıklanan bağlantı öteki ekrandaysa görüntü oraya geçer.
  Pencere küçültülünce geçmez: klavye öteki ekrana kayıyor, iş de peşinden gidiyordu.
- Öteki ekranın yayını bazen hiç kare göndermez; nedeni bulunamadı, kayıtta hep orada
  hiçbir şey kıpırdamazken olmuş. Yarım saniyede kare gelmezse ekranın resmi tek tek
  çekilir (`still.rs`). O da olmazsa modele hâlâ eski ekranı gördüğü söylenir; eskiden
  söylenmiyor, tuşlar yanlış pencereye gidiyordu.
- Pencere `move_app` ile taşınır (`moving.rs`). Model kısayolu tahmin edince istenen
  pencere yerine önündekini taşımıştı. Uygulamanın birden çok penceresi varsa o
  ekranda olmayanı taşınır.
- Modele açık pencerelerin adı, ne işe yaradığı ve ekranı söylenir, değişince yenilenir;
  her görüntüyle öndekinin adı gider (`command/windows.rs`). Yalnızca adları verilince
  gördüğü Shellroom'u tanımamış, "kod düzenleyici" için VS Code'u açmıştı.
- Uygulama yalnızca adıyla kapatılır (`closing.rs`). Çarpıya tıklayan model, VS Code
  kapanınca altından çıkan Shellroom'u da kapatmıştı. Çarpı, `alt+f4` ve `ctrl+q` bu
  yüzden reddedilir; kişinin adını söylemediği uygulama için önce sorulur.
- Bir şey yazılmadan ve tuşa basılmadan önce klavye izlenen ekrana alınır. Yoksa ana
  ekrana bakıp Discord'a yazardı.

**Hep orada olmak**

- Mikrofon bir kez açılınca kişi durdurana kadar dinlenir (`doze.rs`). 15 saniye bir şey
  olmazsa uyuklar: ses gitmeye devam eder, ekran yayını kapanır. Konuşma başlayınca,
  sözler anlaşılmadan, yayın yeniden açılır (yaklaşık 0,1 saniye); model sözü bitirene
  kadar ekranı görmüş olur.
- Uyuklarken modelle bağlantı tazelenir. Uzun hafıza her adımı yavaşlatıyordu,
  bağlantının ömrü de sınırlıdır. Önceki istekler yeni modele kısaca söylenir.
- Jev anahtarı yoksa uyuklamaz, dinleme biter: başkasına söyleneni ayıracak kimse yoktur.
- Tarayıcının sesi, kişinin asistanla konuştuğu anlaşılınca kısılır. Baştan kısılsaydı
  müzik saatlerce susardı.
- Ses kulaklıktan geliyorsa hiç kısılmaz, çünkü mikrofona karışmaz (`hush.rs`). Çıkışın
  türü PipeWire'dan okunur; bilinmiyorsa hoparlör sayılır. Yazılan istekte de
  kısılmaz.
- `Esc` yalnızca iş yapılırken alınır, dinlerken uygulamalarındır.
- Dock yalnızca penceresi olan uygulamaları bilir, dickdive'ın ise penceresi yoktur.
  `presence.js` onu çalışanlara ekler, simgesine nokta ve **Çık** verir. Boş bir pencere
  açmak `Alt+Tab`'da da görünürdü. Dock'un içi değişirse yalnızca nokta ve **Çık** kaybolur.
- Kilit ekranında eklenti kapanır, kapanırken dinlemeyi de durdurur.

**Kurulum**

- Pencere (`setup/`) GJS ve libadwaita ile yazıldı; ikisi de Ubuntu ile gelir. Rust'tan
  GTK kullanmak, kaynaktan kuran herkese ek paketler kurdururdu.
- Pencere karar vermez: durumu `dickdive setup status` söyler, anahtarı
  `dickdive setup key` dener ve saklar. Anahtar borudan geçer, çünkü bir programın
  parametrelerini başkaları da görebilir. Çalışmayan anahtar saklanmaz.
- Anahtar yoksa ya da masaüstü eklentiyi henüz görmüyorsa dickdive'ı açmak bu pencereyi
  getirir. Yoksa kişi uygulamayı açar ve ekranda hiçbir şey olmazdı.
- Brave'e eklentiyi yalnızca kişi yükleyebilir. Yüklendiği, Brave'in başlattığı
  `browser-host` sürecinden anlaşılır.
- İndirilen pakette (`scripts/package.sh`) programlar hazırdır. Dikte orada işlemcide
  çalışır; ekran kartı için kaynaktan kurmak gerekir. Kurulan hiçbir şey indirilen klasöre
  bağlı kalmaz.

**Balon**

- İş bitince kapanmaz, yazı alanı ve mikrofonla bekler. Yazmak için tıklanınca klavyeyi
  alır; dışarı tıklamak ya da `Esc` geri verir.
- Kişinin sözü, yapılan adım ve cevap ayrı alanlardır ve hep birlikte gönderilir;
  biri ötekinin yerine yazılamaz.
- Top (`orbEffect.js`) ekran kartında çizilir ve iş sırasında hiç durmaz; 17 saniye ses
  çıkmazsa uyur, yoksa saatlerce ekranı yeniden boyatırdı. Modele giden görüntüde
  üstü sabit bir kareyle örtülür. Yoksa ekran hiç durulmamış görünür: her adım
  0,4 saniye uzar ve her saniye boşuna bir görüntü gider.
- Balonu yalnızca kişi görür. Modele giden görüntüde onun yerine arkasındaki yer
  durur (`sight.rs`): GNOME o parçayı iki kare arasında balonsuz bir kez daha boyar
  (`closeup.js`, 1 ms'den kısa), kişi hiçbir şey fark etmez. Yayının kendisinden tek
  bir parça çıkarılamaz.
- Balon görünürken model "çeviri önerisini kapat" yazısını kapanmamış öneri sanmıştı.
  Maviyle örtülünce de altındaki düğmeleri göremiyordu: Excalidraw'ın araç çubuğu tam
  oradaydı.
- El tıklarken durdurma düğmesi tıklamayı alttaki pencereye geçirir.

**Durdurmak**

- Konuşurken "dur", "bırak", "vazgeç" gibi tek başına söylenen bir söz modele
  bırakılmaz, işi program keser (`halt.rs`, 10 ms'den kısa). Model bunu duyuyor ama
  önce elindekini bitirmek istiyordu. Yeni bir istek gelene kadar da hiçbir adımı
  yapılmaz.
- "Videoyu durdur" bir istektir, işi kesmez. Söz yarım geldiyse ("Dur" + "dur") kısa
  bir süre devamı beklenir.

**Bitirmek**

- Her adımdan sonra önce "istenen oldu mu" diye sorulur, sonra sıradaki adım istenir.
  Tersi sırada model bitmiş işi bozuyordu.
- Bir işe ikinci kez girişmeden önce ekran, modelin karar verdiği görüntüyle
  karşılaştırılır. Geç açılan bir menü ya da geç giden bir mesaj böyle fark edilir.
- Modele neye ve ne için basıldığı söylenir. "Tıklandı" demek yetmiyordu; listedeki
  kalplerin hepsinin adı aynıdır.
- Enter, geri gitme gibi tuşlardan sonra ekrana biraz daha geç bakılır (`effect.rs`).
- Model bir adıma "son adım" diyebilir. İşe yaradığı görüldüyse ve istekteki her şeye
  dokunulduysa istek o an biter (`enough.rs`), model yeniden bakmaz. Bu 1-2 saniye
  kazandırır ve biten işi bozmasını önler. Tek başına modele güvenilmez: üç adımlık işin
  ilkine de "son" diyebiliyor.
- Soru sorulduysa (`questions.rs`) modelin söylediği tam cümle cevap sayılır. Cevap
  verdikten sonra "sıradaki adımı at" denince soruyu bırakıp ürünü sepete eklemişti.
- Son adım boşa gittiyse ya da istenenlerin sonuncusuna hiç dokunulmadıysa sessiz bitiş
  bir kez geri çevrilir. Kişi "Tamam" görünce iş oldu sanır.
- "Hepsi", "hariç" gibi birden çok iş isteyen sözlerde ilk `finish` kabul edilmez, açık
  uygulamalar söylenip bir kez daha baktırılır.
- İş bitince cevap istenmez, top parlar (`Bubble::Ready`). Sorulara cevap verilir.
- "Biraz daha" bir kez kaydırmaktır.
- Aynı yere iki kez tıklandıysa üçüncüsü bir kez geri çevrilir, dörtten sonrası
  reddedilir (`circles.rs`). Yalnızca gerçekten yapılan tıklamalar sayılır: "iki kez
  tıklandı" denince model beğeniyi geri alındı sanıp yeniden basmıştı. İstekte sayı ya
  da "defa", "kadar" gibi bir söz varsa bu sınır yoktur; Jev varsa buna o karar verir.

**Jev'e sorulanlar**

Jev yazı üretmez, bir sorunun cevabının ne kadar "evet" olduğunu söyler. Yaklaşık 0,2
saniye sürer. Sorular `judge/questions.rs` içindedir ve ölçülerek yazılmıştır.

- **Bana mı söylendi** (`ear.rs`): Konuşma açıkken her söz sorulur. Model bu sırada
  zaten düşünür; ondan önce davranırsa bekletilir. Başkasına söylenen söz istekten
  çıkarılır, modelin ona karşılık yapmak istediği reddedilir, konuşmanın süresi de
  uzamaz. Kısayola basınca söylenen ilk söz sorulmaz: o zaten asistanadır.
- **Aynı iş defalarca mı isteniyor** (`repetition.rs`): Kelime listesi "her zamanki
  gibi" sözünü tekrar sanıp döngü frenini kaldırıyordu.
- **Hepsi bitti mi, takıldı mı** (`course.rs`): Her adımdan sonra, model düşünürken
  sorulur; beklenmez. Takıldıysa sıradaki adım bir kez geri çevrilip başka yol
  düşünmesi istenir, dört adım sonra hâlâ öyleyse bitirmesi söylenir.
- **Bu tıklama zarar verir mi** (`asking.rs`): Kelime listesine eklenir, onun yerine
  geçmez. Jev "Sil" düğmesini tek başına görünce zararsız sanmıştı.

Jev 0,7 saniyede cevap vermezse kurallarla devam edilir; üst üste üç kez olursa bir
dakika hiç sorulmaz.

**Yazmak**

- Birden çok alan `fill_form` ile bir kerede, adlarından bulunup doldurulur
  (`filling.rs`). Yazıyı sayfa kendisi yazar, imleç yalnızca gösterir. Bir form 39
  saniye yerine 9 saniye sürüyor.
- Açılır listeyi Brave sayfanın dışında çizer, içindekini kimse bildirmez. Bu yüzden
  liste açılmaz, seçimi sayfa yapar (`choosing.rs`).
- Öteki yazılar panodan yapıştırılır, kişinin kopyaladığı sonra geri konur. Art arda
  yazılınca geri koyma beklemeye alınır; yoksa eski metin araya giriyordu.
- `type_text` alanın yerini, eskisinin silinip silinmeyeceğini ve Enter'ı birlikte alır;
  program tıklar, yazar, basar (`writing.rs`). Modele iki aracı aynı anda çağırtmak
  denendi: sonucu görmesi gereken işleri de birleştirip yanlış yere yazdı.
- Tıklamadan sonra klavye bir yazı alanında değilse yazılmaz. Çerez çubuğu mesaj
  kutusunu örttüğünde yazı kaybolmuş, form boş gönderilmişti.
- Aynı alana aynı metin aynı istekte ikinci kez yazılmaz.
- Enter'dan sonra yazı hâlâ çok satırlı bir kutudaysa gönderilmemiştir, yeni satır
  açılmıştır. Bu Brave'e sorulur ve modele söylenir.

**Bağlantı**

- Boşta kalan bağlantıyı Google iki dakika sonra kapatır. Önceden açılan
  bağlantı bu yüzden 100 saniye kullanılmazsa bırakılır.
- İş sırasında koparsa yenisi kurulur ve kaldığı yerden sürdürülür (`relink.rs`).
- Ücretsiz hak dolunca eski yola düşülmez, bu açıkça söylenir.

**Duymak**

- Mikrofon tuşa basıldığı an açılır, bağlanırken söylenenler saklanıp sonradan verilir.
- Söz yarım saniyelik sessizlikte bitmiş sayılır (`wire.rs`). 0,3 saniye daha hızlıydı
  ama nefes aralarında cümleyi bölüyordu.
- Gemini'ye dilin Türkçe olduğu, sık söylenen sözler ve açık uygulamaların adları
  bağlanırken verilir (`wire.rs`). Gürültülü 8 kısa sözün önce 1'i, böyle 7'si doğru
  yazıya döküldü. Öncekinde "geri gel" İspanyolca sanılıyordu.

**Hatırlamak**

- Her istek yeni bir bağlantıyla başlar. Eskisini sürdürmek her adımı 1 saniyeden
  3 saniyeye çıkarıyordu.
- Son beş istek ve sonucu kısa not olarak verilir, on dakika sonra unutulur.
  Notlar yalnızca bellekte durur.

**Kayıt**

- Programın kendi günlüğü (`tracing`) ayrıntılarıyla `~/.local/state/dickdive/journal`
  altına da yazılır: her gün için bir klasör, içinde `log.txt` ve görüntüler.
- Diske ayrı bir iş parçacığı yazar. Bir görüntü ve satırı 0,05 ms sürer, bir adım
  ise 1-2 saniyedir.
- Balonun yazdıkları, onay soruları ve cevapları, durdurmalar da yazılır. Dikte
  edilen metin yazılmaz.
- 7 günden eskiler silinir. Toplam 500 MB'ı geçince en eski görüntüler daha önce
  gider, `log.txt` 7 gün kalır.

**Güvenlik**

- Onay konuşarak da verilir (`consent.rs`). Model o sözü yeni istek sandığı için onay
  beklenirken modelin istedikleri yapılmaz. Cümlede "hayır" anlamı varsa o sayılır,
  "hayır, önce şunu yap" sözünün devamı modele yeni istek olarak gider.
- Onaylanıp yapılan bir iş aynı istekte yeniden istenirse önce geri çevrilir (`asking.rs`).
  Boşalan formu model hiç gönderilmemiş sanıyordu. Aynı iş, aynı adla aynı yerdeki
  düğmedir; sayfa kaydıysa adı yeter. Beğenilen ♡, ♥ olur; bu yüzden aynı yerdeki
  harfsiz düğmeler aynı sayılır. İşe yaramayan tıklama yapılmış sayılmaz.
- Bir düğmenin üzerinde yalnızca "At" yazabilir. Riskli tıklamalarda model kime ne
  olacağını yazmadan basamaz, soru da onu söyler (`click.rs`).
- Mesaj kutusuna tıklamak göndermek sayılmaz.
- Onay sorusunda düğmenin bulunduğu satır da yazar, yanlış satır hemen görülür.
- Adında harf olmayan düğmeler sorulur, çünkü ne yapacakları belli değildir. `+` ve `⋮`
  gibi zararsızlar sorulmaz; `↑` ve `→` sorulur, bazı sohbetlerde gönderme düğmesidir.
- Onay kuralını program uygular, model değil: model sayfadaki bir yazıya kanabilir.
- Model isteneni yapamayınca benzer bir şeyi değiştirebiliyor. Sözü edilmeyen bir
  sistem ayarına, örneğin bilgisayarın sesine, dokunmasını program engeller
  (`overreach.rs`).
- Düğmenin adı Brave'e de sorulur; modelin zararsız bir ad vermesi yetmez.
- Enter mesaj gönderebilir, komut çalıştırabilir. Arama kutusu ve adres çubuğu
  gibi bilinen yerler dışında sorulur.
- Kişi istemediği hâlde bir sekme ya da pencere kapatılacaksa sorulur.
- Fareyi ve klavyeyi eklentiden yalnızca dickdive isteyebilir.
- Codex'in araçları kapalıdır; dosyalara ve komutlara erişemez, yalnızca cevap verir.
- Brave çekirdeğe native messaging ile bağlanır, web sayfaları ulaşamaz.

**Brave eklentisi**

- Brave, dosyalar değişse de eklentinin arka plan kısmının eski halini çalıştırmaya
  devam eder. Eklenti her açılışta dosyalarına bakar, değişmişse kendini yeniler
  (`freshness.js`).

**Hafiflik**

- Hiçbir şey kendiliğinden başlamaz.
- Dikte ayrı bir programdır: 1 GB'tan fazla ekran kartı belleği ister ve üç dakika
  kullanılmayınca kapanıp hepsini geri verir.
- GNOME eklentisinde karar mantığı yoktur, çünkü oradaki hata masaüstünü dondurur.

## Neden AGY yok

Antigravity'nin şartları, programı başka bir aracın arkasında model olarak
kullanmayı yasaklıyor ve hesabın askıya alınabileceğini söylüyor.
