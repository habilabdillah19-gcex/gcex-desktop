# -*- coding: utf-8 -*-
"""Sayatan / Penampang 2D: legenda tidak boleh mendorong bingkai plot ke bawah (tampilan "terpotong").

Sejak BM 0.24.117 / DH 0.24.119 legenda 2D memakai yref 'container'. Plotly lalu menyisihkan margin atas setinggi
tepi bawah legenda, sehingga bingkai plot hanya mengisi sisa di bawah legenda (makin panjang legenda, makin terpotong).
Yang diuji, untuk Block Model dan Drill Hole: di 2D, bingkai plot mengisi tinggi wadah (dikurangi margin sumbu),
dan legenda tetap di dalam bingkai, di bawah kompas (tepi atas >= 140 px dari atas wadah).
Pemakaian: python tools/uji/uji_legenda_2d_bingkai.py
"""
import random, subprocess, sys, tempfile, time
from pathlib import Path
from playwright.sync_api import sync_playwright
ROOT = Path(__file__).resolve().parents[2]; gagal = []
def cek(ok, p):
    print(("  ok   " if ok else "  GAGAL ") + p)
    if not ok: gagal.append(p)
M = """(function(){var gd=document.getElementById('plotDiv'),f=gd._fullLayout,lg=gd.querySelector('.legend'),r=lg&&lg.getBoundingClientRect(),d=gd.getBoundingClientRect();
 return {h:gd.clientHeight,top:f._size.t,ph:f._size.h,leg:r?[Math.round(r.top-d.top),Math.round(r.bottom-d.top)]:null};})()"""
for app in ("app", "app-dh"):
    d = Path(tempfile.mkdtemp()); (d / "index.html").write_bytes((ROOT / app / "index.html").read_bytes()); (d / "data-latihan").symlink_to(ROOT / "docs/tutorial-gcex/data")
    P = random.randint(9400, 9799); srv = subprocess.Popen([sys.executable, "-m", "http.server", str(P)], cwd=str(d), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); time.sleep(1)
    with sync_playwright() as pw:
        b = pw.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]); pg = b.new_page(viewport={"width": 1600, "height": 900}); E = []
        pg.on("pageerror", lambda e: E.append(str(e)[:300])); pg.on("dialog", lambda x: x.accept())
        pg.goto("http://127.0.0.1:%d/index.html" % P); pg.wait_for_function("window.DLAT && DLAT.siap", timeout=60000); pg.evaluate("document.getElementById('dlatBtn').click()")
        pg.wait_for_function("window.collars && collars.length > 0", timeout=600000); pg.wait_for_function("!DLAT.busy", timeout=600000); pg.wait_for_timeout(4000)
        pg.evaluate("if(!VIEW2D)toggle2D()"); pg.wait_for_function("document.getElementById('plotDiv')._fullLayout.xaxis", timeout=60000); pg.wait_for_timeout(4000)
        r = pg.evaluate(M); print(app, r)
        cek(r["leg"] is not None and r["leg"][1] - r["leg"][0] > 60, "%s: legenda 2D tampil" % app)
        cek(r["top"] <= 20 and r["ph"] >= r["h"] - 90, "%s: bingkai plot mengisi wadah (atas %s px, tinggi %s dari %s px)" % (app, r["top"], r["ph"], r["h"]))
        cek(r["leg"] is not None and r["leg"][0] >= 140, "%s: legenda tetap di bawah kompas (tepi atas %s px)" % (app, r["leg"] and r["leg"][0]))
        cek(not E, "%s: tanpa galat halaman %s" % (app, E[:2]))
        b.close()
    srv.terminate()
print("\nSEMUA LULUS" if not gagal else "\n%d GAGAL" % len(gagal)); sys.exit(1 if gagal else 0)
