//! Küçük bir QR kodu üretici: bayt kipi, hata düzeltme düzeyi M, sürüm 1-10 (otomatik seçim),
//! 8 maske içinden en düşük cezalı olanı seçer. Çıktı SVG `path` verisidir (modül birimi); arayüz
//! `<path d=…>` olarak çizer, çevresine 4 modüllük sessiz bölge ekler.
//!
//! Doğrulama: `segno` (Python) ile birebir karşılaştırıldı; referans matrisler testlerde gömülüdür.
//! Ceza hesabı, referans üreticiyle aynı biçimde biçim/sürüm bilgisi eklenmeden önce yapılır.

use crate::error::{AppError, AppResult};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct QrCode {
    /// Kenar başına modül sayısı (sessiz bölge hariç).
    pub size: usize,
    /// "M{x} {y}h{w}v1h-{w}z" parçalarından oluşan SVG yol verisi (koyu modüller).
    pub path: String,
}

/// (hata düzeltme sözcüğü/blok, 1. grup blok sayısı, 1. grup veri sözcüğü, 2. grup blok sayısı, 2. grup veri sözcüğü)
/// Düzey M, sürüm 1..=10.
const BLOCKS: [(usize, usize, usize, usize, usize); 10] = [
    (10, 1, 16, 0, 0),
    (16, 1, 28, 0, 0),
    (26, 1, 44, 0, 0),
    (18, 2, 32, 0, 0),
    (24, 2, 43, 0, 0),
    (16, 4, 27, 0, 0),
    (18, 4, 31, 0, 0),
    (22, 2, 38, 2, 39),
    (22, 3, 36, 2, 37),
    (26, 4, 43, 1, 44),
];

const ALIGN: [&[usize]; 10] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
];

fn data_words(v: usize) -> usize {
    let (_, a, b, c, d) = BLOCKS[v - 1];
    a * b + c * d
}

/// Bayt kipinde sığabilen en çok bayt.
fn capacity(v: usize) -> usize {
    let count_bits = if v >= 10 { 16 } else { 8 };
    (data_words(v) * 8 - 4 - count_bits) / 8
}

// ---- GF(256) / Reed-Solomon ----

fn gf_mul(a: u8, b: u8) -> u8 {
    let mut z: u32 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x11D);
        z ^= ((b as u32 >> i) & 1) * a as u32;
    }
    z as u8
}

fn rs_divisor(degree: usize) -> Vec<u8> {
    let mut r = vec![0u8; degree];
    r[degree - 1] = 1;
    let mut root = 1u8;
    for _ in 0..degree {
        for j in 0..degree {
            r[j] = gf_mul(r[j], root);
            if j + 1 < degree {
                r[j] ^= r[j + 1];
            }
        }
        root = gf_mul(root, 2);
    }
    r
}

fn rs_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut r = vec![0u8; divisor.len()];
    for b in data {
        let f = b ^ r.remove(0);
        r.push(0);
        for (x, d) in r.iter_mut().zip(divisor) {
            *x ^= gf_mul(*d, f);
        }
    }
    r
}

// ---- Veri sözcükleri ----

fn push_bits(buf: &mut Vec<bool>, val: u32, n: usize) {
    for i in (0..n).rev() {
        buf.push((val >> i) & 1 == 1);
    }
}

