"""Data bor: tabel CSV, desurvey minimum curvature, komposit, intercept (logika prototipe Pit Shell Optimization)."""
import re
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

RE = {'id': r'^(hole_?id|holeid|bhid|dhid|hole|drillhole|hole_?name|name)$', 'x': r'^(x|east|easting|e|x_?collar)$',
      'y': r'^(y|north|northing|n|y_?collar)$', 'z': r'^(z|rl|elev|elevation|elevasi|z_?collar)$',
      'az': r'^(az|azi|azim|azimuth|azimut|brg|bearing)$', 'dip': r'^(dip|incl|inclination)$',
      'at': r'^(depth|at|distance|md|kedalaman|survey_?depth)$', 'dari': r'^(from|dari|depth_?from|mfrom|from_?m)$',
      'ke': r'^(to|sampai|ke|depth_?to|mto|to_?m)$'}


def baca_tabel(path):
    L = [x for x in Path(path).read_text(encoding='utf-8-sig', errors='replace').splitlines() if x.strip()]
    if not L:
        return [], []
    pis = ';' if (';' in L[0] and ',' not in L[0]) else ('\t' if '\t' in L[0] else ',')
    sp = lambda x: [v.strip().strip('"') for v in x.split(pis)]
    return sp(L[0]), [sp(x) for x in L[1:]]


def _kolom(kolom, kunci, wajib=None, apa=''):
    for i, c in enumerate(kolom):
        if re.match(RE[kunci], c.strip(), re.I):
            return i
    if wajib:
        raise ValueError(f'{apa}: kolom {wajib} tidak ditemukan (judul kolom: {", ".join(kolom)}).')
    return -1


def _angka(s):
    try:
        return float(s)
    except (TypeError, ValueError):
        return float('nan')


def arah_vektor(az, dip, konvensi='negBawah'):
    a = np.radians(az); d = np.radians(-dip if konvensi == 'posBawah' else dip)
    return np.array([np.sin(a) * np.cos(d), np.cos(a) * np.cos(d), np.sin(d)])


def desurvey(stasiun, x, y, z):
    """stasiun: [(md, vektor satuan)] terurut naik. Kembalikan f(md array) -> (n, 3)."""
    md = np.array([s[0] for s in stasiun], float); V = np.array([s[1] for s in stasiun], float)
    P = [np.array([x, y, z], float)]
    for i in range(1, len(md)):
        a, b, dm = V[i - 1], V[i], md[i] - md[i - 1]
        be = np.arccos(np.clip(a @ b, -1, 1))
        rf = 2 / be * np.tan(be / 2) if be > 1e-9 else 1.0
        P.append(P[-1] + dm / 2 * (a + b) * rf)
    P = np.array(P)

    def f(m):
        m = np.atleast_1d(np.asarray(m, float)); out = np.empty((len(m), 3))
        for n, q in enumerate(m):
            i = int(np.searchsorted(md, q, side='left'))
            if i >= len(md) or len(md) == 1:
                out[n] = P[-1] + V[-1] * (q - md[-1])
            elif i == 0:
                out[n] = P[0] + V[0] * (q - md[0])
            else:
                t = (q - md[i - 1]) / ((md[i] - md[i - 1]) or 1)
                out[n] = P[i - 1] + (P[i] - P[i - 1]) * t
        return out
    return f


@dataclass
class Bor:
    lubang: dict = field(default_factory=dict)
    collar: dict = field(default_factory=dict)
    interval: dict = field(default_factory=dict)
    tanpa_collar: int = 0


def _sel(r, i):
    """Isi sel; '' bila baris lebih pendek dari judul kolom atau kolom tidak ada."""
    return r[i] if 0 <= i < len(r) else ''


