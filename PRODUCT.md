# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

Tek bir WebView arayüzü (Tauri 2 + Svelte 5) Android ve iOS'ta aynı tasarım diliyle çalışır; işletim sistemine göre ayrı tasarım dili yok. Telefon dikey ekran (portrait) birincil ve tek hedef.

## Users

Türkiye'deki ebeveynler (anne, baba, bakım veren): bir ya da birkaç çocuğun Sağlık Bakanlığı rutin aşı takvimini takip eder. Tipik an: aşı günü yaklaşırken bildirim gelir, uygulama açılır, hangi aşının ne zaman olduğuna bakılır; aşı yapıldıktan sonra sağlık ocağında/doktorda "yapıldı" işaretlenir; doktora ya da eşe rapor gönderilir. (Çıkarım: kullanıcılar çoğunlukla tek elle, kısa oturumlarla kullanır.)

## Product Purpose

Çocuğun doğum tarihinden Türkiye'nin güncel (2026) aşı takvimini hesaplar, yaklaşan ve geciken aşıları gösterir, zamanında hatırlatır ve yapılan aşıların kaydını tutar. Başarı: hiçbir aşının unutulmaması ve kaydın doktorla kolayca paylaşılabilmesi.

## Positioning

Ücretsiz, reklamsız, hesapsız, internetsiz: bütün veri telefonda kalır, sunucu yok. Türkiye takvimine özgü (Altılı karma, KPA, KKK, OPA, Hepatit A, Suçiçeği, DaBT-İPA). 2013'ten beri yayımlanan Aşı Takvimi uygulamasının yenilenmiş sürümü.

## Operating Context

- Bildirimler (yerel), iOS 26+ AlarmKit alarmı, takvime ekleme.
- Rapor paylaşımı: WhatsApp, e-posta, SMS, paylaşım menüsü; doktor kişileri (telefon, e-posta).
- Sesli komut: Siri (App Intents) ve Android kısayolları / Gemini.
- Şifreli yedek dosyası (parola zorunlu).
- Birden fazla çocuk.

## Capabilities and Constraints

- Katı CSP: `style-src 'self'`; satır içi stil, `{@html}`, `svelte/transition` yok. Uzaktan font/görsel yüklenmez (internet izni yok): bütün varlıklar pakete gömülü olmalı.
- Arayüz dili yalnız Türkçe.
- Sağlık bilgisi tavsiye değildir; uygulama doktor yerine geçmez (Sağlık uyarısı ekranı var).
- Lisans, reklam, uygulama içi satın alma yok.

## Brand Commitments

- Ad: "Aşı Takvimi". Yayıncı: Zafer Software.
- Kullanıcı isteği (bağlayıcı): görsel dil sanatsal ve modern olacak; uygulama simgesinde ve görsellerde bebek çizimi olacak. Önceki teal/Manrope tasarım ve ilk turdaki üç yön (basılı karne, renk blokları, platform-native) "yapay zeka gibi" diye reddedildi.

## Evidence on Hand

- Güncel takvim kaynağı: Sağlık Bakanlığı HSGM `asi_karti_2026.pdf`.
- Gizlilik politikası: `docs/gizlilik.html`.
- Gerçek kullanıcı yorumu, mağaza puanı, kullanıcı sayısı yok: uydurulmaz.

## Product Principles

1. Unutturmamak her şeyden önce gelir: sıradaki ve geciken aşı ilk bakışta görünür.
2. Veri ebeveynindir: telefondan çıkmaz, paylaşım yalnız ebeveynin eliyle olur.
3. Sakinleştir, korkutma: aşı günü stresli bir an; dil ve ton güven verir.
4. Doktorla konuşmayı kolaylaştır: rapor, doktora okunaklı ve eksiksiz gider.

## Accessibility & Inclusion

- (Çıkarım) Dokunma hedefleri en az 44 pt, metin kontrastı WCAG AA; sistem yazı boyutu büyütmeye dayanıklı.
- Ebeveyn rolü cinsiyetsiz anlatılır ("anne" varsayılmaz).
