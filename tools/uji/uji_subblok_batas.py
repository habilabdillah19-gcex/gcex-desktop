# -*- coding: utf-8 -*-
"""Uji P08: sub-blok di batas permukaan (docs/BATAS_PERMUKAAN_SUBBLOK.md butir 4a, 4b, 4c, 4d). Sama untuk GC-Ex Block Model dan
GC-Ex Drill Hole. Pembanding = hitungan kasar per sub-blok (numpy) yang tidak memakai kode aplikasi, lalu Python backend (laporan.run).
Pakai: python tools/uji/uji_subblok_batas.py <index.html> [--waktu]      Data fiktif, dibuat di sini."""
import math, random, shutil, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
import numpy as np
from playwright.sync_api import sync_playwright
AKAR = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(AKAR / 'backend'), str(AKAR / 'uji_emas' / 'permukaan')]
from gcex_backend import laporan
import mdl_tulis
O = np.array([300000.0, 9100000.0, 200.0])
gagal = []


def cek(nama, ok, rinci=''):
    print('  %-6s %s%s' % ('ok' if ok else 'GAGAL', nama, '' if ok or not rinci else '  -> ' + str(rinci)[:300]), flush=True)
    if not ok: gagal.append(nama)


def dekat(a, b, tol=1e-9): return abs(a - b) <= tol * max(1.0, abs(b))


def bidang(nama, z0, bx, by, r=400.0):
    """DTM datar miring (2 segitiga) menutup O ± r: z = z0 + bx (x - Ox) + by (y - Oy). z0 dibuat ganjil di desimal ke-7 supaya
    tidak ada pusat sub-blok yang jatuh TEPAT di permukaan (di situ hasilnya hanya ditentukan pembulatan angka)."""
    V = [[O[0] + a, O[1] + b, z0 + bx * a + by * b] for a, b in ((-r, -r), (r, -r), (r, r), (-r, r))]
    return {'name': nama, 'v': sum(V, []), 't': [0, 1, 2, 0, 2, 3], 'p': (z0, bx, by, r)}


def kasar(M, mins, dtm=(), poly=None, z0=None, z1=None, bh=None, area=None):
    """Tiap sub-blok satu per satu. dtm = [(bidang, 'above' | 'below')]; poly = persegi [x0, x1, y0, y1]."""
    vol, bench, nb = 0.0, {}, 0
    for c, s in zip(M['c'], M['s']):
        n = [max(1, int(math.floor(s[a] / mins[a] + 0.5))) for a in range(3)]
        X, Y, Z = (c[a] - s[a] / 2 + (np.arange(n[a]) + 0.5) * s[a] / n[a] for a in range(3))
        G = np.stack(np.meshgrid(X, Y, Z, indexing='ij'), -1); x, y, z = G[..., 0], G[..., 1], G[..., 2]
        ok = np.ones(x.shape, bool)
        for b, sisi in dtm:
            a, bx, by, r = b['p']; zs = a + bx * (x - O[0]) + by * (y - O[1])
            ok &= (abs(x - O[0]) <= r) & (abs(y - O[1]) <= r) & ((z > zs) if sisi == 'above' else (z < zs))
        for p in (poly, area):
            if p: ok &= (x > p[0]) & (x < p[1]) & (y > p[2]) & (y < p[3])
        if z0 is not None: ok &= z >= z0
        if z1 is not None: ok &= z <= z1
        v = s[0] * s[1] * s[2] / x.size; vol += v * ok.sum(); nb += bool(ok.any())
        if bh:
            k, q = np.unique(np.floor(z[ok] / bh + 1e-9).astype(int), return_counts=True)
            for a, b in zip(k.tolist(), q.tolist()): bench[a] = bench.get(a, 0.0) + v * b
    return {'v': vol, 'nb': nb, 'bench': bench}


def model(blok): return {'c': np.array([b[0] for b in blok], float), 's': np.array([b[1] for b in blok], float)}


