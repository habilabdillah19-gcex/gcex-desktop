"""Uji digitasi poligon wilayah di peta Pit Shell Optimization (model sintetis fiktif).
Jalankan: python uji_wilayah_digitasi.py   (butuh: pip install playwright)"""
import os, sys, tempfile, sqlite3, json
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()  # PSO_HTML: uji app-pso/index.html
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


# segi lima fiktif (koordinat dunia) di dalam model sintetis bawaan (X 10000-10600, Y 20000-20500)
PENTA = [(10150, 20100), (10450, 20120), (10560, 20300), (10350, 20460), (10120, 20350)]

with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    tmp = Path(tmp)
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1600, 'height': 950}, accept_downloads=True)
    err = []; pg.on('pageerror', lambda e: err.append(str(e)))
    pg.goto(HTML); pg.wait_for_timeout(400)
    hasil('tombol Poligon & menu Digitasi poligon ada', pg.is_visible('#bPoligon') and pg.locator('li[data-aksi=poligon]').count() == 1)
    pg.evaluate("()=>{__pso.aturVp('peta');}")
    pg.click('#bPoligon'); pg.wait_for_function("()=>__pso.model&&document.querySelector('#bPoligon').getAttribute('aria-pressed')==='true'", timeout=60000)
    hasil('Poligon membangun model bila perlu dan masuk mode digitasi', pg.get_attribute('#bPoligon', 'aria-pressed') == 'true')
    kotak = pg.locator('#cPeta').bounding_box()
    def layar(x, y):
        X, Y = pg.evaluate(f'__pso.dunia2layar({x},{y})'); return kotak['x'] + X, kotak['y'] + Y
    def klik(x, y):
        pg.mouse.click(*layar(x, y)); pg.wait_for_timeout(60)
    # dua titik lalu Enter: ditolak (< 3 titik), mode tetap aktif
    klik(*PENTA[0]); klik(*PENTA[1]); pg.keyboard.press('Enter'); pg.wait_for_timeout(100)
    hasil('kurang dari 3 titik: ditolak, digitasi tetap aktif', pg.evaluate('__pso.wilayah') is None and pg.get_attribute('#bPoligon', 'aria-pressed') == 'true'
          and 'minimal 3 titik' in pg.inner_text('#status'), pg.inner_text('#status'))
    # titik salah lalu Backspace menghapusnya
    klik(10590, 20020); pg.keyboard.press('Backspace')
    for p in PENTA[2:-1]: klik(*p)
    pg.mouse.dblclick(*layar(*PENTA[-1])); pg.wait_for_timeout(200)
    w = pg.evaluate('__pso.wilayah'); tol = pg.evaluate('__pso.model.dx')  # ketelitian piksel << ukuran blok
    ok = w and w.get('P') and len(w['P']) == 5 and all(abs(a - c) < tol / 2 and abs(bb - d) < tol / 2 for (a, bb), (c, d) in zip(w['P'], PENTA))
    hasil('klik + Backspace + klik ganda: poligon 5 titik sesuai koordinat', bool(ok), w and w.get('P'))
    hasil('mode digitasi selesai, log mencatat luas', pg.get_attribute('#bPoligon', 'aria-pressed') == 'false' and 'Wilayah dari digitasi: poligon 5 titik' in pg.inner_text('#log'))
    # Esc membatalkan digitasi baru tanpa mengubah wilayah
    pg.click('#bPoligon'); klik(10200, 20200); klik(10300, 20200); pg.keyboard.press('Escape'); pg.wait_for_timeout(100)
    hasil('Esc membatalkan digitasi, wilayah lama tetap', pg.evaluate('__pso.wilayah.P.length') == 5 and pg.get_attribute('#bPoligon', 'aria-pressed') == 'false')
    # mask wilayah = blok yang pusatnya di dalam poligon
    m = pg.evaluate("""(()=>{const M=__pso.model,P=__pso.wilayah.P;const di=(x,y)=>{let d=false;for(let a=0,b=P.length-1;a<P.length;b=a++){const [xa,ya]=P[a],[xb,yb]=P[b];if((ya>y)!==(yb>y)&&x<(xb-xa)*(y-ya)/(yb-ya)+xa)d=!d;}return d;};
      let n=0;for(let j=0;j<M.ny;j++)for(let i=0;i<M.nx;i++) if(di(M.x0+(i+.5)*M.dx,M.y0+(j+.5)*M.dy)) n++; return n;})()""")
    Xs = [p[0] for p in PENTA]; Ys = [p[1] for p in PENTA]
    luas = abs(sum(Xs[i] * Ys[(i + 1) % 5] - Xs[(i + 1) % 5] * Ys[i] for i in range(5)) / 2)
    hasil('jumlah kolom di dalam poligon sesuai luasnya', abs(m * 100 - luas) / luas < 0.08, f'{m} kolom x 100 m2 vs {luas:.0f} m2')
    # pushback: lantai baru wajib di dalam poligon (dinding / kerucut lereng di atasnya boleh melewati batas)
    pg.evaluate("()=>{Object.assign(__pso.nilai,{mode:'pushback',modePit:'sintetis',lebarLantai:30,srMaks:12});__pso.bangunFormulir();__pso.modelKotor();}")
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled", timeout=600000)
    r = pg.evaluate("""(()=>{const h=__pso.hasil,M=__pso.model,P=__pso.wilayah.P,C=M.nx*M.ny;if(!h.shell.length) return null;
      const di=(x,y)=>{let d=false;for(let a=0,b=P.length-1;a<P.length;b=a++){const [xa,ya]=P[a],[xb,yb]=P[b];if((ya>y)!==(yb>y)&&x<(xb-xa)*(y-ya)/(yb-ya)+xa)d=!d;}return d;};
      const s=h.shell[0].mask,k=Math.round((h.shell[0].rl-M.z0)/M.dz);let luar=0,n=0;
      for(let c=0;c<C;c++) if(s[c+C*k]){n++;const i=c%M.nx,j=(c/M.nx)|0;if(!di(M.x0+(i+.5)*M.dx,M.y0+(j+.5)*M.dy))luar++;}
      return {lantai:h.shell[0].label,sel:n,luar};})()""")
    hasil('pushback dengan poligon digitasi: lantai seluruhnya di dalam poligon', r and r['sel'] > 0 and r['luar'] == 0, r)
    # ekspor STR poligon (urutan Surpac Y, X)
    with pg.expect_download() as d:
        pg.click('#menubar .mn:has(li[data-aksi=eWilayah])>button'); pg.hover('li.sub:has(li[data-aksi=eWilayah])'); pg.click('li[data-aksi=eWilayah]')
    t = Path(d.value.path()).read_text()
    baris = [l.split(',') for l in t.splitlines() if l.startswith('1,')]
    pts = [(float(c[2]), float(c[1])) for c in baris]
    hasil('ekspor STR: poligon tertutup, urutan Y,X', d.value.suggested_filename == 'PSO_wilayah.str' and len(pts) == 6 and pts[0] == pts[-1]
          and all(abs(a - c) < 1e-3 and abs(bb - dd) < 1e-3 for (a, bb), (c, dd) in zip(pts, w['P'])) and t.rstrip().endswith('END'), f'{len(pts)} titik')
    # STR hasil ekspor bisa diimpor kembali sebagai wilayah
    f = tmp / 'PSO_wilayah.str'; f.write_text(t)
    pg.evaluate("()=>{__pso.wilayah=null;}"); pg.evaluate("()=>__pso.pilihGrup('Jenis optimasi')")
    pg.set_input_files('#p_strWilayah', str(f)); pg.wait_for_timeout(300)
    w2 = pg.evaluate('__pso.wilayah')
    hasil('STR ekspor terbaca ulang sebagai poligon yang sama', w2 and len(w2['P']) >= 5 and all(abs(a - c) < 1e-3 and abs(bb - dd) < 1e-3 for (a, bb), (c, dd) in zip(w2['P'][:5], w['P'])), w2 and len(w2['P']))
    # simpan proyek -> poligon ikut tersimpan
    pg.evaluate("()=>{__pso.wilayah={P:%s,nama:'digitasi'};}" % json.dumps(w['P']))
    u = pg.evaluate("(async()=>Array.from(await __pso.tulisProyek()))()"); prj = tmp / 'p.owproj'; prj.write_bytes(bytes(u))
    con = sqlite3.connect(prj); z, v = con.execute("SELECT z,v FROM bagian WHERE k='wilayah'").fetchone(); con.close()
    hasil('poligon digitasi tersimpan di .owproj', z == 0 and json.loads(bytes(v)) == {'P': w['P'], 'nama': 'digitasi'})
    hasil('tanpa galat halaman', not err, err)
    b.close()
sys.exit(1 if gagal else 0)
