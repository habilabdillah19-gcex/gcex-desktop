import json

import numpy as np
import pytest

from pitshell.bangun import bangun_model
from pitshell.blockmodel import muat_model
from pitshell.cli import main
from pitshell.estimasi import ParamIDW
from pitshell.io_surpac import tulis_outline, tulis_str_dtm
from pitshell.vein import ParamVein
from sintetis import D_, di_lempeng, lempeng, tulis_bor

# data proyek FIKTIF (seperti prototipe-pso/uji_data_proyek.py, diperkecil)
GC = (np.array([10250., 20250., 180.]), 40, 30, 8)
EX = (np.array([10250., 20250., 180.]) + 30 * D_, 60, 50, 12)
topo = lambda x, y: 260 + 0.02 * (x - 10000)
pit_f = lambda x, y: min(topo(x, y), 200 + max(0, np.hypot(x - 10250, y - 20250) - 30))


def grid_surface(f, d=50.):
    xs = np.arange(9900, 10601, d); ys = np.arange(19900, 20601, d); n = len(xs)
    P = np.array([(x, y, f(x, y)) for y in ys for x in xs]); T = []
    for j in range(len(ys) - 1):
        for i in range(n - 1):
            a = j * n + i; T += [(a, a + 1, a + n + 1), (a, a + n + 1, a + n)]
    return P, np.array(T)


def kadar(p):
    return 3.0 if di_lempeng(p, *GC) else 1.5 if di_lempeng(p, *EX) else 0.05


@pytest.fixture(scope='module')
def proyek(tmp_path_factory):
    d = tmp_path_factory.mktemp('proyek')
    tulis_str_dtm(d / 'wf_gc', *lempeng(*GC), 'wf', '12-Dec-26')
    tulis_str_dtm(d / 'wf_exp', *lempeng(*EX), 'wf', '12-Dec-26')
    tulis_str_dtm(d / 'topo', *grid_surface(topo), 'topo', '12-Dec-26')
    tulis_str_dtm(d / 'pit', *grid_surface(pit_f), 'pit', '12-Dec-26')
    gc = tulis_bor(d, 'GC', [(x, y, 0, -90, 120) for x in range(10220, 10281, 10) for y in range(20215, 20286, 10)],
                   kadar, topo)
    ex = tulis_bor(d, 'EXP', [(x, y, 270, -60, 200) for x in range(10290, 10381, 30) for y in range(20200, 20301, 25)],
                   kadar, topo)
    cfg = {'blok': 5.0, 'buffer': 20.0, 'topo': (d / 'topo.str', d / 'topo.dtm'), 'pit': (d / 'pit.str', d / 'pit.dtm'),
           'bor': {'GC': (gc['collar'], gc['assay'], gc['survey']), 'EXP': (ex['collar'], ex['assay'], ex['survey'])},
           'wf': {'GC': [(d / 'wf_gc.str', d / 'wf_gc.dtm')], 'EXP': [(d / 'wf_exp.str', d / 'wf_exp.dtm')]},
           'idw': ParamIDW(radius=30)}
    return d, cfg


def test_bangun_ujung_ke_ujung(proyek, tmp_path):
    d, cfg = proyek
    m, lap = bangun_model(cfg)
    assert m.frac2 is None and m.frac.shape == (len(m.xc), len(m.yc), len(m.zc))
    l_gc = lap['domain']['GC'][0]
    vol_gc = 8 * GC[1] * GC[2] * GC[3]
    assert abs(l_gc['volume'] - vol_gc) / vol_gc < 0.03 and l_gc['sampel'] > 0
    X, Y = np.meshgrid(m.xc, m.yc, indexing='ij')
    assert np.allclose(m.topo, topo(X, Y), atol=1e-6)
    assert (m.pit <= m.topo + 1e-9).all() and (m.pit < m.topo - 1).any()
    # blok di inti GC berkadar sekitar 3
    Z3 = np.stack(np.meshgrid(m.xc, m.yc, m.zc, indexing='ij'), -1)
    inti = di_lempeng(Z3, GC[0], GC[1] - 8, GC[2] - 8, GC[3] - 4) & (m.frac >= 0.999)
    assert inti.any() and np.allclose(m.grade[inti], 3.0, atol=0.3)
    from pitshell.blockmodel import simpan_model
    simpan_model(m, tmp_path / 'model.npz')
    kode = main(['pushback', '--model', str(tmp_path / 'model.npz'), '--keluar', str(tmp_path / 'h'),
                 '--lebar-lantai', '15', '--sr-maks', '20', '--tanggal', '12-Dec-26'])
    assert kode == 0


