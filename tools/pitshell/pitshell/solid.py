"""Wireframe solid (STR + DTM Surpac) dan uji titik-dalam berbasis paritas garis sejajar sumbu X."""
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from pitshell.io_surpac import baca_str, baca_dtm


@dataclass
class Solid:
    nama: str
    V: np.ndarray   # (n, 3) x, y, z
    T: np.ndarray   # (m, 3) indeks titik 0-based


def baca_solid(str_path, dtm_path):
    """Titik semua segmen STR berurutan = indeks DTM."""
    seg = baca_str(str_path)
    V = np.vstack(seg) if seg else np.zeros((0, 3))
    T = baca_dtm(dtm_path)
    if not len(V) or not len(T):
        raise ValueError(f'{Path(str_path).name} / {Path(dtm_path).name}: wireframe tidak berisi titik atau segitiga.')
    if len(T) and T.max() >= len(V):
        raise ValueError(f'{Path(dtm_path).name}: DTM merujuk titik ke-{T.max() + 1} tetapi '
                         f'{Path(str_path).name} hanya berisi {len(V)} titik: file string tidak cocok.')
    return Solid(Path(dtm_path).stem, V, T)


class IndeksYZ:
    """Bin segitiga pada bidang YZ untuk mencari perpotongan garis sejajar sumbu X."""

    def __init__(self, V, T):
        V = np.asarray(V, float); T = np.asarray(T, np.int64)
        self.tri = V[T]                                   # (nt, 3, 3)
        nt = len(T)
        self.y0, y1 = V[:, 1].min(), V[:, 1].max()
        self.z0, z1 = V[:, 2].min(), V[:, 2].max()
        self.ny = self.nz = max(1, min(256, int(np.ceil(np.sqrt(nt)))))
        self.cy = (y1 - self.y0) / self.ny or 1.0
        self.cz = (z1 - self.z0) / self.nz or 1.0
        # perturbasi kecil agar garis tidak tepat melewati tepi / sudut segitiga
        self.gy = 1.37e-7 * (self.cy + self.cz); self.gz = 2.71e-7 * (self.cy + self.cz)
        ty, tz = self.tri[:, :, 1], self.tri[:, :, 2]
        i0 = np.clip(np.floor((ty.min(1) - self.y0) / self.cy), 0, None).astype(int)
        i1 = np.clip(np.floor((ty.max(1) - self.y0) / self.cy), None, self.ny - 1).astype(int)
        j0 = np.clip(np.floor((tz.min(1) - self.z0) / self.cz), 0, None).astype(int)
        j1 = np.clip(np.floor((tz.max(1) - self.z0) / self.cz), None, self.nz - 1).astype(int)
        sel = [[] for _ in range(self.ny * self.nz)]
        for t in range(nt):
            for j in range(j0[t], j1[t] + 1):
                for i in range(i0[t], i1[t] + 1):
                    sel[i + self.ny * j].append(t)
        self.sel = [np.array(s, np.int64) for s in sel]

    def silang(self, y, z):
        """Koordinat X (terurut) tempat garis sejajar sumbu X di (y, z) menembus permukaan."""
        y += self.gy; z += self.gz
        i = int(np.floor((y - self.y0) / self.cy)); j = int(np.floor((z - self.z0) / self.cz))
        if i < 0 or j < 0 or i >= self.ny or j >= self.nz:
            return np.zeros(0)
        t = self.tri[self.sel[i + self.ny * j]]
        if not len(t):
            return np.zeros(0)
        a, b, c = t[:, 0], t[:, 1], t[:, 2]
        d = (b[:, 1] - a[:, 1]) * (c[:, 2] - a[:, 2]) - (c[:, 1] - a[:, 1]) * (b[:, 2] - a[:, 2])
        ok = np.abs(d) >= 1e-12
        d = np.where(ok, d, 1.0)
        u = ((y - a[:, 1]) * (c[:, 2] - a[:, 2]) - (c[:, 1] - a[:, 1]) * (z - a[:, 2])) / d
        v = ((b[:, 1] - a[:, 1]) * (z - a[:, 2]) - (y - a[:, 1]) * (b[:, 2] - a[:, 2])) / d
        ok &= (u >= 0) & (v >= 0) & (u + v <= 1)
        x = a[:, 0] + u * (b[:, 0] - a[:, 0]) + v * (c[:, 0] - a[:, 0])
        return np.sort(x[ok])


def dalam_solid(sol, P, indeks=None):
    """True bila titik di dalam solid: jumlah perpotongan di kiri titik ganjil."""
    P = np.asarray(P, float).reshape(-1, 3)
    I = indeks or IndeksYZ(sol.V, sol.T)
    out = np.zeros(len(P), bool)
    for n, (x, y, z) in enumerate(P):
        out[n] = np.count_nonzero(I.silang(y, z) < x) % 2 == 1
    return out
