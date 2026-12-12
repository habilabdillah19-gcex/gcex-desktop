import numpy as np

from pitshell.bor import muat_bor, intercept_bor
from pitshell.estimasi import Grid
from pitshell.solid import Solid
from pitshell.vein import ParamVein, domain_vein
from sintetis import tulis_bor, lempeng

V60 = np.array([np.cos(np.radians(60)), 0, -np.sin(np.radians(60))])   # az 90 dip -60
KORIDOR = np.array([[10295., 19990.], [10295., 20410.]])                # sengaja digeser 5 m ke barat
G = Grid(10200., 19990., 100., 5., 40, 84, 30)


def intercept_vein(tmp_path):
    """Vein tegak fiktif x = 10300, tebal sebenarnya 2 m, kadar 5, dibor az 90 dip -60."""
    lubang = []
    for y in range(20050, 20351, 25):
        for zt in (210, 170):
            t = (250 - zt) / np.sin(np.radians(60))
            lubang.append((10300 - t * V60[0], y, 90, -60, int(t + 30)))
    f = tulis_bor(tmp_path, 'V', lubang, lambda p: 5.0 if abs(p[0] - 10300) < 1 else 0.05)
    bor = muat_bor(f['collar'], f['assay'], f['survey'])
    return intercept_bor(bor, 0.5)


def test_vein_tegak_kembali_ke_trace(tmp_path):
    ic = intercept_vein(tmp_path)
    frac, grade, info = domain_vein(G, ic, KORIDOR, ParamVein(), [])
    isi = frac > 0
    kol = np.flatnonzero(isi.any(axis=(1, 2)))
    assert len(kol) and (abs(G.xc[kol] - 10300) <= G.B).all()
    assert np.allclose(frac[isi], 0.5, atol=0.02)        # tebal 2 < MMW 2,5 → 2,5/5
    assert np.allclose(grade[isi], 4.0, atol=0.05)       # 5·2/2,5
    assert info['intercept'] == len(ic) and info['blok'] == int(isi.sum())


def test_intercept_di_dalam_wireframe_dibuang(tmp_path):
    ic = intercept_vein(tmp_path)
    wf = Solid('wf', *lempeng((10300., 20200., 190.), 300, 100, 30))   # melingkupi semua intercept
    frac, _, info = domain_vein(G, ic, KORIDOR, ParamVein(luar_wf=True), [wf])
    assert frac.sum() == 0 and info['intercept'] == 0
    frac2, _, _ = domain_vein(G, ic, KORIDOR, ParamVein(luar_wf=False), [wf])
    assert frac2.sum() > 0


def test_intercept_kurang_dari_minimum():
    ic = np.array([[10300., 20200., 200., 5., 4., .5, 0.]])
    frac, grade, info = domain_vein(G, ic, KORIDOR, ParamVein(min_sampel=2), [])
    assert frac.sum() == 0 and grade.sum() == 0
    assert info['intercept'] == 1 and info['blok'] == 0 and 'kosong' in info['pesan']


def test_cutoff_nol_bin_tanpa_bobot():
    # intercept berkadar 0 lolos cutoff 0 → bin tanpa bobot L·g tidak boleh memberi NaN
    ic = np.array([[10300., 20100., 200., 0., 4., .5, 0.], [10300., 20105., 190., 0., 4., .5, 0.],
                   [10300., 20250., 200., 5., 4., .5, 0.], [10300., 20255., 190., 5., 4., .5, 0.]])
    frac, grade, info = domain_vein(G, ic, KORIDOR, ParamVein(cutoff=0.0), [])
    assert np.isfinite(frac).all() and np.isfinite(grade).all() and info['blok'] > 0


def test_bin_nol_ditolak():
    import pytest
    with pytest.raises(ValueError, match='bin'):
        domain_vein(G, np.zeros((3, 7)), KORIDOR, ParamVein(bin=0), [])
