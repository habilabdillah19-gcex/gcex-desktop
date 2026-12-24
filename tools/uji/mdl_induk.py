# -*- coding: utf-8 -*-
"""Block model .mdl octree sintetis (blok INDUK + sub-blok) dan hitung ulang volume harapan per sub-blok minimum.

Dipakai uji regresi GC-Ex Block Model (`uji_regresi_bm.py`) dan GC-Ex Drillhole (`uji_regresi_dh.py`) untuk bug
"blok induk octree dinilai dari pusatnya saja" (umpan balik Mine Design Accuracy, 15 Des 2026; acuan Pit Studio 0.1.39).
Penulis berkas sama dengan `tulis_mdl_induk()` di `uji_regresi_ps.py`, tetapi asalnya bisa dipilih.

Model: kotak 4 x 4 x 4 blok induk 48 x 48 x 24 m (level 2). Satu blok induk (pojok bawah) dipecah habis menjadi
sub-blok minimum 6 x 6 x 3 m (level 5). Atribut au (induk 2,0; sub-blok 0,5) dan sg 2,5. Data fiktif.
"""
import math
import struct
from pathlib import Path

L5, MN = 5, (6.0, 6.0, 3.0)
RT = tuple(v * 2 ** L5 for v in MN)          # akar 192 x 192 x 96 m


def tulis(path, o):
    """Tulis .mdl Version 4.0 di asal o = (x0, y0, z0). Hasil: daftar blok [((cx, cy, cz), (sx, sy, sz), au)]."""
    i32, f64 = (lambda v: struct.pack('>i', v)), (lambda v: struct.pack('>d', v))
    nama = Path(path).stem
    H = [b'### Block Model ###\nVersion 4.0\n', b'\0', nama.encode() + b'.mdl', b'\0', b'\0', bytes(12)]
    for v in tuple(o) + RT + RT:
        H.append(f64(v))
    H += [i32(0), i32(2)]
    for n, d in (('au', 0.0), ('sg', 2.6)):
        H += [n.encode(), b'\0', i32(0), i32(2), i32(2), f64(d), b'\0']
    H.append(i32(0))
    out = bytearray(b''.join(H))
    B = []

    def rec(lv, ix, iy, iz, au):
        dg = ixb = 0
        for l in range(1, lv + 1):
            b = lv - l
            d = (((ix >> b) & 1) << 2) | (((iy >> b) & 1) << 1) | ((iz >> b) & 1)
            if l <= 3:
                dg |= d << (3 * (l - 1))
            else:
                ixb |= d << (3 * (l - 4))
        out.extend(struct.pack('>II', (ixb << 14) | (dg << 5) | lv, 0) + f64(au) + f64(2.5))
        s = tuple(RT[a] * 2.0 ** -lv for a in range(3))
        B.append(((o[0] + (ix + .5) * s[0], o[1] + (iy + .5) * s[1], o[2] + (iz + .5) * s[2]), s, au))

    for ix in range(4):
        for iy in range(4):
            for iz in range(4):
                if (ix, iy, iz) == (0, 0, 0):
                    for jx in range(8):
                        for jy in range(8):
                            for jz in range(8):
                                rec(5, jx, jy, jz, 0.5)
                else:
                    rec(2, ix, iy, iz, 2.0)
    out += b'\xff' * 8 + bytes(16)
    Path(path).write_bytes(bytes(out))
    return B


def dalam(poly, x, y):
    """Titik di dalam poligon (ray crossing, sama dengan rpPip)."""
    c, n = False, len(poly)
    for i in range(n):
        (ax, ay), (bx, by) = poly[i], poly[i - 1]
        if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax:
            c = not c
    return c


def harapan(B, z1=None, poly=None, tz=None, bh=None, br=0.0, sg=2.5):
    """Hitung ulang per sub-blok minimum (pusat sub-blok): z <= z1, di dalam poligon, z <= tz(x, y).
    Hasil: {'vol', 'ton', 'nb', 'bench': {k: vol}} dengan k = floor((z - br) / bh)."""
    v, nb, bench = 0.0, 0, {}
    for c, s, _au in B:
        n = [max(1, round(s[a] / MN[a])) for a in range(3)]
        d = [s[a] / n[a] for a in range(3)]
        w = d[0] * d[1] * d[2]
        ada = False
        for i in range(n[0]):
            x = c[0] - s[0] / 2 + (i + .5) * d[0]
            for j in range(n[1]):
                y = c[1] - s[1] / 2 + (j + .5) * d[1]
                if poly and not dalam(poly, x, y):
                    continue
                for k in range(n[2]):
                    z = c[2] - s[2] / 2 + (k + .5) * d[2]
                    if (z1 is not None and z > z1) or (tz is not None and z > tz(x, y)):
                        continue
                    v += w
                    ada = True
                    if bh:
                        q = math.floor((z - br) / bh + 1e-9)
                        bench[q] = bench.get(q, 0.0) + w
        nb += ada
    return {'vol': v, 'ton': v * sg, 'nb': nb, 'bench': bench}
