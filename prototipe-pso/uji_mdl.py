"""Uji impor / ekspor block model Surpac .mdl dan 'Lengkapi grid' pada Pit Shell Optimization.
Semua data SINTETIS / FIKTIF dibuat oleh uji ini sendiri (penulis .mdl Python independen dari kode aplikasi).
Jalankan: python uji_mdl.py   (butuh: pip install playwright numpy)"""
import os, struct, sys, tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


def kunci(L, ix, iy, iz):
    """kunci octree Surpac: level L, indeks (ix,iy,iz) pada level itu"""
    dg = ib = lo = 0
    for l in range(1, L + 1):
        b = L - l
        d = (((ix >> b) & 1) << 2) | (((iy >> b) & 1) << 1) | ((iz >> b) & 1)
        if l <= 3: dg |= d << (3 * (l - 1))
        elif l <= 9: ib |= d << (3 * (l - 4))
        else: lo |= d << (3 * (l - 10))
    return ((ib << 14) | (dg << 5) | L) & 0xFFFFFFFF, lo & 0xFFFFFFFF


def tulis_mdl(path, O, bs, N, rec, atr=('au', 'sg')):
    """rec: daftar (level, ix, iy, iz, [nilai atribut]); level L0 = akar (ukuran bs*2^L0)."""
    L0 = max(1, (max(N) - 1).bit_length()); RT = [b * 2 ** L0 for b in bs]
    z = b'\0'
    h = b'### Block Model ###\nVersion 4.0\n' + z + b'fiktif.mdl' + z + z + bytes(12)
    h += b''.join(struct.pack('>d', v) for v in [*O, *RT, *RT]) + struct.pack('>ii', 0, len(atr))
    for a in atr: h += a.encode() + z + struct.pack('>iiid', 0, 2, 2, 0.0) + z
    h += struct.pack('>i', 0)
    out = bytearray(h)
    for L, ix, iy, iz, v in rec:
        hi, lo = kunci(L, ix, iy, iz); out += struct.pack('>II', hi, lo) + b''.join(struct.pack('>d', x) for x in v)
    out += bytes([255, 255, 255, 224, 255, 255, 255, 255]); Path(path).write_bytes(bytes(out)); return L0


def au(x, y, z):  # kadar rekaan: lensa miring
    d = abs((x - 10100) * 0.8 + (z - 120) * 0.35); return round(max(0.0, 3.0 - d * 0.1) + (0.2 if y > 20120 else 0.0), 3)


