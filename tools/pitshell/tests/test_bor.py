import numpy as np, pytest
from pitshell.bor import arah_vektor, desurvey, muat_bor, komposit, intercept, sampel, intercept_bor, baca_tabel
from sintetis import tulis_bor


def test_desurvey_tegak():
    f = desurvey([(0, arah_vektor(0, -90))], 10, 20, 100)
    assert np.allclose(f(np.array([0, 50])), [[10, 20, 100], [10, 20, 50]])


def test_desurvey_miring_60():
    f = desurvey([(0, arah_vektor(90, -60))], 0, 0, 0)
    assert np.allclose(f(np.array([100.0]))[0], [50, 0, -86.6025], atol=1e-3)


def test_desurvey_konvensi_dip_positif_bawah():
    assert np.allclose(arah_vektor(0, 60, 'posBawah'), arah_vektor(0, -60))


def test_desurvey_lengkung_panjang_busur():
    st = [(0, arah_vektor(0, -90)), (100, arah_vektor(90, -45))]
    f = desurvey(st, 0, 0, 0)
    b = np.pi / 4; R = 100 / b                       # busur lingkaran: titik akhir minimum curvature eksak
    assert np.allclose(f(np.array([100.0]))[0], [R * (1 - np.cos(b)), 0, -R * np.sin(b)], atol=1e-6)


def test_komposit():
    iv = [(0, 1, 1), (1, 2, 3), (3, 4, 5), (4, 4.5, 7)]
    k = komposit(iv, 2, 0.5)
    assert len(k) == 2 and np.allclose(k[0], (0, 2, 2, 2)) and np.allclose(k[1], (2, 4, 5, 1))
    assert len(komposit(iv, 2, 0.6)) == 1


def test_intercept():
    ic = intercept([(0, 1, .1), (1, 2, 4), (2, 3, 6), (3, 4, .1), (5, 6, 2), (7, 8, 2)], 0.5)
    assert len(ic) == 3 and np.allclose(ic[0], (1, 3, 5, 2))


def test_muat_bor_sintetis(tmp_path):
    f = tulis_bor(tmp_path, 'GC', [(0, 0, 0, -90, 10), (10, 0, 90, -60, 20)], lambda p: 1.0)
    with open(f['assay'], 'a') as h:
        h.write('\nXXX,0,1,9\n')                                # tanpa collar (RF1)
    b = muat_bor(f['collar'], f['assay'], f['survey'])
    assert len(b.lubang) == 2 and sum(len(v) for v in b.interval.values()) == 30 and b.tanpa_collar == 1
    s = sampel(b)
    assert s.shape == (30, 4) and np.allclose(s[:, 3], 1.0)
    assert np.allclose(sampel(b, komposit_m=5).shape, (6, 4))


def test_tanpa_survey_pakai_collar_atau_tegak(tmp_path):
    (tmp_path / 'c.csv').write_text('HOLEID,X,Y,Z,AZI,DIP\nA,0,0,100,90,-60\nB,5,5,100,,\n')
    (tmp_path / 'a.csv').write_text('HOLEID,FROM,TO,Au\nA,0,2,1\nB,0,2,1\n')
    b = muat_bor(tmp_path / 'c.csv', tmp_path / 'a.csv')
    assert np.allclose(b.lubang['A'](np.array([2.0]))[0], [1, 0, 100 - np.sqrt(3)])
    assert np.allclose(b.lubang['B'](np.array([2.0]))[0], [5, 5, 98])


def test_kolom_kadar_tidak_ada(tmp_path):
    f = tulis_bor(tmp_path, 'GC', [(0, 0, 0, -90, 5)], lambda p: 1.0)
    with pytest.raises(ValueError, match='judul kolom'):
        muat_bor(f['collar'], f['assay'], f['survey'], kolom_kadar='Cu')


def test_baca_tabel_titik_koma(tmp_path):
    (tmp_path / 't.csv').write_text('"HOLEID";"X"\n"A";"1,5"\n')
    assert baca_tabel(tmp_path / 't.csv') == (['HOLEID', 'X'], [['A', '1,5']])


def test_intercept_bor_arah(tmp_path):
    f = tulis_bor(tmp_path, 'E', [(0, 0, 90, -60, 10)], lambda p: 5.0 if 3 <= p[0] < 4 else 0.0)
    ic = intercept_bor(muat_bor(f['collar'], f['assay'], f['survey']), 0.5)
    assert ic.shape[1] == 7 and len(ic) == 1 and np.allclose(ic[0, 5:], [0.5, 0], atol=1e-9)   # komponen horizontal vektor satuan 3D (prototipe)


def test_baris_pendek_dilewati(tmp_path):
    (tmp_path / 'c.csv').write_text('HOLEID,X,Y,Z\nA,0,0,100\nB,5\n')
    (tmp_path / 's.csv').write_text('HOLEID,DEPTH,AZIMUTH,DIP\nA,0,90\nA,10,0,-90\n')
    (tmp_path / 'a.csv').write_text('HOLEID,FROM,TO,Au\nA,0,1,2\nA,2\nA,3,4\n')
    b = muat_bor(tmp_path / 'c.csv', tmp_path / 'a.csv', tmp_path / 's.csv')
    assert list(b.lubang) == ['A'] and b.interval['A'] == [(0.0, 1.0, 2.0)]
