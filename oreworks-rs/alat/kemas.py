# -*- coding: utf-8 -*-
"""Folder portabel Ore Works native: oreworks.exe, ow-render.exe, README, BACA_SAYA.txt, syarat, lisensi pihak ketiga.

Pakai: python alat/kemas.py <folder exe (target/release)> <folder keluaran>
Ditolak bila exe membutuhkan DLL yang tidak ada di Windows bawaan (mis. VC++ Redistributable).
Pola sama dengan blockmodel-rs/alat/kemas.py (fungsi baca tabel impor PE dipakai ulang dari sana).
"""
import importlib.util, json, pathlib, re, shutil, subprocess, sys

RS = pathlib.Path(__file__).resolve().parents[1]
REPO = RS.parent
_s = importlib.util.spec_from_file_location('kemas_bm', REPO / 'blockmodel-rs' / 'alat' / 'kemas.py')
_bm = importlib.util.module_from_spec(_s)
_s.loader.exec_module(_bm)
EXE = ('oreworks.exe', 'ow-render.exe')


def lisensi():
    m = json.loads(subprocess.check_output(['cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-msvc'], cwd=RS))
    simpul, pk = {n['id']: n for n in m['resolve']['nodes']}, {p['id']: p for p in m['packages']}
    lihat, tumpuk = set(), [next(p['id'] for p in m['packages'] if p['name'] == 'oreworks')]
    while tumpuk:
        i = tumpuk.pop()
        if i not in lihat:
            lihat.add(i)
            tumpuk += [d['pkg'] for d in simpul[i]['deps'] if any(k['kind'] in (None, 'build') for k in d['dep_kinds'])]
    # crate tertanam (vendor/egui) tidak punya 'source' tetapi tetap pihak ketiga
    L = sorted((pk[i] for i in lihat if pk[i]['name'] != 'oreworks'), key=lambda p: (p['name'], p['version']))
    tanpa = [p['name'] for p in L if not p['license'] and not p['license_file']]
    assert not tanpa, 'crate tanpa keterangan lisensi: %s' % tanpa
    teks = {}
    for p in L:
        for f in sorted(pathlib.Path(p['manifest_path']).parent.iterdir()):
            if f.is_file() and re.match(r'(?i)(licen[sc]e|copying|notice|unlicense)', f.name):
                t = '\n'.join(x.rstrip() for x in f.read_text(encoding='utf-8', errors='replace').strip().splitlines())
                teks.setdefault(t, []).append(p['name'])
    o = ['Ore Works (native) - komponen pihak ketiga', '=' * 42, '', '%d crate Rust ikut terkompilasi ke oreworks.exe (nama versi - lisensi - sumber):' % len(L), '']
    o += ['%s %s - %s - %s' % (p['name'], p['version'], p['license'] or 'lihat teks', p.get('repository') or 'https://crates.io/crates/' + p['name']) for p in L]
    o += ['', 'egui tertanam di vendor/egui dengan tambalan Ore Works (vendor/egui/PATCH-OREWORKS.md); lisensinya tetap MIT / Apache-2.0.',
          'Font: Liberation Sans (SIL OFL 1.1) dan DejaVu (lisensi Bitstream Vera / DejaVu); teksnya di bawah.', '', 'TEKS LISENSI', '=' * 12]
    for f in ('LISENSI-Liberation.txt', 'LISENSI-DejaVu.txt'):
        teks.setdefault((RS / 'aset' / f).read_text(encoding='utf-8', errors='replace').strip(), []).append(f[8:-4] + ' (font)')
    for t, n in teks.items():
        o += ['', '-' * 78, 'Dipakai oleh: ' + ', '.join(sorted(set(n))), '-' * 78, t]
    return '\n'.join(o) + '\n', len(L), len(teks)


def tulis(p, t):
    p.write_text(t, encoding='utf-8', newline='\r\n')


if __name__ == '__main__':
    src, ke = map(pathlib.Path, sys.argv[1:3])
    for e in EXE:
        d = _bm.dll(src / e)
        print(e, 'DLL:', ', '.join(d))
        asing = [x for x in d if re.search(r'vcruntime|msvcp|ucrtbase\.dll|libgcc|libstdc|libwinpthread', x)]
        if asing:
            sys.exit('DITOLAK: %s membutuhkan %s' % (e, ', '.join(asing)))
    # daftar lisensi dulu: bila gagal, tidak ada folder yang bisa ikut terbit tanpanya
    t, n, k = lisensi()
    (ke / 'Legal').mkdir(parents=True, exist_ok=True)
    for e in EXE:
        shutil.copyfile(src / e, ke / e)
    shutil.copyfile(RS / 'README.md', ke / 'README.md')
    tulis(ke / 'BACA_SAYA.txt', (RS / 'BACA_SAYA_PORTABEL.txt').read_text(encoding='utf-8'))
    for f in ('legal/SYARAT_PENGGUNAAN.txt', 'legal/PENAFIAN_MEREK.txt'):
        shutil.copyfile(REPO / f, ke / 'Legal' / pathlib.Path(f).name)
    tulis(ke / 'Legal' / 'LISENSI_PIHAK_KETIGA.txt', t)
    print('%s: oreworks.exe %.1f MB, %d crate, %d teks lisensi' % (ke, (src / EXE[0]).stat().st_size / 1e6, n, k))