def acak(seed, n=70):
    """Blok octree acak: ukuran 8, 4, 2, 1 m (Z separuhnya) di kisi 8 m, tidak saling menindih."""
    r = random.Random(seed); B = []
    for k in r.sample(range(6 * 6 * 4), n):
        i = (k % 6, k // 6 % 6, k // 36); a0 = [O[0] - 24 + 8 * i[0], O[1] - 24 + 8 * i[1], O[2] + 4 * i[2]]; L = r.choice((0, 0, 1, 2, 3)); m = 2 ** L; s = [8 / m, 8 / m, 4 / m]
        for _ in range(1 if L == 0 else 3):
            j = [r.randrange(m) for _ in range(3)]; c = [a0[a] + (j[a] + 0.5) * s[a] for a in range(3)]
            if not any(np.allclose(c, b[0]) for b in B): B.append((c, s))
    return model(B)


PASANG = """(a)=>{var n=a.c.length,F=function(L,k){return Float64Array.from(L.map(function(q){return q[k];}));},m={name:a.nama||'uji_batas',n:n,num:{au:Float32Array.from(a.c.map(function(_,i){return 1+i%3;})),sg:new Float32Array(n).fill(2.5)},cat:{}};
  ['x','y','z'].forEach(function(t,k){m[t]=F(a.c,k);m['s'+t]=Float32Array.from(a.s.map(function(q){return q[k];}));});var E=[1e18,-1e18,1e18,-1e18,1e18,-1e18];for(var i=0;i<n;i++)[m.x[i],m.y[i],m.z[i]].forEach(function(v,k){E[2*k]=Math.min(E[2*k],v);E[2*k+1]=Math.max(E[2*k+1],v);});
  m.ext=E;m.s0=1;m.sizes='-';BX.m=m;BX.ui=bxDefUI(m);if(a.sub){BX.ui.subMode='isi';BX.ui.subMin=a.sub;}BX.ver++;BX.sc={};RP.o=null;RP.res=null;return n;}"""
DTM = "(L)=>{L.forEach(function(q){MD.models.push({name:q.name,jenis:'surf',v:Float64Array.from(q.v),t:Uint32Array.from(q.t),nv:4,nt:2,col:'#888888',op:0.5,vis:false});});return MD.models.length-L.length;}"
LAP = """(a)=>{if(a.poly){var p=a.poly,C=[[p[0],p[2]],[p[1],p[2]],[p[1],p[3]],[p[0],p[3]],[p[0],p[2]]];MD.str.push({name:'uji'+MD.str.length,sn:[1],x:Float64Array.from(C.map(function(q){return q[0]}).concat([NaN])),y:Float64Array.from(C.map(function(q){return q[1]}).concat([NaN])),z:new Float64Array(6)});}
  var o=rpO();Object.assign(o,{gr:'au',atts:['au'],cuts:'0',grp:a.bh?'bench':'none',bh:a.bh||5,bref:0,z0:a.z0==null?'':String(a.z0),z1:a.z1==null?'':String(a.z1),poly:a.poly?'st:'+(MD.str.length-1)+':*':'',polyOut:false,fA:'',dom:'all',surf:'none',frac:'',sfrac:false,show:false,sx:(a.sx||[]).map(function(q){return {k:'wf:'+q[0],side:q[1]};})});
  if('sgMode' in o){o.sgMode='a';o.sgAttr='sg';}else BX.ui.sgCol='sg';RP.res=null;RP.note='';rpRun();if(!RP.res)return {galat:RP.note||'?'};
  var G=RP.res.rows[0].G,r={v:0,t:0,n:0,nb:RP.res.nb,nOut:RP.res.nOut,ms:RP.res.ms,bench:{},ket:''};Object.keys(G).forEach(function(k){r.v+=G[k].v;r.t+=G[k].t;r.n+=G[k].n;r.bench[k]=G[k].v;});
  if(!document.getElementById('rpBody')){var d=document.createElement('div');d.id='rpBody';d.style.display='none';document.body.appendChild(d);}rpPanel();r.ket=document.getElementById('rpBody').textContent;return r;}"""
IMPOR = "async (a)=>{bxDlg();await bxDlgFile(new File([new Uint8Array(a[0])],a[1]));document.querySelectorAll('.dm_at').forEach(function(e){e.checked=true;});await bxDlgGo();RP.o=null;return BX.m.n;}"
INFO = "()=>{if(!window.rpSubInfo){var S=rpSubMin(BX.m);return {s:[S.x,S.y,S.z],k:'',awas:''};}var S=rpSubInfo(BX.m,BX.ui);return {s:[S.x,S.y,S.z],k:S.k,awas:S.awas,hdr:S.hdr,file:S.file};}"


def python(M, mins, dtm=(), poly=None, z0=None, z1=None, bh=None):
    n = len(M['c']); o = {'gr': 'au', 'atts': ['au'], 'cuts': [0], 'grp': 'bench' if bh else 'none', 'bh': bh or 5, 'bref': 0, 'sgCol': 'sg', 'sub': list(mins),
                          'z0': '' if z0 is None else z0, 'z1': '' if z1 is None else z1, 'sx': [{'tin': {'v': b['v'], 't': b['t']}, 'side': s} for b, s in dtm]}
    if poly: o['poly'] = [[[poly[0], poly[2]], [poly[1], poly[2]], [poly[1], poly[3]], [poly[0], poly[3]]]]
    r = laporan.run({'blocks': dict([(t, M['c'][:, k].tolist()) for k, t in enumerate('xyz')] + [('s' + t, M['s'][:, k].tolist()) for k, t in enumerate('xyz')]),
                     'num': {'au': [1 + i % 3 for i in range(n)], 'sg': [2.5] * n}, 'opsi': o})
    G = r['rows'][0]['G']; return {'v': sum(g['v'] for g in G.values()), 't': sum(g['t'] for g in G.values()), 'nb': r['nb'], 'nOut': r['nOut'], 'bench': {k: g['v'] for k, g in G.items()}}


def buka(pw, html):
    T = Path(tempfile.mkdtemp(prefix='uji_batas_')); (T / 'index.html').write_bytes(Path(html).read_bytes())
    lat = AKAR / 'docs' / 'tutorial-gcex' / 'data'
    if lat.is_dir(): shutil.copytree(lat, T / 'data-latihan')
    (T / 'collar.csv').write_text('Hole_ID,Easting,Northing,RL,Total_depth\n' + ''.join('UJI-%d,%d,7080,130,20\n' % (i, 2000 + 40 * i) for i in (1, 2, 3)))
    (T / 'survey.csv').write_text('Hole_ID,Depth,Dip,Azimuth\n' + ''.join('UJI-%d,0,-90,0\n' % i for i in (1, 2, 3)))
    (T / 'assay.csv').write_text('Hole_ID,From,To,Sample_ID,Au\n' + ''.join('UJI-%d,%d,%d,s%d_%d,1.0\n' % (i, k, k + 1, i, k) for i in (1, 2, 3) for k in range(20)))
    port = random.randint(9400, 9899); srv = subprocess.Popen([sys.executable, '-m', 'http.server', str(port), '--bind', '127.0.0.1'], cwd=T, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = 'http://127.0.0.1:%d/index.html' % port
    for _ in range(50):
        try: urllib.request.urlopen(url, timeout=1); break
        except Exception: time.sleep(.2)
    b = pw.chromium.launch(args=['--use-angle=swiftshader', '--enable-unsafe-swiftshader']); pg = b.new_page(viewport={'width': 1400, 'height': 850}); err = []
    pg.on('pageerror', lambda e: err.append(str(e)[:200])); pg.on('dialog', lambda x: x.accept()); pg.goto(url); pg.wait_for_timeout(2500)
    dh = 'Block Model' not in pg.title()     # app/ dan app-dh/ ada di repo yang sama, jadi dikenali dari halamannya
    if dh:
        if pg.query_selector('#fpCard button.sb'): pg.click('#fpCard button.sb'); pg.wait_for_timeout(300)
        for k in ('collar', 'survey', 'assay'):
            pg.locator("input[onchange*=\"slotFile('%s'\"]" % k).first.set_input_files(str(T / (k + '.csv'))); pg.wait_for_timeout(600)
        pg.evaluate("document.getElementById('dsName').value='Uji_batas';try{SA.preview()}catch(e){};SA.go()")
        pg.wait_for_function("document.getElementById('imp').classList.contains('off') && window.collars && collars.length>0 && typeof spAdd==='function' && typeof bxDlgGo==='function'", timeout=120000)
    else:
        pg.wait_for_function("window.DLAT && DLAT.siap", timeout=60000); pg.evaluate("document.getElementById('dlatBtn').click()")
        pg.wait_for_function("window.BX && BX.m && !DLAT.busy && typeof bxDlgGo==='function' && typeof mdImport==='function'", timeout=600000)
    pg.wait_for_timeout(1500)
    return b, pg, srv, err, dh, T


def bandingkan(pg, nama, M, mins, k0, D, **a):
    """aplikasi = hitungan kasar = Python backend (volume, ton, jumlah blok, bench, alasan terbuang)."""
    pg.evaluate(PASANG, {'c': M['c'].tolist(), 's': M['s'].tolist(), 'sub': a.pop('sub', None)})
    h = kasar(M, mins, D, **a); r = pg.evaluate(LAP, dict(a, sx=[[k0[b['name']], s] for b, s in D]))
    if 'galat' in r: return cek(nama, False, r)
    p = python(M, mins, D, **a)
    sama = all(dekat(x['v'], h['v']) and dekat(x['t'], 2.5 * h['v'], 1e-7) and x['nb'] == h['nb'] for x in (r, p)) and r['n'] == h['nb']
    if a.get('bh'): sama = sama and all({int(k) for k in x['bench']} == set(h['bench']) and all(dekat(v, h['bench'][int(k)]) for k, v in x['bench'].items()) for x in (r, p))
    alasan = {k: v for k, v in r['nOut'].items() if v} == {k: v for k, v in p['nOut'].items() if v}
    cek('%s: aplikasi %.3f m3, Python %.3f, kasar %.3f (%d blok)' % (nama, r['v'], p['v'], h['v'], h['nb']), sama and alasan, (r, p, h))


def mdl_uji(T, nama, blok, minimum=(6.0, 6.0, 3.0), L_nol=False, L_blok=0):
    """.mdl fiktif; blok = [(tingkat di atas minimum, i, j, k, au)]. L_nol: tiga int32 di header dikosongkan (header tidak memberi ukuran).
    L_blok = n: tingkat blok pengguna n lebih kasar daripada sub-blok minimum; berkas nyata ada yang memuat 1, 11, 12."""
    f = T / nama; tulis_mdl(f, blok, minimum)
    if L_nol:
        u = bytearray(f.read_bytes()); p = u.index(b'.mdl\0\0') + 6; u[p:p + 12] = bytes(12); f.write_bytes(bytes(u))
    if L_blok:
        u = bytearray(f.read_bytes()); p = u.index(b'.mdl\0\0') + 10; u[p:p + 4] = (int.from_bytes(u[p:p + 4], 'big') - L_blok).to_bytes(4, 'big'); f.write_bytes(bytes(u))
    return [list(f.read_bytes()), nama]


def tulis_mdl(f, blok, minimum):
    a = (O[0] - 96, O[1] - 96, O[2]); B = []
    for t, i, j, k, au in blok:
        s = [m * 2 ** t for m in minimum]
        B.append((*(a[q] + (n + 0.5) * s[q] for q, n in enumerate((i, j, k))), *s, [au, 2.5]))
    mdl_tulis.tulis(str(f), f.stem, a, minimum, tuple(32 * m for m in minimum), [('au', 3, 0.0), ('sg', 2, 2.5)], B)


def main():
    html = sys.argv[1]
    with sync_playwright() as pw:
        b, pg, srv, err, dh, T = buka(pw, html)
        print('  aplikasi:', 'Drill Hole' if dh else 'Block Model', pg.evaluate('window.GCEX_VER'))
        atas, bawah, curam = bidang('uji_atas', 219.1371234, 0.131, -0.057), bidang('uji_bawah', 205.0711234, -0.043, 0.119), bidang('uji_curam', 201.6131234, 0.8137, 0.0971)
        n0 = pg.evaluate(DTM, [atas, bawah, curam]); k0 = {q['name']: n0 + i for i, q in enumerate((atas, bawah, curam))}
        try:
            if '--waktu' in sys.argv: return waktu(pg, k0, atas, bawah)
            # 4b: sub-blok 0,25 m di permukaan miring 39 derajat
            M = model([([O[0] + 4 * i + 2, O[1] + 4 * j + 2, O[2] + 2 + 4 * k], (4, 4, 4)) for i in range(3) for j in range(2) for k in range(2)] + [([O[0] + 20.125, O[1] + .125, O[2] + .125], (.25, .25, .25))])
            bandingkan(pg, '4b sub-blok 0,25 m di permukaan miring', M, (.25, .25, .25), k0, [(curam, 'below')])
            # 4d: 96 x 96 x 48 = 442.368 sub-blok dalam satu blok
            M = model([(O + [0, 0, 12], (48, 48, 24)), (O + [48, 0, 12], (48, 48, 24)), (O + [80.25, .25, .25], (.5, .5, .5))])
            bandingkan(pg, '4d satu blok menjadi 442.368 sub-blok', M, (.5, .5, .5), k0, [(atas, 'below'), (bawah, 'above')], bh=5)
            # campuran acak: DTM, poligon, RL, bench
            for sd in range(3):
                M = acak(sd); a = [dict(), dict(poly=[O[0] - 13.3, O[0] + 9.7, O[1] - 17.1, O[1] + 12.9], z0=202.3, z1=212.7), dict(bh=3, z1=211.3)][sd]
                bandingkan(pg, 'acak %d %s' % (sd, sorted(a)), M, (1, 1, .5), k0, [(atas, 'below'), (bawah, 'above')] if sd != 1 else [(bawah, 'above')], **a)
            # 4a: sumber ukuran minimum. Hanya blok induk 48 x 48 x 24 yang ada; header menyebut 6 x 6 x 3
            induk = [(3, i, j, k, 1.0) for i in range(4) for j in range(4) for k in range(4)]
            Mi = model([((O[0] - 96 + 48 * (i + .5), O[1] - 96 + 48 * (j + .5), O[2] + 24 * (k + .5)), (48, 48, 24)) for _, i, j, k, _ in induk])
            pg.evaluate(IMPOR, mdl_uji(T, 'uji_header.mdl', induk)); I = pg.evaluate(INFO)
            cek('4a header .mdl dipakai dan bedanya ditulis: %s' % I['s'], I['s'] == [6, 6, 3] and I['k'] == 'hdr' and 'PERHATIAN' in I['awas'], I)
            h = kasar(Mi, (6, 6, 3), [(atas, 'below')]); r = pg.evaluate(LAP, {'sx': [[k0['uji_atas'], 'below']]})
            cek('4a volume dengan ukuran header %.1f (harus %.1f), sumber tertulis di laporan' % (r['v'], h['v']), dekat(r['v'], h['v']) and 'header .mdl' in r['ket'], r['ket'])
            pg.evaluate(IMPOR, mdl_uji(T, 'uji_header_dua.mdl', induk, L_blok=1)); I = pg.evaluate(INFO)
            cek('4a header dengan blok pengguna lebih besar daripada sub-blok minimum: %s' % I['s'], I['s'] == [6, 6, 3] and I['k'] == 'hdr', I)
            pg.evaluate(IMPOR, mdl_uji(T, 'uji_header.mdl', induk))
            if pg.evaluate("typeof bxSubSet==='function'"):
                for kode, m, sumber in (("bxSubSet('mode','berkas')", (48, 48, 24), 'blok terkecil di berkas'), ("bxSubSet('mode','isi');bxSubSet(0,'12');bxSubSet(1,'12');bxSubSet(2,'6')", (12, 12, 6), 'isian pemakai'), ("bxSubSet('mode','header')", (6, 6, 3), 'header .mdl')):
                    pg.evaluate("bxPanel();" + kode); h = kasar(Mi, m, [(atas, 'below')]); r = pg.evaluate(LAP, {'sx': [[k0['uji_atas'], 'below']]})
                    cek('4a pilihan pemakai %s: %.1f (harus %.1f)' % (sumber, r['v'], h['v']), dekat(r['v'], h['v']) and sumber in r['ket'] and 'PERHATIAN' not in r['ket'], r)
                cek('4a pilihan ada di panel dan ikut tersimpan', pg.evaluate("!!document.getElementById('bxSub') && JSON.parse(JSON.stringify(BX.ui)).subMode==='header'"))
            else: cek('4a pilihan pemakai', False, 'belum ada')
            # 4a + 4c: header tanpa ukuran, satu induk dipecah di pojok jauh; filter menyisakan blok induk saja
            pecah = [(0, 24 + i, 24 + j, k, 1.0) for i in range(8) for j in range(8) for k in range(8)]
            B = mdl_uji(T, 'uji_tanpa_header.mdl', [q for q in induk if q[1:4] != (3, 3, 0)] + pecah, L_nol=True)
            BACA = """async (a)=>{var f=new File([new Uint8Array(a[0][0])],a[0][1]),H=await SA.mdlHead(f),m;
              if(a[1])m=await SA.mdlRun(f,H,Object.assign({keep:['au','sg'],f32:false},a[2]),null,null,function(){});
              else{var g=a[3],n=g.nx*g.ny;g.z=new Float32Array(n).fill(150);m=await SA.readMDL(f,null,{pit:g,zMax:a[2].hi==null?undefined:a[2].hi});}
              BX.m=m;BX.ui=bxDefUI(m);BX.ver++;BX.sc={};RP.o=null;return {n:m.n,x:Array.from(m.x),y:Array.from(m.y),z:Array.from(m.z),sx:Array.from(m.sx)};}"""
            # area E -96..-50 (tepi kiri): induk ke-1 (E -96..-48) pusatnya di dalam; area E -96..-30: induk ke-2 (E -48..0) pusatnya (-24) di luar
            A = [O[0] - 100, O[0] - 30, O[1] - 100, O[1] - 1]; g = {'x0': A[0], 'y0': A[2], 'c': 1, 'nx': 70, 'ny': 99}
            r = pg.evaluate(BACA, [B, dh, {'x0': A[0], 'x1': A[1], 'y0': A[2], 'y1': A[3], 'lo': None, 'hi': O[2] + 80}, g])
            nx = sorted({round(x - O[0]) for x in r['x']})
            cek('4c blok induk yang pusatnya di luar area tetap dimuat: kolom E %s' % nx, nx == [-72, -24], r['n'])
            I = pg.evaluate(INFO); cek('4a ukuran minimum dari seluruh berkas walau yang termuat hanya induk: %s' % I['s'], I['s'] == [6, 6, 3] and I['k'] == 'file' and set(r['sx']) == {48}, I)
            Ms = model([((x, y, z), (48, 48, 24)) for x, y, z in zip(r['x'], r['y'], r['z'])])
            if dh:
                h = kasar(Ms, (6, 6, 3), [(atas, 'below')], area=A, z1=O[2] + 80); q = pg.evaluate(LAP, {'sx': [[k0['uji_atas'], 'below']]})
                cek('4c laporan dipotong tepat di area muat: %.1f (harus %.1f)' % (q['v'], h['v']), dekat(q['v'], h['v']) and 'area muat' in q['ket'], q['ket'])
            # blok berukuran minimum tetap dinilai dari pusatnya
            B = mdl_uji(T, 'uji_minimum.mdl', pecah); A = [O[0] + 40, O[0] + 64, O[1] + 40, O[1] + 200]; g = {'x0': A[0], 'y0': A[2], 'c': 1, 'nx': 24, 'ny': 160}
            r = pg.evaluate(BACA, [B, dh, {'x0': A[0], 'x1': A[1], 'y0': A[2], 'y1': A[3], 'lo': None, 'hi': None}, g])
            cek('4c blok berukuran minimum tetap menurut pusatnya: E %s' % sorted({round(x - O[0]) for x in r['x']}), {round(x - O[0]) for x in r['x']} == {51, 57, 63}, r['n'])
        finally:
            b.close(); srv.terminate()
    if err: gagal.append('galat halaman: %s' % err[:2])
    print('LULUS' if not gagal else 'GAGAL: %d kasus' % len(gagal)); sys.exit(bool(gagal))


def waktu(pg, k0, atas, bawah):
    """Waktu rpRun pada 1 juta blok (nilai terbaik dari 3). octree: 1/64 blok induk 4x per sumbu."""
    BUAT = """(a)=>{var N=a.N,n=N[0]*N[1]*N[2],m={name:'sejuta',n:n,num:{au:new Float32Array(n),sg:new Float32Array(n).fill(2.5)},cat:{},x:new Float64Array(n),y:new Float64Array(n),z:new Float64Array(n),sx:new Float32Array(n),sy:new Float32Array(n),sz:new Float32Array(n)},q=0;
      for(var i=0;i<N[0];i++)for(var j=0;j<N[1];j++)for(var k=0;k<N[2];k++){var b=a.induk&&(i*7+j*13+k)%20===0?4:1;m.x[q]=a.O[0]-300+6*i+3*b;m.y[q]=a.O[1]-300+6*j+3*b;m.z[q]=a.O[2]-20+k+b/2;m.sx[q]=m.sy[q]=6*b;m.sz[q]=b;m.num.au[q]=q%5;q++;}
      m.ext=[a.O[0]-300,a.O[0]+300,a.O[1]-300,a.O[1]+300,a.O[2]-20,a.O[2]+80];m.s0=6;m.sizes='-';BX.m=m;BX.ui=bxDefUI(m);BX.ver++;BX.sc={};RP.o=null;return n;}"""
    for ket, ind in (('semua berukuran minimum', False), ('5% blok induk', True)):
        n = pg.evaluate(BUAT, {'N': [100, 100, 100], 'O': O.tolist(), 'induk': ind})
        for k2, a in (('2 DTM', dict(sx=[[k0['uji_atas'], 'below'], [k0['uji_bawah'], 'above']])), ('RL + bench', dict(z1=230.2, bh=5))):
            r = [pg.evaluate(LAP, a) for _ in range(3)]; print('  waktu %s, %s, %d blok: %d ms, %.1f m3' % (ket, k2, n, min(q['ms'] for q in r), r[0]['v']))


if __name__ == '__main__': main()
