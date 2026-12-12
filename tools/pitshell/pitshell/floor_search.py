"""Pencarian lantai pushback (aturan dan urutan persis opt3.py kajian Z4)."""
import math
from dataclasses import dataclass, field

import numpy as np
from scipy.ndimage import binary_dilation, binary_opening, label

from .blockmodel import masker
from .value import statistik

_CR = np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], bool)   # kerucut silang per level (opt3)


def cakram_lantai(lebar, B):
    """Elemen struktur cakram selebar `lebar` m pada grid blok B m."""
    r = lebar / 2
    R = int(math.floor(r / B + 1e-9))
    d = np.arange(-R, R + 1)
    DX, DY = np.meshgrid(d, d, indexing='ij')
    return np.hypot(DX * B, DY * B) <= r + 1e-6


@dataclass
class ParamLantai:
    cakram: np.ndarray = field(default_factory=lambda: cakram_lantai(25, 5))
    sr_maks: float = 10.0
    satuan_sr: str = 'bcmt'
    min_ore: int = 2
    maks_iter: int = 10
    simpan_mask: bool = False   # True: tiap kandidat menyimpan maskernya (Pit Studio: kandidat lain bisa dipilih)


@dataclass
class Kandidat:
    rl: float
    komp: int
    sel: int
    st: dict
    mask: np.ndarray | None = None


def cari_lantai(m, e, nb, pemecah, wilayah, param):
    """Kembalikan (terbaik | None, kandidat terurut menurun menurut nilai)."""
    SE = param.cakram
    air, inpit, terbuka = masker(m)
    val = nb.val
    NX, NY, NZ = m.shape
    ZZ = m.zc[None, None, :]
    REG = np.broadcast_to(wilayah[:, :, None], m.shape)
    terbaik, kandidat = None, []
    for k in range(NZ):
        L = m.zc[k] - m.B / 2
        oreL = (val[:, :, k] > 0) & wilayah & ~terbuka[:, :, k] & ~air[:, :, k]
        if oreL.sum() < param.min_ore:
            continue
        cand = binary_dilation(oreL, structure=SE) & wilayah & ~air[:, :, k] & ~terbuka[:, :, k]
        cand &= ~pemecah.terlarang[:, :, k]     # sel yang kerucutnya mencapai blok larang tetap (tepi) bukan calon lantai
        cand = binary_opening(cand | terbuka[:, :, k], structure=SE) & cand
        lab2, n2 = label(cand)
        for cc in range(1, n2 + 1):
            lantai = lab2 == cc
            if (lantai & oreL).sum() < param.min_ore:
                continue
            paksa = np.zeros(m.shape, bool); paksa[:, :, k] = lantai
            kerucut = np.zeros(m.shape, bool); cur = lantai.copy()
            for kk in range(k, NZ):
                kerucut[:, :, kk] = cur
                cur = binary_dilation(cur, structure=_CR)
            larang = (~(REG | inpit) & ~kerucut) | (ZZ < L)
            lvl = np.zeros(m.shape, bool); lvl[:, :, k] = ~lantai
            larang |= lvl & ~inpit
            layak = True
            for _ in range(param.maks_iter):
                add = pemecah.selesaikan(paksa, larang)
                if not pemecah.layak:
                    layak = False
                    break
                lab, nl = label(add)
                buruk = np.zeros(m.shape, bool)
                for c in range(1, nl + 1):
                    cm = lab == c
                    kk = np.nonzero(cm)[2].min()
                    if (cm & paksa).any() and kk == k:
                        continue
                    reg = terbuka[:, :, kk] | add[:, :, kk]
                    op = binary_opening(reg, structure=SE)
                    buruk[:, :, kk] |= cm[:, :, kk] & ~op
                if not buruk.any():
                    break
                larang |= buruk & ~paksa & ~kerucut
            if not layak:      # lantai ini tidak bisa digali tanpa melanggar larangan tetap (blok tepi)
                continue
            st = statistik(add, m, e, nb, param.satuan_sr)
            kd = Kandidat(rl=float(L), komp=cc, sel=int(lantai.sum()), st=st, mask=add.copy() if param.simpan_mask else None)
            kandidat.append(kd)
            if st['sr'] < param.sr_maks and st['ore'] > 0 and (terbaik is None or st['nilai'] > terbaik.st['nilai']):
                if terbaik is not None and not param.simpan_mask:
                    terbaik.mask = None
                terbaik = kd
                terbaik.mask = add.copy()
    kandidat.sort(key=lambda r: -r.st['nilai'])
    return terbaik, kandidat
