"""Baca / tulis string (STR) dan DTM Surpac. Kolom Surpac: Y, X, Z; larik di paket ini selalu X, Y, Z."""
import datetime
import re
import struct
from pathlib import Path

import numpy as np

NL = '\r\n'
_BULAN = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']
_PENUTUP_SEG = f'0, 0.000, 0.000, 0.000,{NL}'
_AKHIR = f'0, 0.000, 0.000, 0.000, END{NL}'


def tanggal_surpac(d=None):
    d = d or datetime.date.today()
    return f'{d.day:02d}-{_BULAN[d.month - 1]}-{d.year % 100:02d}'


def _header(nama, tanggal, judul):
    return f'{nama},{tanggal},,{judul}{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}'


def _baca_str_ascii(teks):
    seg, cur = [], []
    for baris in teks.splitlines()[2:]:
        r = [c.strip() for c in baris.split(',')]
        if len(r) < 4 or r[0] == '':
            continue
        if r[0] == '0':
            if cur:
                seg.append(np.array(cur)); cur = []
            continue
        try:
            cur.append((float(r[2]), float(r[1]), float(r[3])))
        except ValueError:
            pass
    if cur:
        seg.append(np.array(cur))
    return seg


def _baca_str_biner(b):
    # rekaman: penanda b'Aa/' lalu '>3d' Y, X, Z; jarak antar penanda 31 byte = string yang sama
    pos = [m.start() for m in re.finditer(rb'Aa/', b)]
    seg = []
    for n, i in enumerate(pos):
        y, x, z = struct.unpack('>3d', b[i + 3:i + 27])
        if n == 0 or i - pos[n - 1] != 31:
            seg.append([])
        seg[-1].append((x, y, z))
    return [np.array(s) for s in seg]


def baca_str(path):
    b = Path(path).read_bytes()
    # biner: berisi penanda rekaman b'Aa/' dan byte yang tidak lazim di teks (NUL / kontrol / >0x7F)
    if b'Aa/' in b:
        try:
            b.decode('ascii')
            biner = b'\0' in b
        except UnicodeDecodeError:
            biner = True
        if biner:
            return _baca_str_biner(b)
    return _baca_str_ascii(b.decode('latin1'))


def baca_dtm(path):
    tri = []
    for baris in Path(path).read_bytes().decode('latin1').splitlines():
        r = [c.strip() for c in baris.split(',')]
        if len(r) >= 4 and all(c.isdigit() for c in r[:4]):
            tri.append((int(r[1]) - 1, int(r[2]) - 1, int(r[3]) - 1))
    return np.array(tri, dtype=np.int64).reshape(-1, 3)


def tulis_str_dtm(dasar, P, T, judul, tanggal):
    dasar = Path(dasar); nama = dasar.name
    with open(dasar.with_name(nama + '.str'), 'w', newline='') as f:
        f.write(_header(nama, tanggal, judul))
        for x, y, z in P:
            f.write(f'1,{y:.3f},{x:.3f},{z:.3f},{NL}')
        f.write(_PENUTUP_SEG + _AKHIR)
    with open(dasar.with_name(nama + '.dtm'), 'w', newline='') as f:
        f.write(f'{nama}.str,{NL}0, 0.000, 0.000, 0.000, END{NL}OBJECT, 1, {NL}TRISOLATION, 1, {NL}')
        for i, (a, b, c) in enumerate(T, 1):
            f.write(f'{i}, {a + 1}, {b + 1}, {c + 1}, 0, 0, 0,{NL}')
        f.write(f'END{NL}')


def tulis_outline(path, poligon, judul, tanggal):
    path = Path(path)
    with open(path, 'w', newline='') as f:
        f.write(_header(path.stem, tanggal, judul))
        for no, p, ket in poligon:
            p = np.asarray(p, float)
            if np.hypot(*(p[0, :2] - p[-1, :2])) > 0.01:
                p = np.vstack([p, p[:1]])
            for x, y, z in p:
                f.write(f'{no},{y:.3f},{x:.3f},{z:.3f},{ket},{NL}')
            f.write(_PENUTUP_SEG)
        f.write(_AKHIR)
