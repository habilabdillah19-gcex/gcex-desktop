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


def tulis_bor(folder, set_, lubang, kadar_fn, z_fn=lambda x, y: 250.0):
    """Tulis collar/survey/assay CSV fiktif. lubang: daftar (x, y, az, dip, kedalaman); assay 1 m; kadar = kadar_fn(p)."""
    from pathlib import Path
    folder = Path(folder)
    col = ['HOLEID,EAST,NORTH,RL,DEPTH']; sv = ['HOLEID,DEPTH,AZIMUTH,DIP']; asy = ['HOLEID,FROM,TO,Au']
    for n, (x, y, az, dp, dep) in enumerate(lubang):
        hid = f'{set_}{n:04d}'; z = z_fn(x, y)
        col.append(f'{hid},{x},{y},{z:.3f},{dep}'); sv += [f'{hid},0,{az},{dp}', f'{hid},{dep},{az},{dp}']
        a, d = np.radians(az), np.radians(dp); v = np.array([np.sin(a) * np.cos(d), np.cos(a) * np.cos(d), np.sin(d)])
        for f in range(int(dep)):
            p = np.array([x, y, z]) + v * (f + .5)
            asy.append(f'{hid},{f},{f + 1},{kadar_fn(p):.4f}')
    out = {}
    for nm, rows in [('collar', col), ('survey', sv), ('assay', asy)]:
        out[nm] = folder / f'{nm}_{set_}.csv'; out[nm].write_text('\n'.join(rows))
    return out


# lempeng miring fiktif: jurus utara, dip 60 ke timur
S_ = np.array([0, 1, 0.]); D_ = np.array([.5, 0, -np.sqrt(3) / 2]); N_ = np.array([np.sqrt(3) / 2, 0, .5])


def lempeng(c, es, ed, en):
    """Kotak miring berpusat c, setengah-lebar es (jurus), ed (kemiringan), en (normal) → (P, T)."""
    c = np.asarray(c, float)
    P = [c + a * es * S_ + b * ed * D_ + g * en * N_ for g in (-1, 1) for b in (-1, 1) for a in (-1, 1)]
    T = [(0, 2, 1), (1, 2, 3), (4, 5, 6), (5, 7, 6), (0, 1, 4), (1, 5, 4), (2, 6, 3), (3, 6, 7),
         (0, 4, 2), (2, 4, 6), (1, 3, 5), (3, 7, 5)]
    return np.array(P), np.array(T)


def di_lempeng(p, c, es, ed, en):
    q = np.asarray(p, float) - np.asarray(c, float)
    return (abs(q @ S_) <= es) & (abs(q @ D_) <= ed) & (abs(q @ N_) <= en)
