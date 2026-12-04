#!/usr/bin/env bash
# Sağlık Bakanlığı aşı takvimi sayfasını ve resmi kart PDF'ini kayıtlı haliyle karşılaştırır.
# Değişiklik varsa (ve açık bir konu yoksa) depoda konu açar. Siteye ulaşılamazsa hata verir;
# GitHub başarısız zamanlanmış iş akışını depo sahibine e-postayla bildirir.
set -euo pipefail

REF=.github/takvim-izleme.json
UA="Mozilla/5.0 (compatible; AsiTakvimiKontrol/1.0; +https://github.com/${GITHUB_REPOSITORY:-hzkucuk/asi-takvimi})"
ETIKET="takvim-degisikligi"
TMP=$(mktemp -d)

indir() { # url hedef
  curl -sSfL --retry 3 --retry-delay 20 --max-time 120 -A "$UA" -o "$2" "$1"
}

MOD=${1:-}  # boş: kontrol + gerekirse konu aç · --kuru: yalnız rapor · --kaydet: bugünkü hali referans yap

if [ "$MOD" = "--kaydet" ]; then
  # İnceleme bittikten sonra: içerik kopyalarını, PDF listesini, parmak izlerini ve başlıkları güncelle.
  OZET="$(dirname "$0")/metin-ozeti.py"
  mkdir -p .github/takvim-izleme
  while IFS=$'\t' read -r ad tur url; do
    indir "$url" "$TMP/$ad.ham" && python3 -I "$OZET" "$tur" "$TMP/$ad.ham" > ".github/takvim-izleme/$ad.txt"
    echo "kaydedildi: $ad"
  done < <(jq -r '.metin_izleri | to_entries[] | "\(.key)\t\(.value.tur)\t\(.value.url)"' "$REF")
  indir "$(jq -r .sayfa "$REF")" "$TMP/sayfa.html"
  PDFLER=$(grep -oiE 'href="[^"]+\.pdf"' "$TMP/sayfa.html" | sed -E 's/^href="//I; s/"$//' | sort -u | jq -R . | jq -s .)
  YENI=$(jq --argjson p "$PDFLER" --arg gun "$(date +%Y-%m-%d)" '.sayfadaki_pdfler = $p | .son_inceleme = $gun' "$REF")
  for url in $(jq -r '.pdf_parmak_izleri | keys[]' "$REF"); do
    indir "$url" "$TMP/k.pdf"
    iz=$(shasum -a 256 "$TMP/k.pdf" | cut -d' ' -f1)
    BAS=$(curl -sSIL --max-time 60 -A "$UA" "$url" | tr -d '\r')
    lm=$(printf '%s\n' "$BAS" | grep -i '^last-modified:' | tail -1 | cut -d' ' -f2-)
    boy=$(printf '%s\n' "$BAS" | grep -i '^content-length:' | tail -1 | cut -d' ' -f2)
    YENI=$(printf '%s' "$YENI" | jq --arg u "$url" --arg i "$iz" --arg l "$lm" --arg b "$boy" \
      '.pdf_parmak_izleri[$u] = $i | .pdf_basliklari[$u] = {last_modified: $l, boyut: $b}')
  done
  printf '%s\n' "$YENI" > "$REF"
  echo "Referans güncellendi: $REF"
  exit 0
fi

SAYFA=$(jq -r .sayfa "$REF")
indir "$SAYFA" "$TMP/sayfa.html"

grep -oiE 'href="[^"]+\.pdf"' "$TMP/sayfa.html" | sed -E 's/^href="//I; s/"$//' | sort -u > "$TMP/simdi.txt" || true
jq -r '.sayfadaki_pdfler[]' "$REF" | sort -u > "$TMP/onceki.txt"

RAPOR="$TMP/rapor.md"
: > "$RAPOR"

if ! [ -s "$TMP/simdi.txt" ]; then
  echo "- Sayfada hiç PDF bağlantısı bulunamadı; sayfanın yapısı değişmiş olabilir: $SAYFA" >> "$RAPOR"
fi

YENI=$(comm -13 "$TMP/onceki.txt" "$TMP/simdi.txt" || true)
GITTI=$(comm -23 "$TMP/onceki.txt" "$TMP/simdi.txt" || true)
[ -n "$YENI" ] && { echo "- Sayfaya **yeni PDF** eklendi:"; echo "$YENI" | sed 's/^/  - /'; } >> "$RAPOR"
[ -n "$GITTI" ] && { echo "- Sayfadan **kaldırılan PDF**:"; echo "$GITTI" | sed 's/^/  - /'; } >> "$RAPOR"

while IFS=$'\t' read -r url eski; do
  if indir "$url" "$TMP/kart.pdf"; then
    yeni=$( (command -v sha256sum >/dev/null && sha256sum "$TMP/kart.pdf" || shasum -a 256 "$TMP/kart.pdf") | cut -d' ' -f1)
    if [ "$yeni" != "$eski" ]; then
      echo "- Kart PDF'inin **içeriği değişti**: $url (önceki SHA-256 ${eski:0:12}…, şimdi ${yeni:0:12}…)" >> "$RAPOR"
    fi
  else
    echo "- Kayıtlı PDF indirilemedi (taşınmış ya da kaldırılmış olabilir): $url" >> "$RAPOR"
  fi
