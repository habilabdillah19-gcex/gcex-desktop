# -*- coding: utf-8 -*-
"""Tampilan Studio Estimasi di jalur Lanjutan (Studio Estimasi tahap C).

1. Tombol "Studio Estimasi" hanya ada di jalur Lanjutan terkonfirmasi. Masuk Studio: Project Tree diganti navigasi
   8 tahap, panel properti pindah ke kanan dan melebar, view 3D tetap, bilah domain tampil.
2. Pintu ganda sinkron: klik chip domain = domain aktif (terlihat di Project Tree); domain aktif yang diubah dari
   pintu lain terlihat di chip.
3. Navigasi tahap memakai pintu yang sama dengan Project Tree (PT.select / panel Geostatistik); panel Geostatistik
   dan panel properti tidak tampil bersamaan.
4. "Jalankan domain aktif" mati bila domain belum siap (JLR.siap); "Ganti wireframe" hidup bila domain punya wireframe.
5. Keluar Studio mengembalikan tampilan panel. Jalur ditebak: tombol Studio hilang dan Studio tertutup sendiri.
Pemakaian: python tools/uji/uji_studio_dh.py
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

FILE = r"""async function(p,nm){var r=await fetch(p);var b=await r.blob();return new File([b],nm);}"""
ST = r"""(function(){var g=function(i){return document.getElementById(i);},v=function(e){return !!(e&&e.offsetParent!==null);},w=function(e){return e?Math.round(e.getBoundingClientRect().width):0;};
  var me=PT.find('me');
  return{studio:document.body.classList.contains('studio'),btn:v(g('stBtn')),nav:v(g('stNav')),navN:document.querySelectorAll('#stNav button[data-st]').length,navOn:(document.querySelector('#stNav button.on')||{dataset:{}}).dataset.st||'',
    tree:v(g('ptWrap')),treeW:w(g('ptWrap')),side:v(g('side')),sideW:w(g('side')),plotW:w(g('plotDiv')),bar:v(g('stBar')),
    chips:[].map.call(document.querySelectorAll('#stBar button[data-dom]'),function(b){return [b.dataset.dom,b.classList.contains('on')];}),
    meAktif:(me&&me.kids||[]).filter(function(k){return k.mark==='aktif';}).map(function(k){return k.id.slice(5);}),
    act:GM.act,sel:PT.sel,gs:!!GS.open,gsTab:GS.tab,gsVis:v(g('gsPanel')),pME:v(g('pME')),pVal:v(g('pVal')),
    run:g('stRun')?[g('stRun').disabled,JLR.siap(GM.act)]:null,ganti:g('stGanti')?g('stGanti').disabled:null,ids:GM.doms.map(function(d){return d.id;})};})()"""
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

    pg.evaluate("(async function(){var F=%s;await mdImport({files:[await F('data-latihan/QV_Lensa2_Leapfrog.obj','QV_Lensa2_Leapfrog.obj'),await F('baru/Lensa_Revisi.obj','Lensa_Revisi.obj')],value:''},'geo');})()" % FILE); pg.wait_for_timeout(1500)
    pg.evaluate("JLR.wfDomain(0)"); pg.wait_for_timeout(1200); pg.evaluate("JLR.wfDomain(1)"); pg.wait_for_timeout(1200)
    W = lambda ms=700: pg.wait_for_timeout(ms)
    # ---------- 1 ----------
    a = pg.evaluate(ST); print("1", a)
    cek(a["btn"] and not a["studio"] and a["tree"], "1 tombol Studio Estimasi ada, tampilan awal = panel")
    w0 = a["sideW"]
    pg.click("#stBtn"); W(1200); b = pg.evaluate(ST); print("1", b)
    cek(b["studio"] and b["nav"] and b["navN"] == 8 and not b["tree"], "1 Studio: navigasi 8 tahap menggantikan Project Tree")
    cek(b["side"] and b["sideW"] >= 440 and b["sideW"] > w0 + 100, "1 Studio: panel properti melebar (%s -> %s px)" % (w0, b["sideW"]))
    cek(b["plotW"] >= 400, "1 Studio: view 3D tetap tampil (%s px)" % b["plotW"])
    cek(b["bar"] and len(b["chips"]) == 2, "1 Studio: bilah domain berisi 2 domain")
    pg.screenshot(path="/tmp/ujiB/studio.png")

    # ---------- 2 ----------
    i0, i1 = b["ids"][0], b["ids"][1]
    pg.click('#stBar button[data-dom="%s"]' % i0); W(); c = pg.evaluate(ST)
    cek(c["act"] == i0 and c["chips"] == [[i0, True], [i1, False]] and c["meAktif"] == [i0], "2 klik chip = domain aktif, terlihat di Project Tree: %s" % c["chips"])
    pg.evaluate("gxDomAct('%s')" % i1); c = pg.evaluate(ST)
    cek(c["chips"] == [[i0, False], [i1, True]], "2 domain aktif dari pintu lain terlihat di chip: %s" % c["chips"])

    # ---------- 3 ----------
    pg.click('#stNav button[data-st="par"]'); W(900); d = pg.evaluate(ST)
    cek(d["sel"] == "me.2" and d["pME"] and d["navOn"] == "par" and d["side"], "3 tahap Parameter = node Model Estimation > Domain & parameter: %s" % d["sel"])
    pg.click('#stNav button[data-st="var"]'); W(1500); d = pg.evaluate(ST)
    cek(d["gs"] and d["gsVis"] and d["gsTab"] == "V" and not d["side"] and d["navOn"] == "var", "3 tahap Variogram = panel Geostatistik tab Variogram, panel properti disembunyikan")
    cek(d["plotW"] >= 300, "3 view 3D tetap ada saat Geostatistik terbuka (%s px)" % d["plotW"])
    pg.click('#stNav button[data-st="val"]'); W(1200); d = pg.evaluate(ST)
    cek(not d["gs"] and d["side"] and d["pVal"] and d["navOn"] == "val", "3 tahap Validasi menutup Geostatistik dan membuka panel Validasi")
    pg.evaluate("gsToggle()")
    try: pg.wait_for_function("document.body.classList.contains('st-gs')", timeout=8000)   # pintu lain: penyegaran berkala (0,4 dtk saat mesin luang)
    except Exception: pass
    d = pg.evaluate(ST)
    cek(d["gs"] and not d["side"], "3 Geostatistik dibuka dari pintu lain: panel properti ikut disembunyikan")
    pg.evaluate("gsToggle()"); W(900)

    # ---------- 4 ----------
    d = pg.evaluate(ST)
    cek(d["run"] is not None and d["run"][0] == (not d["run"][1]) and d["run"][0] is True, "4 Jalankan domain aktif mati: domain belum berparameter: %s" % d["run"])
    cek(d["ganti"] is False, "4 Ganti wireframe hidup (domain aktif punya wireframe)")

    pg.evaluate("""(function(){var d=GM.doms[0];d.est={el:'Au',L:1,tc:0,nd:[1,1,1],hard:true,m:{vM:[1,0,0],vS:[0,0,-1],vN:[0,1,0],c0:0.1,cs:[0.9],A:[40],B:[30],Cn:[10]},P:[{mult:1,min:2,max:12,mph:0}],tr:'',src:'uji',n:0};ME.sel[d.id]=false;gmDirty(true);})()""")
    pg.click('#stBar button[data-dom="%s"]' % i0); W(900)
    q = pg.evaluate("(function(){var c=document.querySelector('#stBar button.on');return {run:document.getElementById('stRun').disabled,teks:c.textContent,siap:JLR.siap(GM.act)};})()")
    cek(q["siap"] and not q["run"] and "belum" not in q["teks"], "4 domain berparameter: chip 'siap' dan Jalankan domain aktif hidup (kotak centang lama diabaikan): %s" % q)
    pg.click("#stRun"); pg.wait_for_timeout(1500); pg.wait_for_function("!ME.job", timeout=900000, polling=500); W(1200)
    r = pg.evaluate("(function(){var R=(ME.store&&ME.store.runs)||[];return {n:R.length,dom:R.map(function(q){return q.domId;}),nEst:R.map(function(q){return q.nEst;}),tombol:document.getElementById('stRun').textContent};})()"); print("4 run", r)
    cek(r["n"] == 1 and r["dom"] == [i0] and r["nEst"][0] > 0 and r["tombol"] == "Jalankan domain aktif", "4 Jalankan dari bilah Studio: hanya domain aktif yang diestimasi (%s)" % r)

    # ---------- 5 ----------
    pg.click("#stExit"); W(1000); e = pg.evaluate(ST)
    cek(not e["studio"] and e["tree"] and not e["nav"] and abs(e["sideW"] - e["treeW"]) <= 2, "5 keluar Studio: Project Tree dan panel properti kembali satu kolom (%s / %s px)" % (e["treeW"], e["sideW"]))
    pg.click("#stBtn"); W(800); pg.evaluate("JLR.tebak=true;JLR.terapkan()"); W(800); e = pg.evaluate(ST)
    cek(not e["studio"] and not e["btn"] and e["tree"], "5 jalur ditebak: Studio tertutup sendiri dan tombolnya hilang")
    cek(not ERR, "tanpa galat halaman: %s" % ERR[:3])
    ctx.close()
srv.terminate()
print("\n%d GAGAL" % len(gagal) if gagal else "\nSEMUA LULUS"); sys.exit(1 if gagal else 0)
