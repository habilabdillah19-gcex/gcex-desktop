# -*- coding: utf-8 -*-
"""Uji salin poligon As-Mined -> poligon batas Solid Vein (pemilik 29 Nov 2026). Data sintetis (demo DLAT).
V1 flitch aktif: poligon tersalin (sumber 'am', top/bot sama, koordinat = dunia - offX/offY); V2 salin ulang -> tidak ada duplikat;
V3 'Semua flitch' menambah poligon flitch lain; V4 poligon nonaktif tidak ikut; V5 tombol ada di panel Solid Vein; V6 garis luar dari titik atap As-Mined (ptsR) -> poligon SV per flitch
Pemakaian: python tools/uji/uji_sv_dari_am.py"""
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
      var m=BX.m,cx=0,cy=0,nb=0;for(var i=0;i<m.n;i++){if(m.z[i]>236.3&&m.z[i]<238.7){cx+=m.x[i];cy+=m.y[i];nb++;}}cx/=nb;cy/=nb;
      var R=function(x,y,a,b){return [[x,y,238],[x+a,y,238],[x+a,y+b,238],[x,y+b,238]];},o={};
      amRSet('auto',false);amR().auto=false;
      amBndAdd(R(cx-20,cy-20,20,20),'A',{top:238.75,bot:236.25,date:'2026-11-01'});
      amBndAdd(R(cx+5,cy+5,10,10),'B',{top:236.25,bot:233.75,date:'2026-11-01'});
      amBndAdd(R(cx+30,cy+30,8,8),'C',{top:238.75,bot:236.25,date:'2026-11-01'});amBndAll().filter(function(x){return x.name==='C';})[0].on=false;
      uiTab('SV');await w(500);SV.addPer();await w(300);var p=SV.per();
      o.btn=document.body.innerHTML.indexOf('SV.dariAM(false)')>=0;
      SV.dariAM(false);await w(300);o.n1=p.polys.length;var v=p.polys[0]||{};o.src=v.src;o.top=v.top;o.bot=v.bot;o.x0=v.pts?v.pts[0][0]:null;o.ex=(cx-20)-offX;o.nm=v.name;
      SV.dariAM(false);await w(300);o.n2=p.polys.length;
      SV.dariAM(true);await w(300);o.n3=p.polys.length;o.tops=p.polys.map(function(q){return q.top;});
      var D=amD();D.ptsR=[];var pp=[];for(var a=0;a<6;a++)for(var b=0;b<6;b++)pp.push([cx+a*2,cy-40+b*2]);
      pp.forEach(function(q,i){D.ptsR.push({x:q[0],y:q[1],z:238.6,id:i,c:'',f:'ACT_SO261101OB_238-75_236-25_Z4.csv'});});
      var m0=p.polys.length;SV.dariTitikAtap(false);await w(300);o.t1=p.polys.length-m0;var nv=p.polys[p.polys.length-1];o.t1src=nv.src;o.t1top=nv.top;o.t1bot=nv.bot;
      var ar=Math.abs(SV.areaOf?0:0);o.t1pts=nv.pts.length;
      SV.dariTitikAtap(false);await w(300);o.t2=p.polys.length-m0;
      D.ptsR=D.ptsR.concat(pp.map(function(q,i){return {x:q[0]+100,y:q[1],z:236.0,id:i,c:'',f:'tanpa_rl.csv'};}));
      SV.dariTitikAtap(true);await w(300);o.t3=p.polys.length-m0;
      return o;})()""")
    print(json.dumps(a))
    cek(a["btn"], "V5 tombol Salin poligon As-Mined ada di panel Solid Vein")
    cek(a["n1"] == 1 and a["src"] == "am" and a["top"] == 238.75 and a["bot"] == 236.25 and a["nm"] == "A", "V1 flitch aktif: 1 poligon tersalin (sumber am, flitch sama)")
    cek(abs(a["x0"] - a["ex"]) < 0.01, "V1b koordinat = dunia - offX (%s vs %s)" % (a["x0"], a["ex"]))
    cek(a["n2"] == 1, "V2 salin ulang tidak menggandakan (%s)" % a["n2"])
    cek(a["n3"] == 2 and 236.25 in a["tops"], "V3 Semua flitch menambah poligon flitch lain, nonaktif (C) tidak ikut (%s)" % a["n3"])
    cek(a["t1"] == 1 and a["t1src"] == "am" and a["t1top"] == 238.75 and a["t1bot"] == 236.25 and a["t1pts"] >= 4, "V6 titik atap -> 1 poligon garis luar di flitch dari nama file (%s titik)" % a["t1pts"])
    cek(a["t2"] == 1, "V6b ulang tidak menggandakan (%s)" % a["t2"])
    cek(a["t3"] == 2, "V6c Semua flitch: file tanpa RL di nama dipetakan lewat median Z (%s)" % a["t3"])
    cek(not err, "tanpa galat halaman %s" % err[:2])
    ctx.close()
srv.terminate()
print("GAGAL: " + "; ".join(gagal) if gagal else "SEMUA LULUS"); sys.exit(1 if gagal else 0)
