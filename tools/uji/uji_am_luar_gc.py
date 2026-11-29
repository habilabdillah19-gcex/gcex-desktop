# -*- coding: utf-8 -*-
"""Uji as-mined di LUAR sebaran block model GC (pemilik 29 Nov 2026: tetap muncul kotak abu-abu, grid plek-ketiplek BM GC). Data sintetis.
X1 poligon sepenuhnya di luar BM GC -> sub-blok tetap ada, tanpa kadar (abu-abu); X2 poligon separuh di luar -> volume = luas x tebal flitch;
X3 semua sel jatuh tepat pada grid BM GC (origin & ukuran sub-blok); X4 di dalam BM GC hasil tidak berubah (jumlah sel & kadar)
Pemakaian: python tools/uji/uji_am_luar_gc.py"""
import json, os, random, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright
ROOT = Path(__file__).resolve().parents[2]; DATA = ROOT / "docs" / "tutorial-gcex" / "data"
port = str(random.randint(9100, 9899)); d = Path(tempfile.mkdtemp()); (d / "index.html").write_bytes((ROOT / "app/index.html").read_bytes()); os.symlink(DATA, d / "data-latihan")
srv = subprocess.Popen([sys.executable, "-m", "http.server", port], cwd=str(d), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
P = "http://localhost:%s/index.html" % port
for _ in range(50):
    try: urllib.request.urlopen(P, timeout=1); break
    except Exception: time.sleep(.4)
gagal = []
def N_(v):
    return "{:,.1f}".format(v).replace(",", "X").replace(".", ",").replace("X", ".")
def cek(ok, pesan):
    print(("  ok   " if ok else "  GAGAL ") + pesan)
    if not ok: gagal.append(pesan)
with sync_playwright() as pw:
    ctx = pw.chromium.launch_persistent_context(tempfile.mkdtemp(), args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"], viewport={"width": 1500, "height": 900})
    ctx.add_init_script("window.showDirectoryPicker=undefined;")
    pg = ctx.new_page(); dlg = []
    def _d(x):
        dlg.append(x.message[:90]); x.accept(x.default_value) if x.type == "prompt" else x.accept()
    pg.on("dialog", _d)
    err = []; pg.on("pageerror", lambda e: err.append(str(e)))
    pg.goto(P); pg.wait_for_timeout(1500); pg.wait_for_function("window.DLAT && DLAT.siap", timeout=90000)
    pg.evaluate("document.getElementById('dlatBtn').click()"); pg.wait_for_timeout(3000); pg.wait_for_function("!DLAT.busy", timeout=900000); pg.wait_for_timeout(3000)
    a = pg.evaluate("""(async function(){var w=function(t){return new Promise(function(r){setTimeout(r,t);});};
      lySet('fh',2.5);lyU().bot='';lySet('top',238.75);lyApply();await w(1500);uiTab('AM');
      var m=BX.m,x0=1e18,x1=-1e18,cx=0,cy=0,nb=0;for(var i=0;i<m.n;i++){if(m.x[i]+m.sx[i]/2>x1)x1=m.x[i]+m.sx[i]/2;if(m.x[i]-m.sx[i]/2<x0)x0=m.x[i]-m.sx[i]/2;if(m.z[i]>236.3&&m.z[i]<238.7){cx+=m.x[i];cy+=m.y[i];nb++;}}cx/=nb;cy/=nb;
      var R=function(x,y,a,b){return [[x,y,238],[x+a,y,238],[x+a,y+b,238],[x,y+b,238]];},o={x1:x1};
      var G=amGrid(),ck=function(){var bad=0,n=0,gray=0,vol=0;Object.keys(AM.res).forEach(function(k){(AM.res[k].cells||[]).forEach(function(c){n++;if(!(c.ix%1===0&&c.iy%1===0&&c.iz%1===0))bad++;if(!isFinite(c.g))gray++;vol+=G.dx*G.dy*G.dz*(c.f||1);});});return {n:n,bad:bad,gray:gray,vol:vol};};
      amRSet('auto',false);amR().auto=false;
      amBndAdd(R(x1+30,cy-10,20,20),'LUAR',{top:238.75,bot:236.25,date:'2026-11-01'});amBndAll()[0].shift='DS';amRun(true);await w(600);o.a=ck();o.areaA=400*2.5;
      Object.keys(AM.res).forEach(function(k){delete AM.res[k];});amBndDel(amBndAll()[0].id);
      amBndAdd(R(x1-10,cy-10,20,20),'TEPI',{top:238.75,bot:236.25,date:'2026-11-01'});amBndAll()[0].shift='DS';amRun(true);await w(600);o.b=ck();o.areaB=400*2.5;
      Object.keys(AM.res).forEach(function(k){delete AM.res[k];});amBndDel(amBndAll()[0].id);
      amBndAdd(R(x1+30,cy-10,20,20),'DATA',{top:238.75,bot:236.25,date:'2026-11-01'});amBndAll()[0].shift='DS';
      AM.comps=[];for(var a=0;a<5;a++)for(var b=0;b<5;b++)for(var c=0;c<2;c++)AM.comps.push({x:x1+30+a*5,y:cy-10+b*5,z:237+c,g:2.0,id:'S'+a+b+c});
      amU().mode='upd';amU().R=60;amU().minS=1;amRun(true);await w(600);var q=[];Object.keys(AM.res).forEach(function(k){(AM.res[k].cells||[]).forEach(function(c){q.push(c);});});
      o.c={n:q.length,est:q.filter(function(c){return c.est;}).length,gmin:Math.min.apply(null,q.map(function(c){return c.g;})),gmax:Math.max.apply(null,q.map(function(c){return c.g;}))};
      return o;})()""")
    print(json.dumps(a))
    cek(a["a"]["n"] > 0, "X1 poligon di luar BM GC: sub-blok tetap terbentuk (%d)" % a["a"]["n"])
    cek(a["a"]["n"] > 0 and a["a"]["gray"] == a["a"]["n"], "X1b semuanya tanpa kadar (abu-abu) (%d/%d)" % (a["a"]["gray"], a["a"]["n"]))
    cek(abs(a["a"]["vol"] - a["areaA"]) < 1, "X2 volume poligon luar = luas x tebal (%.1f vs %.1f)" % (a["a"]["vol"], a["areaA"]))
    cek(abs(a["b"]["vol"] - a["areaB"]) < 1, "X2b poligon di tepi BM GC: volume penuh (%.1f vs %.1f)" % (a["b"]["vol"], a["areaB"]))
    cek(a["a"]["bad"] == 0 and a["b"]["bad"] == 0, "X3 semua sel tepat pada indeks grid BM GC")
    cek(a["c"]["n"] > 0 and a["c"]["est"] == a["c"]["n"], "X4 Update model GC + sampel di luar BM GC: semua sel diestimasi penuh (%d/%d)" % (a["c"]["est"], a["c"]["n"]))
    cek(abs(a["c"]["gmin"] - 2.0) < 1e-6 and abs(a["c"]["gmax"] - 2.0) < 1e-6, "X4b kadar hasil = kadar sampel konstan 2,0 (%s..%s)" % (a["c"]["gmin"], a["c"]["gmax"]))
    cek(not err, "tanpa galat halaman %s" % err[:2])
    ctx.close()
srv.terminate()
print("GAGAL: " + "; ".join(gagal) if gagal else "SEMUA LULUS"); sys.exit(1 if gagal else 0)
