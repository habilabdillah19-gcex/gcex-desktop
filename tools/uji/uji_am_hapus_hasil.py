# -*- coding: utf-8 -*-
"""Uji hapus hasil hitung as-mined (pemilik 29 Nov 2026: "bagaimana menghapus subblock yang sudah pernah terhitung?"). Data sintetis.
H1 poligon dihitung -> sub-blok ada; H2 tombol Hapus hasil hitung flitch ini membuang sub-blok, poligon tetap; H3 tombol nonaktif tanpa hasil
H4 (Hitung otomatis aktif) poligon aktif terakhir dihapus -> hasil basi ikut terbuang otomatis; H5 hasil poligon TERKUNCI dipertahankan
Pemakaian: python tools/uji/uji_am_hapus_hasil.py"""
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
      var N=function(){return Object.keys(AM.res).reduce(function(s,k){return s+(AM.res[k].cells||[]).length;},0);};
      var btn=function(){return [].filter.call(document.querySelectorAll('button'),function(x){return /Hapus hasil hitung flitch ini/.test(x.textContent);})[0];};
      amRSet('auto',false);amR().auto=false;
      amBndAdd(R(cx-20,cy-20,20,20),'A',{top:238.75,bot:236.25,date:'2026-11-01'});var A=amBndAll().filter(function(x){return x.name==='A';})[0];A.shift='DS';
      amRun(true);await w(600);o.h1=N();o.pol1=amBndAll().length;PT.select('reg.1');await w(900);var b1=btn();o.btnOn=!!b1&&!b1.disabled;
      b1.click();await w(800);o.h2=N();o.pol2=amBndAll().length;PT.select('reg.1');await w(900);o.btnOff=!!btn()&&btn().disabled;
      amRun(true);await w(600);o.h3a=N();amRSet('auto',true);amR().auto=true;amBndDel(A.id);await w(900);o.h3=N();o.pol3=amBndAll().length;
      amRSet('auto',false);amR().auto=false;
      amBndAdd(R(cx-20,cy-20,20,20),'L',{top:238.75,bot:236.25,date:'2026-11-02'});var L=amBndAll().filter(function(x){return x.name==='L';})[0];L.shift='DS';
      amRun(true);await w(600);o.l0=N();AMK.f={date:'2026-11-02',shift:'DS',_init:1};amRegCopy();await w(500);o.lk=AMK.isLk(L);
      amClearRes(true);await w(600);o.l1=N();return o;})()""")
    print(json.dumps(a))
    cek(a["h1"] > 0 and a["pol1"] == 1, "H1 poligon dihitung: ada sub-blok hasil (%d)" % a["h1"])
    cek(a["btnOn"], "H1b tombol Hapus hasil hitung aktif saat ada hasil")
    cek(a["h2"] == 0 and a["pol2"] == 1, "H2 hapus hasil: sub-blok hilang, poligon tetap")
    cek(a["btnOff"], "H3 tombol nonaktif bila tak ada hasil")
    cek(a["h3a"] > 0 and a["h3"] == 0 and a["pol3"] == 0, "H4 (Hitung otomatis aktif) poligon aktif terakhir dihapus -> hasil basi terbuang (%d -> %d)" % (a["h3a"], a["h3"]))
    cek(a["l0"] > 0 and a["lk"] and a["l1"] == a["l0"], "H5 poligon terkunci: hasilnya dipertahankan saat hapus semua (%s -> %s, terkunci=%s)" % (a["l0"], a["l1"], a["lk"]))
    cek(not err, "tanpa galat halaman %s" % err[:2])
    ctx.close()
srv.terminate()
print("GAGAL: " + "; ".join(gagal) if gagal else "SEMUA LULUS"); sys.exit(1 if gagal else 0)
