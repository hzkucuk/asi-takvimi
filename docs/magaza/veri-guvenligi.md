# Veri güvenliği ve gizlilik beyanı önerileri

Bu belge Google Play "Veri güvenliği" ve App Store "Uygulama Gizliliği" (beslenme etiketi) formları için **öneridir**; formu dolduran kişi hesap sahibidir. Dayanak: `docs/gizlilik.html` (sürüm 2.1) ve kod/manifest. Politikayla form birbirini tutmalıdır.

## Dayanak olgular

- Geliştirici sunucusu, hesap, reklam, analitik, çökme raporlama yok. Hiçbir veri geliştiriciye gitmez.
- Android yayın manifestinde `INTERNET` yok (`tools:node="remove"`). Birleşik manifestte yalnızca `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `WAKE_LOCK` ve AndroidX'in uygulamaya özel dahili izni var.
- Fotoğraflar telefonda saklanır. iPhone'da tarama VisionKit ile cihazda. Android'de tarama Google ML Kit Belge Tarayıcı ile (`play-services-mlkit-document-scanner:16.0.0`), Google Play hizmetleri üzerinden.
- Aile eşitlemesi isteğe bağlı: uçtan uca şifreli dosya, kullanıcının seçtiği uygulamayla gider; geliştirici ne dosyayı ne kodu görür.
- Yedek, PDF kart, rapor: kullanıcının başlattığı paylaşımlar.

## Google Play: Veri güvenliği

### Bulduklarım (kaynaklı)

1. **Play'in "toplama" tanımı** cihazdan dışarı veri iletmektir; yalnızca cihazda işlenen veri toplama sayılmaz. SDK/kitaplıkların cihazdan dışarı ilettiği veri de forma yansıtılmalıdır; SDK sağlayıcısının yayımladığı veri güvenliği bilgisine bakılması önerilir. Uçtan uca şifreli ve gönderen/alıcı dışında kimsenin okuyamadığı aktarım ile kullanıcının kendi eylemiyle üçüncü tarafa yaptığı aktarım "paylaşma" beyanından muaftır.
   Kaynak: [Play Console Yardım, Veri güvenliği bölümü](https://support.google.com/googleplay/android-developer/answer/10787469)
2. **Bu sayfa Google Play hizmetlerini ya da Google'ın kendi SDK'larını adıyla anmıyor.** Play hizmetleri üzerinden gelen ML Kit için ayrı, açık bir kural bulamadım.
3. **ML Kit'in kendi açıklaması:** ML Kit Android SDK'ları cihaz bilgisi, uygulama bilgisi, cihaz ya da diğer tanımlayıcılar, performans ölçümleri, API yapılandırması, girdi/çıktı boyutu, sürüm, olay türü ve hata kodları toplar; veri aktarımda HTTPS ile şifrelenir ve üçüncü taraflara aktarılmaz. Sayfa "Veri güvenliği formuna nasıl yanıt vereceğinize yalnızca sizin karar vereceğinizi" söyler. Belge Tarayıcı bu listede ayrıca anılmıyor (son güncelleme 14 Mayıs 2025).
   Kaynak: [ML Kit Android veri açıklaması](https://developers.google.com/ml-kit/android-data-disclosure)
4. **ML Kit koşulları:** "ML Kit API'leri API'lerin performansı ve kullanımı hakkında ölçümleri Google'a gönderir"; Google bunu performans ölçmek, hata ayıklamak, API'leri iyileştirmek ve kötüye kullanımı saptamak için kullanır; "uygulamanızın kullanıcılarını Google'ın bu ölçüm verisini işlemesi konusunda bilgilendirmekten siz sorumlusunuz."
   Kaynak: [ML Kit koşulları](https://developers.google.com/ml-kit/terms)
5. **Belge Tarayıcı sayfası:** modeller, tarama mantığı ve arayüz Google Play hizmetleri tarafından dinamik olarak indirilir. Görüntülerin cihazdan çıkıp çıkmadığına ilişkin bir ifade yok; gizlilik bölümü de yok. Dolayısıyla "tamamen cihazda" demedim, politikada da demedim.
   Kaynak: [ML Kit Belge Tarayıcı, Android](https://developers.google.com/ml-kit/vision/doc-scanner/android)

**Bulamadığım:** diğer uygulamaların ML Kit'in Play hizmetleri tabanlı API'lerini Veri güvenliği formunda nasıl beyan ettiğine dair güvenilir, doğrulanabilir bir kaynak. Bu konuda uydurma "yaygın uygulama" iddiası yazmıyorum.

### Önerilen yanıtlar

Karar gerektiren tek nokta ML Kit ölçüm verisidir (aşağıda "Sahibinin karar vereceği"). İki seçenek:

**Seçenek A (seçildi, 4 Aralık 2026):** ML Kit ölçümlerini beyan et.

| Soru | Yanıt |
|---|---|
| Uygulama kullanıcı verisi topluyor ya da paylaşıyor mu? | Evet (yalnızca aşağıdaki tanılama verisi için) |
| Toplanan veri türleri | Uygulama bilgileri ve performansı: **Tanılama** (performans ölçümleri, hata kodları). Cihaz veya diğer kimlikler: **Cihaz ya da diğer kimlikler** |
| Konum, kişisel bilgiler, finansal bilgiler, **sağlık ve fitness**, mesajlar, **fotoğraf ve videolar**, kişiler, takvim, ses, dosyalar, uygulama etkinliği, web gezinmesi | **Toplanmıyor.** Sağlık, fotoğraf ve dosya verisi yalnızca cihazda; geliştiriciye ya da Google'a gitmez |
| Paylaşılıyor mu? | Hayır (Google, hizmet sağlayıcı olarak kendi API'sini çalıştırıyor; geliştirici üçüncü bir tarafa veri vermiyor). Bu ayrım sahibinin kararıdır |
| Amaç | Uygulama işlevselliği, Analitik (ML Kit'in kendi amaçları) |
| Geçici (ephemeral) işleme | Hayır |
| Kullanıcı bu veriyi kapatabilir mi (isteğe bağlı mı)? | Hayır; Android'de belge tarayıcıyı kullanmak dışında kapatılamaz. Fotoğraf eklemek isteğe bağlıdır, yani tarayıcıyı hiç açmayabilir |
| Aktarımda şifreleme | Evet (Google ML Kit için HTTPS diyor) |
| Veri silme isteği yolu | Geliştiricide silinecek veri yok; uygulamayı kaldırmak yerel veriyi siler |
| Bağımsız güvenlik incelemesi | Hayır |

**Seçenek B (en kısa):** "Kullanıcı verisi toplamıyor ya da paylaşmıyor." Gerekçe: geliştirici hiçbir şey almaz; ML Kit'in ölçümlerini Google Play hizmetleri, uygulama değil, gönderir ve uygulama `INTERNET` izni bile istemez. Risk: Play, SDK'lar aracılığıyla iletilen veriyi forma yansıtmanızı ister; ML Kit ölçümlerinin bu kapsama girip girmediği Google'ın yazdığı bir yerde açık değil. Politika metninde zaten ML Kit ölçümlerinden söz edildiği için B seçilirse form ile politika arasında gerilim doğar.

### Diğer Play beyanları (doğrulamadım, hesap sahibi kontrol etsin)

- **Hedef kitle:** ebeveynler/yetişkinler. Çocuklara yönelik uygulama (Aileler politikası) olarak işaretlenmemeli.
- **Sağlık uygulamaları beyanı:** uygulama sağlık verisi (aşı, büyüme) ile ilgili olduğundan Play Console'daki "Sağlık uygulamaları" ve kategori beyanları sorulabilir. Tıbbi cihaz ya da teşhis iddiası yoktur; metinler bunu açıkça söylüyor.
- **Gizlilik politikası URL'si:** `docs/gizlilik.html` yayımlandığı adres.
- **Reklam kimliği beyanı:** Hayır (reklam kimliği kullanılmıyor).

## App Store: Uygulama Gizliliği ("beslenme etiketi")

**Önerilen yanıt: "Veri Toplanmıyor" (Data Not Collected)**, hiçbir veri türü işaretlenmeden. İzleme (tracking): Hayır.

Gerekçe:

- Apple'ın tanımında "toplama", verinin cihazdan dışarı, geliştiricinin ya da ortaklarının erişimine aktarılmasıdır (kendi bilgimden; bu oturumda Apple sayfasını doğrulamadım, form sırasında Apple'ın güncel tanımına bakın).
- iPhone'da tarama VisionKit ile cihazdadır; ML Kit iPhone sürümünde kullanılmıyor, yani Google ölçümü sorunu yalnızca Android'e özgüdür.
- Siri/Kestirmeler: sorgular Apple tarafından işlenir; geliştirici veri almaz.
- Aile eşitlemesi, yedek, PDF: kullanıcı eylemiyle, kullanıcının seçtiği uygulamayla; geliştirici erişimi yok.
- Kamera erişimi `NSCameraUsageDescription` ile (tr/en/ar yerelleştirilmiş) yalnızca tarama için istenir.

Sahibinin kontrol edeceği: Apple'ın "Privacy Manifest" ve gerekli neden API'leri bildirimi (`PrivacyInfo.xcprivacy`) derlemede doğru mu; kod tarafına dokunmadım, doğrulamadım.

## Sahibinin karar vereceği

1. **Play'de A mı B mi?** Karar: A (4 Aralık 2026). Önerim de A idi. Çünkü bulabildiğim tek resmî ifade, ML Kit'in cihaz/uygulama bilgisi ve tanımlayıcı gönderdiği ve beyan kararının geliştiriciye ait olduğu yönünde; politika da bunu açıkça söylüyor. Play İnceleme ekibinin tutumunu bilmiyorum.
2. **"Paylaşılıyor mu" sorusunda** Google'ı hizmet sağlayıcı saymak sizin yorumunuz.
3. **Mağaza metni:** "İnternet yok" ve "geliştirici hiçbir veri almaz" ifadeleri doğru. "Tamamen çevrimdışı çalışır" Android'de ilk taramada Play hizmetlerinin modeli indirmesi gerekebileceğinden (Google sayfası: modeller dinamik indirilir) ayrıca bir not gerektirebilir; metinde yalnızca "internet olmadan çalışır" dedim, ilk Android taramasını gerçek cihazda çevrimdışı deneyin.
4. **Politika sürümü:** `docs/gizlilik.html` yayımlanınca Play ve App Store'daki adres aynı kalmalı.

## Alınan kararlar (4 Aralık 2026)

- Play veri güvenliği: Seçenek A, yani ML Kit ölçümleri beyan edilir, paylaşılmıyor denir.
- App Store: "Veri Toplanmıyor", izleme yok.
- Arapça uygulama adı: "Aşı Takvimi" olarak kalır.
