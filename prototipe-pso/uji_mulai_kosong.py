"""Uji jendela tampilan kosong saat mulai, hillshade topografi di peta level, dan kanvas 3D yang mengikuti ukurannya (0.1.11).
Model sintetis bawaan (fiktif); tidak ada data nyata.
Jalankan: python uji_mulai_kosong.py   (butuh: pip install playwright)"""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


# warna piksel unik di kanvas (dibatasi kotak), dan keseragaman isi satu sel blok
WARNA = """([id,x0,y0,x1,y1])=>{const c=document.querySelector(id),g=c.getContext('2d');const w=Math.max(1,Math.round(x1-x0)),h=Math.max(1,Math.round(y1-y0));
  const d=g.getImageData(Math.round(x0),Math.round(y0),w,h).data;const s=new Set();for(let i=0;i<d.length;i+=4)s.add(d[i]+','+d[i+1]+','+d[i+2]);return s.size;}"""

with sync_playwright() as pw:
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1500, 'height': 900})
    err = []
    pg.on('pageerror', lambda e: err.append(str(e)))
    pg.goto(HTML); pg.wait_for_timeout(800)
    hasil('saat mulai belum ada block model', pg.evaluate('__pso.model') is None)
    cv = pg.evaluate("(()=>{const c=document.querySelector('#cPeta');return [c.width,c.height]})()")
    n0 = pg.evaluate(WARNA, ['#cPeta', 0, 0, cv[0], cv[1]])
    hasil('peta level kosong saat mulai (hanya latar, tanpa teks / model)', n0 == 1, f'{n0} warna')
    pg.keyboard.press('Control+6'); pg.wait_for_timeout(300)
    hasil('3D kosong saat mulai: tanpa pesan', not pg.is_visible('#pesan3d'))
    # hillshade: lereng menghadap barat laut > datar > menghadap tenggara
    hs = pg.evaluate("(()=>{if(typeof __pso.hillshade!=='function')return null;const a=315*Math.PI/180,t=45*Math.PI/180;return [__pso.hillshade(.5,-.5,a,t),__pso.hillshade(0,0,a,t),__pso.hillshade(-.5,.5,a,t)]})()")
    hasil('hillshade: menghadap cahaya lebih terang', hs is not None and hs[0] > hs[1] > hs[2] and abs(hs[1] - 0.7071) < 1e-3, hs)
    pg.evaluate("Object.assign(__pso.nilai,{mode:'bersarang',sumber:'sintetis'});__pso.bangunFormulir();__pso.jalankan()")
    pg.wait_for_function('__pso.hasil&&__pso.hasil.shell.length', timeout=180000); pg.wait_for_timeout(500)
    # kanvas 3D = ukuran tampilnya (dulu tertinggal ukuran lama ketika Project tree memanjang setelah optimasi)
    d3 = pg.evaluate("(()=>{const c=document.querySelector('#c3d'),r=c.getBoundingClientRect(),d=devicePixelRatio||1;return [c.width,c.height,Math.round(r.width*d),Math.round(r.height*d)]})()")
    hasil('kanvas 3D mengikuti ukurannya setelah optimasi', d3[0] == d3[2] and d3[1] == d3[3], d3)
    # peta level: tekstur hillshade = satu sel blok berisi beberapa tingkat terang (dulu satu warna rata per sel)
    pg.keyboard.press('Control+2'); pg.wait_for_timeout(300)
    pg.evaluate("document.querySelector('#lapisan').value='topo';document.querySelector('#lapisan').dispatchEvent(new Event('change'))"); pg.wait_for_timeout(300)
    g = pg.evaluate('__pso.geomPeta'); M = pg.evaluate('({nx:__pso.model.nx,ny:__pso.model.ny,dx:__pso.model.dx,dy:__pso.model.dy})')
    dp = pg.evaluate('devicePixelRatio||1')
    cw, ch = M['dx'] * g['cs'] * dp, M['dy'] * g['cs'] * dp
    ragam = []
    for (i, j) in [(M['nx'] * a // 4, M['ny'] * c // 4) for a in (1, 2, 3) for c in (1, 2, 3)]:
        x0 = (g['ox'] * dp) + i * cw; y0 = (g['oy'] * dp) + j * ch
        ragam.append(pg.evaluate(WARNA, ['#cPeta', x0 + 1, y0 + 1, x0 + cw - 1, y0 + ch - 1]))
    hasil('peta topografi bertekstur hillshade (bukan warna rata per blok)', sum(r > 1 for r in ragam) >= 6, ragam)
    hasil('tanpa galat halaman', not err, err)
    b.close()
print('SELESAI:', 'semua lulus' if not gagal else f'{gagal} gagal'); sys.exit(1 if gagal else 0)