fn codewords(data: &[u8], v: usize) -> Vec<u8> {
    let cap_bits = data_words(v) * 8;
    let mut bits: Vec<bool> = vec![];
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, data.len() as u32, if v >= 10 { 16 } else { 8 });
    for b in data {
        push_bits(&mut bits, *b as u32, 8);
    }
    let term = (cap_bits - bits.len()).min(4);
    push_bits(&mut bits, 0, term);
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut words: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0u8, |a, b| (a << 1) | *b as u8)).collect();
    let mut pad = [0xECu8, 0x11].into_iter().cycle();
    while words.len() < data_words(v) {
        words.push(pad.next().unwrap_or(0xEC));
    }
    // bloklara böl, hata düzeltme ekle, serpiştir
    let (ecc, g1n, g1d, g2n, g2d) = BLOCKS[v - 1];
    let div = rs_divisor(ecc);
    let mut blocks: Vec<(Vec<u8>, Vec<u8>)> = vec![];
    let mut pos = 0;
    for (n, d) in [(g1n, g1d), (g2n, g2d)] {
        for _ in 0..n {
            let blk = words[pos..pos + d].to_vec();
            pos += d;
            let e = rs_remainder(&blk, &div);
            blocks.push((blk, e));
        }
    }
    let mut out = vec![];
    for i in 0..g1d.max(g2d) {
        for (blk, _) in &blocks {
            if i < blk.len() {
                out.push(blk[i]);
            }
        }
    }
    for i in 0..ecc {
        for (_, e) in &blocks {
            out.push(e[i]);
        }
    }
    out
}

// ---- Matris ----

struct Grid {
    n: usize,
    m: Vec<Vec<bool>>,
    func: Vec<Vec<bool>>,
}

impl Grid {
    fn new(n: usize) -> Self {
        Grid { n, m: vec![vec![false; n]; n], func: vec![vec![false; n]; n] }
    }
    fn set(&mut self, x: usize, y: usize, dark: bool) {
        self.m[y][x] = dark;
        self.func[y][x] = true;
    }
}

fn draw_function_patterns(g: &mut Grid, v: usize) {
    let n = g.n;
    // zamanlama (ayırıcı ve bulucular üstüne yazar)
    for i in 8..n - 8 {
        g.set(6, i, i % 2 == 0);
        g.set(i, 6, i % 2 == 0);
    }
    // bulucular + ayırıcılar
    for (cx, cy) in [(3i32, 3i32), (n as i32 - 4, 3), (3, n as i32 - 4)] {
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let (x, y) = (cx + dx, cy + dy);
                if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 {
                    continue;
                }
                let d = dx.abs().max(dy.abs());
                g.set(x as usize, y as usize, d != 2 && d != 4);
            }
        }
    }
    // hizalama
    let pos = ALIGN[v - 1];
    if let (Some(&first), Some(&last)) = (pos.first(), pos.last()) {
        for &cy in pos {
            for &cx in pos {
                if (cx == first && cy == first) || (cx == first && cy == last) || (cx == last && cy == first) {
                    continue;
                }
                for dy in -2i32..=2 {
                    for dx in -2i32..=2 {
                        g.set((cx as i32 + dx) as usize, (cy as i32 + dy) as usize, dx.abs().max(dy.abs()) != 1);
                    }
                }
            }
        }
    }
    // biçim ve sürüm alanlarını ayır (açık renk; sonra doldurulur)
    for i in 0..9 {
        if !g.func[8][i] {
            g.set(i, 8, false);
        }
        if !g.func[i][8] {
            g.set(8, i, false);
        }
    }
    for i in 0..8 {
        g.set(n - 1 - i, 8, false);
        g.set(8, n - 1 - i, false);
    }
    if v >= 7 {
        for i in 0..6 {
            for j in 0..3 {
                g.set(n - 11 + j, i, false);
                g.set(i, n - 11 + j, false);
            }
        }
    }
}

fn place_data(g: &mut Grid, words: &[u8]) {
    let n = g.n;
    let mut i = 0usize;
    let mut right = n as i32 - 1;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        for vert in 0..n {
            for j in 0..2 {
                let x = (right - j) as usize;
                let upward = ((right + 1) & 2) == 0;
                let y = if upward { n - 1 - vert } else { vert };
                if !g.func[y][x] && i < words.len() * 8 {
                    g.m[y][x] = (words[i >> 3] >> (7 - (i & 7))) & 1 == 1;
                    i += 1;
                }
            }
        }
        right -= 2;
    }
}

fn mask_hit(mask: usize, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => (x * y) % 2 + (x * y) % 3 == 0,
        6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
        _ => ((x + y) % 2 + (x * y) % 3) % 2 == 0,
    }
}

