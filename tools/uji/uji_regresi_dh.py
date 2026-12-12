# -*- coding: utf-8 -*-
"""Uji regresi GC-Ex Drillhole (aturan pemilik 5 Des 2026: satu skrip per aplikasi, dijalankan CI sebelum installer dibangun).

Data sintetis dibuat skrip ini sendiri di folder sementara (4 lubang bor rekaan, koordinat fiktif); tidak ada data nyata.
Kasus:
  1. Aplikasi kosong terbuka tanpa galat halaman, cap versi (GCEX_VER) = builder-dh.json.
  2. Impor collar / survey / assay sintetis lewat form asli: 4 lubang, 120 interval, nilai Au terbaca benar.
  3. Desurvey: lubang tegak berakhir 30 m tepat di bawah collar; lubang miring (dip -60, azimuth 90)
     berakhir 15 m ke timur dan 25,98 m di bawah collar.
  4. Simpan project (.dh3d) -> buka di profil browser BARU (IndexedDB kosong): collar, assay, dan jejak lubang identik.
  5. Export .mdl block model GC (kerangka AOI dari nol) -> header punya >= 10 tingkat octree, baca ulang identik
     (bug 11-12-2026: header < 10 tingkat -> Surpac hanya membaca 1 blok dari 706.954; lihat Handoff_GCEx_MDL_Writer.md).
Pakai : python tools/uji/uji_regresi_dh.py [--html path/ke/index.html]   (keluar 0 bila semua LULUS, 1 bila ada GAGAL)
Tambahkan kasus setiap perbaikan bug / fitur baru Drillhole.
"""
import json, math, random, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
HTML = Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else ROOT / 'app-dh' / 'index.html').resolve()
VER = json.loads((ROOT / 'builder-dh.json').read_text(encoding='utf-8'))['extraMetadata']['version']
TMP = Path(tempfile.mkdtemp(prefix='uji_dh_'))
ARGS = ['--use-angle=swiftshader', '--enable-unsafe-swiftshader']

# ---------- data sintetis ----------
E0, N0, RL, KD = 500000.0, 9100000.0, 300.0, 30.0    # koordinat rekaan, kedalaman 30 m
LUBANG = [('UJI-%02d' % k, E0 + 20 * k, N0, RL, KD) for k in range(1, 5)]
MIRING = 'UJI-04'                                      # dip -60, azimuth 90 (timur)


def tulis_data():
    (TMP / 'collar.csv').write_text('Hole_ID,Easting,Northing,RL,Total_depth\n' +
                                    ''.join('%s,%.3f,%.3f,%.3f,%.1f\n' % h for h in LUBANG), encoding='ascii')
    (TMP / 'survey.csv').write_text('Hole_ID,Depth,Dip,Azimuth\n' +
                                    ''.join('%s,0.0,%s\n' % (h[0], '-60,90' if h[0] == MIRING else '-90,0') for h in LUBANG), encoding='ascii')
    (TMP / 'assay.csv').write_text('Hole_ID,From,To,Sample_ID,Au\n' +
                                   ''.join('%s,%.1f,%.1f,%s_%02d,%.3f\n' % (h[0], i, i + 1, h[0], i, au(k, i))
                                           for k, h in enumerate(LUBANG) for i in range(int(KD))), encoding='ascii')


def au(k, i):
    return round(0.01 * (k + 1) + 0.05 * i, 3)


