import numpy as np, pytest
from pitshell.blockmodel import muat_model, simpan_model, masker, wilayah_poligon
from sintetis import model_kotak


def test_masker_air_dan_inpit():
    m = model_kotak(nx=4, ny=4, nz=4, topo=100.0, pit=90.0)   # zc 82.5, 87.5, 92.5, 97.5
    m.topo[0, 0] = np.nan; m.topo[1, 1] = 95.0
    air, inpit, terbuka = masker(m)
    assert air[0, 0].all()                                 # topo NaN -> seluruh kolom air
    assert air[1, 1].tolist() == [False, False, False, True]
    assert inpit[2, 2].tolist() == [False, False, True, True]
    assert not inpit[0, 0].any() and not (inpit & air).any()
    assert terbuka[2, 2].tolist() == [False, False, True, True]


def test_pit_nan_dianggap_topo():
    m = model_kotak(nx=2, ny=2, nz=4, topo=100.0); m.pit[:] = np.nan
    air, inpit, terbuka = masker(m)
    assert not inpit.any() and not terbuka.any()


def test_simpan_muat_identik(tmp_path):
    m = model_kotak(ore=[(3, 4, 5, .8, 2.5)]); m.frac2 = m.frac * .5; m.grade2 = m.grade + 1
    simpan_model(m, tmp_path / 'm.npz'); n = muat_model(tmp_path / 'm.npz')
    for k in ['xc', 'yc', 'zc', 'frac', 'grade', 'topo', 'pit', 'frac2', 'grade2']:
        assert np.array_equal(getattr(m, k), getattr(n, k))
    assert n.B == m.B and n.shape == (20, 20, 10)


def test_muat_tanpa_domain2(tmp_path):
    m = model_kotak(); simpan_model(m, tmp_path / 'm.npz')
    n = muat_model(tmp_path / 'm.npz'); assert n.frac2 is None and n.grade2 is None


def test_wilayah_poligon():
    m = model_kotak(nx=8, ny=8, x0=0, y0=0)   # pusat 2.5, 7.5, ...
    w = wilayah_poligon(m, np.array([[10, 10], [30, 10], [30, 30], [10, 30]]))
    assert w.shape == (8, 8) and w.sum() == 16 and w[2:6, 2:6].all()


def test_wilayah_kosong_galat():
    m = model_kotak(nx=8, ny=8, x0=0, y0=0)
    with pytest.raises(ValueError, match='tidak memuat'):
        wilayah_poligon(m, np.array([[500, 500], [510, 500], [510, 510]]))
