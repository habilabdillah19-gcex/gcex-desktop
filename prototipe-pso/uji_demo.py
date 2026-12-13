"""Uji Demo terpandu Pit Shell Optimization. Demo membuka proyek demo .owproj pilihan pengguna (tidak ikut installer);
uji ini membuat proyek demo FIKTIF sendiri (model sintetis + pit kerucut + wilayah persegi, mode pushback).
Jalankan: python uji_demo.py   (butuh: pip install playwright)"""
import os, sys, tempfile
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


def tunggu_demo(pg):
    while True:
        st = pg.evaluate(STATUS)
        if SHOT and st['langkah'] in (1, 3, 7, 9, 12, 13) and not os.path.exists(f'{SHOT}/demo_{st["langkah"]:02d}.png'):
            pg.wait_for_timeout(400); pg.screenshot(path=f'{SHOT}/demo_{st["langkah"]:02d}.png')
        if not st['jalan']: return st
        pg.wait_for_timeout(100)


with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    tmp = Path(tmp)
    b = pw.chromium.launch(**KROM)
    ctx = b.new_context(viewport={'width': 1600, 'height': 950})   # satu konteks: IndexedDB bertahan antar halaman
    err = []
    def halaman():
        p = ctx.new_page()
        p.on('pageerror', lambda e: err.append(str(e)))
        p.on('console', lambda m: err.append(m.text) if m.type == 'error' and 'Failed to load resource' not in m.text else None)
        p.on('dialog', lambda d: d.accept())
        p.goto(HTML); p.wait_for_timeout(400); return p
    # 0. proyek demo fiktif dibuat dengan aplikasi itu sendiri
    pg = halaman()
    u = pg.evaluate("""(async()=>{Object.assign(__pso.nilai,{namaProyek:'Proyek Demo Fiktif',sumber:'sintetis',modePit:'sintetis',mode:'pushback',lebarLantai:30,srMaks:12});
      __pso.wilayah={x1:10150,x2:10600,y1:20100,y2:20450}; __pso.bangunFormulir(); return Array.from(await __pso.tulisProyek());})()""")
    demo = tmp / 'Demo_Fiktif.owproj'; demo.write_bytes(bytes(u)); pg.close()
    salah = tmp / 'bukan_demo.owproj'; salah.write_bytes(b'bukan sqlite')

    pg = halaman()
    hasil('tombol Demo, menu Demo terpandu & Ganti berkas demo ada', pg.is_visible('#bDemo') and pg.locator('[data-aksi="demo"]').count() == 1
          and pg.locator('[data-aksi="demoGanti"]').count() == 1)
    # 1. belum ada berkas demo -> dialog meminta berkas, lalu pemilih berkas
    pg.evaluate('__pso.demo.skala=0.05'); pg.click('#bDemo'); pg.wait_for_timeout(300)
    hasil('tanpa berkas demo: dialog meminta proyek demo', pg.is_visible('#dlg') and pg.is_visible('#dlgPilihDemo'), pg.inner_text('#dlgJudul'))
    with pg.expect_file_chooser() as fc:
        pg.click('#dlgPilihDemo')
    fc.value.set_files(str(demo)); pg.wait_for_function('__pso.demo.status().jalan', timeout=30000)
    hasil('kartu demo & tirai tampil', pg.is_visible('#demoKartu') and pg.is_visible('#demoTirai'))
    st = tunggu_demo(pg); n = st['n']
    judul = pg.inner_text('#dkJudul')
    hasil('demo berjalan urut sampai langkah terakhir tanpa galat', judul == 'Selesai' and st['riwayat'] == list(range(1, n + 1)), f'{judul}, langkah {st["riwayat"]}')
    h = pg.evaluate('({n:__pso.hasil.shell.length,k:(__pso.hasil.kandidat||[]).length,mode:__pso.nilai.mode,nama:__pso.nilai.namaProyek,sr:__pso.hasil.shell.length?__pso.hasil.shell[0].st.sr:null,w:__pso.wilayah})')
    hasil('parameter & wilayah dari proyek demo dipakai', h['mode'] == 'pushback' and h['w'] == {'x1': 10150, 'x2': 10600, 'y1': 20100, 'y2': 20450}, h['w'])
    hasil('pushback: kandidat & shell SR < 12', h['k'] > 0 and h['n'] > 0 and h['sr'] < 12, h)
    hasil('nama proyek dari berkas demo', h['nama'] == 'Proyek Demo Fiktif' and pg.inner_text('#namaPrj') == 'Proyek Demo Fiktif')
    hasil('block model dibangun pada langkah Block model', st['hasil'].get('model') == [60, 50, 28], st['hasil'])
    hasil('tema kembali seperti semula', pg.evaluate('document.documentElement.dataset.tema') == 'terang')
    hasil('tirai hilang saat selesai, kartu bisa ditutup', not pg.is_visible('#demoTirai') and pg.inner_text('#dkHenti') == 'Tutup')
    pg.click('#dkHenti'); hasil('Tutup menghapus kartu', pg.locator('#demoKartu').count() == 0)
    pg.close()
    # 2. halaman baru: berkas demo diingat (IndexedDB) -> langsung jalan tanpa pemilih; Esc menghentikan
    pg = halaman(); pg.evaluate('__pso.demo.skala=0.05')
    pilih = []; pg.on('filechooser', lambda f: pilih.append(f))
    pg.click('#bDemo'); pg.wait_for_function('__pso.demo.status().langkah>=3', timeout=60000)
    hasil('berkas demo diingat: Demo langsung berjalan', not pilih and not pg.is_visible('#dlg') and pg.inner_text('#namaPrj') == 'Proyek Demo Fiktif')
    pg.keyboard.press('Escape'); pg.wait_for_function('!__pso.demo.status().jalan', timeout=60000)
    hasil('Esc menghentikan demo dan membersihkan layar', pg.locator('#demoKartu').count() == 0 and pg.locator('#demoTirai').count() == 0)
    # 3. Ganti berkas demo -> berkas tidak sah: demo berhenti dengan pesan jelas
    with pg.expect_file_chooser() as fc:
        pg.click('#menubar .mn:has(li[data-aksi=demoGanti])>button'); pg.click('li[data-aksi=demoGanti]')
    fc.value.set_files(str(salah)); pg.wait_for_function('!__pso.demo.status().jalan&&document.querySelector("#dkJudul")', timeout=30000)
    hasil('berkas demo tidak sah: demo berhenti dengan pesan', pg.inner_text('#dkJudul') == 'Demo berhenti' and 'Ganti berkas demo' in pg.inner_text('#dkTeks'), pg.inner_text('#dkTeks'))
    pg.click('#dkHenti')
    err = [e for e in err if 'bukan berkas SQLite' not in e]
    hasil('tanpa galat halaman', not err, err)
    b.close()
sys.exit(1 if gagal else 0)
