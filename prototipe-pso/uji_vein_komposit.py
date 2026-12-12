"""Uji komposit sampel dan domain vein konseptual prototipe Pit Shell Optimization (data FIKTIF dibuat skrip ini).
Vein tegak berjurus utara di x = 10300, tebal sebenarnya 2 m, kadar 5; dibor miring (az 90, dip -60) tanpa wireframe.
Garis koridor sengaja digeser 5 m ke barat (x = 10295): trace harus kembali ke x = 10300.
Jalankan: python uji_vein_komposit.py   (butuh: pip install playwright numpy)"""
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


def tulis_str(path, nama, titik):
    s = f'{nama},11-Dec-26,,uji fiktif{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}'
    s += ''.join(f'1,{y:.3f},{x:.3f},{z:.3f},{NL}' for x, y, z in titik)
    s += f'0, 0.000, 0.000, 0.000,{NL}0, 0.000, 0.000, 0.000, END{NL}'
    path.write_bytes(s.encode())


def topo_dtm(folder):
    xs = np.arange(10000, 10601, 100.); ys = np.arange(19900, 20501, 100.); n = len(xs)
    P = [(x, y, 250.) for y in ys for x in xs]; T = []
    for j in range(len(ys) - 1):
        for i in range(n - 1):
            a = j * n + i; T += [(a, a + 1, a + n + 1), (a, a + n + 1, a + n)]
    tulis_str(folder / 'topo.str', 'topo', P)
    d = f'topo.str,{NL}0, 0.000, 0.000, 0.000, END{NL}OBJECT, 1, {NL}TRISOLATION, 1, {NL}'
    d += ''.join(f'{i}, {a + 1}, {b + 1}, {c + 1}, 0, 0, 0,{NL}' for i, (a, b, c) in enumerate(T, 1)) + f'END{NL}'
    (folder / 'topo.dtm').write_bytes(d.encode())
    return [str(folder / 'topo.str'), str(folder / 'topo.dtm')]


def buat_data(folder):
    col = ['HOLEID,EAST,NORTH,RL,DEPTH']; sv = ['HOLEID,DEPTH,AZIMUTH,DIP']; asy = ['HOLEID,FROM,TO,Au']
    v = np.array([np.cos(np.radians(60)), 0, -np.sin(np.radians(60))])  # az 90 dip -60
    n = 0
    for y in range(20050, 20351, 25):
        for zt in (210, 170):  # dua level tembus
            # collar di topo 250 sehingga tembus vein x=10300 pada z=zt
            t = (250 - zt) / np.sin(np.radians(60)); x0 = 10300 - t * v[0]
            hid = f'V{n:03d}'; n += 1; dep = int(t + 30)
            col.append(f'{hid},{x0:.3f},{y},250,{dep}'); sv += [f'{hid},0,90,-60', f'{hid},{dep},90,-60']
            for f in range(dep):
                if 37 <= f < 40 and n % 5 == 0:
                    continue  # celah assay (bukan nol)
                xm = x0 + (f + .5) * v[0]
                g = 5.0 if abs(xm - 10300) < 1 else 0.05
                asy.append(f'{hid},{f},{f + 1},{g:.3f}')
    for nm, rows in [('collar', col), ('survey', sv), ('assay', asy)]:
        (folder / f'{nm}_EXP.csv').write_text('\n'.join(rows))
    tulis_str(folder / 'koridor.str', 'koridor', [(10295, 19990, 0), (10295, 20410, 0)])
    return n


