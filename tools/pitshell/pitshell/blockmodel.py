"""Block model grid reguler (indeks [i, j, k] = X, Y, Z naik), masker air / di dalam pit, wilayah."""
from dataclasses import dataclass

import numpy as np


@dataclass
class Model:
    xc: np.ndarray
    yc: np.ndarray
    zc: np.ndarray
    B: float
    frac: np.ndarray
    grade: np.ndarray
    topo: np.ndarray
    pit: np.ndarray
    frac2: np.ndarray | None = None
    grade2: np.ndarray | None = None

    @property
    def shape(self):
        return self.frac.shape


_KUNCI = ['xc', 'yc', 'zc', 'frac', 'grade', 'topo', 'pit']


def simpan_model(m, path):
    d = {k: getattr(m, k) for k in _KUNCI}
    d['B'] = np.array(m.B)
    if m.frac2 is not None:
        d['frac2'], d['grade2'] = m.frac2, m.grade2
    np.savez(path, **d)


def muat_model(path):
    z = np.load(path)
    ada2 = 'frac2' in z.files
    return Model(**{k: z[k] for k in _KUNCI}, B=float(z['B']),
                 frac2=z['frac2'] if ada2 else None, grade2=z['grade2'] if ada2 else None)


def masker(m):
    """(air, inpit, terbuka): air = pusat di atas topo atau topo NaN; inpit = bukan air dan di atas pit;
    terbuka = pusat di atas pit. Pit NaN dianggap sama dengan topo."""
    ZZ = m.zc[None, None, :]
    topo = m.topo[:, :, None]
    pit = np.where(np.isnan(m.pit), m.topo, m.pit)[:, :, None]
    air = (ZZ > topo) | np.isnan(topo)
    inpit = ~air & (ZZ > pit)
    terbuka = ZZ > pit
    return air, inpit, terbuka


def wilayah_poligon(m, P):
    """Masker 2D kolom yang pusatnya di dalam poligon P (K, 2)."""
    from matplotlib.path import Path as _Jalur   # impor di sini: backend GC-Ex memakai modul ini tanpa matplotlib
    GX, GY = np.meshgrid(m.xc, m.yc, indexing='ij')
    w = _Jalur(np.asarray(P, float)[:, :2]).contains_points(np.c_[GX.ravel(), GY.ravel()]).reshape(GX.shape)
    if not w.any():
        raise ValueError('Poligon wilayah tidak memuat satu pun pusat kolom block model.')
    return w
