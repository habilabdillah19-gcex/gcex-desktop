"""Uji simpan / buka proyek .owproj prototipe Pit Shell Optimization (data FIKTIF dibuat skrip ini).
Jalankan: python uji_owproj.py   (butuh: pip install playwright)"""
import os, sys, sqlite3, shutil, tempfile, hashlib, json
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()  # PSO_HTML: uji app-pso/index.html
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


SIDIK = """(()=>{const h=__pso.hasil,M=__pso.model,sd=a=>{let x=0;for(let i=0;i<a.length;i++) x=(x*31+(a[i]?i+1:0))%1000000007;return x;};
  return {n:h.shell.length,st:h.shell.map(s=>[s.label,s.st.tot,s.st.ore,s.st.nilai,s.st.sr]),mask:h.shell.map(s=>sd(s.mask)),
    grade:Array.from(M.grade.slice(0,5000)).reduce((a,b)=>a+b,0),dim:[M.nx,M.ny,M.nz,M.x0,M.y0,M.z0],tabel:document.querySelector('#tShell tbody').innerText}})()"""

with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    tmp = Path(tmp)
    col = tmp / 'collar_GC.csv'
    col.write_bytes(b'HOLEID,EAST,NORTH,RL,DEPTH\nUJI001,10100.5,20100,250,40\nUJI002,10110,20100,251.2,35\nUJI003,10120,20110,,30\n')  # byte apa adanya (Windows: write_text mengubah \n -> \r\n)
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1600, 'height': 950}, accept_downloads=True)
    err = []; pg.on('pageerror', lambda e: err.append(str(e)))
    pg.goto(HTML); pg.wait_for_timeout(300)
    # nama proyek: klik akar project tree -> isian Nama proyek di panel Properti
    pg.click('#tree .simpul[data-s="proyek"]'); pg.fill('#p_namaProyek', 'Tambang Uji A/1')
    hasil('nama proyek tampil di bilah judul dan tree', pg.inner_text('#namaPrj') == 'Tambang Uji A/1'
          and 'Tambang Uji A/1' in pg.inner_text('#tree .simpul[data-s="proyek"]'), pg.inner_text('#namaPrj'))
    pg.evaluate("()=>{const n=__pso.nilai;n.rf='0.7, 0.9, 1.0';n.harga=2600;__pso.bangunFormulir();__pso.wilayah={x1:10100,x2:10500,y1:20100,y2:20400};}")
    asal = pg.evaluate("()=>{const n=__pso.nilai,o={modeTopo:n.modeTopo,modePit:n.modePit};n.sumber='proyek';__pso.bangunFormulir();return o;}")
    pg.set_input_files('#p_collarGC', str(col)); pg.wait_for_timeout(200)
    pg.evaluate("o=>{Object.assign(__pso.nilai,o,{sumber:'sintetis'});__pso.bangunFormulir();}", asal)
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled", timeout=600000)
    print(pg.inner_text('#status'))
    a = pg.evaluate(SIDIK); par_a = pg.evaluate('JSON.stringify(__pso.nilai)')
    with pg.expect_download() as d:
        pg.click('#bSimpanPrj')
    hasil('nama berkas mengikuti nama proyek', d.value.suggested_filename == 'Tambang_Uji_A_1.owproj', d.value.suggested_filename)
    prj = tmp / 'uji.owproj'; shutil.copy(d.value.path(), prj)
    # Simpan sebagai: minta nama baru
    pg.once('dialog', lambda dl: dl.accept('Pit Timur 2027'))
    with pg.expect_download() as d2:
        pg.click('#menubar .mn:nth-child(1)>button'); pg.click('li[data-aksi=simpanSebagai]')
    hasil('Simpan sebagai: nama baru dipakai', d2.value.suggested_filename == 'Pit_Timur_2027.owproj'
          and pg.inner_text('#namaPrj') == 'Pit Timur 2027', d2.value.suggested_filename)
    hasil('berkas .owproj tersimpan', prj.stat().st_size > 1000, f'{prj.stat().st_size / 1024:.0f} KB')

    con = sqlite3.connect(prj)
    info = dict(con.execute('SELECT k,v FROM info'))
    hasil('SQLite terbaca Python: format owproj, aplikasi Pit Shell Optimization', info.get('format') == 'owproj' and info.get('aplikasi') == 'Pit Shell Optimization', info.get('aplikasi'))
    bag = {k for (k,) in con.execute('SELECT k FROM bagian')}
    hasil('bagian parameter, wilayah, berkas, model, hasil', {'parameter', 'wilayah', 'berkas', 'model', 'hasil'} <= bag, sorted(bag))
    rows = con.execute('SELECT HOLEID,EAST,RL FROM bor_gc_collar ORDER BY HOLEID').fetchall()
    hasil('tabel bor_gc_collar terbaca (REAL, kosong = NULL)', rows == [('UJI001', 10100.5, 250.0), ('UJI002', 10110.0, 251.2), ('UJI003', 10120.0, None)], rows)
    asli = [bytes(v) for (v,) in con.execute("SELECT v FROM biner WHERE y='berkas'")]
    hasil('berkas masukan asli tersimpan utuh', col.read_bytes() in asli)
    con.close()

    # buka di halaman baru
    p2 = b.new_page(viewport={'width': 1600, 'height': 950}); err2 = []; p2.on('pageerror', lambda e: err2.append(str(e)))
    p2.goto(HTML); p2.wait_for_timeout(300)
    p2.set_input_files('#fPrj', str(prj)); p2.wait_for_function("()=>__pso.hasil", timeout=60000)
    c = p2.evaluate(SIDIK); par_c = p2.evaluate('JSON.stringify(__pso.nilai)')
    hasil('nama proyek dipulihkan saat dibuka', p2.inner_text('#namaPrj') == 'Tambang Uji A/1', p2.inner_text('#namaPrj'))
    par_a = json.dumps({**json.loads(par_a), 'namaProyek': 'Tambang Uji A/1'})
    hasil('parameter identik setelah dibuka', json.loads(par_a) == json.loads(par_c))
    hasil('hasil shell (statistik, mask, tabel) identik', a == c, f"{a['n']} shell")
    con = sqlite3.connect(prj); z, v = con.execute("SELECT z,v FROM bagian WHERE k='wilayah'").fetchone(); con.close()
    hasil('wilayah ikut tersimpan', z == 0 and json.loads(bytes(v)) == {'x1': 10100, 'x2': 10500, 'y1': 20100, 'y2': 20400}, bytes(v))
    hb = p2.evaluate("(async()=>{const f=__pso.berkas.collarGC.files[0];return [f.name,await f.text()]})()")
    hasil('berkas collar dipulihkan', hb == ['collar_GC.csv', col.read_bytes().decode()])
    # jalankan ulang di halaman yang dibuka: model tidak dibangun ulang, hasil sama
    p2.click('#bJalan'); p2.wait_for_function("()=>!document.querySelector('#bJalan').disabled&&__pso.hasil", timeout=600000)
    c2 = p2.evaluate(SIDIK)
    hasil('optimasi ulang dari proyek terbuka = hasil semula', c2['st'] == a['st'] and c2['mask'] == a['mask'])

    # tolak proyek aplikasi lain
    lain = tmp / 'lain.owproj'; shutil.copy(prj, lain)
    con = sqlite3.connect(lain); con.execute("UPDATE info SET v='Ore Works' WHERE k='aplikasi'"); con.commit(); con.close()
    p2.set_input_files('#fPrj', str(lain)); p2.wait_for_timeout(1500)
    hasil('proyek aplikasi lain ditolak', 'milik aplikasi "Ore Works"' in p2.inner_text('#status'), p2.inner_text('#status'))
    hasil('tanpa galat halaman', not err and not err2, err + err2)
    b.close()
sys.exit(1 if gagal else 0)
