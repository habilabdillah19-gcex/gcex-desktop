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


IMPOR_MDL = r"""async (a)=>{var f=new File([new Uint8Array(a[0])],a[1]);bxDlg();await bxDlgFile(f);
  document.querySelectorAll('.dm_at').forEach(function(e){e.checked=true;});await bxDlgGo();return {n:BX.m.n};}"""

LAPOR_DH = r"""(a)=>{var o=rpO(),O=a.O;
  Object.assign(o,{gr:'au',atts:['au'],cuts:'0',grp:'bench',bh:5,z0:'',z1:a.z1==null?'':String(a.z1),poly:'',polyOut:false,fA:'',
    dom:'all',surf:'none',sx:[],frac:'',sfrac:false,show:false,sgMode:'c',sg:2.5});
  var f=null;if(a.poly){window.MAP=window.MAP||{};MAP.F=MAP.F||[];f={id:'uji_poli_induk',name:'uji poligon',pts:a.poly};MAP.F.push(f);o.poly=f.id;}
  RP.ovr=a.tz?{tz:function(x,y){return O[2]+60+0.1*(x+offX-O[0]);}}:null;
  try{rpRun();}finally{RP.ovr=null;if(f)MAP.F.splice(MAP.F.indexOf(f),1);}
  var R=RP.res,T={v:0,t:0,n:0},B={};Object.keys(R.rows[0].G).forEach(function(k){var g=R.rows[0].G[k];B[k]=g.v;T.v+=g.v;T.t+=g.t;T.n+=g.n;});
  return {vol:T.v,ton:T.t,n:T.n,nb:R.nb,bench:B};}"""


def kasus_blok_induk(pg):
    """Bug (umpan balik Mine Design Accuracy, 15 Des 2026): Reporting BM menguji PUSAT blok induk octree 48 x 48 x 24 m,
    sehingga blok induk yang terpotong RL / permukaan / poligon dihitung utuh atau hilang utuh. Harus dipecah ke sub-blok
    minimum (6 x 6 x 3 m) seperti Surpac; bench ditentukan pusat sub-blok. Harapan dihitung ulang per sub-blok di Python."""
    sys.path.insert(0, str(ROOT / 'tools' / 'uji'))
    import mdl_induk as MI
    O = (E0 - 40.0, N0 - 96.0, 200.0)
    f = TMP / 'bm_induk_uji.mdl'
    B = MI.tulis(f, O)
    M = pg.evaluate(IMPOR_MDL, [list(f.read_bytes()), f.name])
    cek('6a impor .mdl octree sintetis: %d blok (harus %d)' % (M['n'], len(B)), M['n'] == len(B))
    dekat = lambda a, b: abs(a - b) <= 1e-6 * max(1.0, abs(b))
    z1 = O[2] + 30
    h = MI.harapan(B, z1=z1, bh=5, sg=2.5)
    r = pg.evaluate(LAPOR_DH, {'O': O, 'z1': z1})
    bb = {int(k): v for k, v in r['bench'].items()}
    ok_b = set(bb) == set(h['bench']) and all(dekat(bb[k], h['bench'][k]) for k in h['bench'])
    cek('6b RL maks memotong blok induk: volume %.1f m3 (harus %.1f), %d blok (harus %d), per bench %s'
        % (r['vol'], h['vol'], r['nb'], h['nb'], 'cocok' if ok_b else 'BEDA'),
        dekat(r['vol'], h['vol']) and dekat(r['ton'], h['ton']) and r['nb'] == h['nb'] == r['n'] and ok_b,
        '' if ok_b else {'app': dict(sorted(bb.items())), 'harap': dict(sorted(h['bench'].items()))})
    EC, NC = O[0] + 96, O[1] + 96
    poly = [[EC - 50, NC - 70], [EC + 60, NC - 70], [EC + 60, NC + 40], [EC - 50, NC + 40]]
    h = MI.harapan(B, poly=poly, tz=lambda x, y: O[2] + 60 + 0.1 * (x - O[0]), sg=2.5)
    r = pg.evaluate(LAPOR_DH, {'O': O, 'poly': poly, 'tz': True})
    cek('6c permukaan miring + poligon: volume %.1f m3 (harus %.1f), %d blok (harus %d)' % (r['vol'], h['vol'], r['nb'], h['nb']),
        dekat(r['vol'], h['vol']) and dekat(r['ton'], h['ton']) and r['nb'] == h['nb'] == r['n'])


tulis_data()
srv, P = server(HTML)
def kasus_ukuran_csv(pg):
    """Bug (24 Des 2026): ukuran blok CSV tanpa kolom ukuran ditebak dari cuplikan tiap n/50.000 baris. Pada kisi 100 x 100 x 20
    cuplikannya seirama dengan urutan baris: blok 10 m terbaca 40 m di X, sehingga volume dan tonase 4 kali."""
    r = pg.evaluate("""async ()=>{var L=['XC,YC,ZC,AU'],x0=Math.round(offX)+5,y0=Math.round(offY)+5;
      for(var i=0;i<200000;i++)L.push((x0+10*(i%100))+','+(y0+10*(Math.floor(i/100)%100))+','+(205+10*Math.floor(i/10000))+',1');
      var f=new File([L.join('\\n')],'kisi_uji.csv',{type:'text/csv'});bxDlg();await bxDlgFile(f);
      ['bxsx','bxsy','bxsz'].forEach(function(q){var e=document.getElementById(q);e.value='-1';e.dispatchEvent(new Event('change'));});await bxDlgGo();
      var v=function(m){var s=0;for(var i=0;i<m.n;i++)s+=m.sx[i]*m.sy[i]*m.sz[i];return {n:m.n,vol:s,uk:[m.sx[0],m.sy[0],m.sz[0]],warn:m.warn||''};},A=v(BX.m);
      var src=JSON.parse(JSON.stringify(BX.m.src));src.cfg.sxv=40;src.cfg.syv=src.cfg.szv=10;var ff=FP.findFile;FP.findFile=async function(){return {f:f,path:'sumber/kisi_uji.csv'};};
      try{var B=v((await FP.loadSrc(src,{},function(){})).m),C=v((await FP.loadSrc(BX.m.src,{},function(){})).m);}finally{FP.findFile=ff;}return {A:A,B:B,C:C};}""")
    benar = lambda m: m['n'] == 200000 and m['uk'] == [10, 10, 10] and abs(m['vol'] - 2e8) < 1
    cek('7a CSV %d blok tanpa kolom ukuran: ukuran %s (harus 10 x 10 x 10), volume %.0f m3' % (r['A']['n'], r['A']['uk'], r['A']['vol']), benar(r['A']))
    cek('7b folder proyek lama (ukuran tersimpan 40 m): terkoreksi %s dan diberitahukan; tanpa pemberitahuan bila sudah benar' % r['B']['uk'],
        benar(r['B']) and 'dikoreksi' in r['B']['warn'] and 'dikoreksi' not in r['C']['warn'], '' if benar(r['B']) else r['B'])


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
        # 6. blok induk octree dipecah ke sub-blok minimum di Reporting BM (bug 15 Des 2026)
        kasus_blok_induk(pg)
        # 7. ukuran blok CSV tanpa kolom ukuran (bug 24 Des 2026)
        kasus_ukuran_csv(pg)
    except Exception as ex_:
        cek('galat tak terduga: %s' % str(ex_)[:300], False)
    finally:
        ctx.close()
        if ctx2: ctx2.close()
        srv.terminate()

print('\nHASIL: ' + ('SEMUA LULUS' if not gagal else 'GAGAL %d kasus' % len(gagal)))
sys.exit(1 if gagal else 0)
