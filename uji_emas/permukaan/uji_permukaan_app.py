# -*- coding: utf-8 -*-
"""Mengadu Reporting BM aplikasi GC-Ex Block Model dengan jawaban_permukaan.json, lewat berkas asli .mdl + .str/.dtm.
Pakai: python uji_permukaan_app.py <path app/index.html>      Perlu: pip install playwright && playwright install chromium"""
import json, random, shutil, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright
D = Path(__file__).resolve().parent; J = json.loads((D / 'jawaban_permukaan.json').read_text()); S1, S2, S3, S4, S5 = J
T = Path(tempfile.mkdtemp()); (T / 'index.html').write_bytes(Path(sys.argv[1]).read_bytes())
shutil.copytree(D.parents[1] / 'docs' / 'tutorial-gcex' / 'data', T / 'data-latihan')
P = random.randint(9400, 9899); srv = subprocess.Popen([sys.executable, '-m', 'http.server', str(P), '--bind', '127.0.0.1'], cwd=T, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
URL = 'http://127.0.0.1:%d/index.html' % P
for _ in range(50):
    try: urllib.request.urlopen(URL, timeout=1); break
    except Exception: time.sleep(.2)
IMPOR = "async (a)=>{bxDlg();await bxDlgFile(new File([new Uint8Array(a[0])],a[1]));document.querySelectorAll('.dm_at').forEach(function(e){e.checked=true;});await bxDlgGo();return BX.m.n;}"
# Block Model: .dtm dipakai apa adanya lewat Data Referensi, lalu dijadikan batas di Reporting (di bawah topografi, di atas desain pit)
SP = "async (a)=>{await mdImport({files:a.map(function(q){return new File([new Uint8Array(q[1])],q[0]);}),value:''},'surf');return MD.models.map(function(w){return w.name;});}"
LAP = """(a)=>{var o=rpO();Object.assign(o,{gr:'au',atts:['au'],cuts:String(a.cut||0),grp:a.bench?'bench':'none',bh:5,bref:0,z0:'',z1:'',poly:'',polyOut:false,fA:'',dom:'all',surf:'none',frac:false,
  sfrac:!!a.sf,sfN:a.sf||4,show:false,sx:[['topo','below']].concat(a.surf==='pit'?[['pit','above']]:[]).map(function(q){return {k:'wf:'+MD.models.findIndex(function(w){return w.name.indexOf('uji_c_'+q[0])>=0;}),side:q[1]};})});BX.ui.sgCol='sg';RP.res=null;rpRun();if(!RP.res)throw new Error(RP.note||(document.getElementById('rpMsg')||{}).textContent);var G=RP.res.rows[0].G,r={blok:0,volume:0,ton:0,m:0,bench:{}};
  Object.keys(G).forEach(function(k){var g=G[k];r.blok+=g.n;r.volume+=g.v;r.ton+=g.t;r.m+=g.s.au.tw;r.bench[k]=[g.v,g.t];});r.au=r.m/r.ton;return r;}"""
gagal = []
def cek(nama, h, r, wajib=True, tol=1e-9):
    # tonase dan kadar: SG dan au disimpan 32 bit di aplikasi, jadi sama sampai 1e-7; volume harus persis
    ok = all(abs(h[k] - r[k]) <= max(tol, 0 if k == 'volume' else 1e-7) * max(1, abs(h[k])) for k in ('volume', 'ton', 'au')) and (tol > 1e-6 or h['blok'] == r['blok'])
    print('  %-6s %-62s harap %11.3f m3 %12.3f t %.4f | aplikasi %11.3f m3 %12.3f t %.4f' % ('ok' if ok else 'GAGAL' if wajib else 'BEDA', nama, h['volume'], h['ton'], h['au'], r['volume'], r['ton'], r['au']))
    if wajib and not ok: gagal.append(nama)
with sync_playwright() as pw:
    b = pw.chromium.launch(args=['--use-angle=swiftshader', '--enable-unsafe-swiftshader']); pg = b.new_page(viewport={'width': 1400, 'height': 850}); err = []
    pg.on('pageerror', lambda e: err.append(str(e)[:200])); pg.on('dialog', lambda x: x.accept()); pg.goto(URL); pg.wait_for_timeout(2500)
    # viewer (#vsrc) baru hidup sesudah satu impor: data latihan dimuat dulu
    pg.wait_for_function("window.DLAT && DLAT.siap", timeout=60000); pg.evaluate("document.getElementById('dlatBtn').click()")
    pg.wait_for_function("window.BX && BX.m && !DLAT.busy && typeof bxDlgGo==='function' && typeof mdImport==='function'", timeout=600000); pg.wait_for_timeout(2500)
    B = lambda n: [list((D / n).read_bytes()), n]
    print('  DTM:', ', '.join(pg.evaluate(SP, [B(n + e)[::-1] for n in ('uji_c_topo', 'uji_c_pit') for e in ('.str', '.dtm')])))
    for f in ('uji_c.mdl', 'uji_c_barat.mdl'):
        n = pg.evaluate(IMPOR, B(f)); print('  %s: %d blok' % (f, n)); L = lambda **a: pg.evaluate(LAP, a); M1 = 'M1 pusat sub-blok minimum (aturan Surpac)'; M4 = 'M4 volume sebenarnya (eksak)'
        if f == 'uji_c.mdl':
            cek(S1, J[S1][M1], L(surf='topo')); r = L(surf='pit', bench=1); cek(S2, J[S2][M1], r); cek(S3, J[S3][M1], L(surf='pit', cut=1))
            ok = len(J[S5]) == len(r['bench']) and all(max(abs(v[0] - r['bench'][k][0]), abs(v[1] - r['bench'][k][1])) < 1e-2 for k, v in ((str(int(q[3:].split('-')[0]) // 5), v) for q, v in J[S5].items()))
            print('  %-6s %s' % ('ok' if ok else 'GAGAL', S5)); gagal += [] if ok else [S5]
            for n in (4, 8): cek('S2 cara GC-Ex %dx%d kolom vs volume sebenarnya (toleransi 1%%)' % (n, n), J[S2][M4], L(surf='pit', sf=n), tol=.01)
        else: cek(S4, J[S4][M1], L(surf='pit'), wajib='--ketat' in sys.argv)      # BEDA di versi 0.24.128; WAJIB lulus sejak 0.24.132 (--ketat)
    b.close()
srv.terminate()
if err: gagal.append('galat halaman: %s' % err[:2])
print('LULUS' if not gagal else 'GAGAL: %s' % gagal); sys.exit(bool(gagal))
