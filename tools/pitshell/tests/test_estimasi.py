import numpy as np
import pytest

from pitshell.estimasi import Grid, ParamIDW, grid_otomatis, raster_permukaan, estimasi_domain
from pitshell.solid import Solid
from sintetis import lempeng, di_lempeng

C, ES, ED, EN = np.array([10250., 20250., 180.]), 40, 30, 8


def bidang(f, x0=10000, x1=10500, y0=20000, y1=20500, d=50.):
    xs = np.arange(x0, x1 + 1, d); ys = np.arange(y0, y1 + 1, d); n = len(xs)
    P = np.array([(x, y, f(x, y)) for y in ys for x in xs]); T = []
    for j in range(len(ys) - 1):
        for i in range(n - 1):
            a = j * n + i; T += [(a, a + 1, a + n + 1), (a, a + n + 1, a + n)]
    return Solid('bidang', P, np.array(T))


def test_grid_otomatis():
    s = Solid('l', *lempeng(C, ES, ED, EN))
    topo = bidang(lambda x, y: 260.0)
    g = grid_otomatis([s], np.zeros((0, 4)), [topo], B=5.0, buffer=20.0)
    lo, hi = s.V.min(0), s.V.max(0)
    assert g.x0 == np.floor((lo[0] - 20) / 5) * 5 and g.y0 == np.floor((lo[1] - 20) / 5) * 5
    assert g.z0 == np.floor((lo[2] - 5) / 5) * 5
    assert g.nx == int(np.ceil((hi[0] + 20 - g.x0) / 5)) and g.nz == int(np.ceil((260 - g.z0) / 5)) + 1
    assert np.allclose(g.xc[:2], g.x0 + np.array([2.5, 7.5]))
    # tanpa wireframe → kotak sampel
    smp = np.array([[0, 0, 0, 1], [100, 50, 20, 1.]])
    g2 = grid_otomatis([], smp, [], B=10.0, buffer=0.0)
    assert (g2.x0, g2.y0, g2.z0, g2.nx, g2.ny) == (0, 0, -10, 10, 5)
    with pytest.raises(ValueError, match='terlalu besar'):
        grid_otomatis([s], np.zeros((0, 4)), [topo], B=0.2, buffer=20.0)


def test_raster_bidang_miring():
    g = Grid(10100., 20100., 0., 10., 20, 20, 5)
    z = raster_permukaan(g, [bidang(lambda x, y: 260 + 0.02 * (x - 10000))])
    assert np.allclose(z, 260 + 0.02 * (g.xc[:, None] - 10000) + 0 * g.yc[None, :])
    g2 = Grid(10450., 20100., 0., 10., 20, 5, 5)          # sebagian di luar bidang
    z2 = raster_permukaan(g2, [bidang(lambda x, y: 250.)])
    assert np.isnan(z2[-1]).all() and np.isfinite(z2[0]).all()


def sampel_seragam(n=3000, nilai=lambda p: np.full(len(p), 2.0), seed=0):
    rng = np.random.default_rng(seed)
    P = C + rng.uniform(-50, 50, (n, 3))
    return np.column_stack([P, nilai(P)])


def grid_lempeng(B=5.0):
    s = Solid('l', *lempeng(C, ES, ED, EN))
    return s, grid_otomatis([s], np.zeros((0, 4)), [], B=B, buffer=10.0)


def test_volume_lempeng():
    s, g = grid_lempeng()
    frac, grade, lap = estimasi_domain(g, [s], sampel_seragam(), ParamIDW(nsub=2))
    vol = 8 * ES * ED * EN
    assert abs(frac.sum() * g.B ** 3 - vol) / vol < 0.03
    assert abs(lap[0]['volume'] - vol) / vol < 0.03 and lap[0]['tidak_terestimasi'] < 0.05


def test_kadar_di_dalam():
    s, g = grid_lempeng()
    frac, grade, lap = estimasi_domain(g, [s], sampel_seragam(), ParamIDW())
    assert np.allclose(grade[frac > 0], 2.0, atol=1e-5)
    assert frac.max() <= 1.0 and lap[0]['sampel'] == np.count_nonzero(di_lempeng(sampel_seragam()[:, :3], C, ES, ED, EN))


def test_cap_persentil():
    s, g = grid_lempeng()
    smp = sampel_seragam(nilai=lambda p: np.full(len(p), 1.0))
    dalam = np.flatnonzero(di_lempeng(smp[:, :3], C, ES, ED, EN))
    smp[dalam[0], 3] = 1000.0
    _, grade, lap = estimasi_domain(g, [s], smp, ParamIDW(cap_persen=99.5))
    au = np.sort(smp[dalam, 3])
    assert lap[0]['cap'] == au[int(np.floor(99.5 / 100 * (len(au) - 1) + 1e-9))] == 1.0
    assert grade.max() <= 1.0 + 1e-6


def test_solid_tanpa_sampel():
    s, g = grid_lempeng()
    jauh = np.array([[0, 0, 0, 5.0]])
    frac, grade, lap = estimasi_domain(g, [s], jauh, ParamIDW())
    assert frac.sum() == 0 and lap[0]['sampel'] == 0 and lap[0]['tidak_terestimasi'] == 1.0


def test_k_kurang_dari_min_sampel():
    # prototipe menghitung min sampel pada semua sampel dalam radius sebelum dipotong ke k
    s, g = grid_lempeng()
    frac, grade, lap = estimasi_domain(g, [s], sampel_seragam(), ParamIDW(k=1, min_sampel=2))
    assert lap[0]['tidak_terestimasi'] < 0.05 and np.allclose(grade[frac > 0], 2.0)


def test_str_kosong_ditolak(tmp_path):
    from pitshell.solid import baca_solid
    (tmp_path / 'k.str').write_text('k,12-Dec-26,,\r\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\r\n0, 0.000, 0.000, 0.000, END\r\n')
    (tmp_path / 'k.dtm').write_text('k.str,\r\n0, 0.000, 0.000, 0.000, END\r\nOBJECT, 1,\r\nTRISOLATION, 1,\r\nEND\r\n')
    with pytest.raises(ValueError, match='tidak berisi titik'):
        baca_solid(tmp_path / 'k.str', tmp_path / 'k.dtm')


def test_estimasi_bertahap_sama(monkeypatch):
    # subcell diproses per potongan agar memori terbatas; hasil harus identik
    import pitshell.estimasi as est
    s, g = grid_lempeng()
    smp = sampel_seragam(nilai=lambda p: 1 + (p[:, 0] - C[0]) / 50)
    f1, g1, l1 = estimasi_domain(g, [s], smp, ParamIDW())
    monkeypatch.setattr(est, 'POTONG', 257)
    f2, g2, l2 = estimasi_domain(g, [s], smp, ParamIDW())
    assert np.array_equal(f1, f2) and np.allclose(g1, g2) and l1 == l2


def test_puncak_grid_dari_raster_topo():
    # topo kasar (verteks 1 km) yang tidak punya verteks di dalam kotak tetap menentukan puncak grid
    s = Solid('l', *lempeng(C, ES, ED, EN))
    topo = bidang(lambda x, y: 230 + 0.1 * (x - 9000), x0=9000, x1=11000, y0=19000, y1=21000, d=1000.)
    g = grid_otomatis([s], np.zeros((0, 4)), [topo], B=5.0, buffer=20.0)
    zt = np.nanmax(raster_permukaan(g, [topo]))
    assert zt > s.V[:, 2].max() + 50
    assert g.z0 + g.nz * g.B >= zt
