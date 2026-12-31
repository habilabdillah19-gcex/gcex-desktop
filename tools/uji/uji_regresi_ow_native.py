# -*- coding: utf-8 -*-
"""Uji regresi Ore Works NATIVE (Rust, oreworks-rs/). Data SINTETIS (uji Rust membuat datanya sendiri).

Kasus:
  A. Versi: Cargo.lock dan baris pertama README memuat versi oreworks-rs/Cargo.toml.
  B. Portabel: exe MSVC memakai runtime C statis (.cargo/config.toml +crt-static), jadi tidak butuh VC++ Redistributable.
     (alat/kemas.py menolak exe yang masih mengimpor vcruntime / msvcp saat mengemas.)
  C. Paket: berkas yang dikemas alat/kemas.py ada di repo.
  D. cargo test --release --locked: setiap uji Rust dicetak LULUS / GAGAL.
  E. Bahasa: setiap teks antarmuka Indonesia di src/ punya terjemahan Inggris (kamus HTML atau aset/tambahan_en.tsv).

Pakai : python tools/uji/uji_regresi_ow_native.py [--cepat]   (--cepat melewati D)
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL.
"""
import gzip, json, pathlib, re, subprocess, sys

REPO = pathlib.Path(__file__).resolve().parents[2]
RS = REPO / 'oreworks-rs'
UJI_MINIMAL = 179
gagal = 0


def lapor(nama, ok, ket=''):
    global gagal
    gagal += not ok
    print(f"{'LULUS' if ok else 'GAGAL'}  {nama}{'  — ' + ket if ket else ''}", flush=True)


baca = lambda p: p.read_text(encoding='utf-8').replace('\r\n', '\n')
v = re.search(r'^version = "(.+)"', baca(RS / 'Cargo.toml'), re.M)[1]
lapor(f'A  Cargo.lock memuat oreworks {v}', f'name = "oreworks"\nversion = "{v}"' in baca(RS / 'Cargo.lock'))
lapor(f'A  README baris 1 memuat ({v})', f'({v})' in baca(RS / 'README.md').splitlines()[0])

k = RS / '.cargo' / 'config.toml'
ok = k.exists() and re.search(r'\[target\.x86_64-pc-windows-msvc\]\s*\nrustflags = \[[^\]]*\+crt-static', baca(k))
lapor('B  exe MSVC memakai runtime C statis (+crt-static)', bool(ok))

for f in ('README.md', 'BACA_SAYA_PORTABEL.txt', 'alat/kemas.py', 'aset/LISENSI-Liberation.txt', 'aset/LISENSI-DejaVu.txt'):
    lapor(f'C  oreworks-rs/{f}', (RS / f).exists())
for f in ('legal/SYARAT_PENGGUNAAN.txt', 'legal/PENAFIAN_MEREK.txt', 'blockmodel-rs/alat/kemas.py'):
    lapor(f'C  {f}', (REPO / f).exists())

sys.path.insert(0, str(REPO / 'tools' / 'uji'))
from kata_indonesia import indonesia

ANGKA = lambda t: re.sub(r'#+', '#', re.sub(r'\d+(?:[.,]\d+)*', '#', re.sub(r'\{[^{}]*\}', '#', re.sub(r'\s+', ' ', t).strip())))
PETIK = re.compile(r'''//[^\n]*|/\*.*?\*/|r(#+)".*?"\1|r"[^"]*"|'(?:\\.[^']*|[^'\\])'|"((?:[^"\\]|\\.)*)"''', re.S)
kunci = {ANGKA(x) for x in json.loads(gzip.open(RS / 'aset' / 'kamus.json.gz').read())['kamus']}
kunci |= {ANGKA(x.split('\t')[0]) for x in baca(RS / 'aset' / 'tambahan_en.tsv').splitlines()}
kunci |= {ANGKA(x.replace('\\"', '"')) for x in re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"', baca(RS / 'src' / 'bahasa.rs'))}
# bukan teks antarmuka: format berkas, baris perintah, uji kursor (hanya log), isi berkas proyek
LEWAT = {'format', 'gcv', 'simpan', 'ui_kursor', 'bahasa'}
belum = []
for f in sorted((RS / 'src').glob('*.rs')):
    if f.stem in LEWAT:
        continue
    s = re.split(r'#\[cfg\(test\)\]\s*(?:pub )?mod', baca(f))[0]
    for m in PETIK.finditer(s):
        t = ANGKA(re.sub(r'\\\n\s*', '', m[2] or '').replace('\\"', '"').replace('\\n', ' '))
        if ' ' in t and indonesia(t) and t not in kunci and '# · ' + t not in kunci and not re.search(r',\S+,|SELECT|INSERT|CREATE|\(\?i\)|^# Ore Works', t):
            belum.append(f"{f.name}:{s.count(chr(10), 0, m.start()) + 1} {t[:90]}")
lapor(f'E  terjemahan Inggris lengkap ({len(kunci)} entri)', not belum, f'{len(belum)} teks: ' + ' | '.join(belum[:12]) if belum else '')

if '--cepat' in sys.argv:
    print('LEWAT  D cargo test (--cepat)')
else:
    p = subprocess.run(['cargo', 'test', '--release', '--locked', '--no-fail-fast'], cwd=RS, capture_output=True, text=True, encoding='utf-8', errors='replace')
    o = p.stdout + p.stderr
    uji = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', o, re.M)
    for nama, h in uji:
        lapor(f'D  {nama}', h == 'ok', '' if h == 'ok' else h)
    lapor(f'D  cargo test selesai ({len(uji)} uji, minimal {UJI_MINIMAL})', p.returncode == 0 and len(uji) >= UJI_MINIMAL, '' if p.returncode == 0 else o[-1500:])

print(f"\n{'SEMUA LULUS' if not gagal else f'{gagal} GAGAL'}")
sys.exit(1 if gagal else 0)
