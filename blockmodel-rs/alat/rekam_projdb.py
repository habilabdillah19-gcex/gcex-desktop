"""Rekam hasil backend/gcex_backend/proj_db.py (commit acuan) untuk urutan sinkron sintetis → data/proyek/projdb_k.json."""
import importlib, os, sqlite3, subprocess, sys, tempfile, time, types, pathlib

from bm_html import COMMIT, REPO, tulis

DB = ['id', 'rl_atas', 'rl_bawah', 'nama', 'material', 'tujuan', 'luas_m2', 'ton', 'kadar', 'flag', 'titik_xy']
AM = ['id', 'rl_atas', 'rl_bawah', 'kode', 'nama', 'aktif', 'dihitung', 'bcm', 'ton', 'kadar', 'titik_xy']


def t(nama, cols, rows, key=('id',), **k):
    return {'name': nama, 'key': list(key), 'cols': cols, 'rows': rows, **k}


a = ['db1', 325, 322.5, 'HG-01', 'HG', 'ROM é', 120.5, 1500, 2.345, '', [[504600.1, 9011600], [504610, 9011600.25]]]
b = ['db2', 325, 322.5, 'LG "x"', 'LG', '', 80, 900.125, None, 'a; b', []]
c = ['am1', 325, 322.5, 'AM-1', 'Pick 😀', 1, 1, 555, 1443.2, 2.1, [[1, 2]]]
LANGKAH = [
    [t('digblock', DB, [a, b]), t('asmined', AM, [])],
    [t('digblock', DB, [a, b]), t('asmined', AM, [c])],
    [t('digblock', DB, [a[:7] + [1600.5] + a[8:], a]), t('asmined', AM, [c[:6] + [0, 0] + c[8:]])],
    [t('digblock', DB + ['catatan baru!'], [a + ['x']], full=False), t('9 aneh', ['k', 'v'], [[1, 1e-7], [2, 1e16], [2, 5], [3, 123456.75], [4, 0.00001]], key=('k',))],
    [t('digblock', DB, []), t('9 aneh', ['k', 'v'], [[i, i / 8] for i in range(1, 6)], key=('k',))],
]

if __name__ == '__main__':
    with tempfile.TemporaryDirectory(prefix='bm_projdb_') as d:
        pkg = pathlib.Path(d) / 'gb'
        pkg.mkdir()
        src = subprocess.run(['git', 'show', COMMIT + ':backend/gcex_backend/proj_db.py'], cwd=REPO, capture_output=True, check=True).stdout
        (pkg / 'proj_db.py').write_bytes(src)
        (pkg / '__init__.py').write_text('')
        (pkg / 'mdl_io.py').write_text('from pathlib import Path\ndef cache_root():\n    return Path(%r)\n' % d)
        sys.path.insert(0, d)
        P = importlib.import_module('gb.proj_db')
        n = [0]
        P.time = types.SimpleNamespace(strftime=lambda f: '2026-12-01 03:%02d:05' % n[0])
        hasil = []
        for L in LANGKAH:
            n[0] += 1
            r = P.sync('ProyekUji|Vein é', 'bm', 'Uji Sátu', '0.24.125', L)
            r.pop('bytes')
            c = sqlite3.connect(P.cache_path('ProyekUji|Vein é'))
            tab = [x[0] for x in c.execute("SELECT name FROM sqlite_master WHERE type='table' AND name<>'sqlite_sequence' ORDER BY name")]
            isi = {x: [[y if not isinstance(y, float) else {'r': repr(y)} for y in q] for q in c.execute('SELECT * FROM "%s"' % x)] for x in tab}
            isi['rekap_flitch'] = [[y if not isinstance(y, float) else {'r': repr(y)} for y in q] for q in c.execute('SELECT * FROM rekap_flitch')]
            skema = [list(x) for x in c.execute("SELECT type,name,sql FROM sqlite_master WHERE name<>'sqlite_sequence' ORDER BY type,name")]
            c.close()
            i = P.info('ProyekUji|Vein é')
            i.pop('bytes')
            hasil.append({'ringkas': r, 'isi': isi, 'skema': skema, 'info': i})
        tulis('proyek/projdb_k.json', {'cache': P.cache_path('ProyekUji|Vein é').name, 'langkah': LANGKAH, 'hasil': hasil})
