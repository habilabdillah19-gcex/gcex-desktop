# -*- coding: utf-8 -*-
"""Jalur Lanjutan = fokus estimasi (Drill Hole 0.24.122, Studio Estimasi tahap A).

1. Jalur Lanjutan (terkonfirmasi): node Geomodeller Vein, Stratified-Laterite, Struktur Geologi dan Peta (Mapping)
   tidak ada; ribbon Geological Modelling & Map tersembunyi; uiTab('GM') ditolak; acuan wireframe selalu menyala.
2. Wireframe: menu tanpa Serap / Iris; ada "Jadikan domain (batas eksak)" dan "Ganti wireframe"; wfSerap ditolak.
3. Jadikan domain: domain baru bernama wireframe, terkunci eksak, interval bor di dalamnya di-flag; domain bisa
   diganti nama / dihapus dari node Model Estimation.
4. Pembaruan: run pertama = semua blok di solid; impor ulang wireframe BERNAMA SAMA menggantikan yang lama (tidak
   dobel), identitas domain & riwayat run tetap, flag disegarkan, run berikutnya inkremental (bukan run pertama).
5. Ganti wireframe dengan berkas bernama lain: domain tetap (id sama), ikut nama baru.
6. Jalur ditebak (perlu konfirmasi), Demo tur berjalan, dan jalur Mulai dari nol: alat pemodelan tetap tampil.
Pemakaian: python tools/uji/uji_fokus_lanjut_dh.py
"""
import json, os, random, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright
ROOT = Path(__file__).resolve().parents[2]; DATA = ROOT / "docs" / "tutorial-gcex" / "data"
port = str(random.randint(9100, 9899)); d = Path(tempfile.mkdtemp())
(d / "index.html").write_bytes((ROOT / "app-dh/index.html").read_bytes()); os.symlink(DATA, d / "data-latihan")
# wireframe pengganti: lensa yang sama diperbesar 25% terhadap pusatnya (nama sama, dan salinan bernama lain)
src = (DATA / "QV_Lensa2_Leapfrog.obj").read_text().splitlines(); V = [l.split() for l in src if l.startswith("v ")]
c = [sum(float(v[k]) for v in V) / len(V) for k in (1, 2, 3)]
besar = "\n".join(("v " + " ".join("%.3f" % (c[k] + (float(l.split()[k + 1]) - c[k]) * 1.25) for k in range(3))) if l.startswith("v ") else l for l in src)
(d / "baru").mkdir(); (d / "baru" / "QV_Lensa2_Leapfrog.obj").write_text(besar); (d / "baru" / "Lensa_Revisi.obj").write_text("\n".join(src))
srv = subprocess.Popen([sys.executable, "-m", "http.server", port], cwd=str(d), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
P = "http://localhost:%s/index.html" % port
for _ in range(50):
    try: urllib.request.urlopen(P, timeout=1); break
    except Exception: time.sleep(.4)
gagal = []
def cek(ok, pesan):
    print(("  ok   " if ok else "  GAGAL ") + pesan)
    if not ok: gagal.append(pesan)

TREE = r"""(function(){PT.render(true);var top=PT.nodes.map(function(n){return n.id;});
  var f=function(id){var r=null;(function w(L){(L||[]).forEach(function(n){if(n.id===id)r=n;w(n.kids);});})(PT.nodes);return r;};
  var vis=function(id){var e=document.getElementById(id);return !!(e&&e.offsetParent!==null&&getComputedStyle(e).display!=='none');};
  var wf=f('wf'),k0=wf&&wf.kids&&wf.kids[0],mt=function(n){return n&&n.menu?n.menu().map(function(x){return (x&&(x.t||x.h))||'';}):[];};
  var me=f('me');
  return{top:top,rbGM:vis('rbGM'),rbMap:vis('rbMap'),wfMenu:mt(wf),k0:mt(k0),meKids:(me&&me.kids||[]).map(function(n){return n.id;}),
    meDomMenu:mt((me&&me.kids||[]).filter(function(n){return /^me\.d\./.test(n.id);})[0]),acuan:JLR.acuan,mode:JLR.mode,tebak:JLR.tebak};})()"""
FILE = r"""async function(p,nm){var r=await fetch(p);var b=await r.blob();return new File([b],nm);}"""
RUN = "uiTab('ME');meRun()"
def jalankan(pg):
    n0 = pg.evaluate("ME.store&&ME.store.runs?ME.store.runs.length:0")
    pg.evaluate(RUN); pg.wait_for_timeout(1500); pg.wait_for_function("!ME.job", timeout=900000, polling=500); pg.wait_for_timeout(800)
    return pg.evaluate("(function(){var R=ME.store.runs.slice(%d);return {n:R.length,r:R.map(function(q){return {first:q.first,nIn:q.nIn,nEst:q.nEst,nHole:q.nHole,domId:q.domId};}),msg:String(ME.msg||'').replace(/<[^>]+>/g,' ').slice(0,200)};})()" % n0)
FLAG = "(function(){var d=GM.doms[0],n=0;Object.keys(GM.flags).forEach(function(h){GM.flags[h].forEach(function(f){if(f[2]===d.id)n++;});});return n;})()"

with sync_playwright() as pw:
    ctx = pw.chromium.launch_persistent_context(tempfile.mkdtemp(), args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"], viewport={"width": 1500, "height": 900})
    ctx.add_init_script("window.showDirectoryPicker=async function(){throw new Error('batal');};")
    pg = ctx.new_page(); ERR = []; pg.on("pageerror", lambda e: ERR.append(str(e)[:300]))
    pg.on("dialog", lambda x: x.accept(x.default_value) if x.type == "prompt" else x.accept())
    pg.goto(P); pg.wait_for_timeout(1500)
    for r, f in (("collar", "SIM_collar.csv"), ("survey", "SIM_survey.csv"), ("assay", "SIM_assay.csv")):
        pg.set_input_files('#imp .slot[data-role="%s"] input[type=file]' % r, str(DATA / f)); pg.wait_for_timeout(900)
    pg.click('#jlrCard [data-jlr="lanjut"]'); pg.wait_for_timeout(300); pg.evaluate("JLR.acuanPend('bm',true)")
    pg.set_input_files('#imp input[onchange*="SA.bmPick"]', str(DATA / "SIM_BM_GC.csv")); pg.wait_for_timeout(1500)
    pg.click('#btnGo'); pg.wait_for_function("document.getElementById('imp').classList.contains('off')", timeout=300000); pg.wait_for_timeout(5000)
    pg.wait_for_function("window.JLR&&JLR.acuan&&JLR.acuan.wf===true", timeout=120000); pg.wait_for_timeout(500)   # sinkron jalur berjalan lewat timer; tunggu selesai (mesin sibuk)

    # ---------- 1 ----------
    a = pg.evaluate(TREE); print("1", a)
    cek(a["mode"] == "lanjut" and not a["tebak"], "1 jalur Lanjutan terkonfirmasi")
    cek(not any(k in a["top"] for k in ("gm", "sl", "st", "mp")), "1 node Geomodeller Vein / Laterite / Struktur / Peta tidak ada: %s" % a["top"])
    cek(all(k in a["top"] for k in ("wf", "db", "gs", "bm", "me", "val", "rep")), "1 node estimasi & wireframe tetap ada")
    cek(not a["rbGM"] and not a["rbMap"], "1 ribbon Geological Modelling & Map tersembunyi")
    cek(a["acuan"]["wf"] is True, "1 acuan wireframe selalu menyala di Lanjutan (dipilih hanya block model)")
    t = pg.evaluate("(function(){uiTab('GM');var p=document.getElementById('pGM');var a=!!(p&&!p.hidden&&p.offsetParent!==null);uiTab('Map');var q=document.getElementById('pMap');return [a,!!(q&&!q.hidden&&q.offsetParent!==null)];})()")
    cek(t == [False, False], "1 uiTab('GM') / uiTab('Map') ditolak: %s" % t)

    # ---------- 2 ----------
    pg.evaluate("(async function(){var F=%s;await mdImport({files:[await F('data-latihan/QV_Lensa2_Leapfrog.obj','QV_Lensa2_Leapfrog.obj')],value:''},'geo');})()" % FILE); pg.wait_for_timeout(1500)
    b = pg.evaluate(TREE); print("2", b["wfMenu"], b["k0"])
    semua = " | ".join(b["wfMenu"] + b["k0"])
    cek("Serap" not in semua and "Iris" not in semua and "RBF" not in semua, "2 menu wireframe tanpa Serap / Iris / RBF")
    cek(any("Jadikan domain" in x for x in b["k0"]) and any("Ganti wireframe" in x for x in b["k0"]), "2 menu wireframe: Jadikan domain (batas eksak) + Ganti wireframe")
    s = pg.evaluate("(async function(){WFX.o={mi:0,sp:0,nama:'X'};try{var r=wfSerap();if(r&&r.then)await r;}catch(e){}for(var k=0;k<30&&!GM.doms.length;k++)await new Promise(function(r){setTimeout(r,500);});return GM.doms.length;})()")
    cek(s == 0, "2 wfSerap ditolak di Lanjutan (domain: %s)" % s)

    # ---------- 3 ----------
    cek(pg.evaluate("typeof JLR.wfDomain") == "function", "3 JLR.wfDomain ada")
    pg.evaluate("JLR.wfDomain&&JLR.wfDomain(0)"); pg.wait_for_timeout(1500)
    c3 = pg.evaluate("(function(){var d=GM.doms[0];return d?{n:GM.doms.length,name:d.name,wfx:d.wfx,id:d.id,m:MD.models[0].name}:{n:0};})()"); c3["flag"] = pg.evaluate(FLAG) if c3["n"] else 0
    t3 = pg.evaluate(TREE); print("3", c3, t3["meKids"], t3["meDomMenu"])
    cek(c3["n"] == 1 and c3.get("wfx") == c3.get("m") and c3["flag"] > 0, "3 domain dibuat dari wireframe, terkunci eksak, %d interval di-flag" % c3["flag"])
    cek(("me.d.%s" % c3.get("id")) in t3["meKids"] and any("Hapus domain" in x for x in t3["meDomMenu"]) and any("Ganti nama" in x for x in t3["meDomMenu"]), "3 domain dikelola dari node Model Estimation (ganti nama / hapus)")

    # ---------- 4 ----------
    pg.evaluate("""(function(){var d=GM.doms[0];d.est={el:'Au',L:1,tc:0,nd:[1,1,1],hard:true,m:{vM:[1,0,0],vS:[0,0,-1],vN:[0,1,0],c0:0.1,cs:[0.9],A:[40],B:[30],Cn:[10]},P:[{mult:1,min:2,max:12,mph:0}],tr:'',src:'uji',n:0};gmDirty(true);})()""")
    r1 = jalankan(pg); print("4 run1", r1)
    cek(r1["n"] == 1 and r1["r"][0]["first"] and r1["r"][0]["nEst"] > 0, "4 run pertama: semua blok di solid diestimasi (%s)" % (r1["r"][0]["nEst"] if r1["n"] else r1["msg"]))
    pg.evaluate("(async function(){var F=%s;await mdImport({files:[await F('baru/QV_Lensa2_Leapfrog.obj','QV_Lensa2_Leapfrog.obj')],value:''},'geo');})()" % FILE); pg.wait_for_timeout(2500)
    g = pg.evaluate("(function(){var d=GM.doms[0];return {geo:MD.models.filter(function(m){return m.jenis!=='surf';}).length,id:d.id,wfx:d.wfx,sig:!!(ME.store.sig&&ME.store.sig[d.id]),log:(JLR.log||[]).slice(-1)[0].ket};})()"); g["flag"] = pg.evaluate(FLAG); print("4 impor ulang", g)
    cek(g["geo"] == 1, "4 impor ulang bernama sama menggantikan wireframe lama (jumlah: %d)" % g["geo"])
    cek(g["id"] == c3.get("id") and g["wfx"] == c3.get("m") and g["sig"], "4 identitas domain & riwayat run tetap")
    cek(g["flag"] > c3["flag"], "4 flag disegarkan mengikuti wireframe baru (%d -> %d)" % (c3["flag"], g["flag"]))
    cek("wireframe" in g["log"].lower(), "4 penggantian tercatat di jejak jalur: %s" % g["log"])
    r2 = jalankan(pg); print("4 run2", r2)
    cek(r2["n"] == 1 and not r2["r"][0]["first"] and r2["r"][0]["nEst"] > 0 and r2["r"][0]["nIn"] > r1["r"][0]["nIn"], "4 run kedua inkremental (bukan run pertama), solid lebih besar: %s" % r2["r"])
    r3 = jalankan(pg); print("4 run3", r3)
    cek(r3["n"] == 0 or r3["r"][0]["nEst"] == 0, "4 run ketiga tanpa perubahan: tidak ada blok dihitung ulang")

    # ---------- 5 ----------
    cek(pg.evaluate("typeof JLR.wfGanti") == "function", "5 JLR.wfGanti ada")
    pg.evaluate("(async function(){var F=%s;if(JLR.wfGanti)await JLR.wfGanti(0,{files:[await F('baru/Lensa_Revisi.obj','Lensa_Revisi.obj')],value:''});})()" % FILE); pg.wait_for_timeout(2500)
    h = pg.evaluate("(function(){var d=GM.doms[0];return {geo:MD.models.filter(function(m){return m.jenis!=='surf';}).map(function(m){return m.name;}),id:d.id,wfx:d.wfx,sig:!!(ME.store.sig&&ME.store.sig[d.id])};})()"); h["flag"] = pg.evaluate(FLAG); print("5", h)
    cek(len(h["geo"]) == 1 and h["wfx"] == h["geo"][0] and "Revisi" in h["wfx"] and h["id"] == c3.get("id") and h["sig"], "5 Ganti wireframe (nama lain): domain tetap, mengikuti wireframe baru")
    cek(h["flag"] == c3["flag"], "5 flag kembali ke wireframe semula (%d)" % h["flag"])

    # ---------- 6 ----------
    x = pg.evaluate("(function(){var T=function(){PT.render(true);return PT.nodes.map(function(n){return n.id;});},o={};JLR.tebak=true;JLR.terapkan();o.tebak=T();JLR.tebak=false;DM.on=true;JLR.terapkan();o.demo=T();DM.on=false;"
                    "var m=JLR.mode;JLR.mode='nol';JLR.terapkan();o.nol=T();JLR.mode=m;JLR.terapkan();o.balik=T();return o;})()")
    print("6", x)
    for k in ("tebak", "demo", "nol"): cek(all(q in x[k] for q in ("gm", "sl", "st", "mp")), "6 alat pemodelan tetap tampil: %s" % k)
    cek("gm" not in x["balik"], "6 kembali fokus sesudahnya")
    cek(not ERR, "tanpa galat halaman: %s" % ERR[:3])
    ctx.close()
srv.terminate()
print("\nGAGAL:\n  " + "\n  ".join(gagal) if gagal else "\nLULUS")
sys.exit(1 if gagal else 0)
