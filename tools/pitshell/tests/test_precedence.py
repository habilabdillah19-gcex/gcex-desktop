import numpy as np
from pitshell.precedence import POLA_SILANG, pola_lereng, busur


def test_pola_silang_jumlah_busur():
    keep = np.ones((3, 3, 2), bool); sumber = keep.copy(); sumber[:, :, 1] = False
    a, b, tepi = busur(keep, sumber, POLA_SILANG)
    assert len(a) == 9 + 4 * 6 and not tepi.any()
    node = np.full(keep.shape, -1); node[keep] = np.arange(keep.sum())
    assert (node[1, 1, 0], node[2, 1, 1]) in set(zip(a.tolist(), b.tolist()))


def test_busur_hanya_ke_node():
    keep = np.ones((3, 3, 2), bool); keep[1, 1, 1] = False
    a, b, _ = busur(keep, keep, POLA_SILANG)
    assert len(a) == 33 - 5 and (b >= 0).all()


def test_pola_lereng_45_satu_level_sama_silang():
    assert sorted(pola_lereng(45, 5.0, 1)) == sorted(POLA_SILANG)


def test_pola_lereng_tanpa_busur_tersirat():
    p = pola_lereng(45, 5.0, 2)
    assert (0, 0, 2) not in p and sorted(p) == sorted(POLA_SILANG)


def test_pola_lereng_landai_level_dua_menambah_busur():
    p = pola_lereng(35, 5.0, 3)
    assert any(dz > 1 for _, _, dz in p)
    assert all(np.hypot(dx, dy) * 5 <= dz * 5 / np.tan(np.radians(35)) + 1e-6 for dx, dy, dz in p)


def test_tepi():
    keep = np.ones((4, 4, 3), bool)
    _, _, tepi = busur(keep, keep, POLA_SILANG, larang_tepi=True)
    assert tepi[0, 0, 0] and tepi[0, 2, 1] and not tepi[1, 1, 0]
    assert not tepi[1, 1, 2]                        # busur ke atas puncak model bukan tepi
    _, _, t2 = busur(keep, keep, POLA_SILANG, larang_tepi=False)
    assert not t2.any()
