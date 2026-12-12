import datetime, struct
import numpy as np
from pitshell.io_surpac import tanggal_surpac, baca_str, baca_dtm, tulis_str_dtm, tulis_outline


def test_str_dtm_bolak_balik(tmp_path):
    P = np.array([[10, 20, 1.5], [15, 20, 2], [10, 25, 3]]); T = np.array([[0, 1, 2]])
    tulis_str_dtm(tmp_path / 'a', P, T, 'uji', '11-Dec-26')
    b = (tmp_path / 'a.str').read_bytes()
    assert b'\n' not in b.replace(b'\r\n', b'')
    assert b'\n' not in (tmp_path / 'a.dtm').read_bytes().replace(b'\r\n', b'')
    assert b.startswith(b'a,11-Dec-26,,uji')
    assert np.allclose(baca_str(tmp_path / 'a.str')[0], P)
    assert (baca_dtm(tmp_path / 'a.dtm') == T).all()


def test_outline_ditutup(tmp_path):
    sq = np.array([[0, 0, 5], [10, 0, 5], [10, 10, 5]])
    tulis_outline(tmp_path / 'o.str', [(2, sq, 'lantai RL 5.0')], 'uji', '11-Dec-26')
    s = baca_str(tmp_path / 'o.str')[0]
    assert len(s) == 4 and np.allclose(s[0], s[-1])
    assert 'lantai RL 5.0' in (tmp_path / 'o.str').read_text()


def test_baca_str_dua_segmen_ascii(tmp_path):
    P = np.array([[0, 0, 1], [1, 0, 1]]); Q = np.array([[5, 5, 2], [6, 5, 2], [6, 6, 2]])
    tulis_outline(tmp_path / 'd.str', [(1, P, 'a'), (1, Q, 'b')], 'uji', '11-Dec-26')
    seg = baca_str(tmp_path / 'd.str')
    assert len(seg) == 2 and len(seg[1]) == 4


def test_baca_str_biner(tmp_path):
    rek = lambda x, y, z: b'Aa/' + struct.pack('>3d', y, x, z) + b'\0' * 4
    b = b'uji,11-Dec-26,,\n0,0,0,0,0,0,0\n' + rek(1, 2, 3) + rek(4, 5, 6) + b'\xff' * 7 + rek(7, 8, 9)
    (tmp_path / 'b.str').write_bytes(b)
    seg = baca_str(tmp_path / 'b.str')
    assert len(seg) == 2 and np.allclose(seg[0], [[1, 2, 3], [4, 5, 6]]) and np.allclose(seg[1], [[7, 8, 9]])


def test_tanggal():
    assert tanggal_surpac(datetime.date(2026, 12, 11)) == '11-Dec-26'


def test_str_ascii_dengan_karakter_non_ascii(tmp_path):
    # temuan I4
    s = 'wil,12-Dec-26,,lokasi Sélatan\r\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\r\n1,20.000,10.000,0.000,\r\n1,20.000,30.000,0.000,\r\n1,40.000,30.000,0.000,\r\n0, 0.000, 0.000, 0.000,\r\n0, 0.000, 0.000, 0.000, END\r\n'
    for enc in ('latin1', 'utf-8'):
        (tmp_path / 'w.str').write_bytes(s.encode(enc))
        seg = baca_str(tmp_path / 'w.str')
        assert len(seg) == 1 and np.allclose(seg[0][:, :2], [[10, 20], [30, 20], [30, 40]])
