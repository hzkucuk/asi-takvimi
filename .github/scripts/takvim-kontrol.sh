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
    yeni=$(sha256sum "$TMP/kart.pdf" | cut -d' ' -f1)
    if [ "$yeni" != "$eski" ]; then
      echo "- Kart PDF'inin **içeriği değişti**: $url (önceki SHA-256 ${eski:0:12}…, şimdi ${yeni:0:12}…)" >> "$RAPOR"
    fi
  else
    echo "- Kayıtlı PDF indirilemedi (taşınmış ya da kaldırılmış olabilir): $url" >> "$RAPOR"
  fi
done < <(jq -r '.pdf_parmak_izleri | to_entries[] | "\(.key)\t\(.value)"' "$REF")

if ! [ -s "$RAPOR" ]; then
  echo "Değişiklik yok."
  exit 0
fi

echo "Değişiklik bulundu:"; cat "$RAPOR"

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
  echo "3. \`.github/takvim-izleme.json\` dosyasındaki PDF listesini ve parmak izlerini güncelle, bu konuyu kapat."
  echo
  echo "Kaynak sayfa: $SAYFA"
} > "$TMP/govde.md"

gh issue create --title "Aşı takvimi değişmiş olabilir" --label "$ETIKET" --body-file "$TMP/govde.md"
