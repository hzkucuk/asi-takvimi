---
name: Aşı Takvimi
description: Kobalt nazar boncuğunun gözbebeğinde bir bebek; her aşı dönemi boncuğun çevresinde bir halka dilimi.
colors:
  deep: "#0b1e66"
  cob: "#1745c8"
  cob-hi: "#2f63f0"
  cob-lo: "#0e2c93"
  sky: "#8ec5ff"
  ice: "#dcebff"
  brass: "#e8b84a"
  coral: "#ff8e6e"
  skin-0: "#ffe0c8"
  bg: "#eaf1ff"
  card: "#ffffff"
  card-alt: "#f5f8ff"
  text: "#0e1a4a"
  text-2: "#46548a"
  icon-muted: "#7d8bbe"
  primary: "#1745c8"
  primary-ink: "#0b1e66"
  primary-soft: "#dce8ff"
  on-primary: "#ffffff"
  disabled: "#a9b6dc"
  warn: "#b8401f"
  warn-ink: "#7a2812"
  warn-soft: "#ffede6"
  warn-line: "#ffc4ae"
  amber: "#9a5a06"
  danger-solid: "#c2401e"
  line: "#dce4f7"
  line-strong: "#c8d3ee"
  line-soft: "#e8eefb"
  chip: "#e2eafb"
  av0-bg: "#cfe3ff"
  av1-bg: "#ffe0d4"
  av2-bg: "#fff0c8"
  av3-bg: "#e3dcff"
typography:
  display:
    fontFamily: "Bricolage Grotesque, system-ui, sans-serif"
    fontSize: "40px"
    fontWeight: 800
    lineHeight: 1
    letterSpacing: "-1px"
  headline:
    fontFamily: "Bricolage Grotesque, system-ui, sans-serif"
    fontSize: "28px"
    fontWeight: 800
    lineHeight: 1.1
    letterSpacing: "-0.5px"
  title:
    fontFamily: "Bricolage Grotesque, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 700
    letterSpacing: "-0.2px"
  body:
    fontFamily: "Onest, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.5
  body-sm:
    fontFamily: "Onest, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.45
  label:
    fontFamily: "Onest, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 600
  button:
    fontFamily: "Bricolage Grotesque, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 800
    letterSpacing: "-0.2px"
rounded:
  sm: "8px"
  md: "14px"
  lg: "22px"
  xl: "28px"
  pill: "999px"
spacing:
  xs: "8px"
  sm: "12px"
  md: "16px"
  lg: "20px"
  xl: "24px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.button}"
    rounded: "{rounded.pill}"
    height: "56px"
  button-outline:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    height: "52px"
  button-danger:
    backgroundColor: "transparent"
    textColor: "{colors.warn}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    height: "52px"
  card:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    rounded: "{rounded.lg}"
    padding: "14px"
  panel-nazar:
    backgroundColor: "{colors.cob}"
    textColor: "#ffffff"
    rounded: "{rounded.xl}"
    padding: "16px"
  card-late:
    backgroundColor: "{colors.warn-soft}"
    textColor: "{colors.warn-ink}"
    rounded: "24px"
    padding: "16px"
  input:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    rounded: "{rounded.md}"
    height: "52px"
    padding: "0 16px"
  nav-pill:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text-2}"
    rounded: "{rounded.pill}"
    padding: "6px"
  nav-pill-active:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
  tag:
    backgroundColor: "{colors.primary-soft}"
    textColor: "{colors.primary-ink}"
    rounded: "{rounded.sm}"
    padding: "4px 8px"
---

# Design System: Aşı Takvimi

## Overview

**Creative North Star: "Gözbebeği"**

Çocuk, nazar boncuğunun gözbebeğidir; her aşı dönemi boncuğun çevresine bir halka dilimi ekler. Arayüz kobalt camın içinden bakar: açık temada buz mavisi bir zemin, koyu temada kobaltın kendisi. Üzerinde beyaz kartlar, hap biçimli düğmeler ve yuvarlak portreler durur. Sağlık uygulamalarının yeşil-teal kart listesi reddedilmiştir (PRODUCT.md: önceki teal/Manrope tasarım "yapay zeka gibi" bulunup atıldı).