done < <(jq -r '.pdf_parmak_izleri | to_entries[] | "\(.key)\t\(.value)"' "$REF")

# --- İçerik metni izleri: "Son Güncellemeler" sayfası, takvim sayfası, RSS ---
# Her kaynağın yalnız içerik metni çıkarılır (metin-ozeti.py); kayıtlı kopyası .github/takvim-izleme/
# altındadır. Fark varsa rapora satır satır fark eklenir.
OZET="$(dirname "$0")/metin-ozeti.py"
KOPYA_DIZIN=.github/takvim-izleme
while IFS=$'\t' read -r ad tur url; do
  if ! indir "$url" "$TMP/$ad.ham"; then
    echo "- **$ad** indirilemedi: $url" >> "$RAPOR"; continue
  fi
  if ! python3 -I "$OZET" "$tur" "$TMP/$ad.ham" > "$TMP/$ad.txt" 2> "$TMP/$ad.err"; then
    echo "- **$ad**: içerik çıkarılamadı ($(cat "$TMP/$ad.err")): $url" >> "$RAPOR"; continue
  fi
  if ! cmp -s "$TMP/$ad.txt" "$KOPYA_DIZIN/$ad.txt"; then
    {
      echo "- **$ad** içeriği değişti: $url"
      echo '  ```diff'
      { diff -u "$KOPYA_DIZIN/$ad.txt" "$TMP/$ad.txt" || true; } | tail -n +3 | head -80 | sed 's/^/  /'
      echo '  ```'
    } >> "$RAPOR"
  fi
done < <(jq -r '.metin_izleri | to_entries[] | "\(.key)\t\(.value.tur)\t\(.value.url)"' "$REF")

# --- PDF başlıkları: son değişiklik tarihi ve boyut (dosya adı aynı kalıp içerik değişirse) ---
while IFS=$'\t' read -r url lm boy; do
  BAS=$(curl -sSIL --max-time 60 -A "$UA" "$url" | tr -d '\r' || true)
  ylm=$(printf '%s\n' "$BAS" | grep -i '^last-modified:' | tail -1 | cut -d' ' -f2-)
  yboy=$(printf '%s\n' "$BAS" | grep -i '^content-length:' | tail -1 | cut -d' ' -f2)
  if [ -n "$ylm$yboy" ] && { [ "$ylm" != "$lm" ] || [ "$yboy" != "$boy" ]; }; then
    echo "- Kart PDF başlıkları değişti: $url (Last-Modified: $lm → $ylm, boyut: $boy → $yboy)" >> "$RAPOR"
  fi
done < <(jq -r '.pdf_basliklari | to_entries[] | "\(.key)\t\(.value.last_modified)\t\(.value.boyut)"' "$REF")

if ! [ -s "$RAPOR" ]; then
  echo "Değişiklik yok."
  exit 0
fi

echo "Değişiklik bulundu:"; cat "$RAPOR"
[ "$MOD" = "--kuru" ] && exit 1

gh label create "$ETIKET" --color B45309 --description "Bakanlık aşı takviminde olası değişiklik" >/dev/null 2>&1 || true
ACIK=$(gh issue list --label "$ETIKET" --state open --json number --jq 'length')
if [ "$ACIK" != "0" ]; then
  echo "Bu etiketle açık bir konu zaten var; yenisi açılmadı."
  exit 0
fi

{
  echo "Haftalık kontrol, Sağlık Bakanlığı aşı takvimi kaynaklarında değişiklik buldu ($(date -u +%Y-%m-%d))."
  echo
  cat "$RAPOR"
  echo
  echo "**Yapılacaklar**"
  echo "1. Yeni kartı/sayfayı açıp uygulamadaki takvimle ($(jq -r .uygulamadaki_takvim "$REF")) karşılaştır: aşı, doz, ay."
  echo "2. Takvim değiştiyse yeni sürüm dosyası ekle (eski kayıtlar eski sürümle kalır), testleri çalıştır, mağazalara yeni sürüm gönder."
  echo "3. \`.github/takvim-izleme.json\` (PDF listesi, parmak izleri, başlıklar) ve \`.github/takvim-izleme/*.txt\` kopyalarını güncelle: \`bash .github/scripts/takvim-kontrol.sh --kaydet\`. Sonra bu konuyu kapat."
  echo
  echo "Kaynak sayfa: $SAYFA"
} > "$TMP/govde.md"

KONU_URL=$(gh issue create --title "Aşı takvimi değişmiş olabilir" --label "$ETIKET" --body-file "$TMP/govde.md")
echo "$KONU_URL"

# İsteğe bağlı e-posta: makinede `eposta-gonder` (SMTP, şifre Anahtar Zinciri'nde) kuruluysa konu yeni
# açıldığında bir kez gönderilir. Alıcı depoda değil, o programın yerel ayarındadır.
if command -v eposta-gonder >/dev/null; then
  { echo "GitHub konusu: $KONU_URL"; echo; cat "$TMP/govde.md"; } > "$TMP/eposta.txt"
  eposta-gonder --konu "Aşı Takvimi: Bakanlık aşı takvimi değişmiş olabilir" --govde-dosya "$TMP/eposta.txt" \
    || echo "E-posta gönderilemedi."
fi
