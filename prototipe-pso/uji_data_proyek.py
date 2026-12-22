"""Uji impor data proyek prototipe Pit Shell Optimization (data FIKTIF dibuat skrip ini di folder sementara).
Bor GC/EXP (collar, survey, assay CSV), wireframe GC & EXP (STR + DTM ASCII Surpac), surface topo & pit (STR + DTM),
poligon wilayah (STR). Hasil dibandingkan dengan perhitungan langsung di Python.
Jalankan: python uji_data_proyek.py   (butuh: pip install playwright numpy)"""
import os, sys, tempfile
from pathlib import Path
import numpy as np
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()  # PSO_HTML: uji app-pso/index.html
NL = '\r\n'
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


def tulis_str_dtm(folder, nama, P, T):
    s = f'{nama},11-Dec-26,,uji fiktif{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}'
    s += ''.join(f'1,{y:.3f},{x:.3f},{z:.3f},{NL}' for x, y, z in P)
    s += f'0, 0.000, 0.000, 0.000,{NL}0, 0.000, 0.000, 0.000, END{NL}'
    d = f'{nama}.str,{NL}0, 0.000, 0.000, 0.000, END{NL}OBJECT, 1, {NL}TRISOLATION, 1, {NL}'
    d += ''.join(f'{i}, {a + 1}, {b + 1}, {c + 1}, 0, 0, 0,{NL}' for i, (a, b, c) in enumerate(T, 1)) + f'END{NL}'
    (folder / f'{nama}.str').write_bytes(s.encode())
    (folder / f'{nama}.dtm').write_bytes(d.encode())
    return [str(folder / f'{nama}.str'), str(folder / f'{nama}.dtm')]


# lempeng miring: jurus utara, dip 60 ke timur
S_ = np.array([0, 1, 0.]); D_ = np.array([.5, 0, -np.sqrt(3) / 2]); N_ = np.array([np.sqrt(3) / 2, 0, .5])


def lempeng(c, es, ed, en):
    P = [c + a * es * S_ + b * ed * D_ + g * en * N_ for g in (-1, 1) for b in (-1, 1) for a in (-1, 1)]
    T = [(0, 2, 1), (1, 2, 3), (4, 5, 6), (5, 7, 6), (0, 1, 4), (1, 5, 4), (2, 6, 3), (3, 6, 7), (0, 4, 2), (2, 4, 6), (1, 3, 5), (3, 7, 5)]
    return P, T


def di_lempeng(p, c, es, ed, en):
    q = p - c
    return (abs(q @ S_) <= es) & (abs(q @ D_) <= ed) & (abs(q @ N_) <= en)


GC = (np.array([10250., 20250., 180.]), 80, 60, 10)
EX = (np.array([10250., 20250., 180.]) + 40 * D_, 120, 120, 15)
topo = lambda x, y: 260 + 0.02 * (x - 10000)
pit_f = lambda x, y: min(topo(x, y), 200 + max(0, np.hypot(x - 10250, y - 20250) - 30))


def grid_surface(f):
    xs = np.arange(9800, 10801, 50.); ys = np.arange(19800, 20801, 50.)
    P = [(x, y, f(x, y)) for y in ys for x in xs]; n = len(xs); T = []
    for j in range(len(ys) - 1):
        for i in range(n - 1):
            a = j * n + i; T += [(a, a + 1, a + n + 1), (a, a + n + 1, a + n)]
    return P, T


