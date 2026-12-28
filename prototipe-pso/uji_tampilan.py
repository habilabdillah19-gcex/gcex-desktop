"""Uji tampilan Pit Shell Optimization: bahasa Indonesia / English, latar grafik, layar penuh, mode presentasi,
kecepatan Demo, panel yang dapat ditutup. Data sintetis / proyek demo FIKTIF dibuat oleh uji ini sendiri.
Jalankan: python uji_tampilan.py   (butuh: pip install playwright)"""
import os, re, sys, tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


# kata Indonesia yang tidak boleh tersisa di antarmuka berbahasa Inggris
INDO = re.compile(r'\b(yang|dan|di|ke|dari|untuk|dengan|atau|tidak|blok|berkas|belum|harga|biaya|sudut|lantai|wilayah|kadar|'
                  r'tambang|proses|pada|ini|dalam|sebagai|bila|akan|sudah|ada|atas|bawah|mis|satuan|nilai|jumlah|ukuran|lebar|'
                  r'kolom|baris|titik|sampel|garis|peta|penampang|arah|pilih|semua|otomatis|tinggi|rendah|kedalaman|sektor|logam|'
                  r'batas|jarak|dibangun|termuat|selesai|dimuat|perlu|terkini|Barat|Timur|Utara|Selatan|tergali|ekspor|impor|muat|'
                  r'simpan|buka|jalankan|tema|terang|gelap|proyek|lapisan|eksagerasi|posisi|tonase|terpilih|kandidat|bor|'
                  r'permukaan|topografi|versi|Ikuti|Hak cipta|Mulai|bersarang|sintetis)\b', re.I)
TEKS = """()=>{const out=[];const w=document.createTreeWalker(document.documentElement,NodeFilter.SHOW_TEXT);let n;
  while(n=w.nextNode()){const p=n.parentElement;if(!p||p.closest('script,style,[data-i18n=tidak]'))continue;const t=n.nodeValue.trim();if(t)out.push(t);}
  document.querySelectorAll('[title],[aria-label],[placeholder]').forEach(e=>{if(e.closest('[data-i18n=tidak]'))return;
    ['title','aria-label','placeholder'].forEach(a=>{const v=e.getAttribute(a);if(v)out.push('@'+v)});});
  out.push('#'+document.title);return out;}"""
POHON = """()=>{const out=[];const w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);let n;
  while(n=w.nextNode()){const p=n.parentElement;if(!p||p.closest('script,style,#log'))continue;out.push(n.nodeValue);}
  document.querySelectorAll('[title],[aria-label]').forEach(e=>out.push(e.getAttribute('title')||'',e.getAttribute('aria-label')||''));return out.join('\\u0001');}"""


def sisa_indo(pg):
    return sorted({t for t in pg.evaluate(TEKS) if INDO.search(t)})


