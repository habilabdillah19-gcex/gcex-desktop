"""Grid block model, raster permukaan, dan estimasi subcell + IDW per solid (batas keras)."""
from dataclasses import dataclass

import numpy as np
from scipy.spatial import cKDTree

from pitshell.solid import IndeksYZ

BLOK_MAKS = 2e7
POTONG = 200_000          # subcell per potongan query IDW (batas memori)


@dataclass
class Grid:
    x0: float
    y0: float
    z0: float
    B: float
    nx: int
    ny: int
    nz: int

    @property
    def xc(self):
        return self.x0 + (np.arange(self.nx) + .5) * self.B

    @property
    def yc(self):
        return self.y0 + (np.arange(self.ny) + .5) * self.B

    @property
    def zc(self):
        return self.z0 + (np.arange(self.nz) + .5) * self.B

    @property
    def shape(self):
        return (self.nx, self.ny, self.nz)


def grid_otomatis(solids, sampel, topo_solids, B, buffer):
    """Kotak wireframe (atau sampel bila tanpa wireframe) ± buffer di XY; puncak = max(z wireframe, z topo di kotak)."""
    if solids:
        V = np.vstack([s.V for s in solids])
    else:
        V = np.asarray(sampel, float).reshape(-1, 4)[:, :3]
    if not len(V):
        raise ValueError('Grid otomatis butuh wireframe atau sampel bor.')
    lo, hi = V.min(0), V.max(0); b = buffer
    zt = hi[2]
    for t in topo_solids:
        m = (t.V[:, 0] >= lo[0] - b) & (t.V[:, 0] <= hi[0] + b) & (t.V[:, 1] >= lo[1] - b) & (t.V[:, 1] <= hi[1] + b)
        if m.any():
            zt = max(zt, t.V[m, 2].max())
    x0 = np.floor((lo[0] - b) / B) * B; y0 = np.floor((lo[1] - b) / B) * B; z0 = np.floor((lo[2] - B) / B) * B
    nx, ny = int(np.ceil((hi[0] + b - x0) / B)), int(np.ceil((hi[1] + b - y0) / B))
    if topo_solids and nx * ny <= BLOK_MAKS:
        # verteks topo kasar bisa jatuh di luar kotak: pakai juga permukaan di pusat kolom
        zr = raster_permukaan(Grid(float(x0), float(y0), float(z0), float(B), nx, ny, 1), topo_solids)
        if np.isfinite(zr).any():
            zt = max(zt, float(np.nanmax(zr)))
    g = Grid(float(x0), float(y0), float(z0), float(B), nx, ny, int(np.ceil((zt - z0) / B)) + 1)
    N = g.nx * g.ny * g.nz
    if N > BLOK_MAKS:
        raise ValueError(f'Grid {g.nx}×{g.ny}×{g.nz} ({N:,} blok) terlalu besar (batas {BLOK_MAKS:,.0f}). '
                         'Perbesar ukuran blok atau kurangi buffer.')
    return g


def raster_permukaan(g, solids):
    """Z maksimum permukaan di pusat kolom (barycentric pada XY); NaN di luar permukaan."""
    z = np.full((g.nx, g.ny), np.nan)
    for s in solids:
        V = s.V
        for ia, ib, ic in s.T:
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = V[ia], V[ib], V[ic]
            d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
            if abs(d) < 1e-12:
                continue
            i0 = max(0, int(np.ceil((min(ax, bx, cx) - g.x0) / g.B - .5)))
            i1 = min(g.nx - 1, int(np.floor((max(ax, bx, cx) - g.x0) / g.B - .5)))
            j0 = max(0, int(np.ceil((min(ay, by, cy) - g.y0) / g.B - .5)))
            j1 = min(g.ny - 1, int(np.floor((max(ay, by, cy) - g.y0) / g.B - .5)))
            if i1 < i0 or j1 < j0:
                continue
            X, Y = np.meshgrid(g.xc[i0:i1 + 1], g.yc[j0:j1 + 1], indexing='ij')
            u = ((by - cy) * (X - cx) + (cx - bx) * (Y - cy)) / d
            v = ((cy - ay) * (X - cx) + (ax - cx) * (Y - cy)) / d
            w = 1 - u - v
            ok = (u >= -1e-9) & (v >= -1e-9) & (w >= -1e-9)
            zz = np.where(ok, u * az + v * bz + w * cz, np.nan)
            blok = z[i0:i1 + 1, j0:j1 + 1]
            z[i0:i1 + 1, j0:j1 + 1] = np.fmax(blok, zz)
    return z


@dataclass
class ParamIDW:
    nsub: int = 2
    pangkat: float = 2.0
    k: int = 16
    radius: float = 25.0
    min_sampel: int = 2
    cap_persen: float = 99.5


