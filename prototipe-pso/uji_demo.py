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


KOTAK = "(s=>{const e=document.querySelector(s);if(!e||e.hidden)return null;const r=e.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom];})"
def tumpang(a, b):
    return 0 if not a or not b else max(0, min(a[2], b[2]) - max(a[0], b[0])) * max(0, min(a[3], b[3]) - max(a[1], b[1]))
CEK = {}


def tunggu_demo(pg, periksa=False):
    while True:
        st = pg.evaluate(STATUS)
        if periksa and st['langkah'] == 14 and 'penampang' not in CEK:   # langkah Penampang: jeda, ukur, seret, teruskan
            pg.evaluate("document.querySelector('#dkJeda').click()"); pg.wait_for_timeout(700)   # klik langsung: kartu bisa sedang bergeser (transisi)
            k = pg.evaluate(KOTAK + "('#demoKartu')"); v = pg.evaluate(KOTAK + "('#vpPenampang')")
            CEK['penampang'] = (tumpang(k, v), k, v)
            hb = pg.locator('#demoKartu .dk-atas').bounding_box(); x0, y0 = hb['x'] + 40, hb['y'] + hb['height'] / 2
            pg.mouse.move(x0, y0); pg.mouse.down(); pg.mouse.move(x0 - 300, y0 - 120, steps=6); pg.mouse.up(); pg.wait_for_timeout(100)
            CEK['seret'] = (k, pg.evaluate(KOTAK + "('#demoKartu')"))
            pg.evaluate("document.querySelector('#dkJeda').click()"); pg.wait_for_function('__pso.demo.status().langkah>=15', timeout=60000); pg.wait_for_timeout(150)
            CEK['sesudah'] = pg.evaluate(KOTAK + "('#demoKartu')")
            continue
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
      __pso.wilayah={x1:10200,x2:10450,y1:20150,y2:20350}; __pso.bangunFormulir(); return Array.from(await __pso.tulisProyek());})()""")
    demo = tmp / 'Demo_Fiktif.owproj'; demo.write_bytes(bytes(u)); pg.close()
    salah = tmp / 'bukan_demo.owproj'; salah.write_bytes(b'bukan sqlite')

    pg = halaman()
    hasil('menu Demo terpandu & Ganti berkas demo ada; tombol Demo tidak lagi di bilah alat', pg.locator('#bDemo').count() == 0 and pg.locator('[data-aksi="demo"]').count() == 1
          and pg.locator('[data-aksi="demoGanti"]').count() == 1)
    # 1. belum ada berkas demo -> dialog meminta berkas, lalu pemilih berkas
    # perekam: setiap ketikan (event input) dan zoom kamera per frame
    pg.evaluate("""()=>{window.__ketik=[];document.addEventListener('input',e=>{if(e.target.id)__ketik.push([e.target.id,e.target.value]);},true);
      window.__kam=[];(function f(){__kam.push([__pso.kamera.peta.z,__pso.kamera.pen.z]);requestAnimationFrame(f);})();}""")
    pg.evaluate('__pso.demo.skala=0.05'); pg.click('#menubar .mn:has(li[data-aksi=demo])>button'); pg.click('li[data-aksi=demo]'); pg.wait_for_timeout(300)
    hasil('tanpa berkas demo: dialog meminta proyek demo', pg.is_visible('#dlg') and pg.is_visible('#dlgPilihDemo'), pg.inner_text('#dlgJudul'))
    with pg.expect_file_chooser() as fc:
        pg.click('#dlgPilihDemo')
    fc.value.set_files(str(demo)); pg.wait_for_function('__pso.demo.status().jalan', timeout=30000)
    hasil('kartu demo & tirai tampil', pg.is_visible('#demoKartu') and pg.is_visible('#demoTirai'))
    pg.wait_for_function('__pso.demo.status().langkah>=2', timeout=60000); pg.wait_for_timeout(200)
    hasil('tanpa bingkai sorotan; kursor tiruan tampil', not pg.is_visible('#demoSorot') and pg.is_visible('#demoKursor'))
    fs = pg.evaluate("parseFloat(getComputedStyle(document.querySelector('#dkTeks')).fontSize)")
    hasil('teks kartu penjelas 50 % (6,5 px dari 13 px)', abs(fs - 6.5) < 0.01, fs)
    st = tunggu_demo(pg, periksa=True); n = st['n']
    judul = pg.inner_text('#dkJudul')
    hasil('demo berjalan urut sampai langkah terakhir tanpa galat', judul == 'Selesai' and st['riwayat'] == list(range(1, n + 1)), f'{judul}, langkah {st["riwayat"]}')
    h = pg.evaluate('({n:__pso.hasil.shell.length,k:(__pso.hasil.kandidat||[]).length,mode:__pso.nilai.mode,nama:__pso.nilai.namaProyek,sr:__pso.hasil.shell.length?__pso.hasil.shell[0].st.sr:null,w:__pso.wilayah})')
    hasil('parameter & wilayah dari proyek demo dipakai', h['mode'] == 'pushback' and h['w'] == {'x1': 10200, 'x2': 10450, 'y1': 20150, 'y2': 20350}, h['w'])
    hasil('pushback: kandidat & shell SR < 12', h['k'] > 0 and h['n'] > 0 and h['sr'] < 12, h)
    hasil('nama proyek dari berkas demo', h['nama'] == 'Proyek Demo Fiktif' and pg.inner_text('#namaPrj') == 'Proyek Demo Fiktif')
    hasil('block model dibangun pada langkah Block model', st['hasil'].get('model') == [60, 50, 28], st['hasil'])
    hasil('langkah NPV & sensitivitas menampilkan NPV', st['hasil'].get('npv') is True, st['hasil'].get('npv'))
    hasil('langkah Tampilan 3D memutar kamera 3D dengan halus', st['hasil'].get('putar3d', 0) > 2.5, st['hasil'].get('putar3d'))
    hasil('tema kembali seperti semula', pg.evaluate('document.documentElement.dataset.tema') == 'terang')
    tp = st['hasil'].get('tampilan') or {}
    hasil('langkah Tampilan: panel ditutup lewat tombol, bahasa & latar diperagakan', tp == {'kiri': True, 'kanan': True, 'bahasa': True, 'latar': True}, tp)
    hm = st['hasil'].get('mdl') or {}
    hasil('langkah Block model .mdl: model mini fiktif ditulis ke .mdl lalu dibaca ulang (jumlah blok sama, atribut kadar & dens)',
          hm.get('nEkspor', 0) > 500 and hm.get('nImpor') == hm.get('nEkspor') and hm.get('atribut', [])[:2] == ['kadar', 'dens'], hm)
    hl = st['hasil'].get('lengkapi') or {}
    hasil('langkah Lengkapi grid: grid melebar (24×20×12 → 36×32×14 untuk buffer 60 m, 2 blok ke bawah)', hl.get('sebelum') == [24, 20, 12] and hl.get('sesudah') == [36, 32, 14], hl)
    hk = st['hasil'].get('kbm') or {}
    hasil('langkah Block model konseptual: selubung bijih terbentuk dari bor fiktif tanpa wireframe', hk.get('blok', 0) > 50 and hk.get('blok', 0) < hk.get('total', 0) and hk.get('sampel') == 30 * 115, hk)
    hasil('demo .mdl / Lengkapi / KBM tidak mengubah proyek pengguna (kbmAktif tidak aktif, tanpa csvBM, sumber sintetis tetap)',
          pg.evaluate("__pso.nilai.kbmAktif!=='ya'&&!__pso.berkas.csvBM&&__pso.nilai.sumber==='sintetis'"))
    hasil('sesudah langkah Tampilan: panel terbuka, bahasa & latar seperti semula', pg.is_visible('#pTree') and pg.is_visible('#pProp')
          and pg.evaluate('document.documentElement.lang') == 'id' and (pg.evaluate('document.documentElement.dataset.latar') or 'hitam') == 'hitam'
          and pg.evaluate("localStorage.getItem('pso.panel')") in (None, '{"kiri":true,"kanan":true}'))
    t, k, v = CEK.get('penampang', (1, None, None))
    hasil('kartu demo tidak menutupi penampang yang sedang dibahas', k is not None and t == 0, f'kartu {k}, penampang {v}')
    a, c = CEK.get('seret', (None, None))
    hasil('kartu demo bisa diseret', a and c and abs((c[0] - a[0]) + 300) < 2 and abs((c[1] - a[1]) + 120) < 2, f'{a} -> {c}')
    hasil('posisi seretan dipertahankan di langkah berikutnya', c and CEK.get('sesudah') and max(abs(x - y) for x, y in zip(c[:2], CEK['sesudah'][:2])) < 1 and CEK['sesudah'][3] <= 950, CEK.get('sesudah'))
    kt = pg.evaluate('__ketik')
    def urut(idn):
        v = [x for i, x in kt if i == 'p_' + idn]; return v
    nm = urut('namaProyek'); hg = urut('harga'); sd = urut('sudut')
    awal = lambda v, t: len(v) >= len(t) and all(t.startswith(x) for x in v[:-1] if x) and v[-1] == t
    hasil('teks diketik huruf demi huruf (nama proyek, harga, sudut)', awal(nm, 'Proyek Demo Fiktif') and len(set(nm)) >= 18
          and awal(hg, str(pg.evaluate('__pso.nilai.harga'))) and len(sd) >= 2, f'nama {len(nm)} ketikan, harga {hg[-3:]}, sudut {sd}')
    kam = pg.evaluate('__kam'); zp = [a for a, b in kam]; zn = [b for a, b in kam]
    hz = st['hasil']
    hasil('kamera zoom in ke wilayah (peta) dan ke shell (penampang); zoom shell di peta dihitung', hz.get('zoomPeta', 1) > 1.2 and hz.get('zoomPen', 1) > 1.05 and 'zoomShell' in hz, hz)
    antara = len({round(z, 3) for z in zp if 1.01 < z < max(zp) - 0.01}); antara2 = len({round(z, 3) for z in zn if 1.01 < z < max(zn) - 0.01})
    hasil('zoom berlangsung bertahap (banyak nilai antara, bukan lompat)', antara >= 3 and antara2 >= 2, f'peta {antara}, penampang {antara2} nilai antara')
    hasil('akhir demo: kamera kembali ke seluruh model (zoom out)', pg.evaluate('__pso.kamera.peta.z') == 1 and abs(pg.evaluate('__pso.kamera.pen.z') - 1) < 1e-9)
    hasil('kursor tiruan hilang saat demo selesai', pg.locator('#demoKursor').count() == 0)
    hasil('tirai hilang saat selesai, kartu bisa ditutup', not pg.is_visible('#demoTirai') and pg.inner_text('#dkHenti') == 'Tutup')
    pg.click('#dkHenti'); hasil('Tutup menghapus kartu', pg.locator('#demoKartu').count() == 0)
    pg.evaluate("()=>__pso.aturVp('peta')"); pg.wait_for_timeout(300)
    bb = pg.locator('#cPeta').bounding_box(); mx, my = bb['x'] + bb['width'] * .6, bb['y'] + bb['height'] * .4
    w0 = pg.evaluate(f"__pso.layar2dunia({mx - bb['x']},{my - bb['y']})")
    pg.mouse.move(mx, my); pg.mouse.wheel(0, -600); pg.wait_for_timeout(200)
    w1 = pg.evaluate(f"__pso.layar2dunia({mx - bb['x']},{my - bb['y']})"); z = pg.evaluate('__pso.kamera.peta.z')
    hasil('roda tetikus: zoom peta di sekitar kursor', z > 1.5 and abs(w0[0] - w1[0]) < 0.5 and abs(w0[1] - w1[1]) < 0.5, f'z {z:.2f}, titik {w0} -> {w1}')
    pg.mouse.dblclick(mx, my); pg.wait_for_timeout(150)
    hasil('klik ganda: kembali ke seluruh model', pg.evaluate('__pso.kamera.peta.z') == 1)
    pg.close()
    # 2. halaman baru: berkas demo diingat (IndexedDB) -> langsung jalan tanpa pemilih; Esc menghentikan
    pg = halaman(); pg.evaluate('__pso.demo.skala=0.05')
    pilih = []; pg.on('filechooser', lambda f: pilih.append(f))
    pg.click('#menubar .mn:has(li[data-aksi=demo])>button'); pg.click('li[data-aksi=demo]'); pg.wait_for_function('__pso.demo.status().langkah>=3', timeout=60000)
    hasil('berkas demo diingat: Demo langsung berjalan', not pilih and not pg.is_visible('#dlg') and pg.inner_text('#namaPrj') == 'Proyek Demo Fiktif')
    pg.keyboard.press('Escape'); pg.wait_for_function('!__pso.demo.status().jalan', timeout=60000)
    hasil('Esc menghentikan demo dan membersihkan layar', pg.locator('#demoKartu').count() == 0 and pg.locator('#demoTirai').count() == 0)
    # 3. Ganti berkas demo -> berkas tidak sah: demo berhenti dengan pesan jelas
    with pg.expect_file_chooser() as fc:
        pg.click('#menubar .mn:has(li[data-aksi=demoGanti])>button'); pg.click('li[data-aksi=demoGanti]')
    fc.value.set_files(str(salah)); pg.wait_for_function('!__pso.demo.status().jalan&&document.querySelector("#dkJudul")', timeout=30000)
    hasil('berkas demo tidak sah: demo berhenti dengan pesan', pg.inner_text('#dkJudul') == 'Demo berhenti' and 'Ganti berkas demo' in pg.inner_text('#dkTeks'), pg.inner_text('#dkTeks'))
    pg.wait_for_timeout(500); k = pg.evaluate(KOTAK + "('#demoKartu')")
    hasil('demo berakhir: kartu diringkas dan menepi ke pojok kanan bawah', pg.evaluate("document.querySelector('#demoKartu').classList.contains('ringkas')")
          and k and k[2] > 1590 and k[3] > 940 and k[2] - k[0] <= 191, k)
    pg.click('#dkHenti')
    err = [e for e in err if 'bukan berkas SQLite' not in e]
    hasil('tanpa galat halaman', not err, err)
    b.close()
sys.exit(1 if gagal else 0)
