import numpy as np
from scipy.ndimage import binary_opening
from pitshell.value import Ekonomi
from pitshell.precedence import POLA_SILANG
from pitshell.mincut import siapkan
from pitshell.floor_search import cakram_lantai, ParamLantai, cari_lantai
from sintetis import model_kotak


def _model():
    ore = [(i, j, k, 1.0, 4.0) for i in range(9, 15) for j in range(9, 15) for k in (1, 2)]   # badan 30×30 m
    return model_kotak(nx=24, ny=24, nz=8, topo=100.0, ore=ore)


def _jalan(m, wil, **kw):
    e = Ekonomi()
    _, _, _, nb, pm = siapkan(m, e, POLA_SILANG, larang_tepi=False)
    return cari_lantai(m, e, nb, pm, wil, ParamLantai(cakram=cakram_lantai(25, 5), **kw))


def _lantai(mask):
    kmin = np.nonzero(mask)[2].min()
    return kmin, mask[:, :, kmin]


def test_cakram_25m():
    c = cakram_lantai(25, 5)
    harap = np.ones((5, 5), bool); harap[0, 0] = harap[0, 4] = harap[4, 0] = harap[4, 4] = False
    assert (c == harap).all()


def test_lantai_lolos_opening():
    m = _model()
    terbaik, kand = _jalan(m, np.ones((24, 24), bool))
    assert terbaik is not None and terbaik.st['ore'] > 0 and terbaik.st['sr'] < 10
    k, F = _lantai(terbaik.mask)
    assert terbaik.rl == m.zc[k] - 2.5
    assert (binary_opening(F, structure=cakram_lantai(25, 5)) == F).all()
    assert kand[0].st['nilai'] >= kand[-1].st['nilai']


def test_lantai_lebih_sempit_dari_cakram_ditolak():
    wil = np.zeros((24, 24), bool); wil[11:14, :] = True        # wilayah 15 m < cakram 25 m
    terbaik, kand = _jalan(_model(), wil)
    assert terbaik is None and kand == []


def test_tanpa_kandidat_sr():
    terbaik, kand = _jalan(_model(), np.ones((24, 24), bool), sr_maks=0.01)
    assert terbaik is None and len(kand) > 0 and all(k.mask is None for k in kand)


def test_lantai_di_dalam_wilayah():
    wil = np.zeros((24, 24), bool); wil[6:18, 6:18] = True
    terbaik, _ = _jalan(_model(), wil)
    _, F = _lantai(terbaik.mask)
    assert not (F & ~wil).any()


def test_lantai_dekat_tepi_larang_tepi_tetap_closure():
    # temuan C1: lantai di dekat tepi grid + larang_tepi=True tidak boleh menghasilkan shell yang melanggar precedence
    from pitshell.precedence import busur
    ore = [(i, j, 3, 1.0, 4.0) for i in range(0, 13) for j in range(6, 15)]
    m = model_kotak(nx=24, ny=24, nz=8, topo=100.0, ore=ore)
    e = Ekonomi()
    air, inpit, _, nb, pm = siapkan(m, e, POLA_SILANG, larang_tepi=True)
    terbaik, _ = cari_lantai(m, e, nb, pm, np.ones((24, 24), bool), ParamLantai(cakram=cakram_lantai(25, 5)))
    assert terbaik is not None
    keep = ~air
    a, b, tepi = busur(keep, keep & ~inpit, POLA_SILANG, True)
    idx = np.flatnonzero(keep.ravel())
    mk = terbaik.mask.ravel()[idx]
    assert not (mk[a] & ~mk[b]).any()                 # closure
    assert not (terbaik.mask & tepi).any()            # tidak menggali blok tepi
    k, F = _lantai(terbaik.mask)
    assert terbaik.rl == m.zc[k] - 2.5