with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    tmp = Path(tmp)
    O = (10000.0, 20000.0, 100.0); bs = (10.0, 10.0, 10.0); N = (16, 16, 8)
    # ---- model A: blok seragam 10 m (16×16×8), nilai deterministik
    recA = []; vA = {}
    for ix in range(N[0]):
        for iy in range(N[1]):
            for iz in range(N[2]):
                g = au(O[0] + (ix + .5) * 10, O[1] + (iy + .5) * 10, O[2] + (iz + .5) * 10); vA[(ix, iy, iz)] = g
                recA.append((4, ix, iy, iz, [g, 2.5 + 0.1 * (g > 1)]))
    fa = tmp / 'model_fiktif_A.mdl'; tulis_mdl(fa, O, bs, N, recA)
    # ---- model B: sub-blok. Blok induk 10 m; sel (ix 0..7, iy 0..7, iz 0..3) dipecah 2×2×2 menjadi 5 m
    recB = []; vB = {}
    for ix in range(N[0]):
        for iy in range(N[1]):
            for iz in range(N[2]):
                if ix < 8 and iy < 8 and iz < 4:
                    for a in range(2):
                        for b in range(2):
                            for c in range(2):
                                g = round(1.0 + 0.5 * a + 0.25 * b + 0.125 * c, 3); recB.append((5, ix * 2 + a, iy * 2 + b, iz * 2 + c, [g, 2.6]))
                    vB[(ix, iy, iz)] = round(1.0 + 0.25 + 0.125 + 0.0625, 3)  # rata-rata 8 sub-blok (sama volume) = 1.4375
                else:
                    g = 0.3; recB.append((4, ix, iy, iz, [g, 2.6])); vB[(ix, iy, iz)] = g
    fb = tmp / 'model_fiktif_B_subblok.mdl'; tulis_mdl(fb, O, bs, N, recB)

    b = pw.chromium.launch(**KROM); ctx = b.new_context(viewport={'width': 1500, 'height': 900}); err = []
    def halaman():
        p = ctx.new_page(); p.on('pageerror', lambda e: err.append(str(e)))
        p.on('console', lambda m: err.append(m.text) if m.type == 'error' and 'Failed to load resource' not in m.text else None)
        p.on('dialog', lambda d: d.accept()); p.goto(HTML); p.wait_for_timeout(500); return p

    def pasang(pg, berkas, **par):
        pg.evaluate("""p=>{Object.assign(__pso.nilai,{sumber:'csv',modeTopo:'puncak',modePit:'tidak',namaProyek:'Uji MDL Fiktif'},p);__pso.bangunFormulir();}""", par)
        with pg.expect_file_chooser() as fc:
            pg.locator('input[type=file][accept*=".mdl"]').first.evaluate('e=>e.click()')
        fc.value.set_files(str(berkas)); pg.wait_for_function("__pso.berkas.csvBM&&__pso.berkas.csvBM.teks", timeout=60000); pg.wait_for_timeout(200)

    pg = halaman()
    # ---- 1. impor .mdl seragam
    pasang(pg, fa)
    pet = pg.evaluate('__pso.nilai.peta'); kol = pg.evaluate("__pso.berkas.csvBM.teks.split('\\n')[0]")
    hasil('impor .mdl: berkas diubah menjadi tabel x,y,z + atribut; nama berkas asli dipertahankan',
          kol == 'x,y,z,au,sg' and pg.evaluate('__pso.berkas.csvBM.nama') == 'model_fiktif_A.mdl' and pet.get('kadar') == '3' and pet.get('dens') == '4', f'{kol} {pet}')
    M = pg.evaluate("(async()=>{const M=await __pso.mdl.model();return {nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,x0:M.x0,y0:M.y0,z0:M.z0,g:Array.from(M.grade)};})()")
    ok = M['nx'] == 16 and M['ny'] == 16 and M['nz'] == 8 and M['dx'] == 10 and (M['x0'], M['y0'], M['z0']) == (10000, 20000, 100)
    sal = max(abs(M['g'][i + 16 * (j + 16 * k)] - vA[(i, j, k)]) for i in range(16) for j in range(16) for k in range(8)) if ok else 9
    hasil('model dari .mdl: grid 16×16×8 blok 10 m, origin benar, kadar tiap blok = nilai file (selisih < 1e-4)', ok and sal < 1e-4, f'{M["nx"]}×{M["ny"]}×{M["nz"]} selisih {sal:.1e}')

    # ---- 2. sub-blok diseragamkan
    pg2 = halaman(); pasang(pg2, fb)
    M2 = pg2.evaluate("(async()=>{const M=await __pso.mdl.model();return {nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,g:Array.from(M.grade)};})()")
    ok2 = (M2['nx'], M2['ny'], M2['nz']) == (16, 16, 8)
    s2 = max(abs(M2['g'][i + 16 * (j + 16 * k)] - vB[(i, j, k)]) for i in range(16) for j in range(16) for k in range(8)) if ok2 else 9
    hasil('sub-blok 5 m diseragamkan ke blok dominan 10 m dengan rata-rata berbobot volume', ok2 and s2 < 1e-3, f'selisih {s2:.1e}')
    log = pg2.inner_text('#log'); hasil('catatan proses menyebut sub-blok diseragamkan', 'sub-blok diseragamkan' in log, log[-160:])

    # ---- 3. Lengkapi grid
    pg3 = halaman(); pasang(pg3, fa, lengkapi='ya', lengkapiBuffer=50, lengkapiBawah=2, lengkapiAtas=1)
    M3 = pg3.evaluate("(async()=>{const M=await __pso.mdl.model();return {nx:M.nx,ny:M.ny,nz:M.nz,x0:M.x0,y0:M.y0,z0:M.z0,g:Array.from(M.grade)};})()")
    hasil('Lengkapi grid: diperluas 5 blok tiap sisi horizontal, 2 ke bawah, 1 ke atas (26×26×11)', (M3['nx'], M3['ny'], M3['nz']) == (26, 26, 11) and (M3['x0'], M3['y0'], M3['z0']) == (9950, 19950, 80), str(M3)[:120])
    g3 = M3['g']; nx3 = 26
    dalam = max(abs(g3[(i + 5) + nx3 * ((j + 5) + nx3 * (k + 2))] - vA[(i, j, k)]) for i in range(16) for j in range(16) for k in range(8))
    luar = max(g3[q] for q in range(len(g3)) if not (5 <= q % nx3 < 21 and 5 <= (q // nx3) % nx3 < 21 and 2 <= q // (nx3 * nx3) < 10))
    hasil('Lengkapi grid: nilai di dalam data tidak berubah; blok baru berkadar 0 (limbah)', dalam < 1e-4 and luar == 0, f'dalam {dalam:.1e}, luar {luar}')
    pg3.evaluate("__pso.wilayah={x1:9900,x2:10400,y1:19900,y2:20100}"); pg3.evaluate('__pso.modelKotor()')
    M3b = pg3.evaluate("(async()=>{const M=await __pso.mdl.model();return [M.nx,M.ny,M.x0];})()")
    hasil('Lengkapi grid: wilayah di luar data ikut tercakup (+ buffer 50 m)', M3b[0] >= 51 and M3b[2] <= 9850, str(M3b))

    # ---- 3b. manfaat Lengkapi grid: dinding pit tidak lagi terpotong tepi model (tonase shell lebih besar, ore tidak berkurang)
    tot = {}
    for nm, kv in (('tidak', {}), ('ya', dict(lengkapi='ya', lengkapiBuffer=100, lengkapiBawah=0))):
        pgx = halaman(); pasang(pgx, fa, **kv)
        pgx.evaluate("Object.assign(__pso.nilai,{mode:'ultimate',satHarga:'g',harga:60,sudut:45,srMaks:1000});__pso.bangunFormulir()")
        pgx.evaluate("(async()=>{await __pso.jalankan();})()"); pgx.wait_for_function('__pso.hasil&&__pso.hasil.shell.length>0', timeout=120000)
        tot[nm] = pgx.evaluate("(()=>{const t=__pso.hasil.shell[__pso.hasil.shell.length-1].st;return [t.tot,t.ore];})()"); pgx.close()
    hasil('Lengkapi grid: shell tidak terpotong tepi model (tonase total lebih besar, ore tidak berkurang)',
          tot['ya'][0] > tot['tidak'][0] * 1.05 and tot['ya'][1] >= tot['tidak'][1] - 1, f"tanpa {tot['tidak']}, dengan {tot['ya']}")

    # ---- 4. ekspor .mdl: dibaca ulang oleh pembaca aplikasi dan oleh pembaca Python backend GC-Ex
    pg5 = halaman(); pasang(pg5, fa)
    pg5.evaluate("Object.assign(__pso.nilai,{mode:'nested',satHarga:'g',harga:60,sudut:45,srMaks:1000});__pso.bangunFormulir()")
    pg5.evaluate("(async()=>{await __pso.jalankan();})()"); pg5.wait_for_function('__pso.hasil&&__pso.hasil.shell.length>0', timeout=120000)
    dat = pg5.evaluate("(async()=>{const r=__pso.mdl.bangun();const u=new Uint8Array(await r.blob.arrayBuffer());return {a:Array.from(u),n:r.n,atr:r.atribut};})()")
    ex = tmp / 'ekspor.mdl'; ex.write_bytes(bytes(dat['a']))
    hasil('ekspor .mdl: atribut kadar, dens, shell, pilih', dat['atr'] == ['kadar', 'dens', 'shell', 'pilih'], str(dat['atr']))
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'backend'))
    try:
        from gcex_backend import mdl_io
        H = mdl_io.read_header(ex)
        nm = [a['name'] for a in H.get('attrs', H.get('stored', []))] if isinstance(H, dict) else []
        hasil('ekspor .mdl terbaca pembaca Python GC-Ex (header sah, atribut sama)', nm[:4] == ['kadar', 'dens', 'shell', 'pilih'], f'{nm}')
    except Exception as e:
        hasil('ekspor .mdl terbaca pembaca Python GC-Ex', False, repr(e))
    # baca ulang dengan pembaca aplikasi (MDLSA) dan bandingkan dengan model + shell
    rd = pg5.evaluate("""async(a)=>{const f=new File([new Uint8Array(a)],'x.mdl');const m=await __pso.mdl.pembaca.readMDL(f,null,{});const M=__pso.model,H=__pso.hasil,C=M.nx*M.ny;
      let maks=0,salShell=0,n=m.n;for(let t=0;t<n;t++){const i=Math.floor((m.x[t]-M.x0)/M.dx),j=Math.floor((m.y[t]-M.y0)/M.dy),k=Math.floor((m.z[t]-M.z0)/M.dz),q=i+M.nx*j+C*k;
        maks=Math.max(maks,Math.abs(m.num.kadar[t]-M.grade[q])); let f1=0;for(let x=0;x<H.shell.length;x++) if(H.shell[x].mask[q]){f1=x+1;break;} if(f1!==m.num.shell[t]) salShell++;}
      return {n,maks,salShell,attrs:Object.keys(m.num)};}""", dat['a'])
    hasil('ekspor .mdl dibaca ulang: jumlah blok, kadar, dan nomor shell identik dengan model', rd['n'] == dat['n'] and rd['maks'] < 1e-4 and rd['salShell'] == 0, str(rd))

    # ---- 5. simpan → buka proyek: model dari .mdl identik
    u = pg5.evaluate("(async()=>Array.from(await __pso.tulisProyek()))()"); prj = tmp / 'p.owproj'; prj.write_bytes(bytes(u))
    pg6 = halaman(); pg6.evaluate("async a=>{await __pso.bacaProyek(new Uint8Array(a));}", u); pg6.wait_for_timeout(500)
    ok6 = pg6.evaluate("__pso.berkas.csvBM&&__pso.berkas.csvBM.nama")
    hasil('proyek tersimpan memuat model dari .mdl (nama asli, tabel CSV di dalam proyek)', ok6 == 'model_fiktif_A.mdl' and pg6.evaluate("__pso.berkas.csvBM.teks.startsWith('x,y,z,au,sg')"), str(ok6))

    # ---- 6. antarmuka
    pg7 = halaman(); pg7.evaluate("Object.assign(__pso.nilai,{sumber:'csv',lengkapi:'tidak'});__pso.bangunFormulir();__pso.pilihGrup('Block model (CSV / .mdl)');")  # isian Lengkapi grid di grup Block model (CSV / .mdl) sejak 0.1.14
    ada = lambda: pg7.evaluate("[...document.querySelectorAll('#panelProp label,#panelProp .baris,.pgrup,[id^=p_]')].some(e=>/Perluasan horizontal/.test(e.textContent))")
    teks = pg7.evaluate("document.body.innerText")
    t0 = '.mdl' in teks and 'Perluasan horizontal' not in teks
    pg7.evaluate("__pso.nilai.lengkapi='ya';__pso.bangunFormulir();")
    t1 = 'Perluasan horizontal' in pg7.evaluate("document.body.innerText")
    hasil('form: sumber menyebut .mdl; "Perluasan horizontal" muncul hanya bila Lengkapi grid = Ya', t0 and t1, f'{t0} {t1}')
    pg7.evaluate("__pso.aturBahasa('en')")
    hasil('tanpa galat halaman', not err, '; '.join(err[:3]))
    b.close()
print('SELESAI:', 'semua lulus' if not gagal else f'{gagal} gagal'); sys.exit(1 if gagal else 0)
