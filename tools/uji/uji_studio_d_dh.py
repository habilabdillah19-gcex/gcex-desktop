# -*- coding: utf-8 -*-
"""Studio Estimasi tahap D1-D2: tabel status per domain + "Salin parameter dari domain lain".

1. Tabel status di bilah Studio: satu baris per domain (Siap, Domain, Wireframe, Komposit, Top-cut, Variogram,
   Parameter, Run terakhir); klik nama = domain aktif; klik sel = domain aktif + tahapnya; bisa dilipat.
2. Salin parameter (satu fungsi inti JLR.salinPar; pintu: tombol bilah Studio dan menu domain di Project Tree):
   - domain tujuan belum berparameter: seluruh parameter disalin (termasuk orientasi), salinan lepas dari sumber;
   - domain tujuan sudah berparameter: hanya bagian yang dipilih; orientasi variogram tidak ikut kecuali dipilih;
   - sumber dicatat ("disalin dari ..."), riwayat run tidak berubah, semua pintu ikut segar.
3. Dialog: sumber = domain lain yang berparameter; orientasi bawaan tidak dicentang.
Pemakaian: python tools/uji/uji_studio_d_dh.py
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
TB = r"""(function(){var v=function(e){return !!(e&&e.offsetParent!==null);},t=document.getElementById('stTbl');
  var R=[].map.call(document.querySelectorAll('#stTbl tbody tr'),function(r){return [].map.call(r.cells,function(c){return c.textContent.trim();});});
  var f=function(id){var r=null;(function w(L){(L||[]).forEach(function(n){if(n.id===id)r=n;w(n.kids);});})(PT.nodes);return r;};
  var mt=function(n){return n&&n.menu?n.menu().map(function(x){return (x&&x.t)||'';}):[];};
  return{vis:v(t),head:[].map.call(document.querySelectorAll('#stTbl thead th'),function(c){return c.textContent.trim();}),rows:R,act:GM.act,sel:PT.sel,
    chip:[].map.call(document.querySelectorAll('#stBar button.stChip'),function(b){return b.textContent;}),salin:v(document.getElementById('stSalin'))&&!document.getElementById('stSalin').disabled,
    menu:mt(f('dom.'+GM.doms[1].id)),est:GM.doms.map(function(d){return d.est?JSON.parse(JSON.stringify(d.est)):null;}),runs:(ME.store&&ME.store.runs||[]).length,
    dlg:(function(){var d=document.getElementById('jlrSalin');if(!d||getComputedStyle(d).display==='none')return null;return {src:[].map.call(d.querySelectorAll('select option'),function(o){return o.value;}),ck:[].map.call(d.querySelectorAll('input[type=checkbox]'),function(c){return [c.value,c.checked];})};})()};})()"""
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
    i0, i1 = pg.evaluate("GM.doms[0].id"), pg.evaluate("GM.doms[1].id")
    pg.evaluate("(function(){GM.doms[0].est=%s;gmDirty(true);})()" % EST)
    pg.click("#stBtn"); W(1200)
    # ---------- 1 ----------
    a = pg.evaluate(TB); print("1", a["head"], a["rows"])
    cek(a["vis"] and a["head"][:2] == ["Siap", "Domain"] and len(a["rows"]) == 2, "1 tabel status: satu baris per domain")
    cek(a["rows"][0][0] == "siap" and "belum" in a["rows"][1][0], "1 kolom Siap: %s / %s" % (a["rows"][0][0], a["rows"][1][0]))
    kV, kP = a["head"].index("Variogram"), a["head"].index("Parameter")
    cek("belum" not in a["rows"][0][kV] and a["rows"][1][kV] == "belum" and a["rows"][1][kP] == "belum", "1 kolom Variogram / Parameter mengikuti isi domain: %s | %s" % (a["rows"][0][kV], a["rows"][1][kV]))
    pg.click('#stTbl tbody tr:nth-child(1) td:nth-child(2) button'); W(); b = pg.evaluate(TB)
    cek(b["act"] == i0, "1 klik nama domain di tabel = domain aktif")
    pg.click('#stTbl tbody tr:nth-child(2) td:nth-child(%d) button' % (kP + 1)); W(1200); b = pg.evaluate(TB)
    cek(b["act"] == i1 and b["sel"] == "me.2", "1 klik sel Parameter = domain aktif + tahap Parameter: %s %s" % (b["act"] == i1, b["sel"]))
    pg.click("#stTblBtn"); W(500); cek(not pg.evaluate(TB)["vis"], "1 tabel bisa dilipat"); pg.click("#stTblBtn"); W(500)

    # ---------- 3 (dialog, tujuan belum berparameter) ----------
    b = pg.evaluate(TB)
    cek(b["salin"] and any("Salin parameter" in x for x in b["menu"]), "3 pintu Salin parameter: tombol bilah Studio dan menu domain")
    pg.click("#stSalin"); W(700); c = pg.evaluate(TB); print("3", c["dlg"])
    cek(c["dlg"] is not None and c["dlg"]["src"] == [i0], "3 dialog: sumber hanya domain lain yang berparameter")
    cek(dict(c["dlg"]["ck"]).get("ori") is False and all(v for k, v in c["dlg"]["ck"] if k != "ori"), "3 dialog: orientasi tidak dicentang, lainnya dicentang: %s" % c["dlg"]["ck"])
    pg.click("#jlrSalin button.pri"); W(1200); d = pg.evaluate(TB); print("3", d["rows"][1], d["chip"])
    e0, e1 = d["est"]
    cek(d["dlg"] is None and e1 is not None and e1["m"] == e0["m"] and e1["tc"] == 5 and e1.get("hard") is True and e1["P"] == e0["P"], "2 tujuan belum berparameter: seluruh parameter disalin termasuk orientasi")
    cek("disalin dari" in e1["src"] and "belum" not in d["rows"][1][0] and "belum" not in d["chip"][1], "2 sumber dicatat dan semua pintu segar (tabel, chip): %s | %s" % (e1["src"], d["chip"][1]))
    cek(d["runs"] == b["runs"], "2 riwayat run tidak berubah")

    # ---------- 2 (tujuan sudah berparameter: hanya bagian terpilih) ----------
    pg.evaluate("(function(){var e=GM.doms[0].est;e.m.c0=0.3;e.m.A=[55];e.tc=9;e.m.vM=[0,1,0];e.m.vN=[1,0,0];delete e.hard;e.P[0].max=20;gmDirty(true);})()")
    d = pg.evaluate(TB); cek(d["est"][1]["m"]["c0"] == 0.1 and d["est"][1]["P"][0]["max"] == 12, "2 salinan lepas dari sumber (mengubah sumber tidak mengubah tujuan)")
    pg.evaluate("JLR.salinPar('%s','%s',{vario:1})" % (i1, i0)); W(600); e1 = pg.evaluate(TB)["est"][1]
    cek(e1["m"]["c0"] == 0.3 and e1["m"]["A"] == [55] and e1["tc"] == 5 and e1["P"][0]["max"] == 12 and e1.get("hard") is True and e1["m"]["vM"] == [1, 0, 0], "2 hanya variogram: nugget/range ikut; top-cut, pencarian, hard, orientasi tetap")
    pg.evaluate("JLR.salinPar('%s','%s',{cari:1,tc:1,hard:1})" % (i1, i0)); W(600); e1 = pg.evaluate(TB)["est"][1]
    cek(e1["tc"] == 9 and e1["P"][0]["max"] == 20 and not e1.get("hard") and e1["m"]["vM"] == [1, 0, 0], "2 pencarian + top-cut + hard/soft ikut; orientasi tetap")
    pg.evaluate("JLR.salinPar('%s','%s',{ori:1})" % (i1, i0)); W(600); e1 = pg.evaluate(TB)["est"][1]
    cek(e1["m"]["vM"] == [0, 1, 0] and e1["m"]["vN"] == [1, 0, 0], "2 orientasi ikut hanya bila dipilih")
    cek(pg.evaluate("JLR.salinPar('%s','%s',{vario:1})" % (i0, i0)) is False, "2 menyalin ke domain yang sama ditolak")
    cek(not ERR, "tanpa galat halaman: %s" % ERR[:3])
    ctx.close()
srv.terminate()
print("\n%d GAGAL" % len(gagal) if gagal else "\nSEMUA LULUS"); sys.exit(1 if gagal else 0)