with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    folder = Path(tmp); nlubang = buat_data(folder); topo = topo_dtm(folder)
    b = pw.chromium.launch(**KROM); pg = b.new_page(viewport={'width': 1600, 'height': 950})
    err = []; pg.on('pageerror', lambda e: err.append(str(e)))
    pg.goto(HTML); pg.wait_for_timeout(300)

    # ---- unit: komposit panjang tetap
    k = pg.evaluate("""komposit([{a:0,b:1,g:1},{a:1,b:2,g:3},{a:3,b:4,g:5},{a:4,b:4.5,g:7}],2,0.5)""")
    exp = [(0, 2, 2.0, 2.0), (2, 4, 5.0, 1.0)]  # sisa 4-4,5 (0,5 m < 50 % x 2 m) dibuang
    hasil('komposit: kadar tertimbang panjang, celah tidak dihitung nol',
          len(k) == 2 and all(abs(a['a'] - e[0]) < 1e-9 and abs(a['b'] - e[1]) < 1e-9 and abs(a['g'] - e[2]) < 1e-9 and abs(a['L'] - e[3]) < 1e-9 for a, e in zip(k, exp)), k)
    k2 = pg.evaluate("""komposit([{a:0,b:1,g:1},{a:1,b:2,g:3},{a:3,b:4,g:5},{a:4,b:4.5,g:7}],2,0.6)""")
    hasil('komposit: sisa < panjang tersampel minimum dibuang', len(k2) == 1, k2)
    ic = pg.evaluate("""intercept([{a:0,b:1,g:0.1},{a:1,b:2,g:4},{a:2,b:3,g:6},{a:3,b:4,g:0.1},{a:5,b:6,g:2},{a:7,b:8,g:2}],0.5)""")
    hasil('intercept: rangkaian bersambung >= cut-off', len(ic) == 3 and abs(ic[0]['g'] - 5) < 1e-9 and ic[0]['L'] == 2, ic)

    # ---- ujung ke ujung
    pg.select_option('#p_sumber', 'proyek'); pg.wait_for_timeout(100)
    pg.fill('#p_dx', '5'); pg.fill('#p_dy', '5'); pg.fill('#p_dz', '5'); pg.fill('#p_bufferGrid', '20')
    for kk in ['collar', 'survey', 'assay']:
        pg.set_input_files(f'#p_{kk}EXP', str(folder / f'{kk}_EXP.csv')); pg.wait_for_timeout(150)
    pg.set_input_files('#p_dtmTopo', topo); pg.wait_for_timeout(150)
    pg.evaluate("()=>{__pso.nilai.komposit='panjang';__pso.nilai.panjangKomposit=2;__pso.nilai.veinAktif='ya';__pso.nilai.mode='ultimate';__pso.bangunFormulir();}")
    pg.wait_for_timeout(100)
    pg.set_input_files('#p_strKoridor', str(folder / 'koridor.str')); pg.wait_for_timeout(200)
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled", timeout=300000)
    log = pg.inner_text('#log'); print('\n'.join(l for l in log.splitlines() if 'Vein' in l or 'komposit' in l or 'Galat' in l))
    hasil('model vein terbentuk tanpa galat', not err and 'Galat' not in log, err)
    hasil('log komposit 2 m', 'komposit 2 m' in log)
    d = pg.evaluate("""(()=>{const M=__pso.model,v=M.dom.find(d=>d.nama==='Vein');return v&&{nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,x0:M.x0,y0:M.y0,z0:M.z0,
        f:Array.from(v.frac),g:Array.from(v.grade),nd:M.dom.length}})()""")
    hasil('domain Vein ada', bool(d) and d['nd'] == 1)
    nx, ny, nz, B = d['nx'], d['ny'], d['nz'], d['dx']
    f = np.array(d['f']).reshape(nz, ny, nx); g = np.array(d['g']).reshape(nz, ny, nx)
    xc = d['x0'] + (np.arange(nx) + .5) * B
    kol = np.where(f.sum(axis=(0, 1)) > 0)[0]
    hasil('trace vein kembali ke x = 10300 (koridor digeser 5 m)', len(kol) and all(abs(xc[i] - 10300) <= B for i in kol), f'kolom x {sorted(set(xc[kol].round(1)))}')
    isi = f > 0
    # tebal sebenarnya 2 m < MMW 2,5 m -> fraksi 2,5/5 = 0,5; kadar 5*2/2,5 = 4
    hasil('fraksi blok = MMW / ukuran blok (0,5)', isi.any() and np.allclose(f[isi], .5, atol=.02), f'{f[isi].min():.3f}-{f[isi].max():.3f}, {int(isi.sum())} blok')
    hasil('kadar terdilusi ke MMW (4,0)', isi.any() and np.allclose(g[isi], 4.0, atol=.05), f'{g[isi].min():.3f}-{g[isi].max():.3f}')
    st = pg.evaluate('__pso.hasil.shell.length?__pso.hasil.shell[0].st:null')
    hasil('optimasi dengan domain vein menghasilkan shell', bool(st) and st['ore'] > 0, st and f"ore {st['ore'] / 1e3:.1f} kt")
    hasil('tanpa galat halaman', not err, err)
    b.close()
sys.exit(1 if gagal else 0)
