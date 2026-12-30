"""Penulis acuan block model Surpac .mdl Version 4.0 (biner big-endian, octree). Hanya pustaka bawaan Python.
Hasilnya diperiksa byte demi byte terhadap penulis GC-Ex Drill Hole (NY.mdlSynth + bxMdlBytes); lihat periksa_mdl.js."""
import struct
AKHIR = bytes([255, 255, 255, 224, 255, 255, 255, 255])

def kunci(level, ix, iy, iz):
    """Indeks sel (ix, iy, iz) pada tingkat `level` -> dua uint32 (hi, lo).
    Digit tingkat l = x*4 + y*2 + z (bit ke level-l). Tingkat 1-3 mulai bit 5, 4-9 mulai bit 14, >= 10 di lo."""
    hi, lo = level, 0
    for l in range(1, level + 1):
        b = level - l
        d = ((ix >> b & 1) << 2) | ((iy >> b & 1) << 1) | (iz >> b & 1)
        if l <= 3: hi |= d << (5 + 3 * (l - 1))
        elif l <= 9: hi |= d << (14 + 3 * (l - 4))
        else: lo |= d << (3 * (l - 10))
    return hi, lo

def tulis(path, nama, asal, minimum, luas, atribut, blok, L=10):
    """asal = sudut minimum (x, y, z); minimum = ukuran sub-blok terkecil; luas = panjang model per sumbu.
    atribut = [(nama, desimal, nilai_bawaan)] semuanya real; blok = [(cx, cy, cz, sx, sy, sz, [nilai...])].
    L = jumlah tingkat octree, WAJIB >= 10 (kurang dari itu Surpac hanya membaca 1 blok), maksimum 19."""
    assert 10 <= L <= 19
    akar = [m * 2 ** L for m in minimum]
    h = b'### Block Model ###\nVersion 4.0\n' + b'\0' + nama.encode() + b'.mdl\0\0' + struct.pack('>3i', 1, L, L)
    h += struct.pack('>9d', *asal, *akar, *luas) + struct.pack('>2i', 0, len(atribut))
    for n, des, d in atribut:
        h += n.encode() + b'\0' + struct.pack('>3i', 0, des, 2) + struct.pack('>d', d) + b'\0'
    h += struct.pack('>i', 0)
    rek = []
    for cx, cy, cz, sx, sy, sz, v in blok:
        lv = 0
        while akar[0] / 2 ** lv > sx * 1.0000001: lv += 1
        i = [round((c - s / 2 - a) / s) for c, s, a in zip((cx, cy, cz), (sx, sy, sz), asal)]
        urut = 0                                       # urutan rekaman = urutan octree (digit tingkat demi tingkat)
        for l in range(1, L + 1):
            d = [(q << (L - lv)) >> (L - l) & 1 for q in i]; urut = urut * 8 + d[0] * 4 + d[1] * 2 + d[2]
        rek.append((urut, struct.pack('>2I', *kunci(lv, *i)) + struct.pack('>%dd' % len(v), *v)))
    rek.sort(key=lambda q: q[0])
    open(path, 'wb').write(h + b''.join(q[1] for q in rek) + AKHIR)
