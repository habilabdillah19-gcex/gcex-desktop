"""Adaptor data antara kajian Z4 (di luar repo, PITSHELL_Z4_DATA) ke format paket. Data Z4 tidak pernah masuk repo."""
from pathlib import Path
import numpy as np
from pitshell.blockmodel import Model
from pitshell.value import Ekonomi
from pitshell.precedence import POLA_SILANG
from pitshell.mincut import siapkan
from pitshell.floor_search import ParamLantai, cakram_lantai, cari_lantai


def muat_z4(folder):
    d = Path(folder) / 'data_antara'
    bm = np.load(d / 'bm.npz'); s = np.load(d / 'surf_blk.npz'); ev = np.load(d / 'evein_dom.npz')
    sec = np.load(d / 'sec.npy', allow_pickle=True)
    m = Model(xc=s['xc'], yc=s['yc'], zc=s['zc'], B=5.0, frac=(bm['of'] - bm['unest']).clip(0), grade=np.load(d / 'g.npy'),
              topo=s['topo'], pit=s['fin'], frac2=ev['frac'], grade2=ev['gr'])
    GX, GY = np.meshgrid(m.xc, m.yc, indexing='ij')
    BT = np.isin(sec, ['SEKTOR_C', 'SEKTOR_C2'])
    ST = (GX >= 100000) & (GX <= 100170) & (GY >= 200000) & (GY <= 200430) & ~BT
    wil = {'SSE': np.isin(sec, ['SEKTOR_A', 'SEKTOR_A2']), 'BD': np.isin(sec, ['SEKTOR_B', 'SEKTOR_B2']), 'BT': BT, 'ST': ST, 'TG': BT | ST}
    return m, wil


def jalankan_z4(folder, sk):
    m, wil = muat_z4(folder); e = Ekonomi()
    _, _, _, nb, pm = siapkan(m, e, POLA_SILANG, larang_tepi=False)
    return cari_lantai(m, e, nb, pm, wil[sk], ParamLantai(cakram=cakram_lantai(25, m.B)))