def buat_data(folder):
    rng = np.random.default_rng(3)
    berkas = {}
    berkas['wfGC'] = tulis_str_dtm(folder, 'wf_gc', *lempeng(*GC))
    berkas['wfEXP'] = tulis_str_dtm(folder, 'wf_exp', *lempeng(*EX))
    berkas['dtmTopo'] = tulis_str_dtm(folder, 'topo_uji', *grid_surface(topo))
    berkas['dtmPit'] = tulis_str_dtm(folder, 'pit_uji', *grid_surface(pit_f))
    w = f'wilayah,11-Dec-26,,{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}'
    for x, y in [(10150, 20100), (10400, 20100), (10400, 20400), (10150, 20400), (10150, 20100)]:
        w += f'1,{y:.3f},{x:.3f},0.000,{NL}'
    w += f'0, 0.000, 0.000, 0.000,{NL}0, 0.000, 0.000, 0.000, END{NL}'
    (folder / 'wilayah.str').write_bytes(w.encode()); berkas['strWilayah'] = [str(folder / 'wilayah.str')]
    semua = []
    for set_, lubang in [('GC', [(x, y, 0, -90, 80) for x in range(10180, 10341, 10) for y in range(20180, 20321, 10)]),
                         ('EXP', [(x, y, 270, -60, 250) for x in range(10300, 10451, 30) for y in range(20125, 20386, 30)])]:
        col = ['HOLEID,EAST,NORTH,RL,DEPTH']; sv = ['HOLEID,DEPTH,AZIMUTH,DIP']; asy = ['HOLEID,FROM,TO,Au']
        for n, (x, y, az, dp, dep) in enumerate(lubang):
            hid = f'{set_}{n:04d}'; z = topo(x, y)
            col.append(f'{hid},{x},{y},{z:.3f},{dep}'); sv += [f'{hid},0,{az},{dp}', f'{hid},{dep},{az},{dp}']
            a, d = np.radians(az), np.radians(dp); v = np.array([np.sin(a) * np.cos(d), np.cos(a) * np.cos(d), np.sin(d)])
            for f in range(0, dep):
                p = np.array([x, y, z]) + v * (f + .5)
                g = (3 + rng.uniform(-.5, .5)) if di_lempeng(p, *GC) else (1.5 + rng.uniform(-.3, .3)) if di_lempeng(p, *EX) else .05
                asy.append(f'{hid},{f},{f + 1},{g:.3f}'); semua.append((*p, g))
        for nm, rows in [('collar', col), ('survey', sv), ('assay', asy)]:
            (folder / f'{nm}_{set_}.csv').write_text('\n'.join(rows)); berkas[f'{nm}{set_}'] = [str(folder / f'{nm}_{set_}.csv')]
    return berkas, np.array(semua)