with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    tmp = Path(tmp)
    b = pw.chromium.launch(**KROM)
    ctx = b.new_context(viewport={'width': 1500, 'height': 900})
    err = []

    def halaman():
        p = ctx.new_page()
        p.on('pageerror', lambda e: err.append(str(e)))
        p.on('console', lambda m: err.append(m.text) if m.type == 'error' and 'Failed to load resource' not in m.text else None)
        p.on('dialog', lambda d: d.accept())
        p.goto(HTML); p.wait_for_timeout(500); return p

    pg = halaman()
    # ---- 1. bahasa
    hasil('bawaan bahasa Indonesia', pg.evaluate('document.documentElement.lang') == 'id' and pg.inner_text('#bJalan').strip() == 'Jalankan optimasi'
          and pg.inner_text('#bBahasa').strip() == 'EN')
    asli = pg.evaluate(POHON)
    pg.click('#bBahasa'); pg.wait_for_timeout(200)
    hasil('tombol EN: antarmuka berbahasa Inggris', pg.evaluate('document.documentElement.lang') == 'en'
          and pg.inner_text('#bJalan').strip() == 'Run optimization' and pg.inner_text('#menubar .mn>button >> nth=0').strip() == 'File'
          and pg.inner_text('#bBahasa').strip() == 'ID' and pg.evaluate("localStorage.getItem('pso.bahasa')") == 'en')
    # cakupan: semua grup parameter untuk tiap mode & sumber data
    sisa = set()
    for mode in ['ultimate', 'bersarang', 'pushback']:
        for sumber in ['sintetis', 'proyek', 'csv']:
            pg.evaluate(f"Object.assign(__pso.nilai,{{mode:'{mode}',sumber:'{sumber}'}});__pso.bangunFormulir();__pso.pilihGrup('*')")
            sisa |= set(sisa_indo(pg))
    hasil('EN: tidak ada teks Indonesia di formulir (9 kombinasi mode × sumber)', not sisa, '; '.join(list(sisa)[:6]))
    pg.evaluate("Object.assign(__pso.nilai,{mode:'bersarang',sumber:'sintetis',modeTopo:'sintetis'});__pso.bangunFormulir();__pso.pilihGrup('Sumber & grid block model')")  # sumber proyek/csv memaksa modeTopo=dtm; kembalikan topografi sintetis
    pg.evaluate('__pso.jalankan()'); pg.wait_for_function('__pso.hasil&&__pso.hasil.shell.length', timeout=120000); pg.wait_for_timeout(300)
    pg.click('#pProp .tab[data-tab=data]')
    sisa = sisa_indo(pg)
    for a in ['tentang', 'pintasan']:
        pg.evaluate(f"document.querySelector('[data-aksi={a}]').click()"); pg.wait_for_timeout(150); sisa += sisa_indo(pg); pg.keyboard.press('Escape')
    log = pg.inner_text('#log')
    hasil('EN: hasil, tabel, dialog Tentang / Pintasan, status bebas teks Indonesia', not sisa, '; '.join(sisa[:6]))
    hasil('EN: catatan proses baru berbahasa Inggris', 'Start: nested mode' in log and 'Finished ' in log and 'Mulai' not in log, log[-160:])
    hasil('EN: angka berformat en-US', re.search(r'\d,\d{3}', pg.inner_text('#tShell')) is not None, pg.inner_text('#tShell')[:60])
    # kembali ke Indonesia: teks asli pulih persis
    pg.click('#pProp .tab[data-tab=prop]'); pg.evaluate("__pso.pilihGrup('Sumber & grid block model')")
    pg.reload(); pg.wait_for_timeout(500)
    hasil('bahasa tersimpan setelah muat ulang', pg.evaluate('document.documentElement.lang') == 'en' and pg.inner_text('#bJalan').strip() == 'Run optimization')
    pg.click('#bBahasa'); pg.wait_for_timeout(200)
    hasil('kembali ke Indonesia: semua teks asli pulih', pg.evaluate(POHON) == asli and pg.evaluate("localStorage.getItem('pso.bahasa')") == 'id')
    pg.evaluate("document.querySelector('[data-bahasa=en]').click()"); pg.wait_for_timeout(150)
    hasil('menu Tampilan → Bahasa → English', pg.evaluate('__pso.bahasa') == 'en')
    pg.evaluate("document.querySelector('[data-bahasa=id]').click()"); pg.wait_for_timeout(150)

    # ---- 2. latar grafik
    kv = "getComputedStyle(document.documentElement).getPropertyValue('--kv-latar').trim().toUpperCase()"
    hasil('latar grafik bawaan hitam', pg.evaluate(kv) == '#000000')
    pg.evaluate("document.querySelector('[data-latar=putih]').click()"); pg.wait_for_timeout(100)
    ok = pg.evaluate(kv) == '#FFFFFF'
    pg.reload(); pg.wait_for_timeout(400)
    hasil('latar grafik putih dipilih & tersimpan', ok and pg.evaluate(kv) == '#FFFFFF')
    pg.evaluate("__pso.aturLatar('hitam')")

    # ---- 3. mode presentasi & layar penuh
    pg.keyboard.press('Control+Shift+F'); pg.wait_for_timeout(200)
    sembunyi = all(not pg.is_visible(s) for s in ['#pTree', '#pProp', '#bilahAlat'])
    lebar = pg.evaluate("document.querySelector('#cPeta').getBoundingClientRect().width")
    pg.keyboard.press('Escape'); pg.wait_for_timeout(200)
    hasil('mode presentasi: panel & bilah alat disembunyikan, viewport melebar; Esc kembali',
          sembunyi and lebar > 1400 and pg.is_visible('#pTree') and pg.is_visible('#bilahAlat'), f'lebar {lebar:.0f}')
    pg.keyboard.press('F11'); pg.wait_for_timeout(400)
    penuh = pg.evaluate('!!document.fullscreenElement'); tekan = pg.get_attribute('#bLayarPenuh', 'aria-pressed')
    pg.keyboard.press('F11'); pg.wait_for_timeout(400)
    hasil('F11: layar penuh masuk & keluar', penuh and tekan == 'true' and not pg.evaluate('!!document.fullscreenElement')
          and pg.get_attribute('#bLayarPenuh', 'aria-pressed') == 'false')

    # ---- 4. kecepatan demo
    u = pg.evaluate("""(async()=>{Object.assign(__pso.nilai,{namaProyek:'Proyek Demo Fiktif',sumber:'sintetis',modePit:'sintetis',mode:'ultimate'});
      __pso.bangunFormulir(); return Array.from(await __pso.tulisProyek());})()""")
    demo = tmp / 'Demo_Fiktif.owproj'; demo.write_bytes(bytes(u))
    pg.evaluate("localStorage.setItem('pso.demoLaju','2')"); pg.reload(); pg.wait_for_timeout(400)
    pg.evaluate("__pso.aturBahasa('en')")
    with pg.expect_file_chooser() as fc:
        pg.evaluate("document.querySelector('[data-aksi=demoGanti]').click()")
    fc.value.set_files(str(demo)); pg.wait_for_function('__pso.demo.status().jalan', timeout=30000); pg.wait_for_timeout(200)
    hasil('laju demo tersimpan (2×) dipakai: skala waktu 0,5', abs(pg.evaluate('__pso.demo.skalaWaktu') - 0.5) < 1e-9 and pg.input_value('#dkLaju') == '2')
    pg.mouse.click(5, 450); pg.keyboard.press('+'); pg.wait_for_timeout(50)
    naik = pg.input_value('#dkLaju'); pg.keyboard.press('-'); pg.keyboard.press('-'); pg.wait_for_timeout(50)
    hasil('tombol + / − mengubah laju demo', naik == '3' and pg.input_value('#dkLaju') == '1.5'
          and abs(pg.evaluate('__pso.demo.skalaWaktu') - 1 / 1.5) < 1e-9 and pg.evaluate("localStorage.getItem('pso.demoLaju')") == '1.5')
    pg.select_option('#dkLaju', '3'); pg.wait_for_timeout(50)
    hasil('pemilih laju di kartu demo', abs(pg.evaluate('__pso.demo.skalaWaktu') - 1 / 3) < 1e-9)
    tombol = [pg.inner_text(s).strip() for s in ['#dkJeda', '#dkLewati', '#dkHenti']]
    hasil('kartu demo berbahasa Inggris', tombol == ['Pause', 'Next ›', 'Stop'] and pg.inner_text('#dkJudul').strip() in ('Welcome', 'Project'), str(tombol))
    pg.keyboard.press('Escape'); pg.wait_for_function('!__pso.demo.status().jalan', timeout=30000)
    pg.evaluate("localStorage.removeItem('pso.demoLaju');__pso.aturBahasa('id')")
    # ---- 5a. bug lama (≤0.1.6): menyembunyikan panel lewat menu menggeser viewport ke kolom grid yang salah (menyempit)
    pg.reload(); pg.wait_for_timeout(400)
    v0 = pg.evaluate("document.querySelector('#vpIsi').getBoundingClientRect().width")
    pg.evaluate("document.querySelector('#menubar [data-panel=kiri]').click()"); pg.wait_for_timeout(150)
    v1 = pg.evaluate("document.querySelector('#vpIsi').getBoundingClientRect().width")
    pg.evaluate("document.querySelector('#menubar [data-panel=kiri]').click()"); pg.wait_for_timeout(150)
    hasil('menu Tampilan → Project tree: viewport melebar, tidak menyempit', v1 > v0 + 150, f'{v0:.0f}→{v1:.0f}')
    pg.evaluate("localStorage.removeItem('pso.panel')")
    # ---- 5. panel project tree / properti dapat ditutup (hamburger) untuk memperluas viewport
    pg.reload(); pg.wait_for_timeout(400)
    lebar = lambda: pg.evaluate("document.querySelector('#vpIsi').getBoundingClientRect().width")
    w0 = lebar(); ada = pg.evaluate("!!document.querySelector('#bPanelKiri')&&!!document.querySelector('#bPanelKanan')")
    if ada:
        pg.click('#bPanelKiri'); pg.wait_for_timeout(150); w1 = lebar()
        kiri = (pg.is_hidden('#pTree'), pg.get_attribute('#bPanelKiri', 'aria-pressed'))
        pg.click('#bPanelKanan'); pg.wait_for_timeout(150); w2 = lebar()
        kanan = (pg.is_hidden('#pProp'), pg.get_attribute('#bPanelKanan', 'aria-pressed'))
    hasil('tombol panel: tutup project tree & properti, viewport melebar',
          ada and kiri == (True, 'false') and kanan == (True, 'false') and w0 + 150 < w1 < w2, f'{w0:.0f}→{w1 if ada else 0:.0f}→{w2 if ada else 0:.0f}')
    pg.reload(); pg.wait_for_timeout(400)
    hasil('status panel diingat setelah dibuka ulang', ada and pg.is_hidden('#pTree') and pg.is_hidden('#pProp') and abs(lebar() - w2) < 2)
    pg.mouse.click(700, 15); pg.keyboard.press('Control+b'); pg.keyboard.press('Control+Shift+B'); pg.wait_for_timeout(150)
    hasil('Ctrl+B / Ctrl+Shift+B membuka kembali kedua panel', pg.is_visible('#pTree') and pg.is_visible('#pProp') and abs(lebar() - w0) < 2
          and pg.get_attribute('#bPanelKiri', 'aria-pressed') == 'true' if ada else False)
    if ada:
        pg.click('#pTree .tutupPanel'); pg.click('#pProp .tutupPanel'); pg.wait_for_timeout(150)
    menu = pg.evaluate("[...document.querySelectorAll('#menubar [data-panel]')].map(l=>l.dataset.cek)")
    hasil('tombol tutup di kepala panel; menu Tampilan ikut', ada and pg.is_hidden('#pTree') and pg.is_hidden('#pProp') and menu == ['false', 'false'], str(menu))
    pg.evaluate("__pso.aturBahasa('en')")
    hasil('judul tombol panel berbahasa Inggris', ada and 'Show / hide the project tree' in (pg.get_attribute('#bPanelKiri', 'title') or ''))
    pg.evaluate("__pso.aturBahasa('id')"); pg.click('#bPanelKiri') if ada else None; pg.click('#bPanelKanan') if ada else None
    hasil('tanpa galat halaman', not err, '; '.join(err[:3]))
    b.close()

print('SELESAI:', 'semua lulus' if not gagal else f'{gagal} gagal')
sys.exit(1 if gagal else 0)
