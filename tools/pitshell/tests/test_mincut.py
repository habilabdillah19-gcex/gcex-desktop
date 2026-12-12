import numpy as np
from pitshell.blockmodel import masker
from pitshell.value import Ekonomi
from pitshell.precedence import POLA_SILANG, busur
from pitshell.mincut import Pemecah, shell_bersarang
from sintetis import model_kotak


def _pemecah(val, keep=None, inpit=None, larang_tetap=None):
    keep = np.ones(val.shape, bool) if keep is None else keep
    inpit = np.zeros(val.shape, bool) if inpit is None else inpit
    a, b, _ = busur(keep, keep & ~inpit, POLA_SILANG)
    return Pemecah(keep, inpit, ~keep, val, a, b, skala=1.0, larang_tetap=larang_tetap)


def test_satu_blok_ore_kerucut_terbalik():
    val = np.full((7, 7, 4), -1.0); val[3, 3, 0] = 1000
    add = _pemecah(val).selesaikan()
    harap = np.zeros(val.shape, bool)
    for k in range(4):
        for i in range(7):
            for j in range(7):
                harap[i, j, k] = abs(i - 3) + abs(j - 3) <= k
    assert (add == harap).all()


def test_blok_negatif_tidak_tergali():
    val = np.full((5, 5, 3), -1.0); val[2, 2, 0] = 5   # butuh 1+5+13 = 19 blok bernilai -1 → rugi
    assert not _pemecah(val).selesaikan().any()


def test_paksa_dan_larang_dihormati():
    val = np.full((5, 5, 3), -1.0); val[2, 2, 0] = 1000
    p = _pemecah(val)
    larang = np.zeros(val.shape, bool); larang[2, 2, 2] = True
    assert not p.selesaikan(larang=larang)[2, 2, 0]
    paksa = np.zeros(val.shape, bool); paksa[0, 0, 2] = True
    add = p.selesaikan(paksa=paksa)
    assert add[0, 0, 2] and add[2, 2, 0]


def test_larang_tetap_dan_inpit():
    val = np.full((5, 5, 3), -1.0); val[2, 2, 0] = 1000
    lt = np.zeros(val.shape, bool); lt[2, 2, 2] = True
    assert not _pemecah(val, larang_tetap=lt).selesaikan().any()
    inpit = np.zeros(val.shape, bool); inpit[:, :, 2] = True; v2 = val.copy(); v2[inpit] = 0
    add = _pemecah(v2, inpit=inpit).selesaikan()
    assert not add[inpit].any() and add[2, 2, 0]


def test_optimal_vs_bruteforce():
    rng = np.random.default_rng(7)
    for _ in range(3):
        val = rng.integers(-6, 7, size=(3, 3, 2)).astype(float)
        keep = np.ones(val.shape, bool); a, b, _ = busur(keep, keep, POLA_SILANG)
        add = _pemecah(val).selesaikan()
        v = val.ravel(order='C'); n = v.size; best = 0
        for s in range(1 << n):
            ok = all(not (s >> x & 1) or (s >> y & 1) for x, y in zip(a, b))
            if ok:
                best = max(best, sum(v[q] for q in range(n) if s >> q & 1))
        assert val[add].sum() == best


def test_bersarang_monoton():
    m = model_kotak(nx=12, ny=12, nz=6, topo=100.0,
                    ore=[(6, 6, k, 1.0, g) for k, g in [(0, 3.0), (1, 2.0), (2, 1.5)]] + [(3, 3, 1, 1.0, 1.0)])
    sh = shell_bersarang(m, Ekonomi(), [0.3, 0.6, 1.0, 1.5], POLA_SILANG, larang_tepi=True)
    assert [s['rf'] for s in sh] == [0.3, 0.6, 1.0, 1.5]
    for s1, s2 in zip(sh, sh[1:]):
        assert not (s1['mask'] & ~s2['mask']).any()
    assert sh[-1]['mask'].any() and 'nilai' in sh[-1]['st']


def test_terlarang_transitif():
    val = np.full((6, 6, 3), -1.0)
    lt = np.zeros(val.shape, bool); lt[0, 2, 2] = True
    p = _pemecah(val, larang_tetap=lt)
    assert p.terlarang[0, 2, 2] and p.terlarang[1, 2, 1] and p.terlarang[2, 2, 0] and not p.terlarang[3, 2, 0]


def test_nilai_terlalu_besar_ditolak():
    import pytest
    m = model_kotak(nx=6, ny=6, nz=3, ore=[(2, 2, 0, 1.0, 5.0)])
    air, inpit, _ = masker(m)
    keep = ~air & ~inpit
    a, b, _ = busur(keep, keep, POLA_SILANG, False)
    val = np.full(m.shape, -1e9); val[2, 2, 0] = 1e11
    with pytest.raises(ValueError, match='skala'):
        Pemecah(keep, inpit, air, val, a, b, skala=10.0)
