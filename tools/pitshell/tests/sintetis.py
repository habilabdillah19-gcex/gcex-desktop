"""Pembuat model sintetis kecil (fiktif) untuk uji."""
import numpy as np
from pitshell.blockmodel import Model


def model_kotak(nx=20, ny=20, nz=10, B=5.0, ore=(), topo=100.0, pit=None, x0=1000.0, y0=2000.0):
    """ore: daftar (i, j, k, frac, grade). zc naik; puncak model = topo bila topo = 50 + nz*B."""
    xc = x0 + (np.arange(nx) + .5) * B; yc = y0 + (np.arange(ny) + .5) * B
    zc = topo - nz * B + (np.arange(nz) + .5) * B
    frac = np.zeros((nx, ny, nz)); grade = np.zeros((nx, ny, nz))
    for i, j, k, f, g in ore:
        frac[i, j, k] = f; grade[i, j, k] = g
    tp = np.full((nx, ny), float(topo)) if np.isscalar(topo) else np.asarray(topo, float)
    pt = tp.copy() if pit is None else (np.full((nx, ny), float(pit)) if np.isscalar(pit) else np.asarray(pit, float))
    return Model(xc=xc, yc=yc, zc=zc, B=B, frac=frac, grade=grade, topo=tp, pit=pt)