fn apply_mask(g: &mut Grid, mask: usize) {
    for y in 0..g.n {
        for x in 0..g.n {
            if !g.func[y][x] && mask_hit(mask, x, y) {
                g.m[y][x] = !g.m[y][x];
            }
        }
    }
}

fn n3_count(seq: &[bool]) -> u32 {
    let n = seq.len();
    let pat = [true, false, true, true, true, false, true];
    let find = |from: usize| -> Option<usize> { (from..=n.checked_sub(7)?).find(|&i| seq[i..i + 7] == pat) };
    let (mut count, mut idx) = (0, find(0));
    while let Some(i) = idx {
        let off = i + 7;
        let before_light = !seq[i.saturating_sub(4)..i].iter().any(|b| *b);
        let after_light = !seq[off.min(n)..(off + 4).min(n)].iter().any(|b| *b);
        let next = if i == 0 || i == n - 7 || before_light || after_light {
            count += 40;
            off
        } else {
            i + 4
        };
        idx = find(next);
    }
    count
}

/// Biçim/sürüm bilgisi eklenmeden önceki ceza puanı.
fn penalty(m: &[Vec<bool>]) -> u32 {
    let n = m.len();
    let (mut n1, mut n2, mut n3, mut dark) = (0u32, 0u32, 0u32, 0usize);
    for i in 0..n {
        let col: Vec<bool> = (0..n).map(|j| m[j][i]).collect();
        let (mut rp, mut cp): (Option<bool>, Option<bool>) = (None, None);
        let (mut rc, mut cc) = (0u32, 0u32);
        for j in 0..n {
            let (r, c) = (m[i][j], m[j][i]);
            dark += usize::from(r);
            if Some(r) == rp {
                rc += 1;
            } else {
                if rc >= 5 {
                    n1 += rc - 2;
                }
                rc = 1;
            }
            if Some(c) == cp {
                cc += 1;
            } else {
                if cc >= 5 {
                    n1 += cc - 2;
                }
                cc = 1;
            }
            if i > 0 && j > 0 && Some(r) == rp && r == m[i - 1][j] && r == m[i - 1][j - 1] {
                n2 += 3;
            }
            rp = Some(r);
            cp = Some(c);
        }
        if rc >= 5 {
            n1 += rc - 2;
        }
        if cc >= 5 {
            n1 += cc - 2;
        }
        n3 += n3_count(&m[i]) + n3_count(&col);
    }
    let percent = dark as f64 / (n * n) as f64;
    let n4 = 10 * ((percent * 100.0 - 50.0).abs() / 5.0) as u32;
    n1 + n2 + n3 + n4
}

/// `poly_bits`: üreteç polinomunun derecesi.
fn bch(value: u32, poly: u32, poly_bits: u32, shift: u32) -> u32 {
    let mut rem = value;
    for _ in 0..shift {
        rem = (rem << 1) ^ ((rem >> (poly_bits - 1)) * poly);
    }
    rem
}

fn draw_format(g: &mut Grid, mask: usize) {
    let n = g.n;
    // düzey M = 00
    let data = mask as u32;
    let bits = ((data << 10) | bch(data, 0x537, 10, 10)) ^ 0x5412;
    let bit = |i: u32| (bits >> i) & 1 == 1;
    for i in 0..6 {
        g.set(8, i as usize, bit(i));
    }
    g.set(8, 7, bit(6));
    g.set(8, 8, bit(7));
    g.set(7, 8, bit(8));
    for i in 9..15 {
        g.set((14 - i) as usize, 8, bit(i));
    }
    for i in 0..8 {
        g.set(n - 1 - i as usize, 8, bit(i));
    }
    for i in 8..15 {
        g.set(8, n - 15 + i as usize, bit(i));
    }
    g.set(8, n - 8, true); // her zaman koyu modül
}

fn draw_version(g: &mut Grid, v: usize) {
    if v < 7 {
        return;
    }
    let n = g.n;
    let bits = ((v as u32) << 12) | bch(v as u32, 0x1F25, 12, 12);
    for i in 0..18u32 {
        let b = (bits >> i) & 1 == 1;
        let (a, c) = (n - 11 + (i % 3) as usize, (i / 3) as usize);
        g.set(a, c, b);
        g.set(c, a, b);
    }
}

