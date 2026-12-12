"""Adaptor data antara kajian Z4 (di luar repo, PITSHELL_Z4_DATA) ke format paket. Data Z4 tidak pernah masuk repo.
Folder data berisi data_antara/, regresi/ dan wilayah_z4.json (kode sektor + kotak koordinat per skenario)."""
import json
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
    # definisi wilayah (kode sektor, kotak koordinat) adalah data proyek nyata: dibaca dari folder data, tidak ditulis di repo
    W = json.loads((Path(folder) / 'wilayah_z4.json').read_text(encoding='utf-8'))
    GX, GY = np.meshgrid(m.xc, m.yc, indexing='ij')
    wil = {k: np.isin(sec, v) for k, v in W['sektor'].items()}
    for k, (x1, x2, y1, y2) in W.get('kotak', {}).items():
        w = (GX >= x1) & (GX <= x2) & (GY >= y1) & (GY <= y2)
        for kec in W.get('kotak_kecuali', {}).get(k, []):
            w &= ~wil[kec]
        wil[k] = w
    for k, bagian in W.get('gabungan', {}).items():
        wil[k] = np.logical_or.reduce([wil[b] for b in bagian])
    return m, wil


def jalankan_z4(folder, sk):
    m, wil = muat_z4(folder); e = Ekonomi()
    _, _, _, nb, pm = siapkan(m, e, POLA_SILANG, larang_tepi=False)
    return cari_lantai(m, e, nb, pm, wil[sk], ParamLantai(cakram=cakram_lantai(25, m.B)))