Ton sakin ve güven vericidir; korkutmaz. Yoğunluk düşüktür: tek elle, kısa oturumlarda "sıradaki aşı ne, geciken var mı" sorusuna ilk bakışta yanıt verilir. Sanatsal öğe tek ve işlevseldir: bebek çizimli Nazar boncuğu, aşı durumunu halkasında taşır.

**Key Characteristics:**
- Kobalt cam ailesi (deep, cob, cob-hi) tek renk ailesidir; sıcak vurgular yalnız anlam taşır (pirinç = sıradaki, mercan = geciken).
- Hap ve yuvarlak formlar; keskin köşe yok.
- Temalı yüzeyler çiftli çalışır: aynı belirteç adı açık ve koyu temada farklı değer alır.
- Bebek çizimi ve Nazar tamamen SVG, pakete gömülü; uzak görsel yok.
- Düz kartlar, tek gölge ailesi (`--shadow`), bezeme yok.

## Colors

Strateji: kısıtlı kobalt ailesi + iki anlamlı sıcak vurgu. Değerler `:root` (açık tema) içindedir; koyu karşılıkları (`[data-theme="dark"]` ve `prefers-color-scheme` bloğu, ikisi birebir aynıdır) yan dosya `.impeccable/design.json` içinde `colorMeta.*.dark` altında tutulur.

### Primary
- **Kobalt Cam** (`cob`): Nazar panelinin ana tonu, birincil düğme ve bağlantı rengi (`primary`). Koyu temada `primary` gök mavisine döner.
- **Derin Lacivert** (`deep`): Koyu tema zemini, portre çizgileri, kobalt üstündeki koyu metin. Bebek çizimi her zaman bu çizgiyle çizilir.
- **Parlak ve Koyu Kobalt** (`cob-hi`, `cob-lo`): Yalnız Nazar boncuğunun ve `.glass` panelinin ışık-gölge geçişinde.

### Secondary
- **Gök Mavisi** (`sky`): Odak halkası (3px), seçim vurgusu, boncuğun gözbebeği.
- **Buz** (`ice`): Kobalt panel üzerindeki ikincil metin.

### Tertiary
- **Pirinç** (`brass`): Yalnız "sıradaki" anlamı: boncuk dizisi, askı halkası, şapka bandı.
- **Mercan** (`coral`): Yalnız "geciken" anlamı: halka dilimi, nokta işareti. Metin için `warn`/`danger-solid` kullanılır, ham mercan değil.

### Neutral
- **Buz Mavisi Zemin** (`bg`), **Beyaz Kart** (`card`), **Soluk Kart** (`card-alt`): zemin ve yüzey katmanları.
- **Gece Mavisi Metin** (`text`), **Orta Mavi Metin** (`text-2`): birincil ve ikincil metin. İkincil metin yine AA kontrastı geçmelidir.
- **Çizgiler** (`line`, `line-strong`, `line-soft`), **chip**, **track**: ayırıcı ve pasif yüzeyler.
- **Uyarı ailesi** (`warn`, `warn-ink`, `warn-soft`, `warn-line`, `amber`, `danger-solid`): gecikme ve yıkıcı eylem.
- **Portre zeminleri** (`av0-bg` … `av3-bg`): çocuk başına dört sabit pastel; `skin-0..3` ten tonları. Portre zemini iki temada da açık kalır, çizgi hep `deep`.

### Named Rules
**The Anlam Rengi Rule.** Pirinç yalnız "sıradaki", mercan/warn yalnız "geciken" der. Süs için kullanılmaz; ikisi yan yana görünüyorsa durum gerçekten ikisini de içeriyordur.

