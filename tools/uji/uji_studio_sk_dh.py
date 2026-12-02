# -*- coding: utf-8 -*-
"""Studio Estimasi tahap D3: skenario parameter per domain + pembanding (validasi silang, grade x tonase, opini).

1. Simpan skenario: baru (nama) atau timpa yang ada; nama sama tanpa "timpa" ditolak; menimpa menghapus hasil ujinya.
2. Uji skenario TIDAK mengubah block model / riwayat run: validasi silang (tiap komposit domain dibuang bergantian)
   -> mean estimasi vs komposit, kemiringan regresi, persen terestimasi; grade x tonase dari estimasi blok di dalam
   solid ke larik sementara (tonase cut-off 0 = volume blok terestimasi x SG).
3. Opini: perlu minimal dua skenario teruji; menyebut satu skenario beserta alasannya.
4. Pakai skenario: parameter domain = isi skenario, skenario itu bertanda terpakai.
5. Pintu: tombol "Skenario..." di bilah Studio dan menu domain; dialog menampilkan tabel, simpan lewat pop-up
   baru / timpa. Skenario ikut tersimpan di proyek (gmPack).
Pemakaian: python tools/uji/uji_studio_sk_dh.py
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
EST = "{el:'Au',L:1,tc:5,nd:[1,1,1],hard:true,m:{vM:[1,0,0],vS:[0,0,-1],vN:[0,1,0],c0:0.1,cs:[0.9],A:[40],B:[30],Cn:[10]},P:[{mult:1,min:2,max:12,mph:0}],tr:'',src:'uji',n:0}"
Q = r"""(function(){var d=GM.doms[0],f=function(id){var r=null;(function w(L){(L||[]).forEach(function(n){if(n.id===id)r=n;w(n.kids);});})(PT.nodes);return r;};
  var dl=document.getElementById('jlrSk'),on=dl&&getComputedStyle(dl).display!=='none';
  return{sk:JSON.parse(JSON.stringify(d.sk||[])),skA:d.skA||'',est:JSON.parse(JSON.stringify(d.est)),runs:(ME.store&&ME.store.runs||[]).length,nB:ME.store&&ME.store.B?ME.store.B.x.length:0,
    menu:f('dom.'+d.id).menu().map(function(x){return x.t||'';}),btn:!!document.getElementById('stSk')&&!document.getElementById('stSk').disabled,
    dlg:on?{rows:dl.querySelectorAll('tbody.sk tr').length,op:(dl.querySelector('.skop')||{}).textContent||'',gt:dl.querySelectorAll('tbody.gt tr').length}:null,pack:JSON.stringify(gmPack()).indexOf('"sk":[')>=0};})()"""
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
    W = lambda ms=800: pg.wait_for_timeout(ms)
    i0 = pg.evaluate("GM.doms[0].id")
    pg.evaluate("(function(){GM.doms[0].est=%s;gmDirty(true);})()" % EST)
    pg.click("#stBtn"); W(1200); pg.click('#stBar button.stChip[data-dom="%s"]' % i0); W()
    # ---------- 1 ----------
    cek(pg.evaluate("SK.simpan('%s','Skenario A')" % i0) is True, "1 simpan skenario baru")
    pg.evaluate("(function(){var e=GM.doms[0].est;delete e.hard;e.P[0].max=20;e.m.c0=0.5;e.m.cs=[0.5];gmDirty(true);})()")
    cek(pg.evaluate("SK.simpan('%s','Skenario B')" % i0) is True and pg.evaluate("SK.simpan('%s','Skenario B')" % i0) is False, "1 nama sama tanpa timpa ditolak")
    a = pg.evaluate(Q); print("1", [(x["n"], x["est"]["m"]["c0"]) for x in a["sk"]], a["skA"])
    cek([x["n"] for x in a["sk"]] == ["Skenario A", "Skenario B"] and a["sk"][0]["est"]["m"]["c0"] == 0.1 and a["sk"][1]["est"]["m"]["c0"] == 0.5 and a["skA"] == "Skenario B", "1 dua skenario tersimpan lepas; yang terakhir disimpan = terpakai")

    # ---------- 2 ----------
    r0 = a["runs"], a["nB"]
    pg.evaluate("window._u=null;SK.uji('%s','Skenario A').then(function(r){window._u=r||'x';})" % i0); pg.wait_for_function("window._u", timeout=600000)
    pg.evaluate("window._u=null;SK.uji('%s','Skenario B').then(function(r){window._u=r||'x';})" % i0); pg.wait_for_function("window._u", timeout=600000)
    b = pg.evaluate(Q); A, B = b["sk"]; print("2", A["cv"], A["gt"][:2], B["cv"])
    cv = A["cv"]
    cek(cv["n"] >= 3 and 0 <= cv["pct"] <= 100 and cv["nEst"] <= cv["n"], "2 validasi silang: %s komposit, %s%% terestimasi" % (cv["n"], cv["pct"]))
    cek(cv["nEst"] == 0 or (abs(cv["dMean"] - (cv["mEst"] - cv["mAct"]) / cv["mAct"] * 100) < 1e-6 and isinstance(cv["slope"], (int, float))), "2 selisih mean dan kemiringan regresi terhitung: %s%% / %s" % (cv.get("dMean"), cv.get("slope")))
    vol = pg.evaluate("(function(){var d=GM.doms[0],R=meGrpR(d),ms=R.mesh,W=R.W||wfInside(ms),I=meInSolid(ms,W,meBBox(ms)),m=BX.m,v=0;I.forEach(function(i){v+=m.sx[i]*m.sy[i]*m.sz[i];});return [I.length,v,(ME.store&&+ME.store.sg)||2.6];})()")
    g0 = A["gt"][0]
    cek(g0["co"] == 0 and g0["nb"] <= vol[0] and g0["nb"] > 0 and abs(g0["t"] - g0["vol"] * vol[2]) < 1e-6 * max(1, g0["t"]) and g0["vol"] <= vol[1] + 1e-6, "2 grade x tonase cut-off 0: %s dari %s blok di solid, tonase = volume x SG" % (g0["nb"], vol[0]))
    cek(all(A["gt"][k]["t"] >= A["gt"][k + 1]["t"] for k in range(len(A["gt"]) - 1)) and [x["co"] for x in A["gt"]] == [x["co"] for x in B["gt"]], "2 tonase turun terhadap cut-off; cut-off sama untuk semua skenario")
    cek((b["runs"], b["nB"]) == r0, "2 uji skenario tidak mengubah block model / riwayat run")

    # ---------- 3 ----------
    o = pg.evaluate("SK.opini('%s')" % i0); print("3", o)
    cek(o and o["nama"] in ("Skenario A", "Skenario B") and len(o["alasan"]) > 20, "3 opini menyebut satu skenario dengan alasan")
    pg.evaluate("(function(){var e=GM.doms[0].est;e.tc=3;gmDirty(true);})()")
    cek(pg.evaluate("SK.simpan('%s','Skenario A',true)" % i0) is True, "1 timpa skenario yang ada")
    c = pg.evaluate(Q)
    cek(c["sk"][0]["est"]["tc"] == 3 and not c["sk"][0].get("cv") and not c["sk"][0].get("gt") and len(c["sk"]) == 2, "1 menimpa mengganti parameter dan menghapus hasil ujinya")
    cek(pg.evaluate("SK.opini('%s')" % i0) is None, "3 opini perlu minimal dua skenario teruji")

    # ---------- 4 ----------
    pg.evaluate("SK.pakai('%s','Skenario B')" % i0); W(600); c = pg.evaluate(Q)
    eB = dict(c["sk"][1]["est"]); eD = dict(c["est"]); [x.pop(k, None) for x in (eB, eD) for k in ("src", "date")]
    cek(eD == eB and c["skA"] == "Skenario B" and "Skenario B" in c["est"]["src"], "4 pakai skenario: parameter domain = isi skenario, bertanda terpakai")

    # ---------- 5 ----------
    cek(c["btn"] and any("Skenario" in x for x in c["menu"]) and c["pack"], "5 pintu Skenario di bilah Studio dan menu domain; ikut tersimpan di proyek")
    pg.click("#stSk"); W(800); e = pg.evaluate(Q); print("5", e["dlg"])
    cek(e["dlg"] is not None and e["dlg"]["rows"] == 2, "5 dialog menampilkan dua skenario")
    pg.click("#jlrSk [data-a=simpan]"); W(500)
    f = pg.evaluate("(function(){var p=document.getElementById('jlrSk').querySelector('.skpop');return p?{radio:[].map.call(p.querySelectorAll('input[type=radio]'),function(r){return [r.value,r.checked];}),timpa:[].map.call(p.querySelectorAll('select option'),function(o){return o.value;})}:null;})()"); print("5", f)
    cek(f is not None and f["radio"] == [["baru", True], ["timpa", False]] and f["timpa"] == ["Skenario A", "Skenario B"], "5 pop-up simpan: skenario baru (bawaan) atau timpa skenario yang ada")
    pg.fill("#jlrSk .skpop input[type=text]", "Skenario C"); pg.click("#jlrSk .skpop [data-a=ok]"); W(800); e = pg.evaluate(Q)
    cek([x["n"] for x in e["sk"]] == ["Skenario A", "Skenario B", "Skenario C"] and e["dlg"]["rows"] == 3, "5 simpan lewat pop-up menambah skenario dan tabel ikut segar")
    cek(not ERR, "tanpa galat halaman: %s" % ERR[:3])
    ctx.close()
srv.terminate()
print("\n%d GAGAL" % len(gagal) if gagal else "\nSEMUA LULUS"); sys.exit(1 if gagal else 0)
