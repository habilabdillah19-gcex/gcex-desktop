"""Pola dan busur precedence (blok bawah butuh blok di atasnya tergali)."""
import math

import numpy as np

# pola silang opt3.py: blok tepat di atas dan empat tetangga sisi di level atas (urutan opt3)
POLA_SILANG = [(0, 0, 1), (1, 0, 1), (-1, 0, 1), (0, 1, 1), (0, -1, 1)]


def _cakram(sudut, B, dz):
    r = dz * B / math.tan(math.radians(sudut))
    R = int(math.ceil(r / B)) + 1
    return {(di, dj) for dj in range(-R, R + 1) for di in range(-R, R + 1) if math.hypot(di * B, dj * B) <= r + 1e-6}


def pola_lereng(sudut, B, level=6):
    """Busur minimal sampai `level` level untuk sudut lereng global (derajat). Busur yang tersirat
    oleh gabungan busur level lebih rendah dibuang (port polaPrecedence prototipe)."""
    A, Re, busur_ = {}, {}, []
    for m in range(1, max(1, int(round(level))) + 1):
        P = _cakram(sudut, B, m)
        imp = set()
        for k in range(1, m):
            imp |= {(a1 + b1, a2 + b2) for a1, a2 in A[k] for b1, b2 in Re[m - k]}
        baru = sorted(P - imp, key=lambda t: (t[1], t[0]))
        A[m] = set(baru)
        Re[m] = imp | A[m]
        busur_ += [(di, dj, m) for di, dj in baru]
    return busur_


def busur(keep, sumber, pola, larang_tepi=False):
    """(a, b, tepi): busur id node a -> b (id = urutan np.nonzero(keep), C-order) dari blok `sumber & keep`.
    tepi: blok sumber yang punya busur keluar batas XY grid (diisi hanya bila larang_tepi)."""
    NX, NY, NZ = keep.shape
    node = np.full(keep.shape, -1, np.int64)
    node[keep] = np.arange(int(keep.sum()))
    I, J, K = np.nonzero(keep & sumber)
    tepi = np.zeros(keep.shape, bool)
    aa, bb = [], []
    for dx, dy, dz in pola:
        i2, j2, k2 = I + dx, J + dy, K + dz
        dalam_xy = (i2 >= 0) & (i2 < NX) & (j2 >= 0) & (j2 < NY)
        ok = dalam_xy & (k2 < NZ)
        if larang_tepi:
            luar = ~dalam_xy & (k2 < NZ)
            tepi[I[luar], J[luar], K[luar]] = True
        a = node[I[ok], J[ok], K[ok]]
        b = node[i2[ok], j2[ok], k2[ok]]
        m = b >= 0
        aa.append(a[m]); bb.append(b[m])
    return np.concatenate(aa), np.concatenate(bb), tepi