def server(src):
    d = Path(tempfile.mkdtemp(prefix='uji_dh_srv_')); (d / 'index.html').write_bytes(Path(src).read_bytes())
    port = random.randint(9400, 9799)
    s = subprocess.Popen([sys.executable, '-m', 'http.server', str(port), '--bind', '127.0.0.1'], cwd=str(d),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = 'http://127.0.0.1:%d/index.html' % port
    for _ in range(75):
        try: urllib.request.urlopen(url, timeout=1); break
        except Exception: time.sleep(0.4)
    return s, url


def konteks(pw):
    """Profil browser baru (IndexedDB kosong); pemilih berkas sistem dimatikan -> simpan jadi unduhan biasa."""
    ctx = pw.chromium.launch_persistent_context(tempfile.mkdtemp(prefix='uji_dh_prof_'), args=ARGS,
                                                viewport={'width': 1500, 'height': 900}, accept_downloads=True)
    ctx.add_init_script('window.showDirectoryPicker=undefined;window.showSaveFilePicker=undefined;')
    pg = ctx.new_page(); err = []
    pg.on('pageerror', lambda e: err.append(str(e)[:300])); pg.on('dialog', lambda x: x.accept())
    return ctx, pg, err


SIDIK = """()=>JSON.stringify({c:collars.map(function(c){return [c[0],+c[1].toFixed(3),+c[2].toFixed(3),+c[3].toFixed(3),+c[4]];}),
  a:assays.map(function(a){return [a[0],a[1],a[2],a[3],Array.from(a[4]||[])];}),
  p:Object.keys(holeData).sort().map(function(k){var h=holeData[k],pp=h.pp||[];return [k,pp.map(function(q){return [+q.x.toFixed(3),+q.y.toFixed(3),+q.z.toFixed(3)];})];})})"""

gagal = []
def cek(nama, ok, info=''):
    print(('  ok   ' if ok else '  GAGAL ') + nama + ('  ' + str(info) if info else ''))
    if not ok: gagal.append(nama)


tulis_data()
srv, P = server(HTML)
with sync_playwright() as pw:
    ctx, pg, err = konteks(pw); ctx2 = None
    try:
        pg.goto(P); pg.wait_for_timeout(1500)
        if pg.query_selector('#fpCard button.sb'): pg.click('#fpCard button.sb'); pg.wait_for_timeout(400)
        cap = pg.evaluate('window.GCEX_VER || null')
        cek('1 aplikasi kosong terbuka tanpa galat, GCEX_VER=%s (builder-dh.json %s)' % (cap, VER), not err and cap == VER, err[:2])

        # 2. impor lewat form asli
        inp = lambda k: pg.locator('input[onchange*="%s"]' % k).first
        for role in ('collar', 'survey', 'assay'):
            inp("slotFile('%s'" % role).set_input_files(str(TMP / (role + '.csv'))); pg.wait_for_timeout(800)
        pg.evaluate("document.getElementById('dsName').value='Uji_regresi_dh';try{SA.preview()}catch(e){};SA.go()")
        pg.wait_for_function("document.getElementById('imp').classList.contains('off') && window.collars && collars.length>0", timeout=180000)
        pg.wait_for_timeout(2500)
        A = json.loads(pg.evaluate(SIDIK))
        au_ok = all(abs(a[4][0] - au(int(a[0][-2:]) - 1, int(a[1]))) < 1e-9 for a in A['a'])
        cek('2 impor sintetis: %d lubang (harus 4), %d interval (harus 120), Au benar' % (len(A['c']), len(A['a'])),
            len(A['c']) == 4 and len(A['a']) == 120 and au_ok and not err, err[:2])

        # 3. desurvey: posisi ujung relatif terhadap collar
        def ujung(nama):
            pp = dict(A['p'])[nama]; return [pp[-1][i] - pp[0][i] for i in range(3)] if len(pp) >= 2 else None
        t, m = ujung('UJI-01'), ujung(MIRING)
        ex_m = [KD * math.cos(math.radians(60)), 0.0, -KD * math.sin(math.radians(60))]
        ok_t = t is not None and max(abs(t[0]), abs(t[1]), abs(t[2] + KD)) < 1e-3
        ok_m = m is not None and max(abs(m[i] - ex_m[i]) for i in range(3)) < 1e-2
        cek('3 desurvey: tegak %s, miring %s (harus [15, 0, -25.98])' % (t, m), ok_t and ok_m)

        # 4. simpan -> buka di profil baru
        with pg.expect_download(timeout=60000) as dl:
            pg.evaluate('SA.downloadProj()')
        f = TMP / 'proyek_uji.dh3d'; dl.value.save_as(str(f))
        ctx2, pg2, err2 = konteks(pw)
        pg2.goto(P); pg2.wait_for_function('window.SA && SA.openProjFile && window.Plotly', timeout=60000); pg2.wait_for_timeout(800)
        pg2.evaluate("(function(){var i=document.createElement('input');i.type='file';i.id='ujiBuka';i.style.display='none';"
                     "i.onchange=function(){SA.openProjFile(i.files[0]);};document.body.appendChild(i);})()")
        pg2.set_input_files('#ujiBuka', str(f))
        pg2.wait_for_function("document.getElementById('imp').classList.contains('off') && window.collars && collars.length>0", timeout=180000)
        pg2.wait_for_timeout(2500)
        B = json.loads(pg2.evaluate(SIDIK))
        beda = [k for k in ('c', 'a', 'p') if A[k] != B[k]]
        cek('4 simpan (%d kB) -> buka di profil baru: collar, assay, jejak lubang identik' % (f.stat().st_size // 1024),
            not beda and not err2, 'berbeda: %s; galat: %s' % (beda, err2[:2]) if beda or err2 else '')

        # 5. export .mdl kerangka AOI -> header >= 10 tingkat octree, baca ulang identik
        pg.evaluate("""(function(){uiTab('BM');var x=collars.map(function(c){return c[1];}),y=collars.map(function(c){return c[2];});
          AOI.dlg();Object.assign(AOI.cfg,{x0:Math.min.apply(null,x)-10,x1:Math.max.apply(null,x)+10,y0:Math.min.apply(null,y)-10,y1:Math.max.apply(null,y)+10,
          zb:250,zt:300,bx:5,by:5,bz:5,snap:false,topo:0,pit:0,poly:'',mode:'penuh',name:'AOI_uji_mdl'});AOI.body();AOI.go();})()""")
        pg.wait_for_function('window.BX&&BX.m&&BX.m.aoi&&!AOI.busy', timeout=60000); pg.wait_for_timeout(500)
        hasil5 = pg.evaluate("""(async function(){var m=BX.m;var S=NY.mdlSynth(m);if(S.err)return {err:S.err};var R=bxMdlBytes(S.mm,'uji_mdl.mdl'),f=new File(R.parts,'uji_mdl.mdl');var M=await SA.readMDL(f,function(){});
          var k=function(x,y,z){return Math.round(x*4)+'|'+Math.round(y*4)+'|'+Math.round(z*4);},mp={};for(var i=0;i<m.n;i++)mp[k(m.x[i],m.y[i],m.z[i])]=i;
          var hit=0;for(var j=0;j<M.n;j++)if(mp[k(M.x[j],M.y[j],M.z[j])]!==undefined)hit++;
          return {n:m.n,nR:M.n,hit:hit,L:S.L,bad:R.bad};})()""")
        ok5 = (not hasil5.get('err') and hasil5.get('L', 0) >= 10 and hasil5.get('n') == hasil5.get('nR') ==
               hasil5.get('hit') and not hasil5.get('bad'))
        cek('5 export .mdl AOI: %s tingkat (harus >=10), %s/%s blok cocok' % (hasil5.get('L'), hasil5.get('hit'), hasil5.get('n')),
            ok5, hasil5)
    except Exception as ex_:
        cek('galat tak terduga: %s' % str(ex_)[:300], False)
    finally:
        ctx.close()
        if ctx2: ctx2.close()
        srv.terminate()

print('\nHASIL: ' + ('SEMUA LULUS' if not gagal else 'GAGAL %d kasus' % len(gagal)))
sys.exit(1 if gagal else 0)
