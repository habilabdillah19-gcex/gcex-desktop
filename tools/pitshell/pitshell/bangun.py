"""Bangun model.npz dari data proyek: bor GC/EXP, wireframe GC/EXP, topo, pit final, vein konseptual."""
from dataclasses import asdict

import numpy as np

from pitshell.blockmodel import Model
from pitshell.bor import intercept_bor, muat_bor, sampel
from pitshell.estimasi import ParamIDW, estimasi_domain, grid_otomatis, raster_permukaan
from pitshell.io_surpac import baca_str
from pitshell.solid import baca_solid
from pitshell.vein import ParamVein, domain_vein

SET = ('GC', 'EXP')


def _polyline_terpanjang(path):
    seg = [s for s in baca_str(path) if len(s) >= 2]
    if not seg:
        raise ValueError('Vein konseptual: polyline koridor butuh minimal 2 titik.')
    return max(seg, key=lambda s: np.hypot(*np.diff(s[:, :2], axis=0).T).sum())[:, :2]


def gabung_domain(fG, gG, fE, gE, mode):
    """Domain 1 dari GC dan EXP. prioritas: GC dipakai, sisa blok (1 − fG) diisi EXP, kadar tertimbang fraksi;
    logam: domain dengan frac·kadar terbesar."""
    if mode == 'logam':
        pakai = (fG * gG >= fE * gE) & (fG > 0)
        return np.where(pakai, fG, fE), np.where(pakai, gG, gE)
    fe = np.minimum(fE, 1.0 - fG)
    f = fG + fe
    return f, np.where(f > 0, (fG * gG + fe * gE) / np.where(f > 0, f, 1.0), 0.0)


def bangun_model(cfg):
    """cfg: blok, buffer, kolom_kadar, konvensi, bor {GC/EXP: (collar, assay, survey|None)}, wf {GC/EXP: [(str, dtm)]},
    topo (str, dtm), pit (str, dtm)|None, sampel {GC/EXP: semua|gc|exp}, gabung prioritas|logam, komposit (m|None),
    sisa_komposit (%), idw ParamIDW, vein ParamVein|None, koridor STR. → (Model, laporan)."""
    B = float(cfg.get('blok', 10.0)); buf = float(cfg.get('buffer', 100.0))
    idw = cfg.get('idw') or ParamIDW(); vp = cfg.get('vein'); gabung = cfg.get('gabung', 'prioritas')
    if gabung not in ('prioritas', 'logam'):
        raise ValueError(f"gabung harus 'prioritas' atau 'logam', bukan {gabung!r}.")
    if not cfg.get('topo'):
        raise ValueError('Surface topografi (.str + .dtm) wajib.')
    lap = {'bor': {}, 'domain': {}, 'gabung': gabung}
    bor, smp = {}, {}
    for s in SET:
        b = (cfg.get('bor') or {}).get(s)
        if not b:
            continue
        collar, assay, survey = (list(b) + [None])[:3]
        bor[s] = muat_bor(collar, assay, survey, cfg.get('kolom_kadar', 'Au'), cfg.get('konvensi', 'negBawah'))
        smp[s] = sampel(bor[s], cfg.get('komposit'), float(cfg.get('sisa_komposit', 50)) / 100)
        lap['bor'][s] = {'lubang': len(bor[s].lubang), 'sampel': len(smp[s]), 'assay_tanpa_collar': bor[s].tanpa_collar}
    if not bor:
        raise ValueError('Data proyek: berikan collar dan assay bor GC dan/atau EXP.')
    wf = {s: [baca_solid(a, d) for a, d in (cfg.get('wf') or {}).get(s, [])] for s in SET}
    if not wf['GC'] and not wf['EXP'] and vp is None:
        raise ValueError('Data proyek: berikan wireframe GC dan/atau EXP, atau aktifkan vein konseptual.')
    topo_s = [baca_solid(*cfg['topo'])]
    semua = np.vstack([smp[s] for s in smp])
    g = grid_otomatis(wf['GC'] + wf['EXP'], semua, topo_s, B, buf)
    lap['grid'] = {'x0': g.x0, 'y0': g.y0, 'z0': g.z0, 'B': g.B, 'nx': g.nx, 'ny': g.ny, 'nz': g.nz}

    def ambil(pil):
        a = [smp[s] for s in SET if s in smp and (pil == 'semua' or pil == s.lower())]
        return np.vstack(a) if a else np.zeros((0, 4))

    hasil = {}
    for s in SET:
        if wf[s]:
            f, gr, l = estimasi_domain(g, wf[s], ambil((cfg.get('sampel') or {}).get(s, 'semua')), idw)
            hasil[s] = (f, gr); lap['domain'][s] = l
    nol = np.zeros(g.shape)
    fG, gG = hasil.get('GC', (nol, nol)); fE, gE = hasil.get('EXP', (nol, nol))
    frac, grade = gabung_domain(fG, gG, fE, gE, gabung)
    frac2 = grade2 = None
    if vp is not None:
        if not cfg.get('koridor'):
            raise ValueError('Vein konseptual: berikan polyline STR garis tengah koridor.')
        ic = np.vstack([intercept_bor(bor[s], vp.cutoff) for s in bor])
        frac2, grade2, info = domain_vein(g, ic, _polyline_terpanjang(cfg['koridor']), vp, wf['GC'] + wf['EXP'])
        lap['vein'] = info
    topo = raster_permukaan(g, topo_s)
    if cfg.get('pit'):
        pit = raster_permukaan(g, [baca_solid(*cfg['pit'])])
        pit = np.where(np.isfinite(pit) & np.isfinite(topo), np.fmin(pit, topo), np.where(np.isnan(pit), topo, pit))
    else:
        pit = topo.copy()
    lap['parameter'] = {'idw': asdict(idw), 'vein': asdict(vp) if vp is not None else None,
                        'komposit': cfg.get('komposit'), 'sisa_komposit': cfg.get('sisa_komposit', 50),
                        'sampel': cfg.get('sampel') or {}, 'blok': B, 'buffer': buf}
    lap['topo_kolom_kosong'] = int(np.isnan(topo).sum())
    m = Model(xc=g.xc, yc=g.yc, zc=g.zc, B=g.B, frac=frac, grade=grade, topo=topo, pit=pit, frac2=frac2, grade2=grade2)
    return m, lap
