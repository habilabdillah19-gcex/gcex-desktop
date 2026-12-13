"""Uji viewport 3D Pit Shell Optimization (WebGL 2): lapisan, jumlah blok ore, kamera orbit / zoom / pandangan awal,
eksagerasi, pilihan shell, pit eksisting & wilayah, latar, bahasa Inggris. Model sintetis (fiktif).
Jalankan: python uji_3d.py   (butuh: pip install playwright)"""
import os, re, sys
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


# hitung piksel dari kanvas WebGL (preserveDrawingBuffer) di halaman
PIKSEL = """()=>{const c=document.querySelector('#c3d'),t=document.createElement('canvas');t.width=c.width;t.height=c.height;
  const g=t.getContext('2d');g.drawImage(c,0,0);const d=g.getImageData(0,0,t.width,t.height).data;let kuning=0,isi=0,h=0;
  const b0=[d[0],d[1],d[2]];
  for(let i=0;i<d.length;i+=4){const r=d[i],gg=d[i+1],b=d[i+2]; if(Math.abs(r-b0[0])+Math.abs(gg-b0[1])+Math.abs(b-b0[2])>30) isi++;
    if(r>150&&gg>110&&b<70) kuning++; h=(h*31+r+gg*7+b*13)%1000000007;}
  return {kuning,isi,n:d.length/4,h,sudut:b0};}"""
# jumlah blok ore yang seharusnya tampil (dihitung terpisah dari kode 3D)
HARUS = """(mode)=>{const M=__pso.model,H=__pso.hasil,C=M.nx*M.ny,co=H.cutoff,s=H.shell[H.shell.length-1];let n=0;
  for(let k=0;k<M.nz;k++){const z=M.z0+(k+.5)*M.dz;for(let c=0;c<C;c++){const q=c+C*k,g=M.grade[q];
    if(g>=co&&g>0&&z<=M.topo[c]&&!(M.pit&&z>M.pit[c])&&(mode==='semua'||s.mask[q])) n++;}}return n;}"""
ST = '__pso.v3.status'

