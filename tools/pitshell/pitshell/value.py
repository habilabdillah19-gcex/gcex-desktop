"""Nilai ekonomi blok dan statistik shell (logika opt3.py kajian Z4)."""
from dataclasses import dataclass, replace

import numpy as np


@dataclass
class Ekonomi:
    harga: float = 3000.0       # USD per satuan logam (oz)
    recovery: float = 0.8
    cutoff: float = 0.5         # g/t
    proses: float = 25.0        # USD/t ore
    tambang: float = 3.0        # USD/t batuan
    sg: float = 2.7
    per_gram: float = 31.1035   # gram per satuan harga

    def skala(self, rf):
        return replace(self, harga=self.harga * rf)


@dataclass
class NilaiBlok:
    val: np.ndarray
    v1: np.ndarray
    v2: np.ndarray
    pakai1: np.ndarray


def _v(frac, grade, e, rev, syarat_frac):
    with np.errstate(invalid='ignore'):
        ok = grade >= e.cutoff
        if syarat_frac:
            ok &= frac > 0
        ok &= np.isfinite(frac)
        return np.where(ok, np.nan_to_num(frac) * (np.nan_to_num(grade) * rev - e.proses), 0.0)


def nilai_blok(m, e, inpit):
    rev = e.recovery * e.harga / e.per_gram
    v1 = _v(m.frac, m.grade, e, rev, False)
    v2 = _v(m.frac2, m.grade2, e, rev, True) if m.frac2 is not None else np.zeros_like(v1)
    val = m.B ** 3 * e.sg * (np.maximum(v1, v2) - e.tambang)
    val[inpit] = 0
    return NilaiBlok(val=val, v1=v1, v2=v2, pakai1=v1 >= v2)


def statistik(add, m, e, nb, satuan_sr='bcmt'):
    ton = m.B ** 3 * e.sg
    with np.errstate(invalid='ignore'):
        g1 = np.nan_to_num(m.grade)
        ore1 = ton * np.nan_to_num(m.frac) * (g1 >= e.cutoff)
        g2 = np.nan_to_num(m.grade2) if m.grade2 is not None else np.zeros_like(ore1)
        ore2 = ton * np.nan_to_num(m.frac2) * (g2 >= e.cutoff) if m.frac2 is not None else np.zeros_like(ore1)
    ore_b = np.where(nb.pakai1, ore1, ore2)
    ore = float((ore_b * add).sum())
    gm = float((np.where(nb.pakai1, ore1 * g1, ore2 * g2) * add).sum())
    tot = float(add.sum() * ton)
    limbah = tot - ore
    sr = limbah / e.sg / max(ore, 1) if satuan_sr == 'bcmt' else limbah / max(ore, 1)
    dom2 = float((np.where(~nb.pakai1, ore2, 0) * add).sum())
    return {'tot': tot, 'ore': ore, 'kadar': gm / max(ore, 1), 'logam_g': gm, 'limbah': limbah,
            'sr': sr, 'satuan_sr': satuan_sr, 'nilai': float(nb.val[add].sum()), 'porsi_dom2': dom2 / max(ore, 1)}
