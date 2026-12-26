# -*- coding: utf-8 -*-
"""Uji regresi DB-Ex versi HTML (aturan pemilik 5 Des 2026: satu skrip per aplikasi, dijalankan CI sebelum installer dibangun).

Backend sungguhan dijalankan dengan token; browser menyisipkan token seperti yang dilakukan Electron (uji Electron asli:
tools/uji/uji_token_backend.py). Foto core sintetis dibuat skrip ini sendiri; tidak ada data nyata.
Kasus:
  1. Aplikasi terbuka tanpa galat halaman, backend tersambung.
  2. Membuka folder foto: 3 foto, lubang & interval terbaca dari nama berkas, thumbnail tampil.
  3. Simpan -> buka lagi di profil browser BARU: semua baris identik, termasuk isian yang diedit di layar.
  4. Tanpa token folder tidak bisa dibuka, dan pesannya terbaca di layar.
Pakai : python tools/uji/uji_regresi_dbex.py [--html path/ke/index.html]   (keluar 0 bila semua LULUS, 1 bila ada GAGAL)
Tambahkan kasus setiap perbaikan bug / fitur baru DB-Ex HTML.
"""
import json, os, socket, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
HTML = Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else ROOT / 'app-core' / 'index.html').resolve()
TMP = Path(tempfile.mkdtemp(prefix='uji_dbex_')); FOTO = TMP / 'foto'; TOKEN = 'uji-' + os.urandom(16).hex()
HARAP = [('UJI-01', 0.0, 3.5), ('UJI-01', 3.5, 7.0), ('UJI-02', 0.0, 4.2)]
gagal = []


def cek(nama, ok, ket=''):
    print(('LULUS  ' if ok else 'GAGAL  ') + nama + (' — ' + str(ket) if ket and not ok else ''), flush=True)
    if not ok: gagal.append(nama)


def buat_foto():
    from PIL import Image
    for i, (h, a, b) in enumerate(HARAP):
        (FOTO / h).mkdir(parents=True, exist_ok=True)
        Image.new('RGB', (1200, 500), (120 + 30 * i, 100, 80)).save(FOTO / h / ('%s_Box%d_%.1f-%.1f.jpg' % (h, i + 1, a, b)))


def backend():
    with socket.socket() as s: s.bind(('127.0.0.1', 0)); port = s.getsockname()[1]
    p = subprocess.Popen([sys.executable, str(ROOT / 'backend' / 'run_backend.py'), '--port', str(port)], cwd=str(ROOT / 'backend'),
                         env=dict(os.environ, GCEX_TOKEN=TOKEN, GCEX_CACHE=str(TMP / 'cache')), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    u = 'http://127.0.0.1:%d' % port
    for _ in range(120):
        try: urllib.request.build_opener(urllib.request.ProxyHandler({})).open(u + '/health', timeout=1); return p, u
        except Exception: time.sleep(0.5)
    p.kill(); raise SystemExit('GAGAL  backend tidak merespons')


def halaman(pw, u, token=True):
    """Profil browser baru; token disisipkan di luar halaman seperti Electron. Kembali: (browser, page, daftar galat)."""
    b = pw.chromium.launch(); pg = b.new_page(viewport={'width': 1500, 'height': 900}); galat = []
    pg.on('pageerror', lambda e: galat.append(str(e))); pesan = []
    pg.on('dialog', lambda d: (pesan.append(d.message), d.accept('Penguji' if d.type == 'prompt' else None) if d.type == 'prompt' else d.accept()))
    if token: pg.route(u + '/**', lambda r: r.continue_(headers=dict(r.request.headers, **{'x-gcex-token': TOKEN})))
    pg.goto(HTML.as_uri() + '?backend=' + u); pg.wait_for_function("document.querySelector('#sBe').textContent.includes('Backend')", timeout=30000)
    return b, pg, galat, pesan


# isian kosong (null) dan kunci yang tidak ada dianggap sama
BARIS = "() => S.rows.map(r => JSON.parse(JSON.stringify(r, (k, v) => v === null ? undefined : v))).sort((a, b) => a.id - b.id)"


def main():
    buat_foto(); p, u = backend()
    try:
        with sync_playwright() as pw:
            b, pg, galat, _ = halaman(pw, u)
            cek('1. Terbuka tanpa galat, backend tersambung', not galat and 'Backend lokal' in pg.text_content('#sBe'), galat or pg.text_content('#sBe'))
            pg.evaluate("f => openFolder(f)", str(FOTO)); pg.wait_for_timeout(500)
            R = pg.evaluate(BARIS); dapat = sorted((r['hole_id'], r['from_m'], r['to_m']) for r in R)
            cek('2a. Tiga foto terbaca dengan lubang & interval benar', dapat == HARAP, dapat)
            w = pg.evaluate("async () => Promise.all(S.rows.map(r => new Promise(k => { const i = new Image(); i.onload = () => k(i.naturalWidth); i.onerror = () => k(0); i.src = imgUrl(r.id, 200); })))")
            cek('2b. Thumbnail tampil', w == [200, 200, 200], w)
            pg.evaluate("async () => { await saveField(S.rows[0].id, 'lithology', 'Granodiorit uji'); }"); pg.wait_for_timeout(300)
            A = pg.evaluate(BARIS); cek('2c. Tidak ada galat halaman', not galat, galat); b.close()
            b, pg, galat, _ = halaman(pw, u); pg.evaluate("f => openFolder(f)", str(FOTO)); pg.wait_for_timeout(500); B = pg.evaluate(BARIS)
            cek('3. Dibuka lagi di profil baru: baris identik, editan tersimpan', len(A) == 3 and A == B and any('Granodiorit uji' in json.dumps(r) for r in B), [(k, x.get(k), y.get(k)) for x, y in zip(A, B) for k in {*x, *y} if x.get(k) != y.get(k)]); b.close()
            b, pg, galat, pesan = halaman(pw, u, token=False); pg.evaluate("f => openFolder(f)", str(FOTO)); pg.wait_for_timeout(500)
            cek('4. Tanpa token folder tidak terbuka, pesannya terbaca', pg.evaluate("S.rows.length") == 0 and any('token' in x.lower() for x in pesan), pesan); b.close()
    finally: p.kill()
    print('\nSEMUA LULUS' if not gagal else '\nGAGAL: %d kasus' % len(gagal)); sys.exit(1 if gagal else 0)


if __name__ == '__main__': main()