**The Çift Tema Rule.** Hiçbir bileşen ham hex yazmaz; renk her zaman belirteçten gelir ki açık ve koyu tema bedavaya çalışsın. İstisna: Nazar boncuğu ve `.glass` paneli (iki temada da kobalt, beyaz metin).

**The Kobalt Panel Rule.** Bir ekranda tek kobalt `.glass` paneli (Bugün'deki Nazar) ana odaktır; ikincisi eklenmez.

## Typography

**Display Font:** Bricolage Grotesque 600/700/800 (system-ui yedek)
**Body Font:** Onest 400-700 (system-ui yedek)

**Character:** Bricolage'ın dar, karakterli kalın harfleri başlıkta ve sayıda sıcaklık verir; Onest gövdede sakin ve okunaklıdır. İki aile de `@fontsource` ile pakete gömülüdür, uzaktan yüklenmez.

### Hierarchy
- **Display** (800, 40px, 1.0, -1px): Bugün ekranı başlığı, Karşılama başlığı (38px).
- **Headline** (800, 28px, 1.1, -0.5px): ekran başlıkları (`.h1`), Nazar altındaki sıradaki aşı adı (28px, `text-wrap: balance`).
- **Title** (700, 18px, -0.2px): bölüm başlıkları (`.subh`, `h2`); liste öğesi başlıkları 15-17px.
- **Body** (400, 16px, 1.5): açıklama metni; yoğun alanlarda 14px (1.45).
- **Label** (600, 15px): düğme etiketi, çip, liste ana metni; yardımcı metin 13-14px `text-2`.
- **Button** (800 Bricolage, 18px): yalnız birincil düğme; ikincil düğmeler Onest 600, 15px.

### Named Rules
**The Küçük Harf Rule.** Etiketler cümle düzeninde yazılır; büyük harfe zorlama ve geniş harf aralığı yoktur. Başlıklarda eksi harf aralığı (-0.2 ile -1px) vardır, gövdede hiç yok.

**The Tabular Rule.** Tarih, gün ve sayaç sayıları `font-variant-numeric: tabular-nums` (`.tnum`) alır.

**The Okunur Boyut Rule.** Gövde metni 13px altına inmez; 12px yalnız tamamlayıcı üst bilgi için.

## Layout

Tek sütun, dikey telefon. `.screen` en çok 560px genişlikte ortalanır, `100dvh` yüksekliktedir; ortada kaydırılan `.scroll`, altta yüzen gezinme. Güvenli alan payları (`env(safe-area-inset-*)`) üst, alt ve yanlarda her zaman eklenir; üst boşluk `--top` = güvenli alan + 28px.

Ritim: kenar boşluğu 20px (bazı ekranlarda 24px), bölümler arası 20px, kart içi 14-16px, liste öğeleri arası 10px, küçük aralıklar 8/12px. Kartlar tam genişliktir; yan yana ancak iki eşit sütun (`repeat(2, minmax(0,1fr))`) veya üç filtre.

Yoğunluk bilinçli düşüktür. Sıradaki aşı ilk görünümde Nazar'ın altındadır, geciken kartı hemen ardından gelir.

### Kısıtlar (her yeni yüzey için bağlayıcı)
- Dokunma hedefi en az 44px (düğme 46-56, ikon düğme 44, gezinme sekmesi 52, satır 56).
- Metin ve ikon kontrastı WCAG AA.
- Arayüz yalnız Türkçe; ebeveyn rolü cinsiyetsiz anlatılır.
- Katı CSP `style-src 'self'`: markup'ta `style=""` yok, `{@html}` yok, `svelte/transition` yok. Svelte `style:` yönergeleri serbest. Dinamik değer gerekirse `style:` ya da CSS sınıfı.
- Uzak font, görsel, simge yok; her varlık pakete gömülü (SVG çizimler satır içi).
- `prefers-reduced-motion` altında geçişler fiilen kapanır (global kural).

## Elevation & Depth

Hibrit ama sakin: yüzeyler tonal katmanla (zemin `bg`, üstünde `card`) ayrılır; gölge yalnız yüzen ya da odaktaki öğelerde, o da kobalt-lacivert tonlu ve yumuşaktır.

### Shadow Vocabulary
- **Düğme** (`box-shadow: 0 10px 24px var(--shadow)`): birincil düğme.
- **Yüzen gezinme** (`0 10px 28px var(--shadow)`): hap gezinme çubuğu.
- **Nazar paneli** (`0 18px 36px var(--shadow)`): Bugün'deki kobalt panel.
- **Portre/boncuk** (`drop-shadow(0 6px 12px var(--shadow))`): küçük Nazar.

### Named Rules
**The Tek Gölge Rule.** Gölge rengi daima `--shadow` belirtecidir (kobalt-lacivert, yumuşak, dikey). Sert ofset gölge ya da siyah gölge yoktur. İkincil düğmeler ve kartlar gölgesizdir; derinlik yüzeyin açıklık farkından gelir.

## Shapes

Yuvarlak dil: düğme ve gezinme tam hap (999px), portre ve tarih rozeti daire (50%), kartlar 18-28px (kart 22px, Nazar paneli 28px, geciken kart 24px), alan ve küçük kutular 14-16px, etiketler 8px, kapsayıcı seçici 12px. Çizimin kendisi yuvarlak uçlu, kalın çizgili (stroke-linecap/linejoin round, 6-9px) bebek yüzüdür.

Kenarlık: kartlarda 1px `line`; vurgulu kartta 1.5px `primary`; geciken kartta 1.5px `warn-line`; "özel ekle" gibi eylem alanında kesik çizgi (`--dash`).

## Components

### Buttons
- **Shape:** tam hap (999px), tam genişlik, 56px.
- **Primary:** `primary-solid` zemin, `on-primary` metin, Bricolage 800 18px; açık temada kobalt, koyu temada beyaz zemin + lacivert metin. Basılınca `scale(0.97)`, 160ms `cubic-bezier(0.16, 1, 0.3, 1)`.
- **Outline / Danger / Ghost:** Onest 600 15px; outline kart zeminli ve `line-strong` kenarlıklı (52px); danger saydam zemin, `warn` metin, `warn-line` kenarlık (52px); ghost kenarlıksız (48px). `small` varyantı 46px.
- **Disabled:** `disabled` zemin, gölgesiz, `not-allowed`.
- **İkon düğme:** 44px daire, `card` zeminli (`soft` varyantı `bg`).

### Chips / Segmentler
- Nazar panelinde çocuk seçici: 44px hap, yarı saydam beyaz (14%); seçili olan beyaz zemin + `deep` metin; gecikmesi olanda mercan nokta.
- `.seg` segment kontrolü: `chip` zeminli 12px kap, içinde 40px düğmeler; seçili `card` zemin + `text`.
- **Etiket (`.tag`):** 12px, 600, 8px köşe; durumlar: yapıldı (`primary-soft`), yaklaşan (`primary-solid`), plan (`chip`), geciken (`warn-soft` + `warn-line`), ertelenen (`amber`).

### Cards / Containers
- **Corner Style:** 22px (`.card`); Nazar paneli 28px; geciken kart 24px.
- **Background:** `card` (beyaz / koyu kobalt); plan satırları `card-alt`; geciken `warn-soft`.
- **Shadow Strategy:** gölgesiz; yalnız Nazar paneli kendi gölgesini taşır.
- **Border:** 1px `line` ya da yok.
- **Internal Padding:** 12-16px; liste satırları min. 56px.
- **Uyarı kartı (`.warncard`):** `warn-soft` + `warn-line` kenarlık, 16px köşe, solda `warn` ikon.
- **Bildirim şeridi (`.banner`):** `primary-soft`, 14px köşe, 14px/600.

### Inputs / Fields
- **Style:** 52px yükseklik, 14px köşe, 1px `line-strong` kenarlık, `card` zemin, 16px yazı (iOS yakınlaştırmasını önler), 16px yatay boşluk. Etiket 14px/600, üstte, 8px aralıkla.
- **Focus:** global 3px `sky` dış çizgi, 2px (alanlarda 1px) ofset.
- **Error:** `.err` 14px, `warn`, 600; yardımcı metin `.hint` 13px `text-2`.
- **Onay kutusu:** 22px, `accent-color: primary-solid`.

### Navigation
Yüzen hap (`BottomNav`): dört eşit sütun (Bugün, Çocuklar, Rehber, Ayarlar), `card` zeminli, 6px iç boşluk, kenarlardan 14px içeride, güvenli alanın 12px üstünde. Sekme 52px, ikon üstte etiket altta 11px/600. Etkin sekme `primary-solid` dolgulu hap, `aria-current="page"`. Etiketler daima görünür.

### Nazar (imza bileşen)
Kobalt radyal degradeli (`cob-hi` → `cob` → `cob-lo`) boncuk; içinde beyaz halka, gök mavisi göz yuvarlağı ve bebek yüzü (dört saç biçimi: kıvırcık, tutam, şapka, topuz; rengi çocuğun sırasına bağlı). Çevresindeki halka dönem başına bir dilimdir: yapıldı = beyaz yay, sıradaki = dizili pirinç boncuk (en az 3), geciken = mercan yay, plan = ince yarı saydam beyaz. `pin` ile pirinç askı halkası eklenir. Bugün'de ~260px (`min(66vw, 260px)`); detay başlığında küçük. Bebek çizimi süstür, ekran okuyucudan gizlidir; durum her zaman metinle de yazılır.

### Avatar
Çocuk portresi: dört pastel zeminli daire + `BabyFace`, ad her zaman yanında yazılı.

## Do's and Don'ts

### Do:
- **Do** rengi belirteçten ver (`var(--primary)` vb.); her yeni yüzeyi hem açık hem koyu temada doğrula.
- **Do** sıradaki aşıyı pirinç, geciken aşıyı mercan/`warn` ile söyle ve her durumu metinle de yaz (renk tek başına taşıyıcı değil).
- **Do** dokunma hedefini en az 44px yap; hap düğme ve yuvarlak portre dilini sürdür.
- **Do** başlığı Bricolage Grotesque 700-800, gövdeyi Onest ile kur; yazıyı `rem`/px olarak sistem yazı boyutu büyütmesine dayanıklı bırak.
- **Do** dinamik stili Svelte `style:` yönergesiyle ya da sınıfla ver.
- **Do** tonu sakin tut: "gecikti" yerine ne yapılacağını söyle, ünlem ve alarm dili kullanma.

### Don't:
- **Don't** yeşil-teal sağlık kartı listesine, basılı karne taklidine, düz renk bloklarına ya da platform-native görünüme dön (PRODUCT.md'de reddedilen yönler).
- **Don't** markup'ta `style=""`, `{@html}` ya da `svelte/transition` kullanma; CSP `style-src 'self'` bunu kırar.
- **Don't** uzak font, uzak görsel, CDN simgesi ekle; hepsi pakete gömülü olmalı.
- **Don't** arayüze Türkçe dışında metin koyma.
- **Don't** sert ofset gölge, siyah gölge ya da ikinci bir kobalt panel ekle.
- **Don't** pirinç ve mercanı süs için kullanma.
- **Don't** AA altı kontrast kabul et; `disabled` dışında soluk metin yok.

## Bilinen kusurlar (sistem kuralı değildir, kanonlaştırılmadı)
Şu an açık kusur yok. Doz etiketlerindeki zorunlu büyük harf kaldırıldı.

Bilinçli istisna: Bugün ekranındaki tarih karosunda ay kısaltması ("ARA") büyük harf ve 11px yazılır. Bu bir başlık üstü etiket değil, takvim yaprağı geleneğidir; yalnız tarih karosunda kullanılır, başka yere taşınmaz.
