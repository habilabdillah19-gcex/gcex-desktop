"""Domain vein konseptual dari intercept bor (port domainVein prototipe; umum dari evein/evdom kajian Z4)."""
from dataclasses import dataclass

import numpy as np
from scipy.spatial import cKDTree

from pitshell.solid import IndeksYZ


@dataclass
class ParamVein:
    koridor: float = 12.0       # setengah lebar koridor dari garis tengah (m)
    cutoff: float = 0.5
    luar_wf: bool = True        # buang intercept di dalam wireframe GC/EXP
    mmw: float = 2.5            # lebar tambang minimum (m)
    top: float = 20.0           # top cut kadar
    tebal_min: float = 0.2
    tebal_maks: float = 6.0
    bin: float = 20.0           # interval trace sepanjang koridor (m)
    radius: float = 30.0
    k: int = 12
    min_sampel: int = 2
    pangkat: float = 2.0
    jarak_min: float = 2.0      # jarak minimum di bobot IDW


class _Polyline:
    def __init__(self, P):
        self.P = np.asarray(P, float)[:, :2]
        self.cum = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(self.P, axis=0).T))])
        self.L = self.cum[-1]

    def proyeksi(self, x, y):
        """(s, offset kiri positif, tx, ty, di luar ujung)."""
        best = None; n = len(self.P)
        for i in range(1, n):
            a = self.P[i - 1]; v = self.P[i] - a; L2 = v @ v or 1.0
            t = ((x - a[0]) * v[0] + (y - a[1]) * v[1]) / L2; tc = min(1.0, max(0.0, t))
            d = np.hypot(x - a[0] - tc * v[0], y - a[1] - tc * v[1])
            if best is None or d < best[0]:
                L = np.sqrt(L2); tx, ty = v / L
                best = (d, self.cum[i - 1] + tc * L, (x - a[0]) * -ty + (y - a[1]) * tx, tx, ty,
                        (i == 1 and t < 0) or (i == n - 1 and t > 1))
        return best[1:]

    def titik(self, s):
        """(x, y, normal kiri nx, ny) di jarak s."""
        s = min(self.L, max(0.0, s)); i = 1
        while i < len(self.P) - 1 and self.cum[i] < s:
            i += 1
        L = self.cum[i] - self.cum[i - 1] or 1.0; t = (s - self.cum[i - 1]) / L
        d = (self.P[i] - self.P[i - 1]) / L
        q = self.P[i - 1] + t * (self.P[i] - self.P[i - 1])
        return q[0], q[1], -d[1], d[0]


def domain_vein(g, intercept, garis, p, solids=()):
    """frac, grade (nx,ny,nz) dan info. intercept: (n,7) x, y, z, kadar, panjang, ux, uy."""
    if not p.bin > 0:
        raise ValueError(f'Vein konseptual: interval trace (bin) harus > 0, bukan {p.bin}.')
    S = np.asarray(intercept, float).reshape(-1, 7)
    frac = np.zeros(g.shape); grade = np.zeros(g.shape); B = g.B
    dalam = np.zeros(len(S), bool)
    if p.luar_wf:
        for sol in solids:
            lo, hi = sol.V.min(0), sol.V.max(0); I = IndeksYZ(sol.V, sol.T)
            for q in np.flatnonzero(~dalam & ((S[:, :3] >= lo) & (S[:, :3] <= hi)).all(1)):
                dalam[q] = np.count_nonzero(I.silang(S[q, 1], S[q, 2]) < S[q, 0]) % 2 == 1
    pl = _Polyline(garis)
    pil = []
    for q in range(len(S)):
        x, y, z, gr, L, ux, uy = S[q]
        if dalam[q] or gr < p.cutoff:
            continue
        s, off, tx, ty, luar = pl.proyeksi(x, y)
        if luar or abs(off) > p.koridor:
            continue
        tt = min(p.tebal_maks, max(p.tebal_min, L * abs(ux * ty - uy * tx)))   # tebal sebenarnya terhadap jurus
        pil.append((s, off, z, gr, L, tt))
    minS = max(1, int(round(p.min_sampel)))
    info = {'intercept': len(pil), 'blok': 0, 'volume': 0.0, 'kadar_rata': 0.0}
    if len(pil) < minS:
        info['pesan'] = (f'Vein konseptual: hanya {len(pil)} intercept di koridor '
                         '(di luar wireframe, ≥ cut-off); domain kosong.')
        return frac, grade, info
    A = np.array(pil); s_, off_, z_, g_, L_, tt_ = A.T
    # trace: offset tertimbang L·kadar per interval s, dihaluskan rata-rata bergerak 3
    kb = np.floor(s_ / p.bin) * p.bin + p.bin / 2
    bs = np.unique(kb)
    w_ = L_ * g_
    off0 = np.array([np.sum((w_ * off_)[kb == b]) / np.sum(w_[kb == b]) if np.sum(w_[kb == b]) > 0
                     else off_[kb == b].mean() for b in bs])                # bin tanpa bobot L·g: rata-rata biasa
    off = np.array([off0[max(0, i - 1):i + 2].mean() for i in range(len(off0))])
    pohon = cKDTree(np.column_stack([s_, z_]))
    K = max(1, int(round(p.k)))
    kq = min(max(K, minS), len(A))          # min sampel dihitung sebelum dipotong ke k (seperti prototipe)
    zc = g.zc; kk = np.arange(g.nz)
    s = max(0.0, bs[0] - p.bin / 2); s1 = min(pl.L, bs[-1] + p.bin / 2)
    while s <= s1 + 1e-9:
        x, y, nx_, ny_ = pl.titik(s); o = float(np.interp(s, bs, off))
        x += o * nx_; y += o * ny_
        i = int(np.floor((x - g.x0) / B)); j = int(np.floor((y - g.y0) / B))
        if 0 <= i < g.nx and 0 <= j < g.ny:
            d, n = pohon.query(np.column_stack([np.full(g.nz, s), zc]), k=kq, distance_upper_bound=p.radius)
            d = d.reshape(g.nz, kq); n = n.reshape(g.nz, kq)
            ada = np.isfinite(d) & (d < p.radius)
            ok = ada.sum(1) >= minS
            d, n, ada = d[:, :K], n[:, :K], ada[:, :K]
            n = np.minimum(n, len(A) - 1)
            w = np.where(ada, 1.0 / np.maximum(d, p.jarak_min) ** p.pangkat, 0.0)
            sw = np.where(ok, w.sum(1), 1.0)
            gv = (w * np.minimum(g_[n], p.top)).sum(1) / sw
            th = (w * tt_[n]).sum(1) / sw
            wm = np.maximum(th, p.mmw); f = np.minimum(1.0, wm / B)
            up = ok & (f > frac[i, j, kk])
            frac[i, j, up] = f[up]; grade[i, j, up] = (gv * th / wm)[up]
        s += B / 2
    isi = frac > 0
    info.update(blok=int(isi.sum()), volume=float(frac.sum() * B ** 3),
                kadar_rata=float((frac * grade).sum() / frac.sum()) if isi.any() else 0.0)
    info['pesan'] = (f"Vein konseptual: {info['intercept']} intercept di koridor, {info['blok']} blok, "
                     f"volume lebar ore {info['volume']:.0f} m³, kadar terdilusi rata-rata {info['kadar_rata']:.2f}.")
    return frac, grade, info
