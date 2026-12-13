"""Uji Demo terpandu Pit Shell Optimization (model sintetis fiktif, tanpa berkas).
Jalankan: python uji_demo.py   (butuh: pip install playwright)"""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()  # PSO_HTML: uji app-pso/index.html
SHOT = os.environ.get('PSO_DEMO_SHOT')  # folder tangkapan layar (opsional)
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


STATUS = '__pso.demo.status()'
with sync_playwright() as pw:
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1600, 'height': 950})
    err = []
    pg.on('pageerror', lambda e: err.append(str(e)))
    pg.on('console', lambda m: err.append(m.text) if m.type == 'error' else None)
    pg.on('dialog', lambda d: d.accept())
    pg.goto(HTML); pg.wait_for_timeout(400)
    hasil('tombol Demo & menu Bantuan > Demo terpandu ada', pg.is_visible('#bDemo') and pg.locator('[data-aksi="demo"]').count() == 1)
    # 1. demo penuh (jeda dipercepat 20x; optimasi tetap dihitung sungguhan)
    pg.evaluate('__pso.demo.skala=0.05')
    pg.click('#bDemo'); pg.wait_for_timeout(200)
    hasil('kartu demo & tirai tampil', pg.is_visible('#demoKartu') and pg.is_visible('#demoTirai'))
    n = pg.evaluate(STATUS)['n']
    while True:
        st = pg.evaluate(STATUS)
        if SHOT and st['langkah'] in (2, 7, 8, 14, 15) and not os.path.exists(f'{SHOT}/demo_{st["langkah"]:02d}.png'):
            pg.wait_for_timeout(400); pg.screenshot(path=f'{SHOT}/demo_{st["langkah"]:02d}.png')
        if not st['jalan']: break
        pg.wait_for_timeout(100)
    judul = pg.inner_text('#dkJudul'); rw = pg.evaluate(STATUS)['riwayat']
    hasil('demo berjalan urut sampai langkah terakhir tanpa galat', judul == 'Selesai' and rw == list(range(1, n + 1)), f'{judul}, langkah {rw}')
    h = pg.evaluate('({n:__pso.hasil.shell.length,k:(__pso.hasil.kandidat||[]).length,mode:__pso.nilai.mode,nama:__pso.nilai.namaProyek,sr:__pso.hasil.shell.length?__pso.hasil.shell[0].st.sr:null})')
    hasil('shell bersarang terbentuk', pg.evaluate(STATUS)['hasil'].get('n', 0) >= 5, pg.evaluate(STATUS)['hasil'])
    hasil('pushback: kandidat & shell SR < 12', h['mode'] == 'pushback' and h['k'] > 0 and h['n'] > 0 and h['sr'] < 12, h)
    hasil('nama proyek diketik', h['nama'] == 'Demo Tambang Fiktif' and pg.inner_text('#namaPrj') == 'Demo Tambang Fiktif')
    hasil('tema kembali seperti semula', pg.evaluate('document.documentElement.dataset.tema') == 'terang')
    hasil('tirai hilang saat selesai, kartu bisa ditutup', not pg.is_visible('#demoTirai') and pg.inner_text('#dkHenti') == 'Tutup')
    pg.click('#dkHenti'); hasil('Tutup menghapus kartu', pg.locator('#demoKartu').count() == 0)
    # 2. demo kedua (ada hasil -> konfirmasi diterima) lalu dihentikan dengan Esc
    pg.click('#bDemo'); pg.wait_for_function('__pso.demo.status().langkah>=3', timeout=60000)
    pg.keyboard.press('Escape'); pg.wait_for_function('!__pso.demo.status().jalan', timeout=60000)
    hasil('Esc menghentikan demo dan membersihkan layar', pg.locator('#demoKartu').count() == 0 and pg.locator('#demoTirai').count() == 0)
    hasil('tanpa galat halaman', not err, err)
    b.close()
sys.exit(1 if gagal else 0)
