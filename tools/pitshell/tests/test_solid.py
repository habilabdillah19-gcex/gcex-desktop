import numpy as np

from pitshell.io_surpac import tulis_str_dtm
from pitshell.solid import Solid, IndeksYZ, baca_solid, dalam_solid
from sintetis import lempeng, di_lempeng


def kubus(x0=0., x1=10., y0=0., y1=10., z0=0., z1=10.):
    P = np.array([[x, y, z] for z in (z0, z1) for y in (y0, y1) for x in (x0, x1)], float)
    T = np.array([(0, 2, 1), (1, 2, 3), (4, 5, 6), (5, 7, 6), (0, 1, 4), (1, 5, 4), (2, 6, 3), (3, 6, 7),
                  (0, 4, 2), (2, 4, 6), (1, 3, 5), (3, 7, 5)])
    return Solid('kubus', P, T)


def test_kubus_dalam_luar():
    s = kubus()
    P = np.array([[5, 5, 5], [1, 9, 2], [-1, 5, 5], [11, 5, 5], [5, -1, 5], [5, 5, 10.5]])
    assert dalam_solid(s, P).tolist() == [True, True, False, False, False, False]
    assert np.allclose(IndeksYZ(s.V, s.T).silang(5, 5), [0, 10])


def test_lempeng_miring_vs_analitik():
    c, es, ed, en = (np.array([100., 200., 50.]), 40, 30, 8)
    P, T = lempeng(c, es, ed, en)
    rng = np.random.default_rng(1)
    Q = c + rng.uniform(-45, 45, (2000, 3))
    assert (dalam_solid(Solid('l', P, T), Q) == di_lempeng(Q, c, es, ed, en)).all()


def test_titik_di_muka_stabil():
    s = kubus()
    # garis y=z=0 menyusur tepi/sudut; titik tepat di muka x=10 dan x=0
    P = np.array([[10, 5, 5], [0, 5, 5], [5, 0, 0], [5, 10, 10], [5, 5, 0]], float)
    a, b = dalam_solid(s, P), dalam_solid(s, P)
    assert (a == b).all()
    geser = dalam_solid(s, P + np.array([0, 1e-9, 1e-9]))  # searah perturbasi; geser X menyeberangi muka
    assert (a == geser).all()
    # paritas tidak ganda: garis menembus tepat dua kali walau melewati tepi segitiga diagonal
    for y, z in [(5, 5), (0, 0), (10, 10), (2.5, 2.5)]:
        assert len(IndeksYZ(s.V, s.T).silang(y, z)) in (0, 2)


def test_baca_solid_bolak_balik(tmp_path):
    P, T = lempeng((10., 20., 30.), 5, 4, 2)
    tulis_str_dtm(tmp_path / 'wf', P, T, 'uji', '12-Dec-26')
    s = baca_solid(tmp_path / 'wf.str', tmp_path / 'wf.dtm')
    assert s.nama == 'wf'
    assert np.allclose(s.V, P, atol=1e-3) and (s.T == T).all()