/// (matris, sürüm, maske). `mask`: verilirse seçim atlanır.
fn build(data: &[u8], mask: Option<usize>) -> AppResult<(Vec<Vec<bool>>, usize, usize)> {
    let v = (1..=10)
        .find(|v| data.len() <= capacity(*v))
        .ok_or_else(|| AppError::validation("QR için metin çok uzun."))?;
    let words = codewords(data, v);
    let mut g = Grid::new(17 + 4 * v);
    draw_function_patterns(&mut g, v);
    place_data(&mut g, &words);
    let best = match mask {
        Some(m) => m,
        None => {
            let (mut best, mut score) = (0, u32::MAX);
            for m in 0..8 {
                let mut t = Grid { n: g.n, m: g.m.clone(), func: g.func.clone() };
                apply_mask(&mut t, m);
                let s = penalty(&t.m);
                if s < score {
                    score = s;
                    best = m;
                }
            }
            best
        }
    };
    apply_mask(&mut g, best);
    draw_format(&mut g, best);
    draw_version(&mut g, v);
    Ok((g.m, v, best))
}

/// Metni QR'a çevirir (UTF-8 baytları, düzey M, otomatik sürüm ve maske).
pub fn encode(text: &str) -> AppResult<QrCode> {
    let (m, _, _) = build(text.as_bytes(), None)?;
    let n = m.len();
    let mut path = String::new();
    for (y, row) in m.iter().enumerate() {
        let mut x = 0;
        while x < n {
            if row[x] {
                let s = x;
                while x < n && row[x] {
                    x += 1;
                }
                let w = x - s;
                path.push_str(&format!("M{s} {y}h{w}v1h-{w}z"));
            } else {
                x += 1;
            }
        }
    }
    Ok(QrCode { size: n, path })
}

#[cfg(test)]
mod tests {
    use super::*;

    include!("qr_vectors.rs");

    /// Matrisi satır satır bit dizisi olarak onaltılık yazar (sonu 4 bite sıfırla tamamlanır).
    fn bits(m: &[Vec<bool>]) -> String {
        let mut b: Vec<bool> = m.iter().flatten().copied().collect();
        while b.len() % 4 != 0 {
            b.push(false);
        }
        b.chunks(4)
            .map(|c| char::from_digit(c.iter().fold(0u32, |a, x| (a << 1) | *x as u32), 16).unwrap_or('0'))
            .collect()
    }

    #[test]
    fn matches_reference_matrices_for_every_mask() {
        for (input, version, auto_mask, masks) in VECTORS {
            for (mask, want) in masks.iter().enumerate() {
                let (m, _, _) = build(input.as_bytes(), Some(mask)).unwrap();
                assert_eq!(bits(&m), *want, "{input} maske {mask}");
            }
            let (_, v, am) = build(input.as_bytes(), None).unwrap();
            assert_eq!(v, *version, "sürüm: {input}");
            assert_eq!(am, *auto_mask, "otomatik maske: {input}");
        }
    }

    #[test]
    fn real_invite_link_fits_version_3() {
        let (m, v, _) = build(b"asitakvimi://aile#ABCD-EFGH-JKMN-PQRS-TVWX-YZ01", None).unwrap();
        assert!(v >= 3);
        assert_eq!(m.len(), 17 + 4 * v);
        let q = encode("asitakvimi://aile#ABCDEFGHJKMNPQRSTVWXYZ01").unwrap();
        assert_eq!(q.size, 29);
        assert!(q.path.starts_with('M') && q.path.ends_with('z'));
    }

    #[test]
    fn too_long_is_rejected_and_capacities_are_right() {
        assert_eq!([capacity(1), capacity(2), capacity(3), capacity(10)], [14, 26, 42, 213]);
        assert!(encode(&"a".repeat(214)).is_err());
        assert!(encode(&"a".repeat(213)).is_ok());
    }
}
