import numpy as np
from matplotlib.path import Path as MP
from pitshell.surface_export import permukaan_shell, triangulasi, outline, cek_volume, gabung_permukaan
from sintetis import model_kotak


def _shell():
    m = model_kotak(nx=16, ny=16, nz=6, topo=100.0)          # zc 72.5 … 97.5
    add = np.zeros(m.shape, bool)
    for k in range(6):
        r = k + 1
        add[8 - r:8 + r + 1, 8 - r:8 + r + 1, k] = k >= 2      # dasar di k=2 (RL 80), melebar ke atas
    add[1, 1, 4:] = True                                       # pulau kecil terpisah
    return m, add


def test_permukaan_shell():
    m, add = _shell()
    Z, t = permukaan_shell(add, m)
    assert t.sum() == add.any(2).sum()
    assert Z[8, 8] == 80.0 and Z[0, 0] == 100.0 and Z[1, 1] == 90.0


def test_volume_permukaan_sama_blok():
    m, add = _shell(); Z, _ = permukaan_shell(add, m)
    assert cek_volume(add, Z, m) < 0.01


def test_indeks_segitiga_valid():
    m, add = _shell(); Z, _ = permukaan_shell(add, m)
    P, T = triangulasi(m, Z)
    assert len(P) == 256 and T.max() < len(P) and T.min() >= 0 and len(T) == 2 * 15 * 15


def test_triangulasi_buang_nan_dan_sisi_panjang():
    m, add = _shell(); Z, _ = permukaan_shell(add, m); Z[3:6, 3:6] = np.nan
    P, T = triangulasi(m, Z)
    assert len(P) == 256 - 9 and np.isfinite(P).all()
    e = np.max([np.hypot(*(P[T[:, i], :2] - P[T[:, (i + 1) % 3], :2]).T) for i in range(3)], 0)
    assert (e < 1.44 * m.B).all()


def _dalam(poli, x, y):
    return sum(MP(p[:, :2]).contains_point((x, y)) for p in poli) % 2 == 1


def test_outline_memisahkan_kolom():
    m, add = _shell(); Z, t = permukaan_shell(add, m)
    o = outline(m, t, Z)
    crest = [p for no, p, ket in o if no == 1]
    assert all(ket == 'crest pushback' for no, p, ket in o if no == 1)
    assert all(np.allclose(p[0], p[-1]) for p in crest)
    salah = sum(_dalam(crest, m.xc[i], m.yc[j]) != t[i, j] for i in range(16) for j in range(16))
    assert salah == 0 and len(crest) == 2
    assert all(np.isfinite(p[:, 2]).all() for p in crest)


def test_outline_lantai_z_rl():
    m, add = _shell(); Z, t = permukaan_shell(add, m)
    o = outline(m, t, Z)
    lantai = [(p, ket) for no, p, ket in o if no == 2]
    assert len(lantai) == 1 and lantai[0][1] == 'lantai RL 80.0' and np.allclose(lantai[0][0][:, 2], 80.0)
    F = t & (np.abs(Z - 80) < .1)
    assert all(_dalam([lantai[0][0]], m.xc[i], m.yc[j]) == F[i, j] for i in range(16) for j in range(16))


def test_gabung_ambil_minimum():
    pit = np.full((2, 2), 100.0); a = np.array([[90, np.nan], [100, 100.0]]); b = np.array([[95, 80], [np.nan, 100.0]])
    assert np.array_equal(gabung_permukaan([a, b], pit), np.array([[90, 80], [100, 100.0]]))


def test_outline_z_finit_di_samping_topo_nan():
    # temuan I2: kolom topo NaN di sebelah shell tidak boleh membuat Z crest inf/NaN
    m, add = _shell(); m.topo[:, :3] = np.nan; m.pit[:, :3] = np.nan; add[:, :3, :] = False
    Z, t = permukaan_shell(add, m)
    for no, p, ket in outline(m, t, Z):
        assert np.isfinite(p).all()


def test_triangulasi_kurang_dari_tiga_titik():
    m = model_kotak(nx=4, ny=4, nz=3)
    Z = np.full((4, 4), np.nan); Z[1, 1] = 80.0; Z[2, 1] = 80.0
    P, T = triangulasi(m, Z)
    assert len(P) == 2 and T.shape == (0, 3)
    P0, T0 = triangulasi(m, np.full((4, 4), np.nan))
    assert len(P0) == 0 and T0.shape == (0, 3)
