# -*- coding: utf-8 -*-
"""Pembuka GC-Ex Block Model HTML untuk merekam kunci jawaban paritas (Playwright, data latihan bawaan yang SINTETIS).

    from bm_html import buka, js, tulis
    with buka() as pg:
        tulis('satuan/satuan_k.json', pg.evaluate('(%s)(%s)' % (FUNGSI, js(masukan))))

Acuan dikunci pada satu COMMIT, bukan isi folder kerja: halaman, web-src, dan data latihan diambil dengan `git archive`, jadi
HTML yang terus dipelihara di main tidak mengubah kunci jawaban diam-diam. Memindahkan acuan (tahap 10) = ubah ACUAN dan
COMMIT di sini, rekam ulang, lalu tinjau bedanya.

Pengecualian: As-Mined direkam dari folder kerja (`BM_ACUAN=kerja python alat/rekam_asmined.py`) sejak perbaikan 30 Des 2026
(BM 0.24.129), karena HTML dan native diperbaiki bersamaan dan acuan lama memuat kesalahan yang diperbaiki.
"""
import contextlib, functools, gzip, http.server, io, json, math, os, pathlib, shutil, subprocess, tarfile, tempfile, threading

RS = pathlib.Path(__file__).resolve().parents[1]
REPO = RS.parent
ACUAN = '0.24.133'
COMMIT = '743c01e4bcdba34fd9c838d9de468c6e37e30914'
BLOK_LATIHAN = 66147
KERJA = os.environ.get('BM_ACUAN') == 'kerja'
if KERJA:
    ACUAN = json.loads((REPO / 'package.json').read_text(encoding='utf-8'))['version']


class _Diam(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass


@contextlib.contextmanager
def sumber():
    """Folder sementara berisi app/index.html, web-src/, dan data latihan pada COMMIT acuan."""
    if KERJA:
        yield REPO
        return
    g = subprocess.run(['git', 'archive', COMMIT, 'app/index.html', 'web-src', 'docs/tutorial-gcex/data'], cwd=REPO, capture_output=True)
    if g.returncode:
        raise SystemExit('commit acuan %s tidak ada di klon ini (git fetch origin %s): %s' % (COMMIT, COMMIT, g.stderr.decode('utf-8', 'replace')))
    d = pathlib.Path(tempfile.mkdtemp(prefix='bm_acuan_'))
    try:
        with tarfile.open(fileobj=io.BytesIO(g.stdout)) as t:
            t.extractall(d, filter='data')
        yield d
    finally:
        shutil.rmtree(d, ignore_errors=True)


@contextlib.contextmanager
def buka(asal=None):
    """Halaman Playwright dengan data latihan termuat; `asal` = folder dari sumber() bila sudah ada."""
    if asal is None:
        with sumber() as asal, buka(asal) as pg:
            yield pg
        return
    from playwright.sync_api import sync_playwright
    d = pathlib.Path(tempfile.mkdtemp(prefix='bm_rekam_'))
    srv = None
    try:
        shutil.copyfile(asal / 'app' / 'index.html', d / 'index.html')
        shutil.copytree(asal / 'docs' / 'tutorial-gcex' / 'data', d / 'data-latihan')
        srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(_Diam, directory=str(d)))
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        with sync_playwright() as pw:
            br = pw.chromium.launch(args=['--use-angle=swiftshader', '--enable-unsafe-swiftshader'])
            try:
                pg = br.new_page(timezone_id='UTC')
                # jam dibekukan: HTML menulis tanggal hari ini ke setelan, kunci jawaban tidak boleh ikut berganti hari
                pg.clock.set_fixed_time('2026-12-24T03:04:05Z')
                pg.goto('http://127.0.0.1:%d/index.html' % srv.server_address[1])
                v = pg.evaluate('window.GCEX_VER')
                if v != ACUAN:
                    raise SystemExit('DITOLAK: HTML versi %s, acuan migrasi %s (lihat bm_html.py)' % (v, ACUAN))
                pg.wait_for_selector('#dlatBtn', state='attached')
                pg.evaluate("document.getElementById('dlatBtn').click()")
                # viewer (#vsrc) baru dievaluasi sesudah impor
                pg.wait_for_function("window.BX && BX.m && !DLAT.busy && typeof elUnit==='function' && window.PT && PT.nodes.length", timeout=120000)
                n = pg.evaluate('BX.m.n')
                if n != BLOK_LATIHAN:
                    raise SystemExit('DITOLAK: data latihan %d blok, harus %d' % (n, BLOK_LATIHAN))
                yield pg
            finally:
                br.close()
    finally:
        if srv:
            srv.shutdown()
        shutil.rmtree(d, ignore_errors=True)


def js(v):
    """Nilai Python -> teks literal JavaScript. WAJIB untuk angka masukan: argumen `pg.evaluate(js, arg)` Playwright Python
    mengirim 0.0 sebagai -0 (perbandingan `value == -0`), sehingga tanda nol di kunci jawaban salah."""
    if isinstance(v, float) and not math.isfinite(v):
        return 'NaN' if math.isnan(v) else ('Infinity' if v > 0 else '-Infinity')
    if isinstance(v, dict):
        return '({' + ','.join('%s:%s' % (json.dumps(str(k)), js(x)) for k, x in v.items()) + '})'
    if isinstance(v, (list, tuple)):
        return '[' + ','.join(map(js, v)) + ']'
    return json.dumps(v)


def _aman(v):
    """NaN / tak hingga -> teks (JSON tidak mengenalnya; pembacanya umum::angka)."""
    if isinstance(v, float) and not math.isfinite(v):
        return 'NaN' if math.isnan(v) else ('Infinity' if v > 0 else '-Infinity')
    if isinstance(v, dict):
        return {k: _aman(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [_aman(x) for x in v]
    return v


def tulis(nama, isi):
    """Tulis data/<nama>.gz; keluaran deterministik (tanpa jam) sehingga perekaman ulang identik per bita."""
    dasar = pathlib.Path(os.environ.get('BM_KUNCI') or RS / 'data')
    p = dasar / (nama + '.gz')
    p.parent.mkdir(parents=True, exist_ok=True)
    b = json.dumps(_aman(isi), ensure_ascii=False, allow_nan=False, separators=(',', ':')).encode('utf-8')
    p.write_bytes(gzip.compress(b, 9, mtime=0))
    print('%s  %d bita' % (p, p.stat().st_size))