def test_gabung_prioritas_vs_logam(proyek):
    d, cfg = proyek
    mp, _ = bangun_model({**cfg, 'gabung': 'prioritas'})
    ml, lap = bangun_model({**cfg, 'gabung': 'logam'})
    assert lap['gabung'] == 'logam'
    from pitshell.bor import muat_bor, sampel
    from pitshell.estimasi import Grid, estimasi_domain
    from pitshell.solid import baca_solid
    smp = np.vstack([sampel(muat_bor(*b)) for b in cfg['bor'].values()])
    g = Grid(**lap['grid'])
    fG, gG, _ = estimasi_domain(g, [baca_solid(*cfg['wf']['GC'][0])], smp, cfg['idw'])
    fE, gE, _ = estimasi_domain(g, [baca_solid(*cfg['wf']['EXP'][0])], smp, cfg['idw'])
    # logam: domain berlogam terbesar di tiap blok
    assert np.allclose(ml.frac * ml.grade, np.where((fG * gG >= fE * gE) & (fG > 0), fG * gG, fE * gE))
    # prioritas: GC utuh, sisa blok diisi EXP, frac ≤ 1
    fe = np.minimum(fE, 1 - fG)
    assert np.allclose(mp.frac, fG + fe) and np.allclose(mp.frac * mp.grade, fG * gG + fe * gE)
    assert mp.frac.max() <= 1 + 1e-9 and ((fG > 0) & (fG < 1) & (fE > 0)).any()
    with pytest.raises(ValueError, match='gabung'):
        bangun_model({**cfg, 'gabung': 'acak'})


def test_bangun_dengan_vein(proyek, tmp_path):
    d, cfg = proyek
    kor = tmp_path / 'koridor.str'
    tulis_outline(kor, [], 'k', '12-Dec-26')
    kor.write_text(kor.read_text().replace('0, 0.000, 0.000, 0.000, END',
                   '1,20150.000,10290.000,0.000,\r\n1,20350.000,10290.000,0.000,\r\n0, 0.000, 0.000, 0.000,\r\n'
                   '0, 0.000, 0.000, 0.000, END'))
    m, lap = bangun_model({**cfg, 'vein': ParamVein(luar_wf=False, koridor=40), 'koridor': kor})
    assert m.frac2 is not None and m.frac2.shape == m.frac.shape and (m.frac2 > 0).any()
    assert lap['vein']['intercept'] > 0
    with pytest.raises(ValueError, match='koridor'):
        bangun_model({**cfg, 'vein': ParamVein()})


def test_cli_bangun_berkas(proyek, tmp_path):
    d, cfg = proyek
    g, e = cfg['bor']['GC'], cfg['bor']['EXP']
    D = tmp_path / 'out'
    kode = main(['bangun', '--keluar', str(D), '--blok', '5', '--buffer', '20', '--radius', '30',
                 '--collar-gc', str(g[0]), '--assay-gc', str(g[1]), '--survey-gc', str(g[2]),
                 '--collar-exp', str(e[0]), '--assay-exp', str(e[1]), '--survey-exp', str(e[2]),
                 '--wf-gc', str(d / 'wf_gc.str'), str(d / 'wf_gc.dtm'),
                 '--wf-exp', str(d / 'wf_exp.str'), str(d / 'wf_exp.dtm'),
                 '--topo', str(d / 'topo.str'), str(d / 'topo.dtm'), '--pit', str(d / 'pit.str'), str(d / 'pit.dtm')])
    assert kode == 0
    m = muat_model(D / 'model.npz'); ref, _ = bangun_model(cfg)
    assert np.allclose(m.frac, ref.frac) and np.allclose(m.grade, ref.grade) and np.allclose(m.topo, ref.topo)
    lap = json.loads((D / 'laporan_model.json').read_text(encoding='utf-8'))
    assert lap['grid']['B'] == 5 and lap['bor']['GC']['lubang'] == 56 and 'GC' in lap['domain']


def test_prioritas_domain_bersarang():
    # blok tepi GC di dalam EXP: fG 0,125, fE 1 → GC dipakai, sisa blok diisi EXP
    from pitshell.bangun import gabung_domain
    f, g = gabung_domain(np.array([.125, 0, .3, .8]), np.array([4., 0, 4, 4]),
                         np.array([1., .5, .4, .5]), np.array([1., 1, 1, 1]), 'prioritas')
    assert np.allclose(f, [1, .5, .7, 1])
    assert np.allclose(g, [(.125 * 4 + .875) / 1, 1, (.3 * 4 + .4) / .7, (.8 * 4 + .2) / 1])
    f2, g2 = gabung_domain(np.array([.125]), np.array([4.]), np.array([1.]), np.array([1.]), 'logam')
    assert np.allclose(f2, 1) and np.allclose(g2, 1)


def test_cli_bangun_tanpa_bor_pesan_rapi(proyek, tmp_path, capsys):
    d, cfg = proyek
    kode = main(['bangun', '--keluar', str(tmp_path / 'o'), '--topo', str(d / 'topo.str'), str(d / 'topo.dtm'),
                 '--wf-gc', str(d / 'wf_gc.str'), str(d / 'wf_gc.dtm')])
    assert kode == 2 and 'collar dan assay' in capsys.readouterr().err
