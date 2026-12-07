# -*- coding: utf-8 -*-
"""Uji regresi GC-Ex Block Model (aturan pemilik 5 Des 2026: satu skrip per aplikasi, dijalankan CI sebelum installer dibangun).

Data sintetis dibuat skrip ini sendiri (model CSV 8 x 6 x 3 blok, 5 x 5 x 2,5 m); tidak ada data nyata.
Viewer (#vsrc) baru aktif sesudah impor, jadi data latihan bawaan aplikasi (fiktif, sudah ada di repo) dimuat dulu.
Kasus:
  1. Aplikasi kosong terbuka tanpa galat halaman, cap versi (GCEX_VER) = package.json; 1b data latihan dimuat tanpa galat.
  2. Impor model CSV sintetis (bearing 90 = tanpa rotasi): jumlah blok & volume total benar.
  3. Impor ulang dengan bearing 120: jumlah blok sama, pusat blok diputar benar, m.rot.b = 120.
  4. Titik-titik sudut kubus 3D jatuh di grid lokal (5 m), tanpa galat.
  5. Simpan project (.dh3d) -> buka di konteks browser BARU (IndexedDB kosong): block model identik
     (jumlah, pusat, ukuran blok, rotasi, kolom kadar) dan jumlah collar data latihan sama.
Pakai : python tools/uji/uji_regresi_bm.py [--html path/ke/index.html]   (keluar 0 bila semua LULUS, 1 bila ada GAGAL)
Tambahkan kasus setiap perbaikan bug / fitur baru Block Model.
"""
import json, math, random, shutil, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
HTML = Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else ROOT / 'app' / 'index.html').resolve()
VER = json.loads((ROOT / 'package.json').read_text(encoding='utf-8'))['version']


