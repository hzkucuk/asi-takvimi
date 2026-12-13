#!/usr/bin/env python3
"""src-tauri/data/ulkeler/*.json dosyalarını calendar.rs içindeki COUNTRY_RAW listesine yazar."""
import pathlib, re
root = pathlib.Path(__file__).resolve().parent.parent
files = sorted(p.name for p in (root / "src-tauri/data/ulkeler").glob("*.json"))
f = root / "src-tauri/src/calendar.rs"
s = f.read_text()
body = "".join(f'    include_str!("../data/ulkeler/{n}"),\n' for n in files)
s2 = re.sub(r"(    // ULKELER-BASLA \(betikle güncellenir\)\n).*?(    // ULKELER-BITIR)", lambda m: m.group(1) + body + m.group(2), s, flags=re.S)
f.write_text(s2)
print(len(files), "ülke:", " ".join(n[:-5] for n in files))
