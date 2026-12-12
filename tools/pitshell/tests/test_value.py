import numpy as np, pytest
from pitshell.blockmodel import masker
from pitshell.value import Ekonomi, nilai_blok, statistik
from sintetis import model_kotak

TON = 125 * 2.7
REV = 0.8 * 3000 / 31.1035


def _nb(m, e=Ekonomi()):
    air, inpit, _ = masker(m)
    return nilai_blok(m, e, inpit)


def test_nilai_satu_blok():
    nb = _nb(model_kotak(ore=[(5, 5, 3, 1.0, 2.0)]))
    assert nb.val[5, 5, 3] == pytest.approx(TON * (2.0 * REV - 25 - 3))


def test_di_bawah_cutoff_hanya_biaya_tambang():
    nb = _nb(model_kotak(ore=[(5, 5, 3, 1.0, 0.4)]))
    assert nb.val[5, 5, 3] == pytest.approx(-TON * 3)
    assert nb.val[0, 0, 0] == pytest.approx(-TON * 3)


def test_dua_domain_ambil_maks():
    m = model_kotak(ore=[(5, 5, 3, 0.5, 2.0)])
    m.frac2 = np.zeros(m.shape); m.grade2 = np.zeros(m.shape); m.frac2[5, 5, 3] = 0.6; m.grade2[5, 5, 3] = 3.0
    nb = _nb(m)
    assert nb.val[5, 5, 3] == pytest.approx(TON * (0.6 * (3.0 * REV - 25) - 3))
    assert not nb.pakai1[5, 5, 3] and nb.pakai1[0, 0, 0]


def test_grade_nan_bukan_ore():
    m = model_kotak(ore=[(5, 5, 3, 1.0, 2.0)]); m.grade[5, 5, 3] = np.nan
    assert _nb(m).val[5, 5, 3] == pytest.approx(-TON * 3)


def test_inpit_nol():
    nb = _nb(model_kotak(nz=4, topo=100.0, pit=90.0, ore=[(1, 1, 3, 1.0, 5.0)]))
    assert nb.val[1, 1, 3] == 0 and nb.val[1, 1, 2] == 0 and nb.val[1, 1, 1] < 0


def test_skala_rf():
    assert Ekonomi().skala(0.5).harga == 1500


def test_statistik_dan_sr():
    m = model_kotak(ore=[(5, 5, 3, 1.0, 2.0)]); nb = _nb(m); e = Ekonomi()
    add = np.zeros(m.shape, bool); add[5, 5, 3:] = True      # 1 blok ore + 6 blok waste
    st = statistik(add, m, e, nb)
    assert st['tot'] == pytest.approx(7 * TON) and st['ore'] == pytest.approx(TON)
    assert st['kadar'] == pytest.approx(2.0) and st['logam_g'] == pytest.approx(2 * TON)
    assert st['sr'] == pytest.approx(6 * TON / 2.7 / TON)               # bcm/t bawaan
    assert statistik(add, m, e, nb, 'tt')['sr'] == pytest.approx(6.0)
    assert st['nilai'] == pytest.approx(nb.val[add].sum()) and st['porsi_dom2'] == 0


def test_statistik_grade_nan_frac_nol_kadar_finit():
    # temuan I3
    m = model_kotak(ore=[(5, 5, 3, 1.0, 2.0)]); m.grade[5, 5, 4] = np.nan
    nb = _nb(m); add = np.zeros(m.shape, bool); add[5, 5, 3:] = True
    st = statistik(add, m, Ekonomi(), nb)
    assert np.isfinite(st['kadar']) and st['kadar'] == pytest.approx(2.0)


def test_frac_nan_bukan_ore():
    m = model_kotak(ore=[(5, 5, 3, 1.0, 2.0)]); m.frac[5, 5, 3] = np.nan
    nb = _nb(m)
    assert nb.val[5, 5, 3] == pytest.approx(-TON * 3)
