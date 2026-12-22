"""Uji Block model konseptual (selubung bijih dari sampel bor saja, tanpa wireframe / block model lain) pada Pit Shell Optimization.
Data bor SINTETIS / FIKTIF dibuat uji ini sendiri; hasil dibandingkan dengan IDW hitungan langsung di Python (numpy).
Jalankan: python uji_kbm.py   (butuh: pip install playwright numpy)"""
import os, sys, tempfile
from pathlib import Path
import numpy as np
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


TOPO = 260.0


def kadar(x, y, z):  # lensa fiktif miring
    d = abs((x - 10260) * 0.8 + (z - 200) * 0.45)
    return max(0.02, 3.2 - 0.12 * d) * (1.0 if y < 20330 else 0.6)


def buat(folder):
    rng = np.random.default_rng(11); col = ['HOLEID,EAST,NORTH,RL,DEPTH']; asy = ['HOLEID,FROM,TO,Au']; smp = []
    for n, (x, y) in enumerate((x, y) for x in range(10180, 10341, 40) for y in range(20180, 20381, 40)):
        hid = f'KB{n:03d}'; col.append(f'{hid},{x},{y},{TOPO},80')
        for f in range(80):
            z = TOPO - f - .5; g = round(kadar(x, y, z) + rng.uniform(-.05, .05), 3); asy.append(f'{hid},{f},{f + 1},{g}'); smp.append((x, y, z, g))
    (folder / 'collar.csv').write_text('\n'.join(col)); (folder / 'assay.csv').write_text('\n'.join(asy))
    return np.array(smp)


def idw(S, c, r, k, pw, minS):
    d = np.linalg.norm(S[:, :3] - c, axis=1); m = d < r
    if m.sum() < minS: return np.nan
    dm, gm = d[m], S[m, 3]; o = np.argsort(dm, kind='stable')[:k]; w = 1 / np.maximum(dm[o], 1) ** pw
    return float((w * gm[o]).sum() / w.sum())


