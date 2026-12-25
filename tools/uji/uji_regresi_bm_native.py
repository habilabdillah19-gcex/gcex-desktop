# -*- coding: utf-8 -*-
"""Uji regresi GC-Ex Block Model NATIVE (Rust, blockmodel-rs/). Data SINTETIS (data latihan bawaan).

Kasus:
  A. Versi: Cargo.lock sinkron dengan bm-app/Cargo.toml (judul jendela diperiksa uji Rust `judul_memuat_versi`).
  B. cargo test --release --locked: setiap uji Rust dicetak LULUS / GAGAL.
  C. Inventaris: setiap fungsi HTML acuan punya tahap (blockmodel-rs/alat/inventaris.py --cek).
  D. Kunci jawaban: setiap alat/rekam_*.py dijalankan ulang; hasilnya identik per bita dengan data/ di repo.
  E. Uji silang: folder / .prj / .dh3d native dibuka HTML acuan, dan sebaliknya (alat/uji_silang_*.py).
C, D, dan E membuka HTML di Chromium; dilewati dengan --cepat (dicetak LEWAT, bukan LULUS).

Pakai : python tools/uji/uji_regresi_bm_native.py [--cepat]
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL.
"""
import os, pathlib, re, subprocess, sys, tempfile, time

REPO = pathlib.Path(__file__).resolve().parents[2]
RS = REPO / 'blockmodel-rs'
UJI_MINIMAL = 254
gagal = 0


def lapor(nama, ok, ket=''):
    global gagal
    gagal += not ok
    print(f"{'LULUS' if ok else 'GAGAL'}  {nama}{'  — ' + ket if ket else ''}", flush=True)


def jalan(cmd, **k):
    return subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace', **k)


v = re.search(r'^version = "(.+)"', (RS / 'bm-app' / 'Cargo.toml').read_text(encoding='utf-8'), re.M)[1]
lapor(f'A  Cargo.lock memuat bm-app {v}', f'name = "bm-app"\nversion = "{v}"' in (RS / 'Cargo.lock').read_text(encoding='utf-8').replace('\r\n', '\n'))

p = jalan(['cargo', 'test', '--release', '--locked', '--no-fail-fast'], cwd=RS)
o = p.communicate()[0]
uji = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', o, re.M)
for nama, h in uji:
    lapor(f'B  {nama}', h == 'ok', '' if h == 'ok' else h)
lapor(f'B  cargo test selesai ({len(uji)} uji, minimal {UJI_MINIMAL})', p.returncode == 0 and len(uji) >= UJI_MINIMAL, '' if p.returncode == 0 else o[-1500:])

if '--cepat' in sys.argv:
    print('LEWAT  C inventaris, D kunci jawaban, E uji silang (--cepat)')
else:
    with tempfile.TemporaryDirectory(prefix='bm_kunci_') as t:
        env = {**os.environ, 'BM_KUNCI': t, 'PYTHONIOENCODING': 'utf-8'}
        K = {'C  inventaris': jalan([sys.executable, str(RS / 'alat' / 'inventaris.py'), '--cek'], env=env)}
        for f in sorted((RS / 'alat').glob('rekam_*.py')):
            # Chromium boros memori: paling banyak tiga perekam sekaligus, supaya halamannya tidak mati di tengah jalan
            while sum(p.poll() is None for p in K.values()) >= 3:
                time.sleep(0.2)
            K['D  ' + f.name] = jalan([sys.executable, str(f)], env=env)
        rekam = len(K) - 1
        for f in sorted((RS / 'alat').glob('uji_silang_*.py')):
            K['E  ' + f.name] = jalan([sys.executable, str(f)], env=env)
        for nama, p in K.items():
            o = p.communicate()[0]
            lapor(nama + ' selesai', p.returncode == 0, '' if p.returncode == 0 else o[-800:])
        baru = sorted(pathlib.Path(t).rglob('*.gz'))
        for g in baru:
            r = g.relative_to(t)
            lama = RS / 'data' / r
            lapor(f'D  {r.as_posix()} identik', lama.exists() and lama.read_bytes() == g.read_bytes())
        lapor(f'D  perekam menghasilkan kunci ({len(baru)})', len(baru) >= rekam)

lulus = 'LULUS (C, D, E dilewati)' if '--cepat' in sys.argv else 'SEMUA LULUS'
print(f"\n{lulus if not gagal else f'{gagal} GAGAL'}")
sys.exit(1 if gagal else 0)
