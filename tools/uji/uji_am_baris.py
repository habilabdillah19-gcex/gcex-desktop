"""Uji baris daftar poligon as-mined tidak pecah per huruf (pemilik 29 Nov 2026, panel Flitch, poligon, lantai & atap).
Penyebab: rata_panel.js mengubah grid kolom tak sama lebar (16px | nama | 20px) menjadi kolom sama lebar.
B1 baris .amrow tetap 3 kolom tak sama lebar; B2 nama poligon lebar > 100 px; B3 tetap benar sesudah ganti pilihan lantai / atap / metode
Pakai: python tools/uji/uji_am_baris.py"""
import sys
sys.argv = ['x', 'app']
from pathlib import Path
exec(open(Path(__file__).resolve().parent / 'uji_palet.py', encoding='utf-8').read().split('with sync_playwright() as pw:')[0])
gagal = []
def cek(nama, ok, info=''):
    print(('  ok   ' if ok else '  GAGAL ') + nama + ('  ' + str(info)[:250] if info else ''))
    if not ok: gagal.append(nama)
ST = "(()=>({db:DG.S.filter(s=>s.db).length,am:amD().bnd.length,on:DG.on,digOn:AM.digOn,sel:PT.sel,pita:!!document.getElementById('amaPita')}))()"
NODE = "((re)=>{var o=null;(function w(L){(L||[]).forEach(function(n){if(!o&&new RegExp(re).test(n.id))o=n;if(n.kids)w(typeof n.kids==='function'?n.kids():n.kids);});})(PT.nodes);return o})"
def menu(pg, pre, teks):
    return pg.evaluate("""((pre,t)=>{var hit=null;(function w(L){(L||[]).forEach(function(n){if(hit)return;if(n.id&&n.id.indexOf(pre)===0&&typeof n.menu==='function'){var m=n.menu().filter(function(x){return x&&x.t&&x.t.indexOf(t)===0})[0];if(m)hit=m;}if(n.kids)w(typeof n.kids==='function'?n.kids():n.kids);});})(PT.nodes);if(!hit)return 'tanpa item';hit.fn();return 'ok'})(%r,%r)""" % (pre, teks))
def poligon(pg, dx0, tutup='klik'):
    pts = pg.evaluate("""((d)=>{var A=dgAx(),g=document.getElementById('plotDiv').getBoundingClientRect();var xr=A.x.range,yr=A.y.range;
      var cx=(xr[0]+xr[1])/2+d,cy=(yr[0]+yr[1])/2,s=(xr[1]-xr[0])/14;
      return [[cx,cy],[cx+s,cy],[cx+s,cy+s],[cx,cy+s]].map(p=>[g.left+A.x._offset+A.x.d2p(p[0]),g.top+A.y._offset+A.y.d2p(p[1])])})(%s)""" % dx0)
    for x, y in pts: pg.mouse.click(x, y); pg.wait_for_timeout(200)
    if tutup == 'klik': pg.mouse.click(*pts[0])
    else: pg.keyboard.press('Enter')
    pg.wait_for_timeout(900)
JT = """(()=>{var r=document.querySelector('#amBody .amlist .amrow, #amBody .amrow');if(!r)return null;var t=getComputedStyle(r).gridTemplateColumns.split(' ').map(parseFloat);return {t:t,nama:Math.round(r.children[1].getBoundingClientRect().width),h:Math.round(r.getBoundingClientRect().height),n:r.children.length}})()"""
with sync_playwright() as pw:
    b = pw.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    srv, P = server(ROOT / 'app' / 'index.html'); pg = b.new_page(viewport={'width': 1600, 'height': 900}); pg.on('dialog', lambda x: x.accept())
    err = []; pg.on('pageerror', lambda e: err.append(str(e)[:200]))
    muat(pg, P, TUNGGU); pg.wait_for_timeout(1000)
    pg.evaluate("PT.select('am.3');0"); pg.wait_for_timeout(800)
    pg.click("#amBody button:has-text('Digit poligon as-mined')"); pg.wait_for_timeout(1500)
    poligon(pg, 0)
    pg.evaluate("PT.select('am.3');0"); pg.wait_for_timeout(1200)
    r = pg.evaluate(JT)
    cek('B1 baris poligon 4 kolom (kotak centang | nama | warna+edit | x) tak sama lebar', bool(r) and len(r['t']) == 4 and r['t'][0] < 30 and r['t'][3] < 30, r)
    cek('B2 kolom nama lebar dan semua sel sebaris (tinggi < 110 px; teks info boleh 3 baris)', bool(r) and r['nama'] > 100 and r['h'] < 110 and r['n'] == 4, r)
    ok = True; info = []
    for idx in [9, 7, 6, 4, 10]:
        pg.evaluate("((i)=>{var s=document.querySelectorAll('#amBody select')[i];if(!s)return;s.selectedIndex=(s.selectedIndex+1)%s.options.length;s.dispatchEvent(new Event('change',{bubbles:true}));})(" + str(idx) + ")"); pg.wait_for_timeout(1300)
        r = pg.evaluate(JT); info.append(r)
        if not r or len(r['t']) != 4 or r['nama'] < 100 or r['h'] >= 110: ok = False
    cek('B3 tetap benar sesudah ganti pilihan metode / lantai / atap', ok, info)
    pg.evaluate("var r=document.querySelector('#amBody .amrow');r.scrollIntoView();0"); pg.screenshot(path='/tmp/amrow.png', clip=pg.evaluate("(()=>{var b=document.getElementById('side').getBoundingClientRect();return {x:b.x,y:b.y,width:b.width,height:b.height}})()"))
    cek('B4 tanpa galat halaman', not err, err)
    b.close()
print('GAGAL: ' + ', '.join(gagal) if gagal else 'SEMUA LULUS'); sys.exit(1 if gagal else 0)
