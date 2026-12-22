# -*- coding: utf-8 -*-
"""Uji regresi Pit Shell Optimization NATIVE (Rust, pso-rs/). Dijalankan CI sebelum pso.exe dikemas; GAGAL = paket native tidak terbit.

Semua data SINTETIS / fiktif (model bawaan, kunci jawaban HTML di pso-rs/data/mesin/, kunci lisensi UJI).
Kasus:
  A. Versi: pso-rs/pso-app/Cargo.toml tercatat di docs/PANDUAN_INSTALL.md; Cargo.lock sinkron (cargo --locked).
  B. Berkas paket: panduan pengguna (memuat F1), BACA_SAYA portabel, syarat penggunaan, skrip installer memasang panduan.
  C. cargo test --release --locked: setiap uji Rust (paritas mesin / block model / data / STR-DTM / .mdl / .owproj / NPV /
     i18n / lisensi, uji sesi, uji UI tanpa layar) dicetak LULUS / GAGAL satu per satu.
  D. Paritas langsung HTML vs native pada studi kasus sama (pso-rs/tools/bench_pso.py): shell, isi blok, tonase, nilai identik.
     Dilewati dengan --cepat atau bila playwright tidak tersedia (dicetak LEWAT, bukan LULUS).

Pakai : python tools/uji/uji_regresi_pso_native.py [--cepat]
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL.
Setiap perbaikan bug / fitur baru PSO native menambah uji Rust (tercakup C) atau kasus di skrip ini.
"""
import json, pathlib, re, subprocess, sys

REPO = pathlib.Path(__file__).resolve().parents[2]
RS = REPO / 'pso-rs'
CEPAT = '--cepat' in sys.argv
gagal = 0


def lapor(nama, ok, ket=''):
    global gagal
    gagal += not ok
    print(f"{'LULUS' if ok else 'GAGAL'}  {nama}{'  — ' + ket if ket else ''}", flush=True)


# A. versi
v = re.search(r'^version = "(.+)"', (RS / 'pso-app' / 'Cargo.toml').read_text(encoding='utf-8'), re.M).group(1)
lapor(f'A1 versi native {v} tercatat di PANDUAN_INSTALL', f'NATIVE {v}' in (REPO / 'docs' / 'PANDUAN_INSTALL.md').read_text(encoding='utf-8'))
lock = (RS / 'Cargo.lock').read_text(encoding='utf-8')
lapor('A2 Cargo.lock memuat versi pso-app yang sama', bool(re.search(rf'name = "pso-app"\nversion = "{re.escape(v)}"', lock)))

# B. berkas paket
pan = (RS / 'PANDUAN_PENGGUNAAN.md').read_text(encoding='utf-8')
lapor('B1 panduan pengguna lengkap', pan.startswith('# Panduan Penggunaan') and all(k in pan for k in ('Pemasangan', 'lisensi', 'Demo terpandu', 'F1')))
lapor('B2 BACA_SAYA portabel menyebut panduan', 'PANDUAN_PENGGUNAAN.md' in (RS / 'BACA_SAYA_PORTABEL.txt').read_text(encoding='utf-8'))
nsi = (RS / 'installer' / 'pso.nsi').read_text(encoding='utf-8')
lapor('B3 installer memasang & menghapus panduan', nsi.count('PANDUAN_PENGGUNAAN.md') >= 3)
lapor('B4 syarat penggunaan tersedia', (REPO / 'legal-pso' / 'SYARAT_PENGGUNAAN.txt').is_file())

# C. cargo test
r = subprocess.run(['cargo', 'test', '--release', '--locked', '--', '--test-threads=1'], cwd=RS, capture_output=True, text=True, encoding='utf-8', errors='replace')
uji = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', r.stdout, re.M)
for nama, hasil in uji:
    if hasil != 'ignored':
        lapor(f'C  {nama}', hasil == 'ok')
lapor(f'C  cargo test selesai ({len(uji)} uji, minimal 35)', r.returncode == 0 and len(uji) >= 35, '' if r.returncode == 0 else (r.stderr[-1500:] or r.stdout[-1500:]))

# D. paritas langsung HTML vs native
if CEPAT:
    print('LEWAT  D paritas HTML vs native (--cepat)')
else:
    try:
        sys.path.insert(0, str(RS / 'tools')); import bench_pso as B
    except ImportError as e:
        print(f'LEWAT  D paritas HTML vs native (playwright tidak tersedia: {e})')
    else:
        subprocess.run(['cargo', 'build', '--release', '--locked', '--example', 'bench', '-q'], cwd=RS, check=True)
        for kid, judul, par in B.KASUS:
            if kid in ('L',):      # kasus besar hanya untuk pengukuran performa
                continue
            hj, hr = B.ukur_js(par, 1)['hasil'], B.ukur_rs(par, 1)['hasil']
            sama = hj['shell'] == hr['shell'] and hj['mask'] == hr['mask'] and all(abs(x - y) <= 1e-6 * max(1, abs(x)) for x, y in zip(hj['tot'] + hj['nilai'], hr['tot'] + hr['nilai']))
            lapor(f'D  paritas {kid} ({judul})', sama, f"{hj['shell']} vs {hr['shell']} shell")

print(f"\n{'SEMUA LULUS' if not gagal else f'{gagal} GAGAL'}")
sys.exit(1 if gagal else 0)
