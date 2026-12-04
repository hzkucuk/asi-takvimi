#!/usr/bin/env python3
"""Bakanlık sayfasının ya da RSS beslemesinin yalnız İÇERİK metnini çıkarır.

Kullanım: metin-ozeti.py sayfa|rss DOSYA   -> stdout: düz metin (karşılaştırma ve rapor için)

Sayfa: Joomla makale gövdesi (itemprop="articleBody"); menü, tarih, oturum belirteci gibi
her açılışta değişen kısımlar dışarıda kalır, böylece özet yalnız gerçek içerik değişince değişir.
RSS: her öğenin başlık + açıklaması; pubDate güvenilmez (içerik değişse de güncellenmiyor), alınmaz.
"""
import html
import re
import sys
from html.parser import HTMLParser


class Govde(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.derinlik = 0  # articleBody içindeki div derinliği (0 = dışarıda)
        self.parcalar = []
        self.atla = 0  # script/style içinde

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if self.derinlik == 0:
            if tag == "div" and a.get("itemprop") == "articleBody":
                self.derinlik = 1
            return
        if tag in ("script", "style"):
            self.atla += 1
        if tag == "div":
            self.derinlik += 1
        if tag in ("p", "br", "li", "tr", "h1", "h2", "h3", "h4", "div"):
            self.parcalar.append("\n")
        if tag == "a" and a.get("href", "").lower().endswith(".pdf"):
            # PDF bağlantısının adresi de içeriğin parçası: yeni kart = yeni adres.
            self.parcalar.append(f" [{a['href']}] ")

    def handle_endtag(self, tag):
        if self.derinlik == 0:
            return
        if tag in ("script", "style") and self.atla:
            self.atla -= 1
        if tag == "div":
            self.derinlik -= 1

    def handle_data(self, data):
        if self.derinlik and not self.atla:
            self.parcalar.append(data)


def duzle(s: str) -> str:
    satirlar = [re.sub(r"\s+", " ", x).strip() for x in s.splitlines()]
    return "\n".join(x for x in satirlar if x)


def sayfa(metin: str) -> str:
    p = Govde()
    p.feed(metin)
    return duzle("".join(p.parcalar))


def rss(metin: str) -> str:
    cikti = []
    for oge in re.findall(r"<item>(.*?)</item>", metin, re.S):
        baslik = re.search(r"<title>(.*?)</title>", oge, re.S)
        aciklama = re.search(r"<description>(.*?)</description>", oge, re.S)
        govde = html.unescape(re.sub(r"<!\[CDATA\[|\]\]>", "", aciklama.group(1))) if aciklama else ""
        govde = re.sub(r"<[^>]+>", " ", govde)
        cikti.append("## " + html.unescape(baslik.group(1).strip() if baslik else "") + "\n" + govde)
    return duzle("\n".join(cikti))


if __name__ == "__main__":
    tur, dosya = sys.argv[1], sys.argv[2]
    with open(dosya, encoding="utf-8", errors="replace") as f:
        icerik = f.read()
    sonuc = sayfa(icerik) if tur == "sayfa" else rss(icerik)
    if not sonuc:
        sys.exit("İçerik bulunamadı: sayfa yapısı değişmiş olabilir")
    print(sonuc)