with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    folder = Path(tmp); berkas, smp = buat_data(folder)
    P = smp[:, :3]; in_gc = di_lempeng(P.T.T, *GC); in_ex = di_lempeng(P.T.T, *EX)
    b = pw.chromium.launch(**KROM); pg = b.new_page(viewport={'width': 1600, 'height': 950})
    err = []; pg.on('pageerror', lambda e: err.append(str(e)))
    pg.goto(HTML); pg.wait_for_timeout(300)
    pg.select_option('#p_sumber', 'proyek'); pg.wait_for_timeout(100)
    pg.fill('#p_dx', '5'); pg.fill('#p_dy', '5'); pg.fill('#p_dz', '5'); pg.fill('#p_bufferGrid', '40')
    for k in ['collarGC', 'surveyGC', 'assayGC', 'collarEXP', 'surveyEXP', 'assayEXP', 'wfGC', 'wfEXP', 'dtmTopo']:
        pg.set_input_files('#p_' + k, berkas[k]); pg.wait_for_timeout(150)
    pg.evaluate("()=>{__pso.nilai.modePit='dtm';__pso.bangunFormulir();}"); pg.wait_for_timeout(100); pg.set_input_files('#p_dtmPit', berkas['dtmPit']); pg.wait_for_timeout(150)
    pg.evaluate("()=>{__pso.nilai.mode='ultimate';__pso.bangunFormulir();}")
    pg.evaluate("__pso.aturBahasa('en');__pso.pilihGrup('Data bor & wireframe')"); pg.wait_for_timeout(200)
    tp = pg.inner_text('#pProp')
    hasil('EN: keterangan berkas termuat diterjemahkan (Loaded:, bukan Termuat:)', 'Loaded: ' in tp and 'Termuat' not in tp, [l for l in tp.splitlines() if 'muat' in l.lower() or 'Loaded' in l][:2])
    pg.evaluate("__pso.aturBahasa('id')"); pg.wait_for_timeout(200)
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled", timeout=300000)
    print(pg.inner_text('#status'))
    log = pg.inner_text('#log'); print('\n'.join(l for l in log.splitlines() if 'GC' in l or 'EXP' in l or 'Grid' in l))
    hasil('model proyek terbentuk tanpa galat', not err and 'Galat' not in log, err)
    n_gc = pg.evaluate("(()=>{const m=document.querySelector('#log').textContent.match(/GC wf_gc: .*?, (\\d+) sampel/);return m?+m[1]:-1})()")
    n_ex = pg.evaluate("(()=>{const m=document.querySelector('#log').textContent.match(/EXP wf_exp: .*?, (\\d+) sampel/);return m?+m[1]:-1})()")
    hasil('sampel di dalam wireframe GC = hitungan Python', n_gc == int(in_gc.sum()), f'{n_gc} vs {int(in_gc.sum())}')
    hasil('sampel di dalam wireframe EXP = hitungan Python', n_ex == int(in_ex.sum()), f'{n_ex} vs {int(in_ex.sum())}')
    d = pg.evaluate("""(()=>{const M=__pso.model;return {nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,x0:M.x0,y0:M.y0,z0:M.z0,
        f:Array.from(M.dom[0].frac),g:Array.from(M.dom[0].grade),f2:Array.from(M.dom[1].frac),topo:Array.from(M.topo),pit:Array.from(M.pit),nd:M.dom.length}})()""")
    nx, ny, nz, B = d['nx'], d['ny'], d['nz'], d['dx']
    f = np.array(d['f']).reshape(nz, ny, nx); g = np.array(d['g']).reshape(nz, ny, nx); f2 = np.array(d['f2']).reshape(nz, ny, nx)
    xc = d['x0'] + (np.arange(nx) + .5) * B; yc = d['y0'] + (np.arange(ny) + .5) * B; zc = d['z0'] + (np.arange(nz) + .5) * B
    Z, Y, X = np.meshgrid(zc, yc, xc, indexing='ij'); C3 = np.stack([X, Y, Z], -1)
    hasil('dua domain (GC, EXP)', d['nd'] == 2)
    vol_gc = 8 * GC[1] * GC[2] * GC[3]; vol_bm = f.sum() * B ** 3
    hasil('volume ore GC = volume wireframe (< 3 %)', abs(vol_bm - vol_gc) / vol_gc < .03, f'{vol_bm:.0f} vs {vol_gc:.0f} m3')
    dalam = di_lempeng(C3, GC[0], GC[1] - 5, GC[2] - 5, GC[3] - 5); luar = ~di_lempeng(C3, GC[0], GC[1] + 5, GC[2] + 5, GC[3] + 5)
    # blok yang tiap subcell-nya punya >= 2 sampel GC dalam radius (radius 25 dikurangi setengah diagonal blok 4,33 m)
    sg = smp[in_gc, :3]; cb = C3[dalam]
    cukup = np.array([(np.linalg.norm(sg - c, axis=1) < 25 - 4.34).sum() >= 2 for c in cb])
    fd = f[dalam]
    hasil('blok dalam GC dengan sampel cukup: fraksi 1', np.allclose(fd[cukup], 1), f'min {fd[cukup].min():.3f}, {int(cukup.sum())} dari {int(dalam.sum())} blok')
    hasil('blok jauh di luar GC: fraksi 0', (f[luar] == 0).all())
    hasil('kadar GC 2,5-3,5 (sampel 3 ± 0,5)', (g[dalam] > 2.5).all() and (g[dalam] < 3.5).all(), f'{g[dalam].min():.2f}-{g[dalam].max():.2f}')
    vol_ex = 8 * EX[1] * EX[2] * EX[3]; vb2 = f2.sum() * B ** 3
    hasil('volume EXP terestimasi <= volume wireframe', vb2 <= vol_ex * 1.03, f'{vb2:.0f} vs {vol_ex:.0f} m3 (bagian tanpa sampel tidak terestimasi)')
    tp = np.array(d['topo']).reshape(ny, nx); XX, YY = np.meshgrid(xc, yc)
    hasil('raster topo = permukaan analitik', np.allclose(tp, topo(XX, YY), atol=1e-6))
    pt = np.array(d['pit']).reshape(ny, nx)
    # interpolasi linear pada segitiga grid 50 m yang sama: (a, a+1, a+n+1) dan (a, a+n+1, a+n)
    def lin(x, y, fz):
        xa = 9800 + np.floor((x - 9800) / 50) * 50; ya = 19800 + np.floor((y - 19800) / 50) * 50; u = (x - xa) / 50; v = (y - ya) / 50
        z00, z10, z11, z01 = fz(xa, ya), fz(xa + 50, ya), fz(xa + 50, ya + 50), fz(xa, ya + 50)
        return np.where(u >= v, z00 + u * (z10 - z00) + v * (z11 - z10), z00 + v * (z01 - z00) + u * (z11 - z01))
    pitv = np.vectorize(pit_f); ref = np.minimum(lin(XX, YY, pitv), topo(XX, YY))
    hasil('raster pit = interpolasi segitiga DTM, dan tidak di atas topo', np.allclose(pt, ref, atol=1e-6) and (pt <= tp + 1e-9).all(), f'selisih maks {np.abs(pt - ref).max():.2e} m')
    ns = pg.evaluate('__pso.hasil.shell.length'); st = pg.evaluate('__pso.hasil.shell.length?__pso.hasil.shell[0].st:null')
    hasil('optimasi menghasilkan shell', ns == 1 and st and st['ore'] > 0, st and f"ore {st['ore'] / 1e3:.0f} kt, SR {st['sr']:.2f} bcm/t")
    # aturan gabung domain: prioritas GC tidak boleh menaikkan nilai dibanding maks
    # lapisan Wireframe di 3D (HTML 0.1.11, setara native): rusuk unik segitiga wireframe GC + EXP, bisa dimatikan
    def rusuk_dtm(f):
        e = set()
        for l in Path(f).read_text().splitlines():
            r = [c.strip() for c in l.split(',')]
            if len(r) >= 4 and all(c.isdigit() for c in r[:4]):
                a, b, c = int(r[1]), int(r[2]), int(r[3]); e |= {(min(a, b), max(a, b)), (min(b, c), max(b, c)), (min(a, c), max(a, c))}
        return len(e)
    harus_wf = rusuk_dtm(berkas['wfGC'][1]) + rusuk_dtm(berkas['wfEXP'][1])
    pg.evaluate('__pso.aturVp("3d")'); pg.wait_for_timeout(400)
    w3 = pg.evaluate('__pso.v3.status.wf||0')
    cek_px = "()=>{const c=document.querySelector('#c3d'),t=document.createElement('canvas');t.width=c.width;t.height=c.height;const g=t.getContext('2d');g.drawImage(c,0,0);const d=g.getImageData(0,0,t.width,t.height).data;let h=0;for(let i=0;i<d.length;i+=4)h=(h*31+d[i]+d[i+1]*7+d[i+2]*13)%1000000007;return h;}"
    h1 = pg.evaluate(cek_px); ada_cek = pg.locator('#l3d_wf').count() == 1
    if ada_cek: pg.uncheck('#l3d_wf'); pg.wait_for_timeout(200)
    h2 = pg.evaluate(cek_px)
    if ada_cek: pg.check('#l3d_wf')
    hasil('3D: rusuk wireframe GC + EXP tampil (= rusuk unik DTM) dan bisa dimatikan', w3 == harus_wf and harus_wf > 0 and ada_cek and h1 != h2, f'{w3} vs {harus_wf}, kotak {ada_cek}')
    pg.evaluate('__pso.aturVp("peta")')
    pg.evaluate("()=>{__pso.nilai.gabungDomain='prioritas';}")
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled", timeout=300000)
    st2 = pg.evaluate('__pso.hasil.shell[0].st')
    hasil('prioritas GC <= nilai terbesar', st2['nilai'] <= st['nilai'] + 1, f"{st2['nilai'] / 1e6:.2f} vs {st['nilai'] / 1e6:.2f} juta USD")
    # wilayah poligon STR
    pg.set_input_files('#p_strWilayah', berkas['strWilayah']); pg.wait_for_timeout(300)
    w = pg.evaluate("(()=>{const m=window.__psoMaskWilayah?null:0;return document.querySelector('#log').textContent.includes('Wilayah dari wilayah.str')})()")
    hasil('poligon wilayah STR termuat', w)
    pg.screenshot(path=str(Path(tempfile.gettempdir()) / 'pso_proyek.png')) if os.environ.get('PSO_GAMBAR') else None
    hasil('tanpa galat halaman', not err, err)
    b.close()
sys.exit(1 if gagal else 0)