with sync_playwright() as pw:
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1500, 'height': 900})
    err = []
    pg.on('pageerror', lambda e: err.append(str(e)))
    pg.on('console', lambda m: err.append(m.text) if m.type == 'error' and 'Failed to load resource' not in m.text else None)
    pg.goto(HTML); pg.wait_for_timeout(500)
    hasil('tab & menu Tampilan 3D ada', pg.locator('#tabVp button[data-vp="3d"]').count() == 1 and pg.locator('#menubar li[data-vp="3d"]').count() == 1)
    pg.keyboard.press('Control+6'); pg.wait_for_timeout(300)
    hasil('Ctrl+6 membuka Tampilan 3D; sebelum model ada pesan', pg.evaluate("document.querySelector('#vpIsi').dataset.tampil") == '3d'
          and pg.is_visible('#c3d') and pg.evaluate(ST)['webgl'], pg.evaluate(ST))
    pg.evaluate("Object.assign(__pso.nilai,{mode:'bersarang',sumber:'sintetis'});__pso.bangunFormulir();__pso.jalankan()")
    pg.wait_for_function('__pso.hasil&&__pso.hasil.shell.length', timeout=180000); pg.wait_for_timeout(400)
    st = pg.evaluate(ST); M = pg.evaluate('({nx:__pso.model.nx,ny:__pso.model.ny})')
    penuh = 2 * (M['nx'] - 1) * (M['ny'] - 1)
    hasil('pesan disembunyikan setelah model terbentuk', not pg.is_visible('#pesan3d'))
    hasil('topografi dilubangi di area shell, permukaan shell terbentuk', 0 < st['topoTri'] < penuh and st['shellTri'] > 100, st)
    harus = pg.evaluate(HARUS, 'shell')
    hasil('jumlah blok ore di dalam shell = hitungan terpisah', st['blok'] == harus and harus > 0, f"{st['blok']} vs {harus}")
    px = pg.evaluate(PIKSEL)
    hasil('gambar 3D berisi shell (kuning) & objek', px['kuning'] > 2000 and px['isi'] > 0.05 * px['n'], px)
    # kamera
    box = pg.locator('#c3d').bounding_box(); cx, cy = box['x'] + box['width'] / 2, box['y'] + box['height'] / 2
    pg.mouse.move(cx, cy); pg.mouse.down(); pg.mouse.move(cx + 160, cy - 60, steps=6); pg.mouse.up(); pg.wait_for_timeout(100)
    st2 = pg.evaluate(ST); px2 = pg.evaluate(PIKSEL)
    hasil('seret kiri memutar kamera (yaw & pitch berubah, gambar berubah)', abs(st2['yaw'] - st['yaw']) > 0.5 and st2['pitch'] != st['pitch'] and px2['h'] != px['h'],
          f"yaw {st['yaw']:.2f}->{st2['yaw']:.2f}")
    t0 = pg.evaluate('({...__pso.v3.kamera})')
    pg.mouse.move(cx, cy); pg.mouse.down(button='right'); pg.mouse.move(cx + 80, cy + 40, steps=4); pg.mouse.up(button='right')
    t1 = pg.evaluate('({...__pso.v3.kamera})')
    hasil('seret kanan menggeser target', abs(t1['tx'] - t0['tx']) + abs(t1['tz'] - t0['tz']) > 0.01 and abs(t1['ty'] - t0['ty']) > 0.01 and t1['yaw'] == t0['yaw'])
    pg.mouse.move(cx, cy); pg.mouse.wheel(0, -400); pg.wait_for_timeout(100)
    hasil('roda tetikus zoom (jarak mengecil)', pg.evaluate(ST)['jarak'] < st2['jarak'] * 0.8, pg.evaluate(ST)['jarak'])
    pg.mouse.dblclick(cx, cy); pg.wait_for_timeout(100)
    k = pg.evaluate('({...__pso.v3.kamera})')
    hasil('klik ganda = pandangan awal', abs(k['yaw'] + 0.65) < 1e-9 and abs(k['jarak'] - 1.75) < 1e-9 and k['tx'] == 0 and pg.evaluate(PIKSEL)['h'] == px['h'], k)
    # lapisan
    pg.uncheck('#l3d_shell'); pg.wait_for_timeout(100); pk = pg.evaluate(PIKSEL); s3 = pg.evaluate(ST)
    hasil('lapisan Shell dimatikan: tidak ada kuning, topografi utuh', pk['kuning'] < 50 and s3['topoTri'] == penuh, f"kuning {pk['kuning']}, topo {s3['topoTri']}")
    pg.check('#l3d_shell')
    pg.select_option('#blok3d', 'tidak'); pg.wait_for_timeout(100)
    nol = pg.evaluate(ST)['blok']
    pg.select_option('#blok3d', 'semua'); pg.wait_for_timeout(100)
    semua = pg.evaluate(ST)['blok']
    hasil('pilihan blok ore: Sembunyikan = 0, Semua = semua blok ≥ cut-off di bawah topografi', nol == 0 and semua == pg.evaluate(HARUS, 'semua') and semua > harus, f'{nol}, {semua}')
    pg.select_option('#blok3d', 'shell')
    pg.fill('#vex3d', '2'); pg.dispatch_event('#vex3d', 'change'); pg.wait_for_timeout(100)
    hasil('eksagerasi vertikal 2×', pg.evaluate(ST)['vex'] == 2 and pg.evaluate(PIKSEL)['h'] != px['h'])
    pg.fill('#vex3d', '1'); pg.dispatch_event('#vex3d', 'change')
    besar = pg.evaluate(ST)['shellTri']
    pg.click('#pProp .tab[data-tab=data]'); pg.click('#tShell tbody tr >> nth=0'); pg.wait_for_timeout(200)
    hasil('memilih shell lain di tabel memperbarui 3D', pg.evaluate(ST)['shellTri'] < besar and 'RF 0.5' in pg.inner_text('#info3d'), pg.inner_text('#info3d'))
    # latar
    pg.evaluate("__pso.aturLatar('putih')"); pg.wait_for_timeout(150)
    putih = pg.evaluate(PIKSEL)['sudut']
    pg.evaluate("__pso.aturLatar('hitam')"); pg.wait_for_timeout(150)
    hasil('latar grafik putih / hitam berlaku di 3D', putih == [255, 255, 255] and pg.evaluate(PIKSEL)['sudut'] == [0, 0, 0], putih)
    # pushback dengan pit eksisting sintetis + wilayah
    pg.evaluate("""Object.assign(__pso.nilai,{mode:'pushback',modePit:'sintetis',lebarLantai:30,srMaks:12});__pso.wilayah={x1:10200,x2:10450,y1:20150,y2:20350};
      __pso.bangunFormulir();__pso.modelKotor();__pso.jalankan()""")
    pg.wait_for_function("__pso.hasil&&__pso.hasil.param&&__pso.hasil.param.mode==='pushback'&&!document.querySelector('#bJalan').disabled", timeout=240000)
    pg.evaluate('__pso.aturVp("3d")'); pg.wait_for_timeout(300); s4 = pg.evaluate(ST)
    hasil('pushback: pit eksisting & garis wilayah tampil', s4['pitTri'] > 0 and s4['garis'] > 12, s4)
    # bahasa Inggris
    pg.evaluate("__pso.aturBahasa('en')"); pg.wait_for_timeout(150)
    teks = pg.inner_text('#vp3d .alat') + ' ' + pg.inner_text('#vp3d .legenda') + ' ' + pg.inner_text('#tabVp')
    hasil('EN: kendali 3D berbahasa Inggris', '3D view' in teks and 'Existing pit' in teks and 'Ore blocks' in teks and 'ore blocks' in pg.inner_text('#info3d')
          and not re.search(r'\b(Topografi|Sembunyikan|Seret|blok ore|Pandangan)\b', teks), teks[:160])
    pg.evaluate("__pso.aturBahasa('id')")
    hasil('tanpa galat halaman', not err, '; '.join(err[:3]))
    b.close()

print('SELESAI:', 'semua lulus' if not gagal else f'{gagal} gagal')
sys.exit(1 if gagal else 0)
