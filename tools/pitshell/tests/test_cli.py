import json
import numpy as np
from pitshell.blockmodel import simpan_model
from pitshell.io_surpac import tulis_outline, baca_dtm, baca_str
from pitshell.cli import main
from sintetis import model_kotak


def _siap(tmp_path):
    ore = [(i, j, k, 1.0, 4.0) for i in range(9, 15) for j in range(9, 15) for k in (1, 2)]
    m = model_kotak(nx=24, ny=24, nz=8, topo=100.0, ore=ore, x0=0, y0=0)
    simpan_model(m, tmp_path / 'm.npz')
    tulis_outline(tmp_path / 'w.str', [(1, np.array([[10, 10, 0], [110, 10, 0], [110, 110, 0], [10, 110, 0]]), '')], 'wil', '12-Dec-26')
    return m


def test_cli_pushback_sintetis(tmp_path):
    _siap(tmp_path); D = tmp_path / 'hasil'
    kode = main(['pushback', '--model', str(tmp_path / 'm.npz'), '--wilayah', str(tmp_path / 'w.str'),
                 '--keluar', str(D), '--nama', 'UJI', '--tanggal', '12-Dec-26'])
    assert kode == 0
    for f in ['shell.npy', 'statistik.json', 'UJI_shell.str', 'UJI_shell.dtm', 'UJI_outline.str', 'pratinjau.png', 'BACA_SAYA.txt']:
        assert (D / f).exists(), f
    st = json.loads((D / 'statistik.json').read_text())
    assert st['terbaik'] is not None and all(st['verifikasi'].values()) and st['parameter']['harga'] == 3000
    assert st['terbaik']['sr'] < 10 and st['parameter']['satuan_sr'] == 'bcmt'
    assert 'bukan desain pit' in (D / 'BACA_SAYA.txt').read_text()
    assert 'bukan desain pit' in (D / 'UJI_shell.str').read_text().splitlines()[0]
    assert baca_dtm(D / 'UJI_shell.dtm').max() < len(baca_str(D / 'UJI_shell.str')[0])
    assert np.load(D / 'shell.npy').any()


def test_cli_tanpa_lantai(tmp_path, capsys):
    _siap(tmp_path); D = tmp_path / 'hasil'
    kode = main(['pushback', '--model', str(tmp_path / 'm.npz'), '--wilayah', str(tmp_path / 'w.str'),
                 '--keluar', str(D), '--sr-maks', '0.01'])
    assert kode == 0
    st = json.loads((D / 'statistik.json').read_text())
    assert st['terbaik'] is None and len(st['kandidat']) > 0
    assert 'tidak ada lantai dengan SR < batas' in st['pesan'] and 'tidak ada lantai dengan SR < batas' in capsys.readouterr().out
    assert not (D / 'shell.npy').exists()


def test_cli_bersarang(tmp_path):
    _siap(tmp_path); D = tmp_path / 'hasil'
    kode = main(['bersarang', '--model', str(tmp_path / 'm.npz'), '--rf', '0.5,0.8,1.0', '--keluar', str(D), '--nama', 'N'])
    assert kode == 0
    st = json.loads((D / 'statistik.json').read_text())
    assert [s['rf'] for s in st['shell']] == [0.5, 0.8, 1.0]
    assert (D / 'shell_rf1.00.npy').exists() and (D / 'N_rf1.00_shell.dtm').exists()


def test_cli_ultimate_dan_gabung(tmp_path):
    _siap(tmp_path); D = tmp_path / 'u'
    assert main(['ultimate', '--model', str(tmp_path / 'm.npz'), '--keluar', str(D), '--pola', 'lereng', '--sudut', '45']) == 0
    G = tmp_path / 'g'
    assert main(['gabung', '--model', str(tmp_path / 'm.npz'), '--shell', str(D / 'shell.npy'), '--keluar', str(G), '--nama', 'G']) == 0
    assert (G / 'G_gabungan.str').exists() and (G / 'G_gabungan.dtm').exists()


def test_cli_wilayah_npy(tmp_path):
    _siap(tmp_path); w = np.zeros((24, 24), bool); w[4:20, 4:20] = True; np.save(tmp_path / 'w.npy', w)
    assert main(['pushback', '--model', str(tmp_path / 'm.npz'), '--wilayah', str(tmp_path / 'w.npy'), '--keluar', str(tmp_path / 'h')]) == 0


def test_cli_lantai_menyambung_pit_eksisting_lolos_verifikasi(tmp_path):
    # temuan I1: lantai boleh lebih sempit dari cakram bila bersambung dengan lantai pit eksisting
    ore = [(i, j, k, 1.0, 4.0) for i in range(8, 11) for j in range(4, 20) for k in (1, 2)]
    pit = np.full((24, 24), 100.0); pit[2:8, 2:22] = 65.0
    m = model_kotak(nx=24, ny=24, nz=8, topo=100.0, pit=pit, ore=ore, x0=0, y0=0)
    simpan_model(m, tmp_path / 'm.npz')
    D = tmp_path / 'h'
    kode = main(['pushback', '--model', str(tmp_path / 'm.npz'), '--keluar', str(D)])
    st = json.loads((D / 'statistik.json').read_text())
    assert st['terbaik'] is not None
    assert kode == 0 and st['verifikasi']['lantai_lolos_opening']


def test_json_tanpa_nan(tmp_path):
    # temuan I3: statistik.json harus JSON sah walau ada grade NaN
    m = _siap(tmp_path); m.grade[:, :, 6:] = np.nan; simpan_model(m, tmp_path / 'm.npz')
    D = tmp_path / 'h'
    assert main(['ultimate', '--model', str(tmp_path / 'm.npz'), '--keluar', str(D)]) == 0
    teks = (D / 'statistik.json').read_text()
    assert 'NaN' not in teks and 'Infinity' not in teks
    assert json.loads(teks)['terbaik']['kadar'] == json.loads(teks)['terbaik']['kadar']


def test_cli_galat_masukan_rapi(tmp_path, capsys):
    m = _siap(tmp_path)
    M = str(tmp_path / 'm.npz')
    assert main(['bersarang', '--model', M, '--keluar', str(tmp_path / 'b'), '--rf', ' , ']) == 2
    assert 'rf' in capsys.readouterr().err.lower()
    assert main(['ultimate', '--model', str(tmp_path / 'tidak_ada.npz'), '--keluar', str(tmp_path / 'u')]) == 2
    assert 'Galat' in capsys.readouterr().err
    np.save(tmp_path / 'salah.npy', np.zeros((3, 3, 3), bool))
    assert main(['gabung', '--model', M, '--shell', str(tmp_path / 'salah.npy'), '--keluar', str(tmp_path / 'g')]) == 2
    assert 'bentuk' in capsys.readouterr().err