def muat_bor(collar, assay, survey=None, kolom_kadar='Au', konvensi='negBawah'):
    CK, CB = baca_tabel(collar); AK, AB = baca_tabel(assay)
    ci, cx, cy, cz = (_kolom(CK, 'id', 'HOLEID', 'Collar'), _kolom(CK, 'x', 'X/EAST', 'Collar'),
                      _kolom(CK, 'y', 'Y/NORTH', 'Collar'), _kolom(CK, 'z', 'Z/RL', 'Collar'))
    caz, cdp = _kolom(CK, 'az'), _kolom(CK, 'dip')
    ai, af, at = _kolom(AK, 'id', 'HOLEID', 'Assay'), _kolom(AK, 'dari', 'FROM', 'Assay'), _kolom(AK, 'ke', 'TO', 'Assay')
    kk = str(kolom_kadar).strip().lower()
    ag = next((i for i, c in enumerate(AK) if c.strip().lower() == kk), -1)
    if ag < 0:
        raise ValueError(f'Assay: kolom kadar "{kolom_kadar}" tidak ada (judul kolom: {", ".join(AK)}).')
    sur = {}
    if survey:
        SK, SB = baca_tabel(survey)
        si, sa, saz, sd = (_kolom(SK, 'id', 'HOLEID', 'Survey'), _kolom(SK, 'at', 'DEPTH/AT', 'Survey'),
                           _kolom(SK, 'az', 'AZIMUTH', 'Survey'), _kolom(SK, 'dip', 'DIP', 'Survey'))
        for r in SB:
            md, az, dp = _angka(_sel(r, sa)), _angka(_sel(r, saz)), _angka(_sel(r, sd))
            if np.isfinite(md + az + dp):
                sur.setdefault(_sel(r, si), []).append((md, arah_vektor(az, dp, konvensi)))
    b = Bor()
    for r in CB:
        x, y, z = _angka(_sel(r, cx)), _angka(_sel(r, cy)), _angka(_sel(r, cz))
        if not np.isfinite(x + y + z):
            continue
        hid = _sel(r, ci)
        st = sorted(sur.get(hid, []), key=lambda s: s[0])
        if not st:
            az = _angka(_sel(r, caz)) if caz >= 0 else 0.0
            dp = _angka(_sel(r, cdp))
            st = [(0.0, arah_vektor(az, dp, konvensi) if np.isfinite(az + dp) else np.array([0, 0, -1.0]))]
        if st[0][0] > 0:
            st = [(0.0, st[0][1])] + st
        b.lubang[hid] = desurvey(st, x, y, z); b.collar[hid] = (x, y, z)
    for r in AB:
        hid = _sel(r, ai)
        if hid not in b.lubang:
            b.tanpa_collar += 1; continue
        a, e, g = _angka(_sel(r, af)), _angka(_sel(r, at)), _angka(_sel(r, ag))
        if not np.isfinite(a + e) or e <= a or not np.isfinite(g):
            continue
        b.interval.setdefault(hid, []).append((a, e, max(g, 0.0)))
    return b


def komposit(iv, panjang, min_frak):
    iv = sorted(iv)
    if not iv:
        return []
    a0, b1, out, s = iv[0][0], max(x[1] for x in iv), [], iv[0][0]
    while s < b1 - 1e-9:
        e = min(s + panjang, b1); L = G = 0.0
        for a, b, g in iv:
            o = min(e, b) - max(s, a)
            if o > 0:
                L += o; G += o * g
        if L > 0 and L >= min_frak * panjang - 1e-9:
            out.append((s, e, G / L, L))
        s += panjang
    return out


def intercept(iv, cutoff):
    out, c = [], None
    for a, b, g in sorted(iv):
        if g < cutoff:
            c = None; continue
        if c is not None and a - c[1] <= 0.01:
            c[1] = b; c[2] += b - a; c[3] += (b - a) * g
        else:
            c = [a, b, b - a, (b - a) * g]; out.append(c)
    return [(a, b, G / L, L) for a, b, L, G in out]


def sampel(bor, komposit_m=None, min_frak=0.5):
    rows = []
    for hid, iv in bor.interval.items():
        L = komposit(iv, komposit_m, min_frak) if komposit_m else [(a, b, g, b - a) for a, b, g in iv]
        if not L:
            continue
        P = bor.lubang[hid](np.array([(a + b) / 2 for a, b, _, _ in L]))
        rows.append(np.c_[P, [g for _, _, g, _ in L]])
    return np.vstack(rows) if rows else np.zeros((0, 4))


def intercept_bor(bor, cutoff):
    """(n, 7): x, y, z, kadar, panjang, ux, uy — ux, uy = komponen horizontal vektor satuan 3D lubang."""
    rows = []
    for hid, iv in bor.interval.items():
        f = bor.lubang[hid]
        for a, b, g, L in intercept(iv, cutoff):
            q, u, w = f(np.array([(a + b) / 2, a, b]))
            d = w - u; n = np.linalg.norm(d) or 1.0
            rows.append([*q, g, L, d[0] / n, d[1] / n])
    return np.array(rows).reshape(-1, 7)
