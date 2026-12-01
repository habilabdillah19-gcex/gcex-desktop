# -*- coding: utf-8 -*-
"""Jalur Lanjutan: urutan Project Tree mengikuti alur estimasi + node wadah "Domain Estimasi" (Studio Estimasi tahap B).

1. Lanjutan terkonfirmasi: urutan node = Proyek, Data Spasial, Database Bor, Import Wireframe, Domain Estimasi,
   (Ore Geometry, opsional, tanpa nomor), Geostatistik, Block Model, Model Estimation, Validasi, Reporting, Layout;
   nomor langkah berurutan 1..11 tanpa lompat.
2. Node Domain Estimasi: wireframe yang belum jadi domain ditawarkan di menu node; sesudah dijadikan domain, domain
   tampil sebagai anak node (lencana = nama wireframe) dan tawarannya hilang.
3. Pintu ganda sinkron: domain aktif dari node Domain Estimasi terlihat di Model Estimation dan sebaliknya; ganti
   nama dari node Domain Estimasi terlihat di Model Estimation & Geostatistik; hapus menghilangkan di semua node.
4. Jalur ditebak (belum dikonfirmasi): urutan lama, tanpa node Domain Estimasi.
5. "Jalankan semua domain (dicentang)" dan kotak centang domain tidak ada di jalur Lanjutan (pohon & panel Model
   Estimation); hanya "Jalankan domain aktif". Di jalur ditebak tetap ada.
Pemakaian: python tools/uji/uji_urut_lanjut_dh.py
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

T2 = r"""(function(){PT.render(true);
  var f=function(id){var r=null;(function w(L){(L||[]).forEach(function(n){if(n.id===id)r=n;w(n.kids);});})(PT.nodes);return r;};
  var mt=function(n){return n&&n.menu?n.menu().map(function(x){return (x&&(x.t||x.h))||'';}):[];};
  var K=function(id,re){var n=f(id);return (n&&n.kids||[]).filter(function(k){return re.test(k.id);}).map(function(k){return {id:k.id,t:k.t,b:String(k.b||''),mark:k.mark||''};});};
  var dom=f('dom'),og=f('og');
  return{top:PT.nodes.map(function(n){return n.id;}),step:PT.nodes.map(function(n){return n.id+':'+(n.step||'');}),
    dom:!!dom,domMenu:mt(dom),domK:K('dom',/^dom\./),domKMenu:mt(dom&&dom.kids&&dom.kids[0]),meK:K('me',/^me\.d\./),gsK:K('gs',/^gs\.d\./),
    meMenu:mt(f('me')),meDMenu:mt((f('me').kids||[]).filter(function(k){return /^me\.d\./.test(k.id);})[0]),meDChk:(f('me').kids||[]).filter(function(k){return /^me\.d\./.test(k.id)&&k.chk!==undefined;}).length,
    act:GM.act,ogStep:og?(og.step||''):null,ids:GM.doms.map(function(d){return d.id;})};})()"""
FILE = r"""async function(p,nm){var r=await fetch(p);var b=await r.blob();return new File([b],nm);}"""
GO = "(function(id){var r=null;(function w(L){(L||[]).forEach(function(n){if(n.id===id)r=n;w(n.kids);});})(PT.nodes);r.go();})"
MENU = "(function(id,re){var r=null;(function w(L){(L||[]).forEach(function(n){if(n.id===id)r=n;w(n.kids);});})(PT.nodes);var it=r.menu().filter(function(x){return x&&new RegExp(re).test(x.t||'');})[0];it.fn();})"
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
    a = pg.evaluate(T2); print("1", a["step"])
    URUT = ["proj", "sp", "db", "wf", "dom", "og", "gs", "bm", "me", "val", "rep", "out"]
    top = [x for x in a["top"] if x in URUT]
    cek(top == [x for x in URUT if x in a["top"]] and all(x in a["top"] for x in URUT if x != "og"), "1 urutan pohon mengikuti alur estimasi: %s" % a["top"])
    st = [x.split(":")[1] for x in a["step"] if x.split(":")[0] in URUT and x.split(":")[0] != "og"]
    cek(st == [str(i) for i in range(1, 12)], "1 nomor langkah berurutan 1..11: %s" % a["step"])
    cek(a["ogStep"] in (None, ""), "1 Ore Geometry opsional (tanpa nomor langkah): %r" % a["ogStep"])
    cek(a["dom"] and a["domK"] == [], "1 node Domain Estimasi ada dan masih kosong")

    # ---------- 2 ----------
    pg.evaluate("(async function(){var F=%s;await mdImport({files:[await F('data-latihan/QV_Lensa2_Leapfrog.obj','QV_Lensa2_Leapfrog.obj'),await F('baru/Lensa_Revisi.obj','Lensa_Revisi.obj')],value:''},'geo');})()" % FILE); pg.wait_for_timeout(1500)
    b = pg.evaluate(T2); print("2", b["domMenu"])
    cek(sum("Jadikan domain" in x for x in b["domMenu"]) == 2, "2 dua wireframe ditawarkan jadi domain di menu node Domain Estimasi")
    pg.evaluate(MENU + "('dom','QV_Lensa2')"); pg.wait_for_timeout(1500)
    pg.evaluate(MENU + "('dom','Lensa_Revisi')"); pg.wait_for_timeout(1500)
    c = pg.evaluate(T2); print("2", c["domK"], c["domMenu"], c["domKMenu"])
    cek(len(c["domK"]) == 2 and "QV_Lensa2_Leapfrog" in c["domK"][0]["b"], "2 dua domain tampil di node Domain Estimasi dengan lencana wireframe")
    cek(not any("Jadikan domain" in x for x in c["domMenu"]), "2 tawaran Jadikan domain hilang sesudah semua wireframe jadi domain")
    cek(all(any(k in x for x in c["domKMenu"]) for k in ("Ganti nama", "Hapus domain", "Ganti wireframe")), "2 menu domain: ganti nama, hapus, ganti wireframe")

    # ---------- 3 ----------
    i0, i1 = c["ids"][0], c["ids"][1]
    pg.evaluate(GO + "('dom.%s')" % i1); pg.wait_for_timeout(600); e = pg.evaluate(T2)
    cek(e["act"] == i1 and [k["mark"] for k in e["domK"]] == ["", "aktif"] and [k["mark"] for k in e["meK"]] == ["", "aktif"], "3 domain aktif dari node Domain Estimasi terlihat di Model Estimation")
    pg.evaluate(GO + "('me.d.%s')" % i0); pg.wait_for_timeout(600); e = pg.evaluate(T2)
    cek(e["act"] == i0 and [k["mark"] for k in e["domK"]] == ["aktif", ""], "3 domain aktif dari Model Estimation terlihat di node Domain Estimasi")
    pg.evaluate("window.prompt=function(){return 'Vein_Uji';}"); pg.evaluate(MENU + "('dom.%s','Ganti nama')" % i0); pg.wait_for_timeout(600); e = pg.evaluate(T2)
    cek(e["domK"][0]["t"] == "Vein_Uji" and e["meK"][0]["t"] == "Vein_Uji" and e["gsK"][0]["t"] == "Vein_Uji", "3 ganti nama dari node Domain Estimasi terlihat di Model Estimation & Geostatistik")
    pg.evaluate(MENU + "('dom.%s','Hapus domain')" % i1); pg.wait_for_timeout(800); e = pg.evaluate(T2)
    cek(len(e["domK"]) == 1 and len(e["meK"]) == 1 and len(e["gsK"]) == 1, "3 hapus domain hilang di semua node: %s" % [len(e["domK"]), len(e["meK"]), len(e["gsK"])])
    cek(sum("Jadikan domain" in x for x in e["domMenu"]) == 1, "3 wireframe domain yang dihapus ditawarkan lagi")

    # ---------- 5 ----------
    cek(not any("Jalankan semua" in x for x in e["meMenu"] + e["meDMenu"]) and any("Jalankan" in x for x in e["meMenu"]), "5 pohon: tanpa Jalankan semua, Jalankan domain aktif tetap: %s" % (e["meMenu"] + e["meDMenu"]))
    cek(e["meDChk"] == 0, "5 pohon: domain di Model Estimation tanpa kotak centang")
    pg.evaluate("PT.select('me.3')"); pg.wait_for_timeout(1200)
    q = pg.evaluate("(function(){var v=function(e){return !!(e&&e.offsetParent!==null);};return {semua:v(document.getElementById('meBtn')),aktif:v(document.getElementById('meBtnAct')),cb:[].filter.call(document.querySelectorAll('#meBody input[title=\"Ikut run\"]'),v).length,siap:JLR.siap(GM.act),dis:document.getElementById('meBtnAct').disabled};})()")
    cek(not q["semua"] and q["aktif"] and q["cb"] == 0, "5 panel Model Estimation: hanya Jalankan domain aktif, tanpa kotak centang: %s" % q)
    cek(q["dis"] == (not q["siap"]), "5 tombol Jalankan domain aktif mengikuti kesiapan domain (JLR.siap): %s" % q)

    # ---------- 4 ----------
    pg.evaluate("JLR.tebak=true;JLR.terapkan()"); pg.wait_for_timeout(500); g = pg.evaluate(T2)
    cek(not g["dom"] and "gm" in g["top"], "4 jalur ditebak: urutan lama, tanpa node Domain Estimasi")
    cek(any("Jalankan semua" in x for x in g["meMenu"]) and g["meDChk"] == 1, "4 jalur ditebak: Jalankan semua dan kotak centang tetap ada: %s %s" % (g["meMenu"], g["meDChk"]))
    cek(not ERR, "tanpa galat halaman: %s" % ERR[:3])
    ctx.close()
srv.terminate()
print("\n%d GAGAL" % len(gagal) if gagal else "\nSEMUA LULUS"); sys.exit(1 if gagal else 0)
