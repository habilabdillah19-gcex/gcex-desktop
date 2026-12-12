"""Permukaan shell, triangulasi, outline crest / lantai, verifikasi volume (logika exp.py kajian Z4)."""
import contourpy
import numpy as np
from scipy.interpolate import RegularGridInterpolator
from scipy.spatial import Delaunay


def _pit(m):
    return np.where(np.isnan(m.pit), m.topo, m.pit)


def permukaan_shell(add, m):
    """(Z, tergali): Z = min(pit, dasar blok tergali terdalam) per kolom."""
    tergali = add.any(2)
    k = np.argmax(add, 2)
    bot = np.where(tergali, m.zc[k] - m.B / 2, np.inf)
    return np.fmin(_pit(m), bot), tergali


def triangulasi(m, Z, maks_sisi=None):
    maks_sisi = 1.44 * m.B if maks_sisi is None else maks_sisi
    GX, GY = np.meshgrid(m.xc, m.yc, indexing='ij')
    ok = np.isfinite(Z)
    P = np.c_[GX[ok], GY[ok], Z[ok]]
    if len(P) < 3 or np.linalg.matrix_rank(P[:, :2] - P[0, :2]) < 2:
        return P, np.zeros((0, 3), np.int64)          # kurang dari 3 titik / segaris: tidak ada segitiga
    T = Delaunay(P[:, :2]).simplices
    e = np.max([np.hypot(*(P[T[:, i], :2] - P[T[:, (i + 1) % 3], :2]).T) for i in range(3)], 0)
    return P, T[e < maks_sisi].astype(np.int64)


def _kontur(m, mask):
    X = np.r_[m.xc[0] - m.B, m.xc, m.xc[-1] + m.B]
    Y = np.r_[m.yc[0] - m.B, m.yc, m.yc[-1] + m.B]
    g = contourpy.contour_generator(x=X, y=Y, z=np.pad(mask.astype(float), 1).T, line_type='Separate')
    return [p for p in g.lines(0.5) if len(p) >= 3]


def outline(m, tergali, Z, rl_lantai=None):
    """[(1, titik, 'crest pushback'), ..., (2, titik, 'lantai RL x'), ...]; titik (K, 3) X, Y, Z."""
    ok = np.isfinite(Z)
    Zi = np.where(ok, Z, Z[ok].mean() if ok.any() else 0.0)
    fz = RegularGridInterpolator((m.xc, m.yc), Zi, bounds_error=False, fill_value=None)
    out = [(1, np.c_[p, fz(p)], 'crest pushback') for p in _kontur(m, tergali)]
    if tergali.any():
        rl = float(Z[tergali].min()) if rl_lantai is None else float(rl_lantai)
        F = tergali & (np.abs(Z - rl) < 0.1)
        out += [(2, np.c_[p, np.full(len(p), rl)], f'lantai RL {rl:.1f}') for p in _kontur(m, F)]
    return out


def cek_volume(add, Z, m):
    """Selisih relatif volume di antara permukaan pit dan shell terhadap volume blok tergali."""
    vb = add.sum() * m.B ** 3
    vs = np.nansum(np.where(add.any(2), _pit(m) - Z, 0)) * m.B ** 2
    return abs(vs - vb) / max(vb, 1e-9)


def gabung_permukaan(Zs, pit):
    out = np.array(pit, float)
    for Z in Zs:
        out = np.fmin(out, Z)
    return out
