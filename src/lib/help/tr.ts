// Yardım içeriği, Türkçe (anahtar kaynağı). en.ts ve ar.ts konu ve ipucu kimliklerini buradan türetir:
// eksik ya da fazla bir konu tür hatasıdır. Vurgu: **kalın**. HTML yok.
// Düğme ve ekran adları locales/tr.ts içindeki arayüz metinleriyle birebir aynıdır.
import type { HelpPack } from "./types";

const tr = {
  ui: {
    title: "Yardım",
    searchLabel: "Yardımda ara",
    searchPh: "Konu ara, örn. yedek, WhatsApp",
    noResult: "“{q}” için sonuç bulunamadı. Başka bir sözcük deneyin.",
    topicCount: "{count} konu",
    stepsHeading: "Adım adım",
    scenarioHeading: "Örnek senaryo",
    tipLabel: "İpucu",
    relatedHeading: "İlgili konular",
    hintDismiss: "Anladım",
    hintMore: "Nasıl yapılır?",
    disclaimer: "Aşı Takvimi bir hatırlatma aracıdır; tıbbi tavsiye vermez. Sağlıkla ilgili her konuda aile hekiminize danışın.",
    back: "Konulara dön",
  },

  sections: {
    baslarken: "Başlarken",
    asilar: "Aşılar",
    hatirlatmalar: "Hatırlatmalar",
    paylasim: "Paylaşım ve rapor",
    aile: "Aile eşitlemesi",
    fotograf: "Fotoğraf ve büyüme",
    yedek: "Yedek ve gizlilik",
    sorun: "Sorun giderme",
  },

  topics: {
    "ilk-cocuk": {
      title: "Çocuk ekleme ve aşı takvimi",
      summary: "Adı ve doğum tarihini girin; Sağlık Bakanlığı'nın 2026 takvimi saniyeler içinde hazır olur.",
      steps: [
        "Alttaki menüden **Çocuklar**'a, oradan **+ Çocuk ekle**'ye dokunun. İlk açılışta Bugün ekranından da aynı yere ulaşırsınız.",
        "**Adı** ve **Doğum tarihi** alanlarını doldurun. İsterseniz bir portre seçin ya da sonradan fotoğraf ekleyin.",
        "**Cinsiyet** alanında **Kız** ya da **Erkek**'i seçin. Büyüme eğrileri de buna göre çizilir.",
        "Varsa **Doktoru / aile hekimi** alanından kişiyi seçin. Henüz kayıtlı değilse **Yeni doktor ekle**'ye dokunabilirsiniz.",
        "**Takvimi oluştur**'a dokunun. Bakanlığın güncel takvimine göre bütün aşı tarihleri otomatik hesaplanır.",
        "Çocuk daha önce aşı olduysa sıradaki ekranda **Bugüne kadarki aşılar yapıldı mı?** sorusu çıkar. Geçmişteki aşılar yapıldı sayılır; yapılmayanların işaretini kaldırmanız yeterlidir.",
        "Son olarak hatırlatma izni istenir. **Evet, hatırlat**'a dokunursanız zamanı gelen aşılar için telefonunuz size haber verir.",
      ],
      scenarios: [
        {
          title: "Defne 6 aylık, aşı kartı elde",
          text: [
            "Ayşe ve Murat'ın kızı Defne 6 aylık. Ayşe uygulamayı ilk kez açıyor, **Çocuk ekle**'ye dokunup “Defne” yazıyor ve doğum tarihini seçiyor.",
            "**Takvimi oluştur**'dan sonra uygulama Defne'nin geçmişte kalan aşılarını soruyor. Ayşe aşı kartına bakıp hepsinin yapıldığını görüyor ve listeyi olduğu gibi onaylıyor. Karttaki bir aşının eksik olduğunu fark etseydi yalnızca onun işaretini kaldıracaktı.",
            "Bugün ekranında artık Defne'nin sıradaki aşısı ve kalan gün sayısı görünüyor.",
          ],
        },
        {
          title: "İki kardeş tek telefonda",
          text: [
            "Elif'in iki çocuğu var: Mert ve Ada. Elif önce Mert'i, sonra **Çocuklar** ekranından **+ Çocuk ekle** ile Ada'yı ekliyor. Bugün ekranında iki çocuk arasında geçiş yapabiliyor; her çocuğun kendi halkası ve takvimi var.",
          ],
        },
      ],
      tips: [
        "Doğum tarihini sonradan düzeltirseniz yapılmamış aşıların tarihleri yeniden hesaplanır; yapılmış aşılara dokunulmaz.",
        "Emin olmadığınız bir aşı için aşı kartına ya da e-Nabız'daki aşı listesine bakın.",
      ],
    },

    "bugun-halka": {
      title: "Bugün ekranı ve halka",
      summary: "Halkadaki renkler yapılan, sıradaki ve geciken aşı dönemlerini bir bakışta gösterir.",
      steps: [
        "Alttaki menüden **Bugün**'e dokunun. Ortadaki nazar boncuğunun gözbebeğinde çocuğunuz görünür.",
        "Boncuğun çevresindeki halkanın her dilimi bir aşı dönemidir: **beyaz** dilim yapıldı, **pirinç** boncuklar sıradaki aşıyı, **mercan** dilim geciken aşıyı gösterir.",
        "Boncuğun altında sıradaki aşının adı ve kaç gün kaldığı yazar. Aşı yapıldıysa **Yapıldı**'ya, randevu aldıysanız **Randevu tarihi gir**'e dokunun.",
        "Gecikmiş bir aşı varsa altında ayrı bir uyarı kartı çıkar. Karttaki aşıyı yine buradan kaydedebilirsiniz.",
        "**Yaklaşan** başlığı altında önümüzdeki aylardaki aşılar sıralanır.",
        "Birden fazla çocuk varsa çocuk seçiciyle diğer çocuğa geçin. Boncuğa dokunmak o çocuğun tam çizelgesini açar.",
      ],
      scenarios: [
        {
          title: "Sabah bildirimi geldi",
          text: [
            "Murat işe giderken Defne için aşı günü bildirimini görüyor. Uygulamayı açtığında halkada pirinç boncukların Defne'nin sıradaki aşısını gösterdiğini, geri kalan dilimlerin beyaz olduğunu görüyor. Hiç mercan dilim yok: geciken aşı da yok.",
            "Akşam aşı yapılınca aynı ekrandan **Yapıldı**'ya dokunacak.",
          ],
        },
        {
          title: "Bir aşı gecikmiş",
          text: [
            "Ali'nin ailesi bir randevuyu kaçırmış. Bugün ekranında halkanın bir dilimi mercana dönmüş ve altında kaç gün geciktiğini yazan bir kart var. Bu bir suçlama değil; yalnızca “şu aşı hâlâ bekliyor” demektir. Aile hekimiyle yeni bir randevu alıp **Randevu tarihi gir**'e yazmak yeterli.",
          ],
        },
      ],
      tips: ["Renkler yalnızca anlam taşır: pirinç “sıradaki”, mercan “geciken”. İkisi birlikte görünüyorsa hem sıradaki hem geciken aşı vardır."],
    },

    "asi-kaydet": {
      title: "Aşıyı kaydetme, erteleme, atlama",
      summary: "Aşı yapılınca tarih, yer ve seri numarasıyla kaydedin; yapılamadıysa yeni randevu girin ya da “yapılmayacak” deyin.",
      steps: [
        "Bugün ekranında **Yapıldı**'ya ya da çocuğun çizelgesinde (**Çocuklar** › çocuğun adı › **Aşılar**) ilgili aşıya dokunun. **Aşı kaydı** sayfası açılır.",
        "**Durum** olarak **Yapıldı**, **Ertelendi** ya da **Yapılmayacak**'tan birini seçin.",
        "**Yapıldı** için **Ne zaman yapıldı?** sorusuna Bugün, Dün ya da **Başka tarih…** ile yanıt verin. Aynı ziyarette birden fazla aşı yapıldıysa **Aynı ziyarette yapılanlar** listesinden hepsini işaretleyin.",
        "İsterseniz **Detay ekle (isteğe bağlı)**'ya dokunup **Nerede yapıldı**, **Seri / lot no** ve not alanlarını doldurun. Birden fazla aşı seçiliyken seri no girilmez.",
        "**Ertelendi** için **Yeni randevu tarihi**'ni seçin (1 hafta sonra, 2 hafta sonra ya da **Tarih seç…**) ve **Yeni tarihi kaydet**'e dokunun. Uygulama yeni randevuyu telefonunuzun takvimine eklemeyi de önerir.",
        "**Yapılmayacak** için, doktorunuzun kararıysa nedenini not düşebilirsiniz; sonra **Kaydet**'e dokunun.",
        "Yanlış kaydettiyseniz aynı sayfada **Kaydı geri al**'a dokunun.",
      ],
      scenarios: [
        {
          title: "Aşı yapıldı, seri numarası kartta",
          text: [
            "Defne bugün aile sağlığı merkezinde iki aşı oldu. Ayşe **Yapıldı**'ya dokunuyor, tarih olarak Bugün'ü seçiyor ve ikinci aşıyı da **Aynı ziyarette yapılanlar** listesinden işaretliyor. “2 aşıyı yapıldı olarak kaydet” düğmesi ikisini birlikte kaydediyor.",
            "Ayşe seri numarasını da yazmak istiyor; bunun için her aşıyı ayrı ayrı kaydediyor, çünkü birden fazla aşı seçiliyken seri no girilmez. **Detay ekle**'den merkezin adını ve aşı kartındaki etiketten numarayı yazıyor.",
          ],
        },
        {
          title: "Çocuk hasta, randevu ertelendi",
          text: [
            "Mert'in aşı günü nezle oldu; aile hekimi aşıyı bir hafta sonraya aldı. Elif **Ertelendi**'yi seçip **1 hafta sonra**'ya dokunuyor, **Yeni tarihi kaydet** diyor. Uygulama yeni tarihte yine hatırlatacak.",
          ],
        },
        {
          title: "Doktor aşıyı yapmama kararı verdi",
          text: [
            "Doktor bir aşının yapılmamasını söylediyse ebeveyn **Yapılmayacak**'ı seçip notuna “doktor önerdi” yazabilir. Bu karar doktorundur; uygulama yalnızca kaydı tutar.",
          ],
        },
      ],
      tips: [
        "Yapıldı tarihi gelecekte ya da doğum tarihinden önce olamaz; uygulama sizi uyarır.",
        "Aşı sonrası ateş ya da belirti gördüyseniz kayıttan sonra çıkan öneriden **Aşı sonrası takip ekle**'yi kullanabilirsiniz.",
      ],
    },

    telafi: {
      title: "Geç yapılan doz ve sonraki doz tarihi",
      summary: "Bir doz geç yapılırsa aynı aşının sonraki dozları en kısa aralığa göre kayabilir.",
      steps: [
        "Geciken dozu **Yapıldı** olarak, gerçekte yapıldığı tarihle kaydedin.",
        "Çizelgede aynı aşının sonraki dozlarına bakın. Tarihi kayanların altında “Önceki doz geç yapıldığı için en erken bu tarihte yapılabilir.” notu görünür.",
        "O tarih, dozun **en erken** yapılabileceği gündür; daha erken yapılması beklenmez.",
        "Yeni tarihi aile hekiminizle kontrol edin ve randevuyu ona göre alın. Hatırlatmalar yeni tarihe göre kurulur.",
      ],
      scenarios: [
        {
          title: "Altılı karma iki hafta gecikti",
          text: [
            "Defne'nin ailesi bir randevuyu kaçırdı; doz iki hafta geç yapıldı. Ayşe bunu gerçek tarihle kaydedince sonraki dozun altında “Önceki doz geç yapıldığı için en erken bu tarihte yapılabilir.” yazısını görüyor.",
            "Eski tarih artık geçerli değil: her dozun önceki dozdan sonra en az belirli bir süre geçmesi gerekiyor ve uygulama bunu hesaba katıyor. Ayşe yeni tarihi aile hekimine soruyor ve randevusunu o güne alıyor.",
          ],
        },
      ],
      tips: ["Yalnızca ilgili aşının sonraki dozları etkilenir; takvimin tamamı kaymaz. Ne yapılacağına aile hekiminiz karar verir."],
    },

    "ozel-asi": {
      title: "Program dışı aşılar (rotavirüs, menenjit, grip…)",
      summary: "Ücretsiz takvimde olmayan ama doktorunuzun önerdiği aşıları kendi takviminize ekleyin.",
      steps: [
        "Çocuğun çizelgesinde en alttaki **Özel aşı ekle (rota, menenjit, grip…)**'ye dokunun.",
        "**Hangi aşı?** listesinden bir öneri seçin ya da **Aşının adı** alanına kendiniz yazın.",
        "**Doz sayısı**, **Dozlar arası** süre ve **İlk doz tarihi**'ni doktorunuzun söylediği gibi girin. **Oluşacak tarihler** altında önizleme görürsünüz.",
        "**Takvime ekle**'ye dokunun. Aşılar çizelgede **Özel aşılar** başlığı altında görünür.",
        "Bu aşıları da diğerleri gibi kaydedebilir, erteleyebilir ve raporda paylaşabilirsiniz.",
      ],
      scenarios: [
        {
          title: "Doktor rotavirüs aşısı önerdi",
          text: [
            "Çocuk doktoru Can ve Selin'e bebekleri Mert için rotavirüs aşısını önerdi ve dozların tarihlerini söyledi. Selin **Özel aşı ekle**'ye giriyor, Rotavirüs'ü seçiyor, doz sayısını ve ilk doz tarihini doktorun söylediği gibi yazıyor ve **Takvime ekle**'ye dokunuyor.",
            "Uygulama bu aşılar için kendi takvimini önermez; yalnızca sizin girdiğiniz tarihleri hatırlatır.",
          ],
        },
      ],
      tips: [
        "Özel aşı tarihleri sizin girdiğiniz gibidir; Bakanlık takvimi güncellendiğinde değişmez.",
        "Her yıl Ekim'de grip aşısı hatırlatması için **Hatırlatmalar: bildirim, alarm, takvim, grip** konusuna bakın.",
      ],
    },

    "enabiz-aktar": {
      title: "e-Nabız aşı kartından aktarma",
      summary: "e-Nabız'dan indirdiğiniz aşı kartı PDF'ini seçin; yapılmış aşılar tek tek yazmadan kaydedilir.",
      steps: [
        "e-Nabız'da çocuğunuzun Aşı Takvimi sayfasını açın ve Elektronik Aşı Kartı'nı PDF olarak indirin.",
        "Uygulamada **Çocuklar** › çocuğun adı › **Aşılar** listesinin sonundaki **e-Nabız aşı kartından aktar**'a dokunun. Çocuğu yeni eklediyseniz aynı seçenek **Bugüne kadarki aşılar yapıldı mı?** ekranında da var.",
        "**PDF seç**'e dokunup indirdiğiniz dosyayı seçin. Dosya yalnızca telefonunuzda okunur, hiçbir yere gönderilmez.",
        "Önizlemede aşılar gruplanır: **Yapıldı olarak işaretlenecek**, **Özel aşı olarak eklenecek**, **Başka bir tarihle kayıtlı** ve **Zaten kayıtlı**. İstemediğiniz satırın işaretini kaldırın.",
        "Karttaki doğum tarihi çocuğunuzunkiyle aynı değilse uyarı çıkar: başka bir çocuğun kartını seçmiş olabilirsiniz.",
        "**Aktar**'a dokunun. Aşılar karttaki tarihlerle kaydedilir, notlarına “e-Nabız aşı kartından aktarıldı.” yazılır.",
      ],
      scenarios: [
        {
          title: "Eski takvimle aşılanmış büyük çocuk",
          text: [
            "Emir 2013 doğumlu. O yıllarda takvim farklıydı: beşli karma aşı, üç doz Hepatit B, dört doz zatürre aşısı. Babası e-Nabız'dan kartı indirip uygulamaya veriyor.",
            "Önizlemede beşli karma dozları bugünkü takvimdeki karma aşı satırlarına eşleniyor. 2. ve 3. Hepatit B dozunun bugünkü takvimde karşılığı olmadığı için **Özel aşı olarak eklenecek** başlığında görünüyor. Babası hepsini onaylıyor; Emir'in geçmişi saniyeler içinde tamamlanıyor.",
            "Kartta Td aşısı “!” işaretiyle bekliyor görünüyor. Uygulama onu aktarmıyor, çünkü takvimde zaten var ve zamanı gelince hatırlatacak.",
          ],
        },
        {
          title: "Bir tarih farklı kaydedilmiş",
          text: [
            "Zeynep, kızının KKK aşısını aşı günü uygulamaya bir gün sonrasının tarihiyle kaydetmiş. Kartı aktarırken bu satır **Başka bir tarihle kayıtlı** başlığında, işaretsiz olarak geliyor. Zeynep e-Nabız'daki tarihin doğru olduğunu düşünüyor ve satırı işaretleyerek kaydı düzeltiyor.",
          ],
        },
      ],
      tips: [
        "Aynı kartı ikinci kez aktarmak kayıtları çoğaltmaz; daha önce aktarılanlar **Zaten kayıtlı** görünür.",
        "Uygulama belgeyi doğrulamaz, yalnızca PDF'teki yazıyı okur. Kartın fotoğrafı ya da ekran görüntüsü okunmaz; e-Nabız'dan indirilen PDF'i seçin.",
      ],
    },

    "takvim-guncelleme": {
      title: "Bakanlık takvimi değişirse",
      summary: "Takvim değiştiğinde uygulama güncellemesi mevcut çocukları uyarlar; yapılmış dozlara hiç dokunmaz.",
      steps: [
        "Bakanlık takvimi değiştirdiğinde bu, uygulama güncellemesiyle gelir. Uygulamayı mağazadan güncellemeniz yeterlidir.",
        "Güncellemeden sonra Bugün ekranında **Aşı takvimi güncellendi** kartı çıkar. **Ayrıntıları gör**'e dokunun.",
        "Özette **Eklenen aşılar**, **Tarihi değişen aşılar** ve varsa **Güncel takvimde olmayan aşılar** listelenir.",
        "Yapılmış dozlar asla değiştirilmez ya da silinmez. Güncel takvimde olmayan aşıların kaydı korunur, yalnızca not düşülür.",
        "Özetteki uyarıyı okuyun: yeni tarihler için **Aile hekiminize danışın**. Okuyunca **Anladım, kapat**'a dokunun.",
      ],
      scenarios: [
        {
          title: "Güncelleme sonrası küçük bir kart",
          text: [
            "Murat uygulamayı güncelledikten sonra Bugün ekranında yeni bir kart görüyor. Özet, Defne'nin bir aşısının tarihinin kaydığını söylüyor. Yapılmış hiçbir doz değişmemiş. Murat özeti okuyor, kartı kapatıyor ve bir sonraki aile hekimi ziyaretinde yeni tarihi soruyor.",
          ],
        },
      ],
      tips: ["Takvim sürümünü **Ayarlar** › **Hakkında** altında **Aşı takvimi sürümü** satırında görebilirsiniz."],
    },

    bildirimler: {
      title: "Hatırlatmalar: bildirim, alarm, takvim, grip",
      summary: "Aşı günü ve öncesinde bildirim, isteğe bağlı alarm, telefon takvimine ekleme ve her Ekim'de grip hatırlatması.",
      steps: [
        "**Ayarlar** › **Bildirimler**'e girin. İzin kapalıysa **İzin ver**'e (ya da Bugün'deki **Hatırlatmaları aç**'a) dokunun.",
        "**Kaç gün önce hatırlatalım?** için Yalnızca aşı günü, 1 gün, 3 gün ya da 1 hafta önce seçeneklerinden birini seçin. **Bildirim saati**'ni de belirleyin.",
        "**Gecikmede tekrar** ile geciken aşı için nazik bir hatırlatma sıklığı seçin (3 günde bir, haftada bir ya da kapalı).",
        "iPhone'da (iOS 26 ve üzeri) **Aşı günü alarmı** ile aşı sabahı sessiz modda bile çalan bir alarm kurabilirsiniz. Alarm izni verilmediyse iPhone'da Ayarlar > Aşı Takvimi bölümünden izin verin.",
        "Yeni bir randevu girdiğinizde çıkan öneriden ya da **Takvime ekle** düğmesinden aşıyı telefonunuzun takvimine de ekleyebilirsiniz.",
        "**Her yıl Ekim'de grip aşısı hatırlatması** seçeneğini açarsanız 6 aylıktan büyük çocuklar için her Ekim'de bir hatırlatma gelir.",
        "Kilit ekranında aşı adının görünmesini istemiyorsanız **Ayarlar**'da **Bildirimde içeriği gizle**'yi açın.",
      ],
      scenarios: [
        {
          title: "Unutkan bir sabah için üç katman",
          text: [
            "Kemal, Ali'nin aşı gününü kaçırmaktan çekiniyor. Bildirimi 3 gün önce olarak ayarlıyor, bildirim saatini 09:00 yapıyor ve iPhone'unda aşı günü alarmını açıyor. Böylece hem üç gün önceden hem aşı sabahı haber alıyor; alarm telefon sessizdeyken bile çalıyor.",
          ],
        },
        {
          title: "Ekim geldi",
          text: [
            "Zeynep grip aşısı hatırlatmasını açmıştı. Ekim'de telefonuna bir bildirim geliyor. Aşının yapılıp yapılmayacağı doktorun kararı: Zeynep aile hekimine soruyor ve yaptırırsa **Özel aşı ekle**'den kaydediyor.",
          ],
        },
      ],
      tips: ["Telefonunuz hatırlatmaları sessizce engelliyorsa **Bildirim gelmiyor** konusuna bakın."],
    },

    kisayollar: {
      title: "Widget, sesli komut ve dil",
      summary: "Ana ekran widget'ı, Siri ve Android kısayolları ve üç dil seçeneği.",
      steps: [
        "Ana ekranınıza Aşı Takvimi widget'ını ekleyin: boş bir yere uzun basın, widget listesinden Aşı Takvimi'ni seçin. Widget sıradaki aşıyı ya da gecikmeyi gösterir; dokununca Bugün ekranı açılır.",
        "iPhone'da Siri'ye uygulamanın adıyla seslenin: “Aşı Takvimi sıradaki aşı” ya da “Aşı Takvimi ile Defne için sıradaki aşı”. Siri çocuğun adını ve sıradaki aşıyı söyler.",
        "Android'de uygulama simgesine uzun basın; **Sıradaki aşı** ve **Aşı kaydet** kısayolları çıkar. Sesli asistanınıza (Gemini ya da Google Asistan) “Aşı Takvimi’ni aç” diyerek de uygulamayı açabilirsiniz. Hangi asistanın kullanılacağı telefonun ayarlarında, **Varsayılan uygulamalar** altında **Dijital asistan** bölümünden seçilir.",
        "Sesli komut hiçbir şeyi kendiliğinden kaydetmez: “Aşı kaydet” yalnızca kayıt sayfasını açar, kaydetmek için **Kaydet**'e siz dokunursunuz.",
        "Dili değiştirmek için **Ayarlar**'da **Uygulama dili**'ni açın ve Sistem, Türkçe, English ya da العربية'yi seçin. Arapçada ekran sağdan sola akar.",
      ],
      scenarios: [
        {
          title: "Elleri dolu bir ebeveyn",
          text: [
            "Murat bebeği kucağında tutarken “Siri, Aşı Takvimi sıradaki aşı” diyor ve Siri Defne'nin sıradaki aşısını söylüyor. Telefona dokunmasına gerek kalmıyor.",
          ],
        },
        {
          title: "Dil değişikliği",
          text: [
            "Defne'nin Arapça konuşan babaannesi Amira uygulamayı kendi dilinde kullanmak istiyor. **Ayarlar**'dan **Uygulama dili**'ni العربية yapıyor. Aşı adları Türkçe özgün biçimde, yanında kısa Arapça açıklamayla kalıyor; böylece aşı kartıyla ve sağlıkçının söylediğiyle eşleştirmesi kolay.",
          ],
        },
      ],
      tips: ["Sesli asistan kullanırsanız söyledikleriniz Apple'a ya da Google'a iletilir. Uygulama asistana yalnızca çocuk adını ve sıradaki aşıyı verir."],
    },

    rapor: {
      title: "Rapor, aşı kartı ve doktora gönderme",
      summary: "Aşı geçmişini WhatsApp, e-posta, SMS ya da PDF aşı kartı olarak doktorunuza ve eşinize gönderin.",
      steps: [
        "Çocuğun çizelgesinde **Rapor ve paylaş**'a dokunun.",
        "**Rapor seçenekleri**'nden **Planlanan aşıları ekle** ve **Yer, seri no ve notları ekle** seçeneklerini istediğiniz gibi ayarlayın; **Önizleme**'de raporu görün.",
        "Alıcıyı seçin: kayıtlı bir doktorsa WhatsApp, E-posta ya da SMS düğmesi doğrudan o kişiye gider. Ya da **Alıcı seçmeden paylaş** altındaki **WhatsApp'ta paylaş** ve **Diğer uygulamalarla paylaş** düğmelerini kullanın.",
        "**Kopyala** ile metni panoya alıp istediğiniz yere yapıştırabilirsiniz.",
        "Doktor eklemek için raporun içindeki **doktor ekleyin** bağlantısına dokunun ve **Doktor ekle** sayfasında ad, telefon, e-posta ve not girin.",
        "Basılı belge isterseniz çocuğun **Aşı kartı** sekmesinde **Aşı kartı (PDF)**'ye dokunun; A4 boyutunda bir PDF hazırlanır.",
      ],
      scenarios: [
        {
          title: "Kontrole giderken",
          text: [
            "Can, Mert'in kontrolünden önce aile hekimine aşı geçmişini göndermek istiyor. **Rapor ve paylaş**'ı açıyor, hekimi alıcı olarak seçiyor ve WhatsApp düğmesine dokunuyor. Mesaj hekimin numarasına hazır gidiyor; Can yalnızca gönder düğmesine basıyor.",
          ],
        },
        {
          title: "Yazdırılacak aşı kartı",
          text: [
            "Kreş kaydı için basılı kart gerekiyor. Zeynep **Aşı kartı** sekmesinden **Aşı kartı (PDF)**'yi hazırlıyor ve yazıcısı olan komşusuna gönderiyor. Kartın altında “Bu belge ebeveynin tuttuğu kayıttır; resmi aşı kartı yerine geçmez” yazar.",
          ],
        },
      ],
      tips: [
        "Rapor çocuğunuzun sağlık bilgisini içerir; yalnızca güvendiğiniz kişilerle paylaşın.",
        "Rapor resmi belge değildir; resmi kayıt için e-Nabız'ı kullanın.",
      ],
    },

    "aile-eslesme": {
      title: "Eşinizle bir kez eşleşin",
      summary: "İki telefonu yan yana koyun: biri QR kodu gösterir, öbürü okutur ya da 25 karakterlik kodu yazar.",
      steps: [
        "İki ebeveyn aynı yerde olsun. İlk telefonda **Ayarlar** › **Aile eşitlemesi**'ni açın, **Bu telefonun adı**'nı yazın (örn. “Ayşe'nin telefonu”) ve **Aile kur**'a dokunun.",
        "**Davet kodunu göster**'e dokunun. Ekranda bir QR kod ve 25 karakterlik kod görünür.",
        "İkinci telefonda sistem kamerasını açıp QR koda tutun; Aşı Takvimi açılır ve “Bu aileye katılmak istiyor musunuz?” diye sorar. Okutamazsanız **Aileye katıl**'a girin, kodu **Aile kodu** alanına yazın ve **Kodu kontrol et**'e dokunun.",
        "İki ekranda yazan **aile parmak izi**'nin aynı olduğunu kontrol edin, sonra **Evet, katıl**'a dokunun.",
        "**İlk dosyayı gönder**'e dokunup ilk dosyanızı gönderin; eşiniz de kendi dosyasını size gönderir. Dosyayı nasıl göndereceğiniz ve açacağınız bir sonraki konuda anlatılır.",
      ],
      scenarios: [
        {
          title: "Akşam yemeğinden sonra, yan yana",
          text: [
            "Ayşe ve Murat kanepede yan yana oturuyor. Ayşe kendi telefonunda **Aile kur**'u açıyor, adını yazıyor ve **Davet kodunu göster**'e dokunuyor. Murat kamerasını QR koda tutuyor, Aşı Takvimi açılıyor ve katılmak isteyip istemediğini soruyor. İki ekrandaki parmak izi aynı: Murat **Evet, katıl** diyor.",
            "Bu eşleşme bir kez yapılır. Sonrasında ikisi de değişiklikleri birbirine dosyayla gönderecek.",
          ],
        },
      ],
      tips: [
        "Kodu mesajla göndermeyin ve ekran görüntüsünü almayın. Kodu bilen herkes çocuk kayıtlarınızı okuyabilir; yalnızca eşinize, yüz yüze gösterin.",
        "Bir telefon yalnızca bir aileye bağlı olabilir; başka bir aileye katılmak için önce **Aileden ayrıl**'a dokunun.",
      ],
    },

    "aile-gonder-ac": {
      title: "Değişiklikleri gönder, gelen dosyayı aç",
      summary: "Bir değişiklik yaptıktan sonra şifreli dosyayı WhatsApp ile gönderin; eşiniz dosyayı açıp Uygula'ya dokunur.",
      steps: [
        "Bir aşıyı kaydettiniz ya da başka bir değişiklik yaptınız. “Eşinizin görmediği değişiklik var” şeridindeki **Gönder**'e dokunun ya da **Aile eşitlemesi** ekranında **Değişiklikleri gönder**'e dokunun.",
        "Telefon şifreli bir .asitakvimi dosyası hazırlar. Paylaşım menüsünden **WhatsApp**'ı ve eşinizi seçin. Fotoğraflar çoksa dosya birkaç parçaya bölünür; hepsini sırayla gönderin.",
        "Eşiniz WhatsApp'ta dosyayı açar. **Android'de** dosyaya dokunun, **Şununla aç** altında **Aşı Takvimi**'ni seçin. **iPhone'da** dosyaya dokunun, **Paylaş**'a dokunun ve **Aşı Takvimi**'ni seçin.",
        "Aşı Takvimi bir önizleme gösterir: kimden geldiği ve neler değişeceği. **Uygula**'ya dokunun. Vazgeçerseniz **Vazgeç**'e dokunun; hiçbir şey değişmez.",
        "Uyguladıktan sonra, sizin de karşı tarafın görmediği değişiklikleriniz varsa uygulama bunu söyler. **Geri gönder**'e dokunup kendi değişikliklerinizi de gönderin.",
      ],
      scenarios: [
        {
          title: "Defne'nin aşısı: Ayşe gönderiyor",
          text: [
            "Ayşe, Defne'nin bir aşısını kaydetti. **Değişiklikleri gönder**'e dokunup dosyayı Murat'a WhatsApp'tan yolluyor. Murat Android kullandığı için dosyaya dokunuyor ve **Şununla aç** altında **Aşı Takvimi**'ni seçiyor. Önizlemede Defne'nin aşısının yapıldığı görünüyor; Murat **Uygula**'ya dokunuyor.",
          ],
        },
        {
          title: "Aynı gün ikisi de değişiklik yaptı",
          text: [
            "Aynı akşam Murat da Defne'nin boyunu ölçüp kaydetmişti. Ayşe'nin dosyasını uyguladıktan sonra ekranda Ayşe'nin onun değişikliğini görmediği yazıyor. Murat **Geri gönder**'e dokunuyor; Ayşe de ölçümü kendi telefonunda görüyor.",
          ],
        },
      ],
      tips: [
        "iPhone'da dosya doğrudan açılmazsa dokunduktan sonra **Paylaş**'ı kullanın.",
        "Aynı dosyayı iki kez uygulamak zararsızdır: değişiklikler “zaten vardı” diye atlanır.",
      ],
    },

    "aile-birlestir": {
      title: "Aynı çocuk, fotoğraflar, aileden ayrılma",
      summary: "İki telefonda da aynı çocuk varsa birleştirin; fotoğraflar küçültülmüş kopya olarak gider; ayrılsanız da kayıtlarınız kalır.",
      steps: [
        "Eşleştikten sonra ilk dosya uygulandığında, iki telefonda da aynı çocuk kayıtlıysa **Aynı çocuk mu?** diye sorulur.",
        "Aynı çocuksa **Aynı çocuk, birleştir**'e, iki ayrı çocuksa **Ayrı çocuklar**'a dokunun. Birleştirince aşı kayıtları tek çizelgede toplanır.",
        "Fotoğraflar eşinize küçültülmüş kopyalar olarak gider; tam çözünürlüklü özgün fotoğraf telefonunuzda kalır.",
        "Silme de eşitlenir: bir telefonda silinen kayıt öbüründe de silinmiş kalır.",
        "Bir eşi listeden çıkarmak için **Eşi çıkar**'a dokunun. Kendi telefonunuzun aileden çıkması için **Aileden ayrıl**'a dokunun: aile anahtarı silinir ve eşitleme durur, ama çocuk kayıtlarınız bu telefonda kalır.",
      ],
      scenarios: [
        {
          title: "İki telefonda da Defne var",
          text: [
            "Ayşe ve Murat daha önce Defne'yi ayrı ayrı eklemişti. Eşleştikten sonra uygulama Murat'ın telefonundaki Defne ile Ayşe'nin telefonundaki Defne'nin aynı çocuk olabileceğini söylüyor. İkisi de **Aynı çocuk, birleştir**'e dokunuyor; artık tek bir Defne takvimi var ve iki telefonda da aynı.",
          ],
        },
        {
          title: "Telefon değişti",
          text: [
            "Murat yeni bir telefon aldı. Eski telefonda **Aileden ayrıl** diyor, kayıtlar eski telefonda kalıyor. Yeni telefonda şifreli yedeği geri yükleyip eşiyle yeniden eşleşiyor.",
          ],
        },
      ],
      tips: ["Eşi listeden çıkarmak aile anahtarını değiştirmez. Eşitlemeyi tamamen kesmek için tüm telefonların aileden ayrılıp yeni bir aile kurması gerekir."],
    },

    fotograf: {
      title: "Fotoğraflar: aşı kartı albümü, etiket, portre",
      summary: "Kâğıt aşı kartını tarayın, aşı etiketini fotoğraflayın ve çocuğun fotoğrafını halkada gösterin.",
      steps: [
        "Çocuğun çizelgesinde **Aşı kartı** sekmesine girin. **Tara** ile kâğıt kartı telefonla çekin ya da **Galeriden seç** ile var olan fotoğrafları ekleyin.",
        "Fotoğrafa dokununca büyür; iki parmakla yakınlaştırabilirsiniz. **Fotoğrafı sil** ile kaldırabilirsiniz.",
        "Bir aşı kaydında **Etiket fotoğrafı ekle**'ye dokunup şişenin etiketini (seri numarası) fotoğraflayabilirsiniz.",
        "Çocuğun portresi için çocuğu düzenleyin ve **Fotoğraf kullan**'a dokunun. Fotoğraf, Bugün ekranında bebek çiziminin yerine halkada görünür. Kaldırmak için **Fotoğrafı kaldır**.",
        "Fotoğraflar internete yüklenmez; yalnız telefonunuzda ve aile eşitlemesi açıksa eşinizin telefonunda durur.",
      ],
      scenarios: [
        {
          title: "Kâğıt kart kaybolmasın",
          text: [
            "Zeynep, Ali'nin kâğıt aşı kartının her sayfasını **Tara** ile çekiyor. Kart bir yerde kaybolsa bile telefonunda fotoğrafı var; aile eşitlemesi açık olduğu için küçültülmüş bir kopya Kemal'in telefonuna da gidiyor.",
          ],
        },
      ],
      tips: ["Eşinize giden fotoğraflar daha küçük kopyalardır; özgün tam boyutlu fotoğraf yalnızca çektiğiniz telefonda kalır."],
    },

    buyume: {
      title: "Büyüme: kilo, boy, baş çevresi",
      summary: "Ölçümleri girin, DSÖ persentil eğrileri üzerinde izleyin. Çocuğun cinsiyetinin seçili olması gerekir.",
      steps: [
        "Çocuğun çizelgesinde **Büyüme** sekmesine girin.",
        "Eğriler görünmüyorsa “Persentil eğrileri için çocuğun cinsiyeti gerekir.” yazar: **Cinsiyeti düzenle**'ye dokunup **Kız** ya da **Erkek**'i seçin.",
        "**Ölçüm ekle**'ye dokunun. **Ölçüm tarihi**'ni seçin; **Kilo (kg)**, **Boy (cm)** ve **Baş çevresi (cm)** alanlarından en az birini doldurun. Virgül ya da nokta kullanabilirsiniz.",
        "**Ölçü** ile kilo, boy ve baş çevresi arasında geçin. Çocuğun ölçümü, DSÖ'nün 3., 15., 50., 85. ve 97. persentil bantları üzerinde görünür.",
        "Ölçümü düzenlemek ya da silmek için **Ölçümler** listesinde ilgili satıra dokunun.",
      ],
      scenarios: [
        {
          title: "Her kontrolden sonra",
          text: [
            "Selin, Mert'in kontrolünden dönünce doktorun söylediği kilo ve boyu yazıyor. Ay ay eklendikçe ölçümlerin hangi bantta seyrettiğini görüyor.",
            "Bir ölçüm bantların dışında kalırsa uygulama aile hekimiyle konuşmayı önerir. Selin bunu bir teşhis olarak değil, doktora soracağı bir not olarak alıyor.",
          ],
        },
      ],
      tips: ["Persentiller bilgi amaçlıdır; tek bir ölçüm bir şey kanıtlamaz. Yorum için aile hekiminize danışın."],
    },

    "asi-sonrasi": {
      title: "Aşı sonrası takip ve güvenlik kutusu",
      summary: "Aşıdan sonra ateşi ve belirtileri not edin; hekimle konuşurken işinize yarar. Endişeniz varsa beklemeyin.",
      steps: [
        "Çocuğun çizelgesinde **Aşı sonrası** sekmesine girin. Aşı kaydından hemen sonra çıkan öneriden de gelebilirsiniz.",
        "**Aşı sonrası takip ekle**'ye dokunun. **Tarih**, **Ateş (°C)** ve **Belirtiler** (kızarıklık, şişlik, huzursuzluk…) alanlarını doldurun; **İlgili aşı**'yı seçip not ekleyin.",
        "Kaydedin. Kayıtlar listede görünür; düzenlemek için **Takibi düzenle**'ye dokunun.",
        "Sayfadaki güvenlik kutusunu okuyun: yüksek ateş, nöbet, nefes darlığı, yaygın döküntü ya da sizi endişelendiren bir durumda **hemen bir sağlık kuruluşuna başvurun ya da 112'yi arayın.**",
      ],
      scenarios: [
        {
          title: "Akşam hafif ateş",
          text: [
            "Defne aşıdan sonra akşam huzursuzlaşıyor. Ayşe ateşini ölçüp 37,8 yazıyor, huzursuzluk belirtisini işaretliyor ve **İlgili aşı**'yı seçiyor. Ertesi gün aile hekimini aradığında kayıt elinin altında.",
            "Bu uygulama ilaç ya da doz önermez. Aklınıza takılan her şeyi hekime sormak en doğrusudur.",
          ],
        },
      ],
      tips: ["Kayıtlar internete yüklenmez; yalnız telefonunuzda ve aile eşitlemesi açıksa eşinizin telefonunda durur."],
    },

    yedek: {
      title: "Şifreli yedek",
      summary: "Parola zorunludur ve unutulursa yedek asla açılamaz. Parolayı güvenli bir yere yazın.",
      steps: [
        "**Ayarlar** › **Yedekle ve geri yükle**'ye girin.",
        "**Yedek oluştur**'a dokunun, **Yedek parolası**'nı iki kez yazın. Parola gücü göstergesine bakın; en az 8 karakter gerekir.",
        "**Şifreli yedeği kaydet / paylaş**'a dokunun ve dosyayı kendinize e-postayla, bir bulut klasörüne ya da bilgisayarınıza kaydedin.",
        "Yeni telefonda **Yedekten geri yükle**'ye, **Devam et**'e ve **Dosya seç ve geri yükle**'ye dokunun, dosyayı seçip parolayı girin. Bu işlem bu telefondaki mevcut verilerin yerine geçer.",
        "Parolayı bir yere yazın. **Parolayı unutursanız yedek açılamaz ve kurtarmanın hiçbir yolu yoktur.**",
      ],
      scenarios: [
        {
          title: "Telefonu değiştirirken",
          text: [
            "Kemal yeni telefon alacak. Eski telefonda **Yedek oluştur**'a, ardından parola belirleyip **Şifreli yedeği kaydet / paylaş**'a dokunuyor ve dosyayı kendi e-postasına gönderiyor. Parolayı da bir şifre yöneticisine yazıyor. Yeni telefonda dosyayı seçip parolayı giriyor; Ali'nin bütün kayıtları geri geliyor.",
          ],
        },
      ],
      tips: [
        "Aile eşitlemesi yedeğin yerini tutmaz. Düzenli yedek alın; yedek ekranı son yedeğin ne zaman alındığını gösterir.",
        "Telefonun otomatik bulut yedeği bu uygulama için kapalıdır; yedek yalnızca sizin seçtiğiniz yere gider.",
      ],
    },

    "gizlilik-saglik": {
      title: "Gizlilik ve sağlık uyarısı",
      summary: "Sunucu, hesap ve internet yok: bilgiler telefonunuzda kalır. Uygulama tıbbi tavsiye vermez.",
      steps: [
        "Aşı Takvimi ücretsizdir, reklamı yoktur ve hesap açmanızı istemez; internetsiz çalışır.",
        "Hiçbir veri bir sunucuya gönderilmez. Paylaşım, yalnızca sizin göndermeyi seçtiğiniz bir rapor ya da şifreli bir dosya olarak sizin elinizle olur.",
        "Aile eşitlemesi isteğe bağlıdır; açarsanız şifreli dosya yalnızca eşinizin telefonuna gider. Kapalıyken hiçbir şey telefonunuzdan çıkmaz.",
        "Tam metin için **Ayarlar** › **Gizlilik politikası**'na, sağlık uyarısı için **Ayarlar** › **Sağlık uyarısı**'na bakın.",
        "Uygulama bir hatırlatma aracıdır. Aşı zamanlaması çocuğun sağlık durumuna göre değişebilir; aşı tarihleri için aile hekiminize danışın, resmi kayıtlar ve aşı kartı esastır.",
      ],
      scenarios: [
        {
          title: "Bilgilerim nerede?",
          text: [
            "Ayşe, çocuğunun sağlık bilgilerinin bir yerlere yüklenip yüklenmediğini merak ediyor. **Ayarlar** › **Gizlilik politikası**'nı açıyor ve okuyor: veriler yalnızca telefonda duruyor. Defne'nin raporunu hekime göndermek istediğinde bunu kendisi, **Rapor ve paylaş** ile yapıyor.",
          ],
        },
        {
          title: "Ateş yükseldi",
          text: [
            "Bir aşıdan sonra çocuğun ateşi yükselirse uygulamada not almak yerine önce hekime başvurun: yüksek ateş, nefes darlığı ya da sizi endişelendiren her durumda hemen aile hekiminize ya da bir sağlık kuruluşuna gidin, gerekirse 112'yi arayın.",
          ],
        },
      ],
      tips: ["Sesli asistan kullanırsanız söyledikleriniz Apple'a ya da Google'a iletilir; uygulama asistana yalnızca çocuk adını ve sıradaki aşıyı verir."],
    },

    "sorun-bildirim": {
      title: "Bildirim gelmiyor",
      summary: "Önce bildirim iznine, sonra Android'de pil tasarrufuna bakın.",
      steps: [
        "**Ayarlar** › **Bildirimler**'i açın. “Bildirim izni açık” yazmıyorsa **İzin ver**'e dokunun. İzin reddedilmişse Bugün'deki **Bildirim ayarları** düğmesi telefonun ayarlarına götürür; orada Aşı Takvimi için bildirimleri açın.",
        "Telefonun sessiz, Rahatsız etme ya da odak modunda olmadığını kontrol edin.",
        "**Android'de**: Ayarlar > Uygulamalar > Aşı Takvimi > Pil bölümüne girin ve “kısıtlama yok” (Unrestricted) seçin. Bazı telefonlarda uygulamayı uyutma ya da otomatik başlatma ayarlarını da açmak gerekir.",
        "**iPhone'da**: Ayarlar > Bildirimler > Aşı Takvimi'nde bildirimlerin açık olduğuna bakın. Alarm için Ayarlar > Aşı Takvimi bölümünden alarm iznini verin.",
        "**Ayarlar** › **Bildirimler**'de **Bildirim saati**'ne bakın; yapılmış bir aşı için bildirim gelmez.",
      ],
      scenarios: [
        {
          title: "Pil tasarrufu hatırlatmayı yuttu",
          text: [
            "Elif'in Android telefonunda hiç bildirim gelmiyor. İzin açık ama telefon pil tasarrufunda uygulamayı uyutuyor. Elif Ayarlar > Uygulamalar > Aşı Takvimi > Pil'e girip “kısıtlama yok”u seçiyor; ertesi günden bildirimler geliyor.",
          ],
        },
      ],
      tips: ["Bildirim gelsin gelmesin, Bugün ekranı sıradaki ve geciken aşıyı her zaman gösterir."],
    },

    "sorun-dosya": {
      title: "WhatsApp'taki dosya açılmıyor",
      summary: "Dosyaya dokunduğunuzda Aşı Takvimi seçeneği çıkmıyorsa aşağıdakileri deneyin.",
      steps: [
        "**Android'de** dosyaya dokunun ve **Şununla aç** altında **Aşı Takvimi**'ni seçin. Liste çıkmıyorsa dosyayı indirip telefonun Dosyalar uygulamasından açın.",
        "**iPhone'da** dosyaya dokunun, **Paylaş**'a dokunun ve **Aşı Takvimi**'ni seçin.",
        "Uygulamanın yüklü ve güncel olduğundan emin olun; dosya daha yeni bir sürümle hazırlandıysa güncelleme isteyen bir uyarı çıkar.",
        "“Bu dosya başka bir aileye ait” uyarısı çıkarsa iki telefonun aynı aile koduyla eşleştiğinden emin olun.",
        "Dosya bozulmuş olabilir: eşinizden dosyayı yeniden göndermesini isteyin. Dosyayı e-postayla da gönderebilirsiniz.",
      ],
      scenarios: [
        {
          title: "“Şununla aç” listesinde yok",
          text: [
            "Kemal, Zeynep'in gönderdiği dosyaya dokunuyor ama Aşı Takvimi listede yok. Dosyayı WhatsApp'tan indirip telefonun Dosyalar uygulamasında buluyor ve oradan **Şununla aç** ile Aşı Takvimi'ni seçiyor. Önizleme açılıyor; **Uygula** diyor.",
          ],
        },
      ],
      tips: ["Aşı Takvimi açılınca önce önizleme gelir; **Uygula**'ya dokunana kadar telefonunuzdaki hiçbir şey değişmez."],
    },

    "sorun-es": {
      title: "Eşimin değişiklikleri görünmüyor",
      summary: "Eşitleme otomatik değildir: değişiklikler dosya olarak gider ve açılıp Uygula'ya dokunulmadan görünmez.",
      steps: [
        "Eşinize, değişikliği yaptıktan sonra **Değişiklikleri gönder**'e dokunup dosyayı size gönderip göndermediğini sorun.",
        "Dosyayı açıp önizlemede **Uygula**'ya dokunduğunuzdan emin olun; yalnızca açmak yetmez.",
        "**Aile eşitlemesi** ekranında eşin satırına bakın: Güncel ya da kaç değişikliğin gönderilmediği yazar.",
        "Dosya birkaç parçaya bölündüyse hepsini açın.",
        "İki telefon aynı aileye bağlı olmalı: **Aile eşitlemesi**'nde iki telefonda da aynı **aile parmak izi** görünmeli.",
        "Hâlâ görünmüyorsa çocuk iki telefonda ayrı kaydedilmiş olabilir: **Aynı çocuk mu?** sorusu çıktığında **Aynı çocuk, birleştir**'i seçin.",
      ],
      scenarios: [
        {
          title: "Dosya geldi ama aşı yapılmamış görünüyor",
          text: [
            "Murat, Ayşe'nin aşıyı kaydettiğini biliyor ama kendi telefonunda aşı yapılmamış görünüyor. WhatsApp'ta Ayşe'nin dosyasını bulup açıyor, önizlemeyi görüyor ve henüz **Uygula**'ya dokunmadığını fark ediyor. Dokununca aşı yapıldı olarak görünüyor.",
          ],
        },
      ],
      tips: ["İki taraf da değişiklik yaptıysa uygulama **Geri gönder** önerir; böylece iki telefon da aynı duruma gelir."],
    },

    "sorun-parola": {
      title: "Yedek parolamı unuttum",
      summary: "Dürüst yanıt: parola geri alınamaz ve o yedek açılamaz. Çözüm yeni bir yedek almaktır.",
      steps: [
        "Önce parolayı deneyebileceğiniz her yeri deneyin: not defteriniz, şifre yöneticiniz, o gün kullandığınız alışılmış parolalar. Büyük/küçük harf ve boşluklara dikkat edin.",
        "Yedek şifreli olduğu için uygulamanın, geliştiricinin ya da başka birinin onu açmasının yolu yoktur. Parola sıfırlama ya da kurtarma yoktur.",
        "Telefonunuzdaki veri hâlâ duruyorsa **Ayarlar** › **Yedekle ve geri yükle** altında **Yedek oluştur** ile yeni bir parolayla yeni bir yedek alın ve parolayı bu kez güvenli bir yere yazın.",
        "Veriler yalnızca eski yedekteydiyse çocukları yeniden ekleyip geçmiş aşıları işaretlemeniz gerekir. Aile eşitlemesi açıksa eşinizin telefonunda kayıtlar durur; **Değişiklikleri gönder** ile size geri gönderebilir.",
      ],
      scenarios: [
        {
          title: "Eski yedek açılmadı",
          text: [
            "Elif eski bir yedeği geri yüklemek istiyor ama parolayı hatırlamıyor. Denemeler başarısız. Neyse ki Mert'in bilgileri hâlâ telefonunda duruyor: **Yedek oluştur**'la yeni bir yedek alıyor ve parolayı bu sefer güvenli bir yere yazıyor.",
          ],
        },
      ],
      tips: ["Parolayı yedek dosyasıyla aynı yerde saklamayın; bir şifre yöneticisi ya da kâğıda yazıp güvenli bir yerde tutmak iyi bir seçimdir."],
    },

    "sorun-dogum": {
      title: "Yanlış doğum tarihi girdim",
      summary: "Doğum tarihi düzeltilebilir; yapılmamış aşıların tarihleri yeniden hesaplanır, yapılanlar korunur.",
      steps: [
        "**Çocuklar**'dan çocuğu açın ve **Düzenle**'ye dokunun.",
        "**Doğum tarihi**'ni düzeltin. Formda “Doğum tarihi değişirse yapılmamış aşıların tarihleri yeniden hesaplanır.” notu görünür.",
        "Kaydedin. Yapılmamış aşıların tarihleri yeni doğum tarihine göre güncellenir.",
        "Daha önce yapıldı olarak kaydedilen dozlara bir göz atın; yapılma tarihleri doğru mu kontrol edin. Gerekirse o kaydı açıp düzeltin ya da **Kaydı geri al**'a dokunun.",
        "Aile eşitlemesi açıksa değişikliği **Değişiklikleri gönder** ile eşinize de gönderin.",
      ],
      scenarios: [
        {
          title: "Gün ile ay karışmış",
          text: [
            "Murat Defne'nin doğum tarihini 3.11 yerine 11.03 yazmış. Bunu aşı günü yaklaşırken fark ediyor. **Düzenle**'ye giriyor, tarihi düzeltiyor ve kaydediyor. Gelecekteki aşıların tarihleri değişiyor; Murat yeni tarihleri aile hekimiyle karşılaştırıyor.",
          ],
        },
      ],
      tips: ["Çocuğu silip yeniden eklemek gerekmez; silmek bütün aşı kayıtlarını da siler."],
    },
  },

  hints: {
    "hint.firstChild": "Adı ve doğum tarihini girmeniz yeterli: Sağlık Bakanlığı'nın 2026 takvimi otomatik hazırlanır. Geçmiş aşıları sonraki adımda işaretlersiniz.",
    "hint.ring": "Halkada beyaz dilim yapılan, pirinç boncuk sıradaki, mercan dilim geciken aşı dönemidir. Boncuğa dokunursanız çocuğun tam çizelgesi açılır.",
    "hint.recordDose": "Aşıyı yaptırdığınızda tarihini, yerini ve seri numarasını kaydedin. Randevu ertelendiyse **Ertelendi**'yi seçip yeni tarihi girin.",
    "hint.catchUp": "Bir doz geç yapılınca sonraki dozlar en kısa aralığa göre kayabilir. Yeni tarihi aile hekiminizle kontrol edin.",
    "hint.customVaccine": "Rotavirüs ya da menenjit gibi program dışı aşıları doktorunuzun önerdiği tarihlerle ekleyin; uygulama bunlar için kendi takvimini önermez.",
    "hint.report": "Raporu doğrudan kayıtlı bir doktora gönderebilirsiniz. Rapor çocuğunuzun sağlık bilgisini içerir; yalnızca güvendiğiniz kişilerle paylaşın.",
    "hint.growthGender": "Persentil eğrilerini görmek için çocuğun cinsiyeti gerekir. Düzenle ekranından Kız ya da Erkek'i seçin.",
    "hint.afterVaccine": "Aşıdan sonra gördüğünüz ateş ve belirtileri buraya not edin. Endişeniz varsa beklemeyin; hemen sağlık kuruluşuna başvurun ya da 112'yi arayın.",
    "hint.photoAlbum": "Kâğıt aşı kartının sayfalarını Tara ile çekin; kart kaybolsa bile telefonunuzda durur.",
    "hint.familyPairing": "Eşleşmek için iki telefonu yan yana koyun: biri QR kodu gösterir, öbürü kamerayla okutur. Kodu mesajla göndermeyin.",
    "hint.syncFirstFile": "Dosyayı nasıl açarım? Android'de WhatsApp'ta dosyaya dokunup Şununla aç altında Aşı Takvimi'ni seçin. iPhone'da dosyaya dokunun, Paylaş'a dokunup Aşı Takvimi'ni seçin.",
    "hint.syncSendBack": "Sizin de eşinizin görmediği değişiklikleriniz varsa Geri gönder'e dokunun; böylece iki telefon aynı olur.",
    "hint.backupReminder": "Yedek parolası zorunludur ve unutulursa yedek açılamaz. Parolayı güvenli bir yere yazın; aile eşitlemesi yedeğin yerini tutmaz.",
    "hint.notifBattery": "Android'de hatırlatmalar gelmiyorsa pil ayarlarından Aşı Takvimi'ni “kısıtlama yok” yapın.",
    "hint.voice": "Siri'ye “Aşı Takvimi sıradaki aşı” diyebilirsiniz. Sesli komut hiçbir şeyi kendiliğinden kaydetmez.",
    "hint.voiceAndroid": "Gemini’ye ya da Google Asistan’a “Aşı Takvimi’ni aç” diyebilirsiniz. Hangi asistanın açılacağını telefonun ayarlarından seçersiniz. Sesli komut hiçbir şeyi kendiliğinden kaydetmez.",
  },
} satisfies HelpPack<string, string>;

export default tr;
export type TopicId = keyof typeof tr.topics;
export type HintId = keyof typeof tr.hints;