with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    folder = Path(tmp); S = buat(folder)
    b = pw.chromium.launch(**KROM); pg = b.new_page(viewport={'width': 1600, 'height': 950}); err = []
    pg.on('pageerror', lambda e: err.append(str(e))); pg.on('dialog', lambda d: d.accept())
    pg.goto(HTML); pg.wait_for_timeout(300)
    pg.select_option('#p_sumber', 'proyek'); pg.wait_for_timeout(100)
    pg.fill('#p_dx', '10'); pg.fill('#p_dy', '10'); pg.fill('#p_dz', '10'); pg.fill('#p_bufferGrid', '30')
    for k in ('collarGC', 'assayGC'): pg.set_input_files('#p_' + k, str(folder / (k[:-2] + '.csv'))); pg.wait_for_timeout(150)
    pg.evaluate("__pso.pilihGrup('Block model konseptual')"); pg.wait_for_timeout(150)
    hasil('parameter KBM tersembunyi saat belum dipakai', 'Cut-off selubung bijih' not in pg.inner_text('#pProp'))
    pg.evaluate("()=>{Object.assign(__pso.nilai,{modeTopo:'datar',rlTopo:260,modePit:'tidak',kolomKadar:'Au',nsub:1,capPersen:100,kbmAktif:'ya',kbmCutoff:0.5,kbmJarak:25,kbmMinSampel:3,kbmK:16,kbmPangkat:2,mode:'ultimate',satHarga:'g',harga:60});__pso.bangunFormulir();}")
    pg.evaluate("__pso.pilihGrup('Block model konseptual')"); pg.wait_for_timeout(150)
    hasil('parameter KBM muncul saat dipakai', 'Cut-off selubung bijih' in pg.inner_text('#pProp') and 'Jarak pengaruh maksimum dari sampel' in pg.inner_text('#pProp'))
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled", timeout=300000)
    log = pg.inner_text('#log')
    hasil('model terbentuk tanpa wireframe / block model apa pun, tanpa galat', not err and 'Galat' not in log and pg.evaluate('!!__pso.model'), f'{err} {pg.inner_text("#status")}')
    d = pg.evaluate("""(()=>{const M=__pso.model;return {nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,x0:M.x0,y0:M.y0,z0:M.z0,dom:M.dom.map(x=>x.nama),f:Array.from(M.dom[0].frac),g:Array.from(M.dom[0].grade)}})()""")
    hasil('satu domain bernama KBM', d['dom'] == ['KBM'], str(d['dom']))
    nx, ny, nz, B = d['nx'], d['ny'], d['nz'], d['dx']
    f = np.array(d['f']).reshape(nz, ny, nx); g = np.array(d['g']).reshape(nz, ny, nx)
    xc = d['x0'] + (np.arange(nx) + .5) * B; yc = d['y0'] + (np.arange(ny) + .5) * B; zc = d['z0'] + (np.arange(nz) + .5) * B
    # bandingkan SEMUA blok dengan IDW Python independen (nsub = 1: subcell = pusat blok)
    maks = 0.0; salah = 0; n_sel = 0; kandidat = 0
    for k in range(nz):
        for j in range(ny):
            for i in range(nx):
                c = np.array([xc[i], yc[j], zc[k]])
                if np.min(np.abs(S[:, :3] - c).max(axis=1)) >= 25: continue
                kandidat += 1; gp = idw(S, c, 25, 16, 2, 3); ada = (gp == gp) and gp >= 0.5
                if ada:
                    n_sel += 1; maks = max(maks, abs(g[k, j, i] - gp))
                    if abs(f[k, j, i] - 1) > 1e-6: salah += 1
                elif f[k, j, i] != 0: salah += 1
    hasil('kadar & selubung tiap blok = IDW Python independen (selisih kadar < 1e-3; fraksi 0 / 1 cocok)', kandidat > 200 and n_sel > 50 and salah == 0 and maks < 1e-3,
          f'{kandidat} kandidat, {n_sel} blok selubung, salah {salah}, selisih maks {maks:.1e}')
    hasil('blok jauh dari sampel (> jarak pengaruh): fraksi 0', (f[(zc[:, None, None] > 300) | (np.zeros(f.shape, bool))] == 0).all() and f.sum() > 0 and f[0, 0, 0] == 0)
    hasil('catatan proses menyebut domain KBM', 'KBM selubung' in log, log[-200:])
    st = pg.evaluate('__pso.hasil.shell.length?__pso.hasil.shell[0].st:null')
    hasil('optimasi pada KBM menghasilkan shell berbijih', st and st['ore'] > 0, st and f"ore {st['ore'] / 1e3:.0f} kt")
    # simpan -> buka proyek
    u = pg.evaluate("(async()=>Array.from(await __pso.tulisProyek()))()")
    pg2 = b.new_page(); pg2.goto(HTML); pg2.wait_for_timeout(300); pg2.evaluate("async a=>{await __pso.bacaProyek(new Uint8Array(a));}", u); pg2.wait_for_timeout(500)
    hasil('proyek tersimpan memuat parameter KBM & model identik', pg2.evaluate("__pso.nilai.kbmAktif==='ya'&&__pso.nilai.kbmCutoff===0.5&&__pso.model.dom[0].nama==='KBM'")
          and pg2.evaluate("Array.from(__pso.model.dom[0].frac).reduce((a,b)=>a+b,0)") == pg.evaluate("Array.from(__pso.model.dom[0].frac).reduce((a,b)=>a+b,0)"))
    # bahasa Inggris
    pg.evaluate("__pso.aturBahasa('en');__pso.pilihGrup('Block model konseptual')"); pg.wait_for_timeout(300); en = pg.inner_text('#pProp')
    hasil('bahasa Inggris: parameter KBM diterjemahkan', 'Ore-envelope cut-off' in en and 'Maximum influence distance from samples' in en and 'Cut-off selubung' not in en)
    hasil('tanpa galat halaman', not err, err)
    b.close()
print('SELESAI:', 'semua lulus' if not gagal else f'{gagal} gagal'); sys.exit(1 if gagal else 0)