def _subcell_dalam(g, sol, ns):
    """Pusat subcell (n,3) di dalam solid, lewat interval perpotongan garis sejajar X."""
    s = g.B / ns
    lo, hi = sol.V.min(0), sol.V.max(0)
    rng = []
    for d, o, n in ((0, g.x0, g.nx), (1, g.y0, g.ny), (2, g.z0, g.nz)):
        rng.append((max(0, int(np.ceil((lo[d] - o) / s - .5))), min(n * ns - 1, int(np.floor((hi[d] - o) / s - .5)))))
    (a0, a1), (b0, b1), (c0, c1) = rng
    I = IndeksYZ(sol.V, sol.T)
    out = []
    for c in range(c0, c1 + 1):
        z = g.z0 + (c + .5) * s
        for b in range(b0, b1 + 1):
            y = g.y0 + (b + .5) * s
            xs = I.silang(y, z)
            for m in range(0, len(xs) - 1, 2):
                aa = max(a0, int(np.ceil((xs[m] - g.x0) / s - .5)))
                ab = min(a1, int(np.floor((xs[m + 1] - g.x0) / s - .5)))
                if ab >= aa:
                    a = np.arange(aa, ab + 1)
                    out.append(np.column_stack([a, np.full(len(a), b), np.full(len(a), c)]))
    return (np.vstack(out) if out else np.zeros((0, 3), int)), I


def estimasi_domain(g, solids, sampel, p):
    """frac, grade (nx,ny,nz) dan laporan per solid; tiap solid hanya memakai sampel di dalamnya."""
    ns = max(1, int(round(p.nsub))); s = g.B / ns; w = 1.0 / ns ** 3
    K = max(1, int(round(p.k))); minS = max(1, int(round(p.min_sampel)))
    S = np.asarray(sampel, float).reshape(-1, 4)
    frac = np.zeros(g.shape); gs = np.zeros(g.shape); lap = []
    for sol in solids:
        idx, I = _subcell_dalam(g, sol, ns)
        lo, hi = sol.V.min(0) - 1, sol.V.max(0) + 1
        kand = np.flatnonzero(((S[:, :3] >= lo) & (S[:, :3] <= hi)).all(1))
        dalam = np.array([np.count_nonzero(I.silang(S[q, 1], S[q, 2]) < S[q, 0]) % 2 == 1 for q in kand], bool)
        pil = S[kand[dalam]] if len(kand) else np.zeros((0, 4))
        au = np.sort(pil[:, 3])
        cap = float(au[min(len(au) - 1, int(np.floor(p.cap_persen / 100 * (len(au) - 1) + 1e-9)))]) if len(au) else 0.0
        rata = float(au.mean()) if len(au) else 0.0
        nest = 0
        if len(idx) and len(pil):
            pohon = cKDTree(pil[:, :3])
            kq = min(max(K, minS), len(pil))   # min sampel dihitung sebelum dipotong ke k (seperti prototipe)
            for o in range(0, len(idx), max(1, int(POTONG))):
                ix = idx[o:o + max(1, int(POTONG))]
                P = np.column_stack([g.x0 + (ix[:, 0] + .5) * s, g.y0 + (ix[:, 1] + .5) * s, g.z0 + (ix[:, 2] + .5) * s])
                d, j = pohon.query(P, k=kq, distance_upper_bound=p.radius)
                d = d.reshape(len(P), kq); j = j.reshape(len(P), kq)
                ada = np.isfinite(d) & (d < p.radius)
                ok = ada.sum(1) >= minS
                d, j, ada = d[:, :K], j[:, :K], ada[:, :K]
                gv = np.minimum(pil[np.minimum(j, len(pil) - 1), 3], cap)
                wt = np.where(ada, 1.0 / np.maximum(d, 1.0) ** p.pangkat, 0.0)
                g_est = (wt * gv).sum(1) / np.where(ok, wt.sum(1), 1.0)
                q = ix[ok] // ns
                np.add.at(frac, (q[:, 0], q[:, 1], q[:, 2]), w)
                np.add.at(gs, (q[:, 0], q[:, 1], q[:, 2]), w * g_est[ok])
                nest += int(ok.sum())
        n = len(idx)
        lap.append({'nama': sol.nama, 'subcell': n, 'volume': n * s ** 3, 'sampel': int(len(pil)), 'rata': rata,
                    'cap': cap, 'tidak_terestimasi': (1 - nest / n) if n else 0.0})
    grade = np.where(frac > 0, gs / np.where(frac > 0, frac, 1), 0.0)
    return np.minimum(frac, 1.0), grade, lap