def server(src):
    """Server statis di folder sementara: index.html + data latihan bawaan (fiktif, docs/tutorial-gcex/data).
    Symlink folder bila diizinkan; bila ditolak (Windows tanpa hak symlink) folder disalin."""
    d = Path(tempfile.mkdtemp(prefix='uji_bm_')); (d / 'index.html').write_bytes(Path(src).read_bytes())
    data = ROOT / 'docs' / 'tutorial-gcex' / 'data'
    try: (d / 'data-latihan').symlink_to(data, target_is_directory=True)
    except OSError: shutil.copytree(data, d / 'data-latihan')
    port = random.randint(9400, 9799)
    s = subprocess.Popen([sys.executable, '-m', 'http.server', str(port), '--bind', '127.0.0.1'], cwd=str(d),
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = 'http://127.0.0.1:%d/index.html' % port
    for _ in range(75):
        try: urllib.request.urlopen(url, timeout=1); break
        except Exception: time.sleep(0.4)
    return s, url


def muat_latihan(pg):
    """Viewer (#vsrc) baru dievaluasi sesudah impor: muat data latihan bawaan lewat tombol aplikasi."""
    pg.evaluate("document.getElementById('dlatBtn').click()")
    pg.wait_for_function("window.BX && BX.m", timeout=600000); pg.wait_for_function("!DLAT.busy", timeout=600000)
    pg.wait_for_function("typeof bxDlg==='function' && typeof bxDlgGo==='function'", timeout=60000); pg.wait_for_timeout(3000)

gagal = []
def cek(nama, ok, info=''):
    print(('  ok   ' if ok else '  GAGAL ') + nama + ('  ' + str(info) if info else ''))
    if not ok: gagal.append(nama)

NX, NY, NZ, S, SZ, X0, Y0, Z0 = 8, 6, 3, 5.0, 2.5, 504700.0, 9011750.0, 200.0
rows = ['XC,YC,ZC,AU']
for k in range(NZ):
    for j in range(NY):
        for i in range(NX):
            rows.append('%.3f,%.3f,%.3f,%.3f' % (X0 + S / 2 + S * i, Y0 + S / 2 + S * j, Z0 + SZ / 2 + SZ * k, 0.1 * (i + j + k)))
CSV = '\n'.join(rows)
N = NX * NY * NZ

IMPOR = r"""async (a)=>{var csv=a[0],b=a[1],mode=a[2];var f=new File([csv],'regresi_uji.csv',{type:'text/csv'});bxDlg();await bxDlgFile(f);
  var set=function(id,v){var e=document.getElementById(id);e.value=v;e.dispatchEvent(new Event('change'));};
  set('bxsx','-1');set('bxsy','-1');set('bxsz','-1');set('bxrb',String(b));set('bxrm',mode);await bxDlgGo();
  var m=BX.m;return {n:m.n,rot:m.rot||null,x:Array.from(m.x),y:Array.from(m.y),sx:Array.from(m.sx),sy:Array.from(m.sy),sz:Array.from(m.sz)};}"""

SIDIK_BX = """()=>{var m=BX.m,o={};Object.keys(m).sort().forEach(function(k){
  o[k]=JSON.stringify(m[k],function(_,v){if(ArrayBuffer.isView(v))v=Array.from(v);return typeof v==='number'?Math.round(v*1e3)/1e3:v;});});
  o.__collar=collars.length;return o;}"""

with sync_playwright() as pw:
    br = pw.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    srv, P = server(HTML)
    def halaman():
        """Konteks baru (IndexedDB kosong); pemilih berkas sistem dimatikan -> simpan project jadi unduhan biasa."""
        c = br.new_context(viewport={'width': 1500, 'height': 860}, accept_downloads=True)
        c.add_init_script('window.showDirectoryPicker=undefined;window.showSaveFilePicker=undefined;')
        p_ = c.new_page(); e_ = []
        p_.on('dialog', lambda d: d.accept()); p_.on('pageerror', lambda e: e_.append(str(e)[:300]))
        return c, p_, e_
    ctx, pg, err = halaman()
    try:
        pg.goto(P); pg.wait_for_function("window.DLAT && DLAT.siap", timeout=60000); pg.wait_for_timeout(1500)
        # 1. halaman kosong terbuka tanpa galat + cap versi = package.json
        cap = pg.evaluate("window.GCEX_VER || null")
        cek('1 aplikasi kosong terbuka tanpa galat, GCEX_VER=%s (package.json %s)' % (cap, VER), not err and cap == VER, err[:2])
        muat_latihan(pg)
        cek('1b data latihan bawaan dimuat tanpa galat halaman', not err, err[:2])

        # 2. impor tanpa rotasi
        M = pg.evaluate(IMPOR, [CSV, 90.0, 'lokal'])
        vol = sum(M['sx'][q] * M['sy'][q] * M['sz'][q] for q in range(M['n']))
        cek('2 impor CSV sintetis: %d blok (harus %d), volume %.1f m3' % (M['n'], N, vol),
            M['n'] == N and abs(vol - N * S * S * SZ) < 1e-6)

        # 3. impor dengan bearing 120: pusat blok diputar
        M = pg.evaluate(IMPOR, [CSV, 120.0, 'lokal'])
        r = math.radians(120.0); ex = (math.sin(r), math.cos(r)); ey = (-math.cos(r), math.sin(r))
        e = 0.0
        for q in range(N):
            i, j = q % NX, (q // NX) % NY
            dx, dy = S / 2 + S * i, S / 2 + S * j
            wx, wy = X0 + dx * ex[0] + dy * ey[0], Y0 + dx * ex[1] + dy * ey[1]
            e = max(e, abs(M['x'][q] - wx), abs(M['y'][q] - wy))
        b_ok = M['rot'] is not None and abs(M['rot']['b'] - 120) < 1e-9
        cek('3 bearing 120: %d blok, galat pusat maks %.2e m, m.rot.b=%s' % (M['n'], e, M['rot'] and M['rot']['b']),
            M['n'] == N and e < 1e-6 and b_ok)

        # 4. sudut kubus 3D di grid lokal
        V = pg.evaluate("""()=>{var T=[];bxTraces(T,{});var o=[];T.forEach(function(t){if(t.type==='mesh3d')for(var i=0;i<t.x.length;i++)o.push([t.x[i]+offX,t.y[i]+offY]);});return o;}""")
        def lok(p):
            dx, dy = p[0] - X0, p[1] - Y0
            return dx * ex[0] + dy * ex[1], dx * ey[0] + dy * ey[1]
        eg = max((abs(c / S - round(c / S)) * S for p in V for c in lok(p)), default=1.0)
        cek('4 %d titik sudut kubus 3D di grid lokal 5 m (galat maks %.2e m)' % (len(V), eg), len(V) > 0 and eg < 1e-4)

        # 5. simpan project (.dh3d) -> buka di konteks browser baru: block model identik
        A = pg.evaluate(SIDIK_BX)
        with pg.expect_download(timeout=180000) as dl:
            pg.evaluate('SA.downloadProj()')
        f = Path(tempfile.mkdtemp(prefix='uji_bm_prj_')) / 'proyek_uji.dh3d'; dl.value.save_as(str(f))
        ctx2, pg2, err2 = halaman()
        pg2.goto(P); pg2.wait_for_function('window.SA && SA.openProjFile && window.Plotly', timeout=120000); pg2.wait_for_timeout(800)
        pg2.evaluate("(function(){var i=document.createElement('input');i.type='file';i.id='ujiBuka';i.style.display='none';"
                     "i.onchange=function(){SA.openProjFile(i.files[0]);};document.body.appendChild(i);})()")
        pg2.set_input_files('#ujiBuka', str(f))
        pg2.wait_for_function('window.BX && BX.m && BX.m.n > 0', timeout=600000); pg2.wait_for_timeout(2500)
        B = pg2.evaluate(SIDIK_BX)
        beda = [k for k in A if A[k] != B[k]]
        cek('5 simpan (%.1f MB) -> buka di konteks baru: block model identik (%d blok, rot.b=%s)' % (f.stat().st_size / 1e6, json.loads(B['n']), (json.loads(B['rot']) or {}).get('b')),
            not beda and not err2, 'berbeda: %s; galat: %s' % (beda, err2[:2]) if beda or err2 else '')
        ctx2.close()
    except Exception as ex_:
        cek('galat tak terduga: %s' % str(ex_)[:200], False)
    finally:
        srv.terminate(); br.close()

print('\nHASIL: ' + ('SEMUA LULUS' if not gagal else 'GAGAL %d kasus' % len(gagal)))
sys.exit(1 if gagal else 0)
