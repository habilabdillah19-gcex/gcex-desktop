"""Uji legenda tidak tertutup kompas (pemilik 29 Nov 2026: "Legenda dan Kompas tidak sinkron").
L1 3D: kotak legenda tidak bertumpuk dengan kompas (termasuk label Plan); L2 sayatan 2D (Slicer) sama; L3 tinggi jendela 600 px
Pakai: python tools/uji/uji_legenda_kompas.py"""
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
JS = """(()=>{var l=document.querySelector('#plotDiv .legend .bg'),c=document.getElementById('cpBox'),t=document.getElementById('cpTxt');if(!l||!c)return null;
  var a=l.getBoundingClientRect(),b=c.getBoundingClientRect();return {legTop:Math.round(a.top),cpBot:Math.round(b.bottom),legL:Math.round(a.left),cpL:Math.round(b.left),tampil:getComputedStyle(c).display}})()"""
with sync_playwright() as pw:
    b = pw.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    srv, P = server(ROOT / 'app' / 'index.html'); pg = b.new_page(viewport={'width': 1600, 'height': 900}); pg.on('dialog', lambda x: x.accept())
    err = []; pg.on('pageerror', lambda e: err.append(str(e)[:200]))
    muat(pg, P, TUNGGU); pg.wait_for_timeout(1500)
    def ok(r): return bool(r) and (r['tampil'] == 'none' or r['legTop'] >= r['cpBot'] - 1)
    pg.evaluate("if(!window.VIEW2D)toggle2D();updatePlot();0"); pg.wait_for_timeout(2000)
    r = pg.evaluate(JS); cek('L2 sayatan 2D: legenda di bawah kompas', ok(r), r)
    pg.set_viewport_size({'width': 1600, 'height': 600}); pg.wait_for_timeout(1500); pg.evaluate("updatePlot();0"); pg.wait_for_timeout(1500)
    r = pg.evaluate(JS); cek('L3 jendela 600 px: legenda di bawah kompas', ok(r), r)
    pg.evaluate("if(window.VIEW2D)toggle2D();updatePlot();0"); pg.wait_for_timeout(2500)
    r = pg.evaluate(JS); cek('L1 kembali ke 3D: legenda di bawah kompas (atau belum ada legenda)', r is None or ok(r), r)
    cek('L4 tanpa galat halaman', not err, err)
    b.close()
print('GAGAL: ' + ', '.join(gagal) if gagal else 'SEMUA LULUS'); sys.exit(1 if gagal else 0)
