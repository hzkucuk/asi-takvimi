# Konsol cevapları: Google Play Console ve App Store Connect

Hazırlanma: 4 Aralık 2026. Formu dolduran hesap sahibidir; bu belge **öneridir**. Resmî sayfalar bu oturumda okundu; okunamayan ya da doğrulanamayan her şey **[DOĞRULANMADI]** diye işaretlidir. Politika uydurulmadı: kaynakta yazmayan şey "bulamadım" diye yazıldı.

Uygulama: Aşı Takvimi · com.zafersoftware.asitakvimi · 2.1.0 · Yayıncı: Zafer Software (bireysel hesap) · Genel iletişim: hzkucuk@zaferbilgisayar.com

Önceden verilen kararlar (`docs/magaza/veri-guvenligi.md`): Play Veri güvenliği = Seçenek A; App Store = "Veri Toplanmıyor", izleme yok.

---

## 0. Önce bilmeniz gereken üç risk

1. **Play'de sağlık uygulamaları kuruluş hesabı ister mi?** Google "Play Console Requirements" sayfası: "Health apps, such as Medical apps and Human Subjects Research apps" sağlayan geliştiriciler **Organization** olarak kayıt olmalı (Organization için D-U-N-S zorunlu). Sizin hesabınız bireysel. Google'ın "Health app categories" sayfası "Medical apps" tanımını "tıbbi bakımı geliştirmek için bilgi/araç sunan, genelde sağlık kuruluşunca geliştirilen uygulamalar" diye verir; "Health and fitness" ise "sağlık ve zindeliği yönetmeye yardım eden" uygulamadır. Aşı takvimi hangisine girer, Google'ın yazdığı bir yerde açık değil. **Bulamadım:** bireysel hesabın bu beyanla reddedileceğini söyleyen bir kural. Risk gerçek; bkz. 1.7. Kaynak: [Play Console Requirements](https://support.google.com/googleplay/android-developer/answer/10788890), [Health app categories](https://support.google.com/googleplay/android-developer/answer/13996367).
2. **Play Sağlık İçeriği politikası** tıbbi cihaz olmayan sağlık uygulamalarında uygulama **içinde** "tıbbi cihaz değildir; hiçbir tıbbi durumu teşhis etmez, tedavi etmez, iyileştirmez, önlemez" yönünde bir uyarı ve "sağlık uzmanına danışın" yönlendirmesi ister. Kodda ve gizlilik politikasında "tıbbi cihaz" ifadesini **bulamadım**; uygulamada "ateş yüksekse doktora danışın" iletisi ve "tıbbi tavsiye değildir" ifadesi var. Eksik cümleyi eklemeniz önerilir (bkz. 1.7). Kaynak: [Health Content and Services](https://support.google.com/googleplay/android-developer/answer/12261419).
3. **Gizlilik politikası adresi henüz yok.** GitHub Pages kapalı (`gh api repos/hzkucuk/asi-takvimi/pages` → 404). Bkz. 1.1.

---

## 1. Google Play Console

Yol: Play Console → uygulama → **Monitor and improve → Policy and programs → App content** (Türkçe arayüzde "Uygulama içeriği").

### 1.1 Gizlilik politikası URL'si

- **Cevap:** `https://hzkucuk.github.io/asi-takvimi/gizlilik.html` (Pages açıldıktan ve sayfa 200 verdikten sonra).
- **Durum:** `docs/gizlilik.html` depoda var (sürüm 2.1). Depo herkese açık, varsayılan dal `main`. Pages **etkin** (4 Aralık 2026): https://hzkucuk.github.io/asi-takvimi/gizlilik.html
- **Pages'i açma adımları (sizin yapacağınız):**
  1. github.com/hzkucuk/asi-takvimi → **Settings → Pages**.
  2. Build and deployment → Source: **Deploy from a branch**.
  3. Branch: **main**, klasör: **/docs** → **Save**.
  4. 1-2 dakika sonra `https://hzkucuk.github.io/asi-takvimi/gizlilik.html` adresini tarayıcıda açıp doğrulayın. (`docs/index.html` yok; kök adres 404 verebilir, sorun değil. Kılavuz: `/kilavuz/`.)
  5. Aynı adresi App Store Connect "Privacy Policy URL" alanına da yazın; uygulama içinde de erişilebilir olmalı.
- **Neden:** Play, politikanın herkese açık, etkin ve PDF olmayan bir URL'de olmasını ve uygulama içinden de bağlanmasını ister (Sağlık İçeriği politikasında: "publicly accessible and linked in both the Play Console field and within the app"). [Health Content and Services](https://support.google.com/googleplay/android-developer/answer/12261419)
- Pages'in sürdürülebilirliği: bu adres mağaza kaydında kalıcıdır; depo adını ya da kullanıcı adını değiştirmeyin.

### 1.2 Reklamlar

- **Cevap:** **Hayır**, uygulama reklam içermiyor.
- **Neden:** Reklam SDK'sı yok. Reklam kimliği beyanı (Advertising ID) sorulursa: **Hayır**.

### 1.3 Uygulama erişimi (App access)

- **Cevap:** **"Tüm işlevler özel erişim gerekmeden kullanılabilir"** (All functionality is available without special access). Giriş, hesap, kod yok.
- İnceleyici için ek not gerekmez; isterseniz "Örnek veri için Ayarlar'dan örnek çocuk eklenebilir" yazın (bkz. 2.5'teki not; uygulamada örnek veri yolunu siz doğrulayın).

### 1.4 İçerik derecelendirmesi (IARC)

Yol: App content → **Content rating → Start**. E-posta adresi olarak **hzkucuk@zaferbilgisayar.com** girin.

- **Kategori:** Uygulama/oyun olmayan "yardımcı program" grubu: **"Utility, Productivity, Communication, or Other"** (Türkçe: "Yardımcı Program, Üretkenlik, İletişim veya Diğer"). **[DOĞRULANMADI]** Kategori adlarını resmî sayfa listelemiyor; formda görünen adı kontrol edin. "Reference, News, or Educational" da seçilebilir; ikisi de aynı sonuçlanmalı, soruların çoğu aynıdır.
- **Cevaplar (beklenen çıktı: tüm bölgelerde en düşük yaş sınıfı, ör. IARC 3+ / PEGI 3 / ESRB Everyone):**

| Konu | Cevap |
|---|---|
| Şiddet, kan, gore (gerçekçi ya da çizgi) | Hayır |
| Cinsel içerik, çıplaklık | Hayır |
| Küfür, kaba dil | Hayır |
| Alkol, tütün, uyuşturucu (kullanım/gösterim) | Hayır |
| Kumar, simüle kumar | Hayır |
| Korku | Hayır |
| Uygulama içi satın alma / dijital satın alma | Hayır |
| Kullanıcıların etkileşimi, kullanıcı içeriği paylaşımı, sohbet | **Hayır** (aile eşitlemesi kullanıcının seçtiği uygulamayla şifreli dosya gönderir; uygulama içinde herkese açık içerik, sohbet, sosyal özellik yok) |
| Konum paylaşımı | Hayır |
| Kısıtsız internet erişimi / web tarayıcı | Hayır (uygulama uzak içerik yüklemez) |
| Kişisel bilgi paylaşımı üçüncü kişilerle | Hayır |
| Devlet/haber niteliği | Hayır |

- **Neden:** Play, doğru cevap ister; "Misrepresentation of your app's content may result in its removal or suspension." Soru metinlerinin tam sırasını resmî sayfa vermiyor, yukarıdaki tablo konuya göre eşlemedir **[DOĞRULANMADI: formdaki tam soru metni]**. Kaynak: [Content ratings](https://support.google.com/googleplay/android-developer/answer/9859655)
- Sağlık/tıbbi bilgi ayrı IARC sorusu olarak sorulursa: tedavi/ilaç/doz önerisi vermediğinizi, yalnızca sabit bir "doktora danışın" iletisi gösterdiğinizi esas alın.

### 1.5 Hedef kitle ve içerik (Target audience and content)

- **Cevap:** Yalnızca **18 yaş ve üzeri** işaretleyin. **13-15, 16-17 ve 13 yaş altı gruplarının hiçbirini seçmeyin.**
- "Uygulama çocukları çekiyor mu (appeals to children)?" → **Hayır**.
- **Neden:** Uygulamanın kullanıcısı ebeveyn/vasidir; çocuk verisini ebeveyn girer. Google'ın sayfası: Families politikası, hedef yaş gruplarından **en az biri çocuk içeriyorsa** geçerlidir; 5 ve altı ile 6-8 "çoğu bölgede çocuk" sayılır, 13-15 ve 16-17 bazı bölgelerde çocuk içerebilir. Çocuk grubu seçerseniz: reklam SDK kuralları, yaş ekranı (neutral age screen), çocuklardan kişisel veri toplanıyorsa açıklama/ebeveyn onayı gibi yükümlülükler başlar; ayrıca "yalnızca gerçekten tüm yaşlar için tasarladıysanız karma yaş grubu seçin" uyarısı var. 13+ seçmek bu yükü gereksiz yere açar.
- **Dikkat (reddedilme riski):** Mağaza görselleri/metni çocuğa hitap ediyor gibi görünürse ("appeal to children") Google reddedebilir. Ekran görüntülerinde çizgi film karakteri, bebek maskotu, çocuksu dil kullanmayın; kullanıyorsanız ebeveyne yönelik tutun. 18+ seçimi "Restrict Minor Access" özelliğini açabilir (bilgi olarak). Kaynak: [Target audience and content](https://support.google.com/googleplay/android-developer/answer/9867159)

### 1.6 Haber uygulaması, hükümet uygulaması, finansal özellikler

| Form | Cevap | Neden |
|---|---|---|
| **Haber / dergi uygulaması** | **Hayır**, haber uygulaması değil | Haber ya da dergi içeriği yok. [News and magazine apps](https://support.google.com/googleplay/android-developer/answer/10523915) |
| **Hükümet uygulaması (Government apps)** | **Hayır**, hükümet kurumu tarafından ya da adına geliştirilmedi | Beyan 31 Ocak 2023'ten beri zorunlu. Ama Google'ın ayrı kuralı var: hükümet bilgisi aktaran **bağlı olmayan** uygulama (1) bilgi kaynağını mağaza açıklamasında ve uygulamada görünür vermeli, (2) bir hükümet ya da siyasi kuruluşu temsil etmediğini belirtmeli. Aşı Takvimi Bakanlık takvimini kullandığı için bu kapsamda sayılabilir. [Government information](https://support.google.com/googleplay/android-developer/answer/9514050) |
| **Finansal özellikler** | **Hayır** ("My app doesn't provide any financial features") | Ödeme, kredi, kripto yok. |

- **Hükümet kuralı için yapılacak:** Mevcut açıklamada "Resmi bir uygulama değildir ve Sağlık Bakanlığı tarafından onaylanmamıştır" cümlesi var, iyi. Eksik olan **kaynak bağlantısı**: açıklamanın "ÖNEMLİ" bölümüne takvimin dayandığı Bakanlık kaynağını (kurum adı + resmî sayfa adı/adresi) ekleyin. Adresi ben doğrulamadım, siz resmî sayfadan alın. Uygulamanın adı, simgesi ve görselleri Bakanlık logosu ya da resmî görünüm içermemeli.

### 1.7 Sağlık uygulamaları beyanı (Health apps declaration)

Yol: App content → **Health apps**. Zorunlu: Play'de yayımlanmış (kapalı/açık test ve üretim dahil) **tüm** uygulamalar; "sağlık özelliği yok" diyen de beyan vermek zorunda. Son tarih 31 Ağustos 2024'tü, yani şimdi her yükleme için gerekli. Kaynak: [Health apps declaration](https://support.google.com/googleplay/android-developer/answer/14738291)

**Formdaki seçenekler (resmî liste):** Health and fitness (Activity and Fitness, Nutrition and Weight Management, Period Tracking, Sleep Management, Stress Management/Relaxation/Mental Acuity) · Medical (Diseases and Conditions Management, Clinical Decision Support, **Disease Prevention and Public Health**, Emergency and First Aid, **Healthcare Services and Management**, Mental and Behavioral Health, **Medical Reference and Education**, Medication and Treatment Management, Physical Therapy and Rehabilitation, Reproductive and Sexual Health) · Medical Device Apps · Health subjects research · "My app doesn't provide any health features".

**Önerilen cevap:**

| Soru | Cevap |
|---|---|
| Uygulama sağlık özellikleri sunuyor mu? | **Evet** ("sağlık özelliği yok" demeyin: aşı, büyüme ölçümü, belirti notu, sağlık kaydı fotoğrafı var; yanlış beyan olur) |
| Kategori (ana) | **Medical → Disease Prevention and Public Health** (aşı takvimi, bağışıklama = hastalıktan korunma) |
| Kategori (ikincil, işaretlenebilir) | **Medical → Healthcare Services and Management** (aşı kartı kaydı, doktor kişileri, PDF kart). Yalnızca kayıt/yönetim yönünü beyan etmek isterseniz; zorunlu değil |
| Health and fitness altındakiler | **İşaretlemeyin.** Büyüme eğrisi "Nutrition and Weight Management" gibi görünse de uygulama beslenme/kilo yönetimi sunmaz **[yorum, resmî tanım yok]** |
| Medical Device Apps | **Hayır**: düzenleyici kurumca tıbbi cihaz olarak düzenlenmiyor, teşhis/ölçüm yapmıyor |
| Health subjects research | **Hayır** |
| Health Connect / sağlık izinleri | Kullanılmıyor; sağlık izni beyanı yok |

- **Tıbbi cihaz uyarısı gerekli mi?** **Evet, uygulama içinde olmalı.** Politika: tıbbi cihaz olmayan sağlık uygulamaları "not a medical device and does not diagnose, treat, cure, or prevent any medical condition" yönünde bir uyarı göstermeli ve kullanıcıyı sağlık uzmanına danışmaya yönlendirmeli. Mevcut: "tıbbi tavsiye vermez", "aile hekiminize danışın" ve aşı sonrası sabit iletisi. **Eksik:** "tıbbi cihaz değildir, teşhis/tedavi etmez" cümlesi. Önerilen metin: "Aşı Takvimi bir tıbbi cihaz değildir; hiçbir hastalığı teşhis etmez, tedavi etmez, önlemez. Sağlık sorunlarında doktorunuza danışın." Bunu (a) uygulamada Hakkında/Ayarlar ekranına, (b) gizlilik politikasına, (c) mağaza açıklamasının "ÖNEMLİ" bölümüne ekleyin. Ben kodu değiştirmedim. İngilizce karşılığı: "Aşı Takvimi is not a medical device. It does not diagnose, treat, cure or prevent any medical condition. Consult your doctor for health concerns."
- **Hesap türü uyarısı:** Medical kategorisini seçmek bireysel hesapla çelişebilir (bkz. 0.1). Yani iki yol var:
  - **Yol 1 (dürüst ve önerilen):** Yukarıdaki beyanı verin, yükleyin; Google bireysel hesabı sorun ederse kuruluş hesabı (D-U-N-S) gerekir.
  - **Yol 2:** "Health and fitness" altında en yakın kategoriyi seçmek. Yanlış beyan riski taşıdığı için **önermiyorum**.
  Google'dan önceden bilgi alın: Play Console → Help → Contact support ile "Aşı takvimi (medical reference/prevention) bireysel hesapla yayımlanabilir mi?" diye sorabilirsiniz.
- Ek: Google "Medical apps" için ek bilgi ister mi? Sayfada medikal cihaz AB (MDR/IVDR) bildirimleri **yalnızca düzenlenmiş tıbbi cihazlar** için sayılıyor; sizin için geçerli değil.

### 1.8 Veri güvenliği

Karar: **Seçenek A** (`veri-guvenligi.md`). Tablo oradaki "Önerilen yanıtlar" bölümündedir; aynen girin. Kısaca: ML Kit tanılama + cihaz/diğer kimlikler beyan, paylaşılmıyor, sağlık/fotoğraf/dosya toplanmıyor. Kaynak: [Data safety](https://support.google.com/googleplay/android-developer/answer/10787469). Politika (`gizlilik.html`) ile form tutarlı kalmalı.

### 1.9 Kişisel hesap şartları (2023 sonrası kurallar)

| Şart | Geçerli mi? | Durum |
|---|---|---|
| **Kapalı test: en az 12 test kullanıcısı, 14 gün kesintisiz** | **Hesap 13 Kasım 2023'ten SONRA açıldıysa evet; öncesindeyse hayır** | Google: "personal developer accounts created after November 13, 2023" için; üretim erişimi başvurusundan önce. "Zafer Software" hesabının açılış tarihini ben bilmiyorum: **sizin kontrol etmeniz gerek** (Play Console → Hesap ayrıntıları / Ayarlar). Hesap sonrasıysa: kapalı testi başlatın, ≥12 kişiyi 14 gün tutun, sonra "Apply for production" (Türkçe: üretim erişimi için başvur). Üretim ve ön kayıt o zamana dek kapalıdır. Kaynak: [App testing requirements for new personal accounts](https://support.google.com/googleplay/android-developer/answer/14151465) |
| **D-U-N-S numarası** | **Hayır (bireysel hesap için)**, yalnızca Organization hesapta zorunlu | Ancak sağlık uygulaması için kuruluş hesabı istendiği yazıldığından (0.1) D-U-N-S ileride gerekebilir. Başvuru Dun & Bradstreet'te ücretsiz; para isteyen aracılara dikkat. Kaynak: [Choose a developer account type](https://support.google.com/googleplay/android-developer/answer/13634885) |
| **Android geliştirici doğrulaması / paket adı kaydı** | Muhtemelen evet | Play Console Requirements: "Register your app package names via Play Console to comply with Android developer verification requirements." Ayrıntı sayfasını okumadım **[DOĞRULANMADI]**; Play Console'daki uyarıyı izleyin. |

### 1.10 Mağaza sayfası öğeleri (Play)

- Kategori: **Health & Fitness** ya da **Medical**; mağaza kategorisi ile Health beyanı tutarlı olsun. Öneri: Medical beyanıyla çelişmemesi için **Medical** ya da **Parenting**; kategori sayfasını okumadım **[DOĞRULANMADI]**.
- Etiketler (tags) serbest. İletişim e-postası: hzkucuk@zaferbilgisayar.com.
- Metinler: `docs/magaza/google-play.md`.

---

## 2. App Store Connect

### 2.1 Kategori

- **Birincil:** **Health & Fitness**. **İkincil:** **Lifestyle** (ebeveynlik) ya da yok.
- **Alternatif:** Birincil **Medical**.
- **Ödünleşim:** Apple 1.4.1: "Medical apps that could provide inaccurate data or information, or that could be used for diagnosing or treating patients **may be reviewed with greater scrutiny**." Bu ifade tıbbi uygulamalar için; kategori seçiminin incelemeyi doğrudan sıkılaştırdığını söyleyen resmî bir cümle **bulamadım**. Yine de Medical kategorisi inceleyicinin 1.4.1'i daha dikkatle uygulamasına yol açabilir (beklenti, kanıt değil). Aşı Takvimi teşhis, ölçüm, doz önerisi yapmadığı için Health & Fitness daha uygun ve daha az sürtünmeli. Medical seçerseniz 2.7'deki 1.4.1 cevaplarını inceleme notuna da koyun. Kategori tanımları sayfasını okumadım **[DOĞRULANMADI]**. Kaynak: [Review Guidelines 1.4.1](https://developer.apple.com/app-store/review/guidelines/#physical-harm)

### 2.2 Yaş derecelendirmesi (2025 yenilenen anket: 4+, 9+, 13+, 16+, 18+)

Yol: App Information → Age Rating → Edit. Apple'ın "değerler ve tanımlar" sayfasına göre eşleme:

- **Sağlık/zindelik konuları (health or wellness topics)** → **9+** (örnek: kalori takibi, diyet tavsiyesi, egzersiz önerisi).
- **Tıbbi veya tedavi bilgisi: seyrek** → **13+**; **sık** → **16+**.
- Ebeveyn denetimi, yaş doğrulama, kullanıcı içeriği, mesajlaşma 4+'ı **yükseltmez**.

Önerilen cevaplar:

| Soru | Cevap | Gerekçe |
|---|---|---|
| Uygulama içi denetimler: Parental controls / Age assurance | Yok | Böyle özellik yok |
| Yetenekler: **User-generated content** | **Hayır** | Başkalarına gösterilen kullanıcı içeriği yok; aile eşitlemesi iki yakının şifreli özel dosyasıdır, yayın değil |
| Yetenekler: **Messaging and chat** | **Hayır** | Sohbet yok |
| Yetenekler: Unrestricted web access | Hayır | Uzak içerik yok |
| Yetenekler: Advertising | Hayır | Reklam yok |
| **Health or wellness topics** | **Evet** | Büyüme/ölçüm kaydı |
| **Medical or treatment information** | **Seyrek (Infrequent)** (muhafazakâr) | Aşı takvimi ve sabit "yüksek ateşte doktora danışın" iletisi; tanı, ilaç, doz yok. "Yok" demek de savunulabilir ama bu, doğrulanamayan bir yorumdur. Seyrek ⇒ **13+**. Sonuç: 13+. Kitle ebeveyn olduğu için 13+ ticari sorun yaratmaz; eksik beyan ise ret nedeni olur |
| Küfür, şiddet, korku, cinsellik, alkol/tütün/uyuşturucu, kumar, loot box, yarışma | Yok / Hayır | |
| Age Category and Override | **Not Applicable** | **"Made for Kids" seçmeyin**: çocuklara yönelik değil |
| Age Suitability URL | Boş | |

- **[DOĞRULANMADI]** Formdaki sorunun tam adı ve sırası (Apple'ın anket sayfası soruları vermiyor). Yukarıdakiler konuya göre eşlemedir; formda en yakın soruyu seçin.
- **Sağlık referans uygulamaları:** Apple'ın tanımı sağlık/zindelik konularını 9+, tıbbi/tedavi bilgisini 13+/16+ seviyesine bağlıyor; "health reference" diye ayrı bir sınıf bulamadım. Kaynak: [Age ratings values and definitions](https://developer.apple.com/help/app-store-connect/reference/app-information/age-ratings-values-and-definitions), [Set an app age rating](https://developer.apple.com/help/app-store-connect/manage-app-information/set-an-app-age-rating).
- Apple "Unrated" uygulamaların yayımlanamayacağını belirtir; sizin için konu değil.

### 2.3 İhracat uyumu (Export compliance, şifreleme)

**Olgular:** `Info.plist`'te şu an `ITSAppUsesNonExemptEncryption = false`. Uygulama HTTPS yapmaz. Yedekte Argon2id + XChaCha20-Poly1305, aile eşitlemesinde XChaCha20-Poly1305: standart ve yayımlanmış algoritmalar, açık kaynak Rust kitaplıklarından; **Apple işletim sisteminin şifrelemesi değil**, uygulamanın içinde.

**Apple'ın yazdıkları (okundu):**
- Anahtar: "Set the value to `NO` if your app—including any third-party libraries it links against—doesn't use encryption, or if it only uses forms of encryption that are exempt from export compliance documentation requirements. Otherwise, set it to `YES`." İşletim sistemine gömülü şifreleme (ör. URLSession HTTPS) genelde muaf; "proprietary encryption" değil. [Complying with Encryption Export Regulations](https://developer.apple.com/documentation/security/complying-with-encryption-export-regulations)
- Apple tablosu: yalnızca Apple işletim sistemi şifrelemesi ⇒ belge yok. **OS'ta bulunmayan sektör standardı algoritma ⇒ Fransa şifreleme beyanı (French encryption declaration) yüklenir, ama yalnızca uygulamayı Fransa App Store'unda dağıtıyorsanız.** Tescilli (IEEE/IETF/ITU dışı) algoritma ⇒ CCATS + Fransa beyanı. [Export compliance documentation for encryption](https://developer.apple.com/help/app-store-connect/reference/app-information/export-compliance-documentation-for-encryption)
- Fransa: "The import and export of encryption apps distributed in France are also controlled by the French Government... Exemptions include Banking and Medical applications." [Overview of export compliance](https://developer.apple.com/help/app-store-connect/manage-app-information/overview-of-export-compliance) (Tıbbi uygulama muafiyetinin sizin uygulamanız için geçerli olduğunu **doğrulayamadım**; ANSSI sitesine bakılmadı.)
- Yıl sonu raporu: Apple: muaf şifreleme kullanıyorsanız, "you might alternatively be required to submit a year-end self-classification report to the U.S. government" (belge sağlıyorsanız gerekmez). Rapor, BIS 740.17(e)(3)'e göre yalnızca belirli sınıflandırılmış ürünler (mass market 5D992 **yürütülebilir yazılım** ile 5x002 kalan ürünler) içindir; son tarih ertesi yılın 1 Şubat'ı. [eCFR 15 CFR 740.17](https://www.ecfr.gov/current/title-15/subtitle-B/chapter-VII/subchapter-C/part-740/section-740.17)

**ABD EAR değerlendirmesi:** BIS: bir ürünün **birincil işlevi** bilgi güvenliği, iletişim/ağ, bilgisayar/depolama değilse ve şifreleme yalnızca o birincil işlevi destekliyorsa (EAR Kategori 5 Bölüm 2, **Not 4**) ürün Kategori 5 Bölüm 2 dışındadır; BIS örneği: tamirciyle güvenli haberleşen tek amaçlı uygulama Cat. 5 Bölüm 2 dışında. Aşı Takvimi'nin birincil işlevi aşı takibidir; şifreleme yedek/eşitleme dosyasını korur. Bu durumda uygulama büyük olasılıkla **Kategori 5 Bölüm 2 dışında (EAR99 gibi)** kalır ve sınıflandırma/yıl sonu raporu gerekmez. [BIS 5A002.a.1-a.5](https://www.bis.gov/learn-support/encryption-controls/5a002-a.1-a.5) Bu, hukuki sonuç değil, okumamdır. **[DOĞRULANMADI]** Not 4'ün tam metnini ve BIS'in "kullanıcı verisini korumak" için standart şifrelemeye ilişkin açık bir örneğini bulamadım; BIS, genel amaçlı sohbet uygulamasını Cat. 5 Bölüm 2 kapsamında sayıyor. Aile eşitleme dosyası WhatsApp vb. ile taşınır ama uygulama içinde sohbet yoktur.

**Sonuç (belirsizlik var, muhafazakâr yol önerilir):**

| Konu | Öneri |
|---|---|
| **Info.plist anahtarı** | **`ITSAppUsesNonExemptEncryption` = `true` (YES)** muhafazakâr değer. Mevcut `false` savunulabilir (Not 4 ve "kendi verisini koruyan standart şifreleme"), ama Apple'ın "OS dışı standart algoritma" satırı ve Apple'ın formundaki "standart algoritma" sorusu göz önüne alındığında `true` yanlış beyan riskini ortadan kaldırır. `true` olduğunda her derlemede Apple soruları sorar; ücretsiz ve belgesizdir (Fransa hariç). Kodu ben değiştirmedim. |
| Sınıflandırma / CCATS | **Gerekmez** (tescilli algoritma yok). |
| ABD yıl sonu kendi sınıflandırma raporu | **Büyük olasılıkla gerekmez** (Not 4 ile Cat. 5 Bölüm 2 dışı). Emin olmak için BIS'e (crypt-supp8@bis.doc.gov) sorulabilir. |
| **Fransa** | Fransa mağazasında dağıtıyorsanız Apple tablosu **Fransa şifreleme beyanı** ister. Kolay yol: **Fransa'yı kullanılabilirlik ülkelerinden çıkarın** (Türkiye odaklı dağıtım için kayıp yok). Fransa kalacaksa beyanı ANSSI formundan hazırlayıp App Encryption Documentation'a yükleyin; Apple onaylayınca `ITSEncryptionExportComplianceCode` verir, Info.plist'e eklenir. Beyanın gerekliliğini ve tıbbi muafiyeti ANSSI'den doğrulayın **[DOĞRULANMADI]**. |

**App Store Connect sorularına cevaplar (Apps → uygulama → App Information → App Encryption Documentation → +):**

1. "Uygulamanız şifreleme kullanıyor mu?" → **Evet**.
2. "Apple işletim sistemindeki şifrelemeye ek olarak ya da onun yerine **standart şifreleme algoritmaları** uyguluyor mu?" → **Evet** (XChaCha20-Poly1305, Argon2id).
3. "Tescilli (IEEE/IETF/ITU dışı) algoritma?" → **Hayır**.
4. Muafiyet sorusu (ABD EAR Cat. 5 Bölüm 2 muafiyetleri) → ürün birincil işlevi şifreleme olmayan uygulama olduğundan, formda "diğer/muaf" seçeneği varsa onu; yoksa belge gerekmediğini onaylayın. **[DOĞRULANMADI]** Soru metinlerini bu oturumda göremedim (Apple sayfaları metni vermedi). Çıktı tablosunun (Apple, yukarıda) dışında bir belge istenirse durup bana/Apple'a danışın.
5. Fransa'da dağıtım: yukarıdaki satıra göre ya çıkarın ya beyan yükleyin.

**Muhafazakâr olmayan seçenek:** Anahtarı `false` bırakıp Fransa'yı çıkarmak. Hukuki bir ihlal göstermiyorum, ama Apple'ın "standart algoritma" satırıyla çelişir.

### 2.4 Uygulama Gizliliği (App Privacy)

Karar: **"Veri Toplanmıyor" (Data Not Collected)**, izleme (tracking) **Hayır**. Detay `veri-guvenligi.md` "App Store" bölümünde. Doğrulanması gerekenler orada: Privacy Manifest (`PrivacyInfo.xcprivacy`) ve gerekli neden API'leri. Gizlilik politikası URL'si: 1.1'deki adres.

### 2.5 İnceleme notları (App Review Information, İngilizce, yapıştırılabilir)

**Sign-in required:** işaretlemeyin (giriş yok). Contact: hzkucuk@zaferbilgisayar.com.

```
Aşı Takvimi is a free child vaccination reminder and record-keeping app for parents in Türkiye. It follows the 2026 childhood vaccination schedule published by the Turkish Ministry of Health. The app is NOT affiliated with, endorsed by or published on behalf of the Ministry of Health or any government body; the app, its name and its listing say so. It is not a medical device, does not diagnose or treat anything and recommends no drug or dose.

NO LOGIN: there is no account, server, ads, analytics, tracking or in-app purchase. Nothing needs to be signed in. The app does not use the network (no remote content); all data stays on the device.

HOW TO SEE THE FEATURES WITH SAMPLE DATA (English menu names; language: Settings > App language):
1. On first launch tap "Let's start", then "Got it, continue" on the privacy screen. The "Add child" form opens. Enter any name, choose Girl or Boy and a birth date, for example 6 months ago.
2. The next screen, "Have the vaccines so far been given?", counts past doses as given. Untick one or two to see overdue doses. The schedule, upcoming and overdue doses and reminders then appear on Today and on the child's page.
3. Tap a dose and save it as given. After saving you can "Add an after-vaccine note" (fixed safety message: contact a doctor or call 112 for high fever) and "Add a label photo".
4. On the child's page, tabs: "Growth" > "Add measurement" shows the WHO growth chart; "After vaccine" lists the notes; "Vaccine card" > "Scan" opens the document scanner (VisionKit; the camera permission is only used for this).
5. "Report and share" on the child's page > "Vaccine card (PDF)" creates a PDF vaccine card.

IMPORT FROM e-NABIZ (optional): on a child's page, "Import from e-Nabız vaccination card" lets the parent pick the Electronic Vaccine Card PDF they downloaded from Türkiye's e-Nabız health portal. The PDF is read on the device only; a preview is shown and only the rows the parent approves are saved. This feature can be skipped during review.

FAMILY SYNC (optional, no server): Settings > Family sync. Device A taps "Create a family" and shows a 24-character family code (also as a QR code). Device B taps "Join a family" and enters the code. Each device then uses "Send changes" to share an encrypted sync file (XChaCha20-Poly1305, key derived from the family code) through the system share sheet (AirDrop, Messages, WhatsApp, Files); the other device opens the file and the records are merged. It needs two devices and can be skipped.

ENCRYPTED BACKUP: Settings > Back up and restore creates a password-protected file (Argon2id + XChaCha20-Poly1305, standard algorithms from open-source Rust libraries). Source code: https://github.com/hzkucuk/asi-takvimi

ALARMKIT (iOS 26+): the app uses AlarmKit only for an optional "Vaccine day alarm" that the user turns on under Settings > Notifications. The system asks for permission (NSAlarmKitUsageDescription). Alarms are created locally only for vaccination dates entered by the user; the feature is off by default. On earlier iOS versions the app uses standard local notifications.

OTHER: Calendar events are added only through the system event editor (write-only access, user-initiated). The home screen widget shows upcoming/overdue vaccines; when Settings > "Hide content in notifications" is on, it hides child names.

SOURCES (Guideline 1.4.1): Settings > Sources links to the official sources (Ministry of Health schedule and 2026 vaccine card, WHO Child Growth Standards). The same links appear on every vaccine page, in the Guide, in the health notice and under the growth chart.

NO DOSAGE CALCULATION (Guideline 1.4.2): "dose" means one shot of a vaccine in the national schedule, shown on the date the schedule sets. The app calculates no medicine or dosage amount, does not diagnose or treat, and tells parents to follow their family doctor.
```

**Doğrulandı (2026-12-08):** menü adları ve akış koddan (src/lib/locales/en.ts, ekranlar) kontrol edildi ve 8 Aralık'ta App Store Connect'e girildi (2.1.1, Waiting for Review). Eski nottan farklar: ilk açılışta "Add child" yok (Let's start > Got it, continue); geçmiş dozlar varsayılan yapıldı sayıldığı için gecikmiş doz ancak işaret kaldırılınca görünür; tarayıcı (VisionKit) doz ekranında değil, çocuk sayfası "Vaccine card" sekmesinde; menü "Backup" değil "Back up and restore"; alarm Settings > Notifications altında; tek cihazda eşitleme denenemez. Karakter: 3828/4000.

### 2.6 Yönerge 1.4.1 ve 5.1.1 riskleri

| Yönerge | Risk | Uygulama nasıl karşılıyor |
|---|---|---|
| **1.4.1** "doğruluk iddiaları için veri ve yöntem" | Yanlış sağlık verisi | Cihaz sensörüyle ölçüm iddiası yok; büyüme eğrileri DSÖ yayımlanmış verisi; aşı takvimi Bakanlık takvimi, yayımlanan sürüm bildirilir |
| **1.4.1** "doktora danışmayı hatırlatın" | Hatırlatma eksikliği | Aşı sonrası sabit iletisi, mağaza metni "tıbbi tavsiye vermez, aile hekiminize danışın" |
| **1.4.1** tanı/tedavi | Tanı koyan uygulama daha sıkı incelenir | Teşhis, tedavi, ilaç, doz önerisi **yok** (1.4.2 doz hesaplayıcı da yok) |
| **1.4.1** "düzenleyici onay varsa bağlantı" | | Onay yok; tıbbi cihaz iddiası yok, ifade açık |
| **5.1.1(i)** gizlilik politikası | Politika yok ya da eksik | `gizlilik.html` (sürüm 2.1): veri, saklama, silme (çocuğu silmek/uygulamayı kaldırmak), iletişim; URL hem ASC alanında hem uygulama içinde olmalı |
| **5.1.1(ii)** izin/rıza | Kamera, bildirim, takvim, AlarmKit izinleri | Kullanım açıklamaları tr/en/ar; izinler yalnızca kullanıcı eylemiyle istenir |
| **5.1.3(ii)** "kişisel sağlık bilgisini iCloud'da saklamayın" | iCloud kullanımı | Uygulama iCloud'a yazmaz; yedek/eşitleme kullanıcı dosyasıdır **[kod tarafında iCloud/CloudKit entitlement'ı olmadığını doğrulayın]** |
| **5.1.3(i)** sağlık verisinin reklam/veri madenciliği için kullanımı | | Üçüncü tarafa gitmez; reklam yok |
| **4.1(b)/5.2.1** taklit/yanıltıcı | Resmî uygulama sanılma | Ad, simge, görseller Bakanlık logosu taşımaz; açıklamada "resmî değildir" |

Kaynak: [App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/). Not: Yönergeler sayfasının son bölümü (5.2.5 sonrası) bu oturumda okunamadı; resmî kurum temsili ile ilgili ayrı bir madde var mı **[DOĞRULANMADI]**.

### 2.7 Diğer ASC alanları

- Fiyat: Ücretsiz. Telif/Yayıncı: Zafer Software. Destek URL'si: gizlilik politikasıyla aynı Pages sitesinde bir sayfa ya da `https://github.com/hzkucuk/asi-takvimi`; iletişim e-postası hzkucuk@zaferbilgisayar.com.
- Metinler: `docs/magaza/app-store.md`. Ayrıca "Content Rights: Third-party content?" → **Hayır** (DSÖ verisi için kaynak ve lisansı ayrıca doğrulayın).
- Cihazlar: iPhone ve **iPad** (aşağıda).

---

## 3. Gönderim öncesi kontrol listesi (sıralı)

### 3.1 Hazırlık (ikisi için)

1. GitHub Pages'i açın (1.1) → gizlilik URL'sini doğrulayın (HTTP 200).
2. "Tıbbi cihaz değildir, teşhis/tedavi etmez" cümlesini uygulama, politika ve mağaza metnine ekleyin (1.7). Uygulama içeriği değişirse sürüm/derleme yenilenir.
3. Mağaza açıklamasına Bakanlık kaynağının adını/bağlantısını ekleyin (1.6).
4. Ekran görüntülerini ve grafikleri üretin (3.4).

### 3.2 Google Play

1. Hesap açılış tarihini kontrol edin (13 Kasım 2023 sonrası mı?). Sonrasıysa **kapalı test**: ≥12 test kullanıcısı, 14 gün kesintisiz; sonra üretim erişimi başvurusu (1.9).
2. Sağlık beyanı için hesap türü riskini netleştirin (0.1, 1.7).
3. Paket adını (com.zafersoftware.asitakvimi) kaydedin / geliştirici doğrulaması uyarılarını izleyin (1.9).
4. App content sırası: Gizlilik politikası → Reklamlar (Hayır) → Uygulama erişimi → İçerik derecelendirme (1.4) → Hedef kitle 18+ (1.5) → Veri güvenliği (A) → Hükümet (Hayır) → Finansal (Hayır) → Sağlık beyanı (1.7) → Haber (Hayır).
5. Mağaza girdisi: ad, kısa/tam açıklama (tr, en, ar), simge 512×512, **feature graphic 1024×500**, telefon ekran görüntüleri.
6. AAB yükleyin (INTERNET izni kaldırılmış sürüm), sürüm notu, **Release**.

### 3.3 App Store Connect

1. Uygulama kaydı: bundle ID com.zafersoftware.asitakvimi, ad, birincil dil (Türkçe), kategoriler (2.1).
2. Yaş derecelendirmesi (2.2), Uygulama Gizliliği (2.4), gizlilik/destek URL'leri.
3. **Export compliance**: Info.plist anahtarı (2.3) ve Fransa kararı.
4. Mağaza metinleri (tr/en/ar) + ekran görüntüleri + inceleme notu (2.5), varsa demo yok.
5. Widget uzantısı dahil arşiv: yükleyin, TestFlight'ta bir kez deneyin, sonra incelemeye gönderin.

### 3.4 Görsel varlıklar: mevcut durum (sips ile ölçüldü)

| Varlık | Mağaza gerekliliği | Elinizdeki | Eksik mi? |
|---|---|---|---|
| Ekran görüntüleri `docs/kilavuz/gorseller/*.png` (20 adet) | Play telefon: 2-8 adet, her kenar 320-3840 px, 9:16 ya da 16:9. Apple iPhone | Hepsi **390×844 px** (kılavuz görselleri, ~2,16:1) | Play'in alt sınırını geçer ama kalitesi çok düşük; **Apple için kullanılamaz** (en küçük kabul edilen iPhone ölçüsü 1179×2556 ve üstü; 6,9" için 1320×2868). Yeniden çekin |
| iPhone ekran görüntüsü | En az 1 adet, 1-10 adet. Önerim 6,9": **1320×2868** (ya da 1290×2796); Apple sayfası zorunlu sınıfı "Dynamic Island orta (1179×2556 / 1206×2622)" olarak da gösterdi, ve en yüksek çözünürlük küçük boylara ölçeklenir. Konsolda hangisinin zorunlu olduğunu görün | Yok | **Eksik** |
| **iPad ekran görüntüsü** | **Gerekli.** Uygulama iPad'i destekliyor: derlenmiş Info.plist `UIDeviceFamily = [1, 2]` ve iPad yönelimleri var (`project.yml`'deki `TARGETED_DEVICE_FAMILY: "1,2"` widget hedefinde; ana hedef varsayılanı Xcode'da 1,2). 13" iPad: **2064×2752** ya da 2048×2732 (en az 1 adet) | Yok | **Eksik**. Kaçınmak isterseniz iPad desteğini kapatmak kod değişikliğidir (burada yapılmadı) |
| App Store simgesi 1024×1024 | Alfa kanalı olmamalı | `app-icon.png` 1024×1024, **alfa yok**, 450 KB | Tamam |
| Play uygulama simgesi 512×512 | 32 bit PNG, alfalı olabilir, ≤1024 KB | `src-tauri/icons/icon.png` 512×512, alfalı, 124 KB | Tamam |
| **Play feature graphic 1024×500** | JPEG ya da 24 bit PNG, alfa yok | tr, en-US, ar için ayrı görsel (8 Ara 2026 incelemeye gönderildi) | **Tamam** |
| Play tablet ekran görüntüleri | İsteğe bağlı (en az 4 önerilir); kenar 1080-7680 | Yok | İsteğe bağlı |

Kaynaklar: [Play preview assets](https://support.google.com/googleplay/android-developer/answer/9866151), [ASC screenshot specifications](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications).

Ekran görüntüleri çocuğa hitap eden öğeler içermemeli (1.5) ve Bakanlık logosu taşımamalı. Arapça için sağdan sola yerleşimli görüntüler önerilir.

---

## 4. Info.plist notu (tek satır)

`ITSAppUsesNonExemptEncryption` = `false` (sahibinin "muaf" kararı, 4 Aralık 2026). Hem `src-tauri/Info.ios.plist` hem `src-tauri/gen/apple/asi-takvimi_iOS/Info.plist`.

## 5. Sahibinin karar vereceği / açık sorular

1. "Zafer Software" Play hesabı 13 Kasım 2023'ten önce mi sonra mı açıldı? (12 test kullanıcısı / 14 gün)
2. Sağlık beyanı (Medical kategorisi) bireysel hesapla kabul edilir mi? Gerekirse kuruluş hesabı + D-U-N-S? **Yanıtlandı (8 Aralık 2026):** bireysel hesap yetiyor; 2.1 sağlık beyanıyla onaylandı, 2.1.1 yayında.
3. İhracat: `true` (önerilen) mi `false` mı? Fransa'da dağıtım var mı (beyan mı, çıkarmak mı)?
4. iPad ekran görüntüsü üretmek mi yoksa iPad desteğini kapatmak mı?
5. Apple yaş anketinde "tıbbi bilgi" için "Seyrek (13+)" mi "Yok (9+)" mı?
6. Mağaza kategorisi: Health & Fitness mi Medical mi (Play ve Apple için)?
7. İnceleme notundaki menü adlarını ve örnek-veri adımlarını gerçek uygulamadan doğrulayın.

## Alınan kararlar (4 Aralık 2026)

- **Şifreleme (4 Aralık 2026 akşam, güncel):** `ITSAppUsesNonExemptEncryption` = `false`. Sahibinin kararı: "muaf"; şifreleme yalnızca kullanıcının kendi yedek ve eşitleme dosyasını korur, uygulamanın birincil işlevi bilgi güvenliği değildir. Fransa yine dağıtım dışıdır.
- **Cihaz:** Uygulama yalnızca iPhone için (`TARGETED_DEVICE_FAMILY = 1`). iPad ekran görüntüsü gerekmez; iPad'de iPhone uygulaması olarak çalışır.
- **Tıbbi cihaz uyarısı:** "Tıbbi cihaz değildir; teşhis ya da tedavi amacı taşımaz" cümlesi uygulamanın sağlık uyarısı ekranına (tr/en/ar), gizlilik politikasına ve mağaza açıklamalarına eklendi.
- **Bakanlık kaynağı:** Mağaza açıklamalarına kaynak bağlantısı eklendi (https://asi.saglik.gov.tr).
- **Play veri güvenliği:** Seçenek A. **App Store:** "Veri Toplanmıyor".
- **Arapça ad:** "Aşı Takvimi".
- **Fransa:** Dağıtılmayacak. App Store'da ülke listesinden Fransa çıkarılır; Fransa şifreleme beyanı gerekmez.
- **Play kapalı test:** Gerekmez. Hesap 13 Kasım 2023'ten önce açıldı ve bu, var olan uygulamanın güncellemesi.
- **Kurumsal hesap / D-U-N-S:** Yok. Var olan uygulama bireysel hesapla güncellendi; 2.1 sağlık beyanıyla onaylandı, 2.1.1 8 Aralık 2026'da yayına çıktı. Play desteğine soru gönderilmesine gerek kalmadı.

### Play desteğine gönderilecek soru (taslak, gönderilmedi: gerek kalmadı, 8 Aralık 2026)

> Merhaba. "Aşı Takvimi" (com.zafersoftware.asitakvimi) uygulamam bireysel geliştirici hesabımda yıllardır yayında. 2.1 sürümüyle güncelliyorum. Uygulama, ebeveynlerin çocuklarının aşı tarihlerini Sağlık Bakanlığı takvimine göre telefonda takip ettiği ücretsiz, reklamsız ve çevrimdışı bir hatırlatma aracı. Tıbbi cihaz değil, teşhis ya da tedavi sunmuyor, veri toplamıyor ve resmî bir kurumla bağlantısı yok. Sağlık uygulamaları beyanında "Medical > Disease Prevention and Public Health" kategorisini seçeceğim. Bu güncelleme için kuruluş hesabı ya da D-U-N-S numarası gerekiyor mu, yoksa bireysel hesabımla yayınlamaya devam edebilir miyim? Teşekkürler.
