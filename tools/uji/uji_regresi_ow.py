# -*- coding: utf-8 -*-
"""Uji regresi Ore Works (pemilik 5 Des 2026: tes otomatis di repo + dijalankan CI, build berhenti bila gagal).

Kasus (data sintetis dibuat di folder sementara; tidak ada data nyata):
  1. Aplikasi kosong terbuka tanpa galat.
  2. Impor 2 kampanye lewat form asli (GC kolom Au + Eksplorasi kolom Auppm dengan baris assay kosong).
  3. Simpan -> buka project, Filter kadar Auppm: data identik, tanpa galat            (bug 0.36.1 'Auppm').
  4. Drape collar ke topografi: RL = topo, jejak ikut, assay tetap, Kembalikan persis   (fitur 0.36.2).
  5. Label 3D di balik / di bawah topografi tersembunyi, di permukaan tampil             (fitur 0.36.3).
  6. Layout peta: jejak bor tebal + warna kadar, opsi tersedia, ukuran kertas tetap      (fitur 0.36.4).
     Kasus 5 juga: topografi opasitas < 100 % tidak menutup label                         (fitur 0.36.6).
  7. Ukuran font 90 % + legenda 3D di pojok kiri-atas: halaman tidak membeku             (bug 0.38-0.40.1.3 "Not Responding").
  8. Tema GC-Ex native bawaan, tema tersimpan tetap dipakai, warna penampang tidak dibalik (0.40.5).
  9. Layar mulai: tampil saat project kosong, impor lewat tombolnya, lalu hilang; ikut bahasa (0.40.5).
  10. Tampilan ringkas: pita kadar di toolbar, kelompok kosong satu baris, status tanpa isian kosong, penampang tanpa data, tanpa garis tebal di sisi kiri kartu (0.40.6).
  11. Bahasa Inggris: semua teks, petunjuk, dialog project dan kanvas bebas kata Indonesia; kompas N / E / S / W (0.40.6).
  12. Kadar negatif di atas kadar terkecil kolomnya (-1, -2 di kolom Au berisi 0,01) = kode tanpa assay, bukan batas
      deteksi 1 g/t; -0,005 dan -1 di kolom Cu_ppm berisi >= 3 tetap nilai DL                    (bug 0.40.6).
      Pilihan impor "Separuh batas deteksi": nilai di bawah deteksi dibaca 1/2 DL            (fitur 0.40.7).
  13. Desurvey minimum curvature (bawaan dialog impor): titik akhir lubang = rumus baku yang dihitung terpisah;
      pilihan Tangent memberi hasil cara lama                                                    (fitur 0.40.7).
  14. Komposit: Ekspor XYZ memberi titik tengah tiap komposit di lintasan lubang (E, N, RL)      (fitur 0.40.7).
  15. Kadar utama mengikuti data: assay tanpa kolom emas (Ni, Fe) dipetakan sendiri dengan Ni sebagai kadar utama,
      dan label memakai "Ni (%)" / "%·m", bukan "Au (g/t)"; data emas tetap "Au (g/t)"         (fitur 0.40.7).

Pakai : python tools/uji/uji_regresi_ow.py [--html path/ke/index.html]
Perlu : playwright + chromium (python -m playwright install chromium).
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL.
Tambahkan kasus baru di sini setiap ada perbaikan bug Ore Works.
"""
import asyncio, csv, json, math, os, pathlib, random, sys, tempfile, time, traceback
from playwright.async_api import async_playwright
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kata_indonesia import indonesia

REPO = pathlib.Path(__file__).resolve().parents[2]
HTML = pathlib.Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else REPO / 'app-ow' / 'index.html').resolve()
ARGS = ['--use-gl=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
TMP = pathlib.Path(tempfile.mkdtemp(prefix='uji_ow_'))

GALAT = "()=>[...document.querySelectorAll('*')].filter(e=>e.children.length===0&&/^Galat:/.test(e.textContent)).map(e=>e.textContent.slice(0,200))"


# ---------- data sintetis ----------
def tulis(nama, baris):
    p = TMP / nama
    with open(p, 'w', newline='', encoding='utf-8') as f:
        csv.writer(f).writerows(baris)
    return str(p)


def data_kampanye():
    """GC: 8 lubang, Au. EKS: 6 lubang x 40 interval, header Auppm/Agppm, sebagian baris kosong (pemicu bug 0.36.1)."""
    rnd = random.Random(7)
    gc_c, gc_s, gc_a = [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth']], [['Hole_ID', 'Depth', 'Azimuth', 'Dip']], [['Hole_ID', 'From', 'To', 'Au', 'Ag']]
    for i in range(8):
        h = f'GC_{i:02d}'
        gc_c.append([h, 1000 + i * 12, 2000 + (i % 3) * 10, 250, 30]); gc_s += [[h, 0, 90, -60], [h, 30, 90, -60]]
        gc_a += [[h, k, k + 1, f'{rnd.random() * 3:.2f}', f'{rnd.random() * 9:.1f}'] for k in range(30)]
    ek_c, ek_s, ek_a = [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth']], [['Hole_ID', 'Depth', 'Azimuth', 'Dip']], [['Hole_ID', 'From', 'To', 'Auppm', 'Agppm']]
    for i in range(6):
        h = f'EKS_{i:02d}'
        ek_c.append([h, 1010 + i * 15, 2060, 255, 40]); ek_s += [[h, 0, 0, -90], [h, 40, 0, -90]]
        for k in range(40):
            kosong = k < 10 or k % 3 == 0
            ek_a.append([h, k, k + 1, '' if kosong else f'{rnd.random() * 4:.2f}', '' if kosong else f'{rnd.random() * 5:.1f}'])
    return ({'collar': tulis('gc_collar.csv', gc_c), 'survey': tulis('gc_survey.csv', gc_s), 'assay': tulis('gc_assay.csv', gc_a)},
            {'collar': tulis('ek_collar.csv', ek_c), 'survey': tulis('ek_survey.csv', ek_s), 'assay': tulis('ek_assay.csv', ek_a)})


TZ_BIDANG = lambda e, n: 100 + 0.05 * (e - 1000) + 0.02 * (n - 2000)
DRAPE = [('T1', 1100, 2100, 5, -90), ('T2', 1200, 2150, -3, -90), ('T3', 1300, 2200, 0.5, -90), ('T4', 1800, 2900, 4, -90), ('T5', 1150, 2300, 6, -60)]


def data_drape():
    c, s, a = [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth']], [['Hole_ID', 'Depth', 'Azimuth', 'Dip']], [['Hole_ID', 'From', 'To', 'Au', 'Cu']]
    for h, e, n, d, dip in DRAPE:
        c.append([h, e, n, f'{TZ_BIDANG(e, n) + d:.3f}', 40]); s += [[h, 0, 45, dip], [h, 40, 45, dip]]
        a += [[h, k, k + 2, f'{(k % 7) * 0.3:.2f}', k * 10] for k in range(0, 40, 2)]
    return {'collar': tulis('dr_collar.csv', c), 'survey': tulis('dr_survey.csv', s), 'assay': tulis('dr_assay.csv', a)}


TZ_BUKIT = lambda e, n: 100 + 40 * math.exp(-((e - 1200) ** 2 + (n - 2200) ** 2) / (2 * 80 ** 2))


def data_bukit():
    c, s, a = [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth']], [['Hole_ID', 'Depth', 'Azimuth', 'Dip']], [['Hole_ID', 'From', 'To', 'Au']]
    for h, e, n in [('DEPAN', 1200, 2000), ('BELAKANG', 1200, 2400)]:
        c.append([h, e, n, f'{TZ_BUKIT(e, n):.3f}', 30]); s += [[h, 0, 0, -90], [h, 30, 0, -90]]
        a += [[h, k, k + 1, 2.5] for k in range(30)]
    return {'collar': tulis('bk_collar.csv', c), 'survey': tulis('bk_survey.csv', s), 'assay': tulis('bk_assay.csv', a)}


# ---------- bantu ----------
async def buka(ctx):
    pg = await ctx.new_page(); er = []
    pg.on('pageerror', lambda e: er.append(str(e)[:300]))
    pg.on('dialog', lambda d: asyncio.ensure_future(d.accept()))
    await pg.goto(HTML.as_uri())
    await pg.wait_for_function("()=>typeof DS!=='undefined'&&typeof holesBuild==='function'&&!!document.getElementById('dsgo')", timeout=120000)
    await pg.wait_for_timeout(1500)
    return pg, er


async def impor(pg, files, nama):
    n0 = await pg.evaluate('()=>DS.length')
    for k, p in files.items():
        await pg.set_input_files('#dsf-' + k, p); await pg.wait_for_timeout(300)
    await pg.evaluate('n=>{document.getElementById("dsn").value=n;document.getElementById("dsgo").click()}', nama)
    await pg.wait_for_function('n=>DS.length>n', arg=n0, timeout=60000)
    await pg.wait_for_timeout(800)


async def simpan_buka(pg, nama):
    async with pg.expect_download(timeout=120000) as dl:
        await pg.evaluate("()=>document.getElementById('pjs').click()")
    d = await dl.value; fp = str(TMP / nama); await d.save_as(fp)
    await pg.evaluate('()=>{window.__dsLama=DS[0];}')
    await pg.set_input_files('#pjo', fp)
    await pg.wait_for_function('()=>DS.length&&DS[0]!==window.__dsLama', timeout=120000)
    await pg.wait_for_timeout(2500)


async def galat(pg, er):
    return er + await pg.evaluate(GALAT)


# ---------- kasus ----------
async def k1_kosong(ctx):
    pg, er = await buka(ctx); await pg.wait_for_timeout(2000)
    g = await galat(pg, er); await pg.close()
    return not g, {'galat': g}


SIG = '''()=>{let n=0,k=0,s=0,noV=0;for(const d of DS)for(const T of [d.ael,d.geo])for(const id in T||{})for(const q of T[id]){n++;if(!q.v){noV++;continue;}
 for(const c in q.v){k++;const x=+q.v[c];if(isFinite(x))s+=x;}}return {ds:DS.map(d=>d.nm),n,k,s:+s.toFixed(4),noV};}'''


async def k2_k3_kampanye(ctx, GC, EK):
    pg, er = await buka(ctx); hasil = {}
    await impor(pg, GC, 'GC'); await impor(pg, EK, 'Eksplorasi')
    st = await pg.evaluate("()=>({ds:DS.map(d=>[d.nm,d.on,Object.keys(d.ael||{}).length]),acols:DS[1].acols})")
    ok2 = len(st['ds']) == 2 and all(d[1] for d in st['ds']) and st['ds'][1][2] == 6 and 'Auppm' in (st['acols'] or [])
    hasil['k2'] = (ok2 and not await galat(pg, er), {'dataset': st['ds'], 'kolom_eks': st['acols']})
    s0 = await pg.evaluate(SIG)
    await simpan_buka(pg, 'uji_kampanye.owproj')
    s1 = await pg.evaluate(SIG)
    cek = await pg.evaluate('''()=>{gfOpts();const s=document.getElementById('gfe');const v=[...s.options].map(o=>o.value).find(x=>/Auppm/.test(x));
      if(!v)return {hb:'opsi Auppm tidak ada'};s.value=v;try{holesBuild();return {hb:'ok',opsi:v};}catch(e){return {hb:e.message};}}''')
    await pg.wait_for_timeout(1500)
    g = await galat(pg, er)
    ok3 = s0 == s1 and s1['noV'] == 0 and cek['hb'] == 'ok' and not g
    hasil['k3'] = (ok3, {'sebelum': s0, 'sesudah': s1, 'filter': cek, 'galat': g[:3]})
    await pg.close()
    return hasil


ST_DRAPE = '''()=>{const d=DS[0],o={};for(const h of d.holes){const c=hCol(h),z=topoZ(c[0],c[1]);o[h.id]={rl:+c[2].toFixed(3),dz:isFinite(z)?+(c[2]-z).toFixed(3):null,
 bot:+(h.p[h.p.length-1]/10+O[2]).toFixed(3),hdz:h.dz||0};}o._ael=JSON.stringify(d.ael);return o}'''


async def k4_drape(ctx, DR):
    pg, er = await buka(ctx)
    await pg.evaluate('''()=>{const L=[];for(let n=1950;n<=2450;n+=10){const l=[];for(let e=950;e<=1450;e+=10)l.push([e,n,100+0.05*(e-1000)+0.02*(n-2000)]);L.push(l);}
      sfAdd({nm:'Topo uji',kind:'topo',L});if(window.sfList)sfList();}''')
    await impor(pg, DR, 'Uji drape')
    if not await pg.evaluate("()=>typeof owDrapeCollar==='function'"):
        await pg.close(); return False, {'alasan': 'fitur drape tidak ada'}
    s0 = await pg.evaluate(ST_DRAPE)
    await pg.evaluate("()=>{owDrapeCollar(DS[0]);document.getElementById('dcok').click()}"); await pg.wait_for_timeout(800)
    s1 = await pg.evaluate(ST_DRAPE)
    harap = {'T1': -5, 'T2': 3, 'T3': 0, 'T4': 0, 'T5': -6}  # T3 di bawah ambang 1 m, T4 di luar topografi
    gs = {h: round(s1[h]['rl'] - s0[h]['rl'], 2) for h in harap}
    jejak = all(abs((s1[h]['bot'] - s0[h]['bot']) - (s1[h]['rl'] - s0[h]['rl'])) < 0.01 for h in harap)
    rl_topo = all(abs(s1[h]['dz']) < 0.01 for h in ('T1', 'T2', 'T5'))
    await pg.evaluate("()=>document.getElementById('dcx').click()")
    await simpan_buka(pg, 'uji_drape.owproj')
    s2 = await pg.evaluate(ST_DRAPE)
    tahan = all(json.dumps(s2[h]) == json.dumps(s1[h]) for h in harap)
    await pg.evaluate("()=>{window.confirm=()=>true;owDrapeCollar(DS[0]);document.getElementById('dcbalik').click();document.getElementById('dcx').click();}")
    await pg.wait_for_timeout(800)
    s3 = await pg.evaluate(ST_DRAPE)
    balik = all(s3[h]['rl'] == s0[h]['rl'] and s3[h]['bot'] == s0[h]['bot'] and not s3[h]['hdz'] for h in harap)
    g = await galat(pg, er)
    ok = gs == harap and jejak and rl_topo and s0['_ael'] == s1['_ael'] and tahan and balik and not g
    await pg.close()
    return ok, {'geser': gs, 'jejak_ikut': jejak, 'rl_eq_topo': rl_topo, 'assay_tetap': s0['_ael'] == s1['_ael'], 'simpan_buka': tahan, 'kembalikan': balik, 'galat': g[:3]}


async def k5_label(ctx, BK):
    pg, er = await buka(ctx)
    await pg.evaluate('''()=>{const L=[];for(let n=1950;n<=2450;n+=5){const l=[];for(let e=950;e<=1450;e+=5)l.push([e,n,100+40*Math.exp(-((e-1200)**2+(n-2200)**2)/(2*80*80))]);L.push(l);}
      const s=sfAdd({nm:'Bukit',kind:'topo',L});s.op=1;if(window.sfList)sfList();}''')  # 0.36.6: hanya opasitas 100 % yang menutup label
    await impor(pg, BK, 'Bukit')
    if not await pg.evaluate("()=>!!document.getElementById('hlocc')&&typeof owOcclRun==='function'"):
        await pg.close(); return False, {'alasan': 'fitur label-topografi tidak ada'}
    await pg.evaluate('''()=>{const g=new THREE.Group();W.add(g);window.__U={};const tz=(e,n)=>100+40*Math.exp(-((e-1200)**2+(n-2200)**2)/(2*80*80));
      const mk=(nm,E,N,Z)=>{const sp=new THREE.Sprite(new THREE.SpriteMaterial({depthTest:false}));sp.position.set(E-O[0],Z-O[2],-(N-O[1]));g.add(sp);__U[nm]=sp;};
      mk('bawah_tanah',1000,2000,95);mk('balik_bukit',1200,2400,tz(1200,2400)+3);mk('permukaan_depan',1200,2000,tz(1200,2000)+1);mk('atas_bukit',1200,2400,200);mk('samping',1400,2300,tz(1400,2300)+2);
      window.kam=(E,N,Z,tE,tN,tZ)=>{const p=new THREE.Vector3(E-O[0],Z-O[2],-(N-O[1]));W.localToWorld(p);const t=new THREE.Vector3(tE-O[0],tZ-O[2],-(tN-O[1]));W.localToWorld(t);
        C.position.copy(p);CT.target.copy(t);CT.update();};kam(1200,1850,130,1200,2400,110);}''')
    st = "()=>{owOcclRun();return Object.fromEntries(Object.entries(__U).map(([k,s])=>[k,s.layers.mask===1]))}"
    await pg.wait_for_timeout(800)
    a = await pg.evaluate(st)
    ok_a = a == {'bawah_tanah': False, 'balik_bukit': False, 'permukaan_depan': True, 'atas_bukit': True, 'samping': True}
    await pg.evaluate("()=>{const c=document.getElementById('hlocc');c.checked=false;c.dispatchEvent(new Event('change'));}")
    b = await pg.evaluate(st); ok_b = all(b.values())
    await pg.evaluate("()=>{const c=document.getElementById('hlocc');c.checked=true;c.dispatchEvent(new Event('change'));kam(1000,2000,80,1200,2200,100);}")
    c = await pg.evaluate(st); ok_c = all(c.values())
    # 0.36.6: topografi tembus pandang (opasitas < 100 %) tidak menutup label
    await pg.evaluate("()=>{kam(1200,1850,130,1200,2400,110);SF.find(q=>q.nm==='Bukit').op=0.7;}")
    d = await pg.evaluate(st); ok_d = all(d.values())
    g = await galat(pg, er); await pg.close()
    return ok_a and ok_b and ok_c and ok_d and not g, {'kamera_selatan(True=tampil)': a, 'opsi_mati_semua_tampil': ok_b, 'kamera_bawah_topo_semua_tampil': ok_c,
                                                        'opasitas_70_semua_tampil': ok_d, 'galat': g[:3]}


async def k6_layout(ctx, GC):
    pg, er = await buka(ctx)
    await impor(pg, GC, 'GC')
    if not await pg.evaluate("()=>!!document.getElementById('flxbw')&&!!document.getElementById('flxbt')"):
        await pg.close(); return False, {'alasan': 'opsi jejak bor Layout tidak ada'}
    rnd = '''([m,t])=>{document.querySelector('#fmlay2 [data-k="bor"]').checked=true;document.getElementById('flxbw').value=m;document.getElementById('flxbt').value=t;
      const cv=flRender(),d=cv.getContext('2d').getImageData(0,0,cv.width,cv.height).data;let abu=0,warna=0;
      for(let i=0;i<d.length;i+=4){const r=d[i],g=d[i+1],b=d[i+2];if(Math.abs(r-134)<6&&Math.abs(g-142)<6&&Math.abs(b-150)<6)abu++;
        else if(Math.max(r,g,b)-Math.min(r,g,b)>60&&!(Math.abs(r-25)<20&&Math.abs(g-113)<25&&Math.abs(b-194)<25))warna++;}return {w:cv.width,h:cv.height,abu,warna};}'''
    tipis = await pg.evaluate(rnd, ['abu', '1'])
    tebal = await pg.evaluate(rnd, ['abu', '3'])
    kadar = await pg.evaluate(rnd, ['kadar', '2'])
    g = await galat(pg, er); await pg.close()
    ok = (tebal['abu'] > tipis['abu'] * 1.5 and kadar['warna'] > tebal['warna'] + 200
          and (tipis['w'], tipis['h']) == (tebal['w'], tebal['h']) == (kadar['w'], kadar['h']) and not g)
    return ok, {'abu_tipis': tipis, 'abu_tebal': tebal, 'kadar': kadar, 'galat': g[:3]}


async def k7_zoom_legenda(br, GC):
    """Bug 0.38-0.40.1.3: ukuran font != 100 % + legenda 3D di pojok kiri-atas -> observer zoom dan observer legenda
    saling membalas tanpa henti -> halaman membeku ("Not Responding") begitu legenda muncul (buka project / demo / impor)."""
    ctx = await br.new_context(viewport={'width': 1366, 'height': 768})
    await ctx.add_init_script("try{localStorage.setItem('owFsz','0.9');localStorage.setItem('ow.lgpoj','la');}catch(e){}")
    pg, er = await buka(ctx)
    try:
        await asyncio.wait_for(impor(pg, GC, 'GC'), 60)
        # halaman harus tetap menjawab: hitungan frame terus bertambah
        info = await asyncio.wait_for(pg.evaluate('''()=>new Promise(r=>{let n=0;const f=()=>{if(++n<10)requestAnimationFrame(f);else{const w=document.getElementById('lgw');
          r({frame:n,legenda:!!w&&w.style.display!=='none',left:w&&w.style.left,top:w&&w.style.top});}};requestAnimationFrame(f);})'''), 30)
    except asyncio.TimeoutError:
        await ctx.close(); return False, {'alasan': 'halaman membeku (tidak menjawab dalam batas waktu)'}
    g = await galat(pg, er); await ctx.close()
    ok = info['frame'] >= 10 and info['legenda'] and info['left'] == '10px' and info['top'] == '10px' and not g
    return ok, {**info, 'galat': g[:3]}


async def k8_tema(br, GC):
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900})
    pg, er = await buka(ctx)
    baca = "()=>({tema:owTema.aktif(),aksen:owTema.aksenAktif(),surf:getComputedStyle(document.documentElement).getPropertyValue('--ow-surf').trim()})"
    a = await pg.evaluate(baca)
    await impor(pg, GC, 'GC')
    filt = await pg.evaluate("()=>{scOpen(true);stdoBuka();return getComputedStyle(document.getElementById('scc')).filter;}")
    tukar = await pg.evaluate("()=>{const t=document.getElementById('stdoTema');t.click();const x=owTema.aktif();t.click();return [x,owTema.aktif()];}")
    implisit = await pg.evaluate("()=>{const w=document.getElementById('imw'),c=document.getElementById('scc');if(!w.classList.contains('dk'))return 'tidak gelap';document.getElementById('imSec').appendChild(c);return getComputedStyle(c).filter;}")
    g = await galat(pg, er); await ctx.close()
    ctx = await br.new_context(); await ctx.add_init_script("localStorage.setItem('ow.tema','terang');localStorage.setItem('ow.aksen','teal')")
    pg, er = await buka(ctx); b = await pg.evaluate(baca); g += await galat(pg, er); await ctx.close()
    ok = (a == {'tema': 'native', 'aksen': 'baja', 'surf': '#2A2A2A'} and filt == implisit == 'none' and tukar == ['terang', 'native']
          and b['tema'] == 'terang' and b['aksen'] == 'teal' and not g)
    return ok, {'baru': a, 'tersimpan': b, 'filter_penampang': filt, 'filter_implisit': implisit, 'tukar': tukar, 'galat': g[:3]}


async def k9_mulai(br, GC):
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900})
    pg, er = await buka(ctx)
    awal = await pg.locator('#owMulai').is_visible(); mati = await pg.locator('#owMulai .ut').is_disabled()
    for k, p in GC.items():
        async with pg.expect_file_chooser() as fc:
            await pg.locator(f'#owMulai [data-k="{k}"] button').click()
        await (await fc.value).set_files(p)
    nama = await pg.locator('#owMulai [data-k="collar"] span').inner_text()
    await pg.wait_for_timeout(300)
    await pg.locator('#owMulai .ut').click()
    await pg.wait_for_function('()=>DS.length===1', timeout=60000); await pg.wait_for_timeout(900)
    akhir = await pg.locator('#owMulai').is_visible()
    g = await galat(pg, er); await ctx.close()
    ctx = await br.new_context(); await ctx.add_init_script("localStorage.setItem('ow.lang','en')")
    pg, er = await buka(ctx); await pg.wait_for_timeout(1500); en = await pg.locator('#owMulai').inner_text(); g += await galat(pg, er); await ctx.close()
    ok = awal and mati and nama == 'gc_collar.csv' and not akhir and 'Start with drillhole data' in en and 'Pilih' not in en and not g
    return ok, {'awal': awal, 'tombol_mati': mati, 'nama': nama, 'tampil_sesudah_impor': akhir, 'en': en, 'galat': g[:3]}


async def k10_ringkas(br, GC):
    ctx = await br.new_context(viewport={'width': 1600, 'height': 900})
    pg, er = await buka(ctx); await pg.wait_for_timeout(1000)
    await pg.locator('#dtb [data-k="pen"]').click(); await pg.wait_for_timeout(700)
    kosong = await pg.locator('#owKosong').is_visible(); pita0 = await pg.locator('#uelp').is_visible()
    await pg.locator('#owKosong button').nth(1).click(); await pg.wait_for_timeout(500)
    mulai = await pg.locator('#owMulai').is_visible() and not await pg.locator('#owKosong').is_visible()
    pohon = await pg.evaluate("()=>({em:document.querySelectorAll('#ptb .em').length,ks:[...document.querySelectorAll('#ptb .ks .ct')].map(e=>e.textContent)})")
    status = await pg.locator('#status').inner_text()
    await impor(pg, GC, 'GC'); await pg.wait_for_timeout(1800)
    pita = await pg.locator('#uelp').inner_text() if await pg.locator('#uelp').is_visible() else ''
    padat = await pg.evaluate("()=>document.getElementById('otb').classList.contains('cmp')")
    await pg.locator('#dtb [data-k="pen"]').click(); await pg.wait_for_timeout(700)
    tutup = await pg.locator('#owKosong').is_visible()
    # garis tebal berwarna di sisi kiri kartu/baris tidak dipakai lagi (permintaan pemilik 2026-12-29)
    garis = await pg.evaluate("()=>[...document.querySelectorAll('body *')].filter(e=>{const c=getComputedStyle(e),l=parseFloat(c.borderLeftWidth);return (l>=2&&l>parseFloat(c.borderRightWidth)&&c.borderLeftColor!=='rgba(0, 0, 0, 0)')||/(^|\\) )[2-9]px 0px 0px 0px inset/.test(c.boxShadow);}).map(e=>e.id||e.className||e.tagName).slice(0,8)")
    g = await galat(pg, er); await ctx.close()
    ok = not garis and kosong and not pita0 and mulai and pohon['em'] == 0 and len(pohon['ks']) >= 4 and set(pohon['ks']) == {'kosong'} and 'Belum ada pesan' not in status and 'VE' not in status \
        and '0,1' in pita and '3' in pita and not padat and not tutup and not g
    return ok, {'garis': garis, 'kosong': kosong, 'pita0': pita0, 'mulai': mulai, 'pohon': pohon, 'status': status, 'pita': pita, 'padat': padat, 'tutup': tutup, 'galat': g[:3]}


async def k11_inggris(br, GC):
    ctx = await br.new_context(viewport={'width': 1600, 'height': 900}, accept_downloads=True)
    await ctx.add_init_script("localStorage.setItem('ow.lang','en');window.__K=new Set();{const P=CanvasRenderingContext2D.prototype,f=P.fillText;P.fillText=function(s,...r){window.__K.add(String(s));return f.call(this,s,...r);};}")
    pg, er = await buka(ctx); await pg.wait_for_timeout(1200)
    kumpul = """()=>{const S=window.__S=window.__S||new Set(),w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT|NodeFilter.SHOW_ELEMENT);let n;while(n=w.nextNode()){
      if(n.nodeType===3){const p=n.parentElement;if(/^(SCRIPT|STYLE)$/.test(p.tagName)||p.closest('#owlang,#pjname'))continue;S.add(n.nodeValue.trim());}else for(const a of ['title','placeholder'])if(n.id!=='owlang'&&n.getAttribute(a))S.add(n.getAttribute(a));}}"""
    await pg.evaluate(kumpul); await impor(pg, GC, 'GC'); await pg.wait_for_timeout(800); await pg.evaluate(kumpul)
    for k in range(await pg.locator('#mbar .mbb:visible').count()):
        await pg.locator('#mbar .mbb:visible').nth(k).click(); await pg.wait_for_timeout(120); await pg.evaluate(kumpul); await pg.keyboard.press('Escape')
    for k in await pg.evaluate("()=>[...document.querySelectorAll('#dtb .dt[data-k]')].map(e=>e.dataset.k)"):
        await pg.locator(f'#dtb [data-k="{k}"]').click(); await pg.wait_for_timeout(700); await pg.evaluate(kumpul)
        if await pg.locator('#scw.studio').count(): await pg.keyboard.press('F9'); await pg.wait_for_timeout(300)
    teks = await pg.evaluate("()=>[...window.__S,...window.__K]")
    sisa = sorted({t[:90] for t in teks if indonesia(t) and 'NaN' not in t})
    kompas = await pg.evaluate("()=>['kpLU','kpLT','kpLS','kpLB'].map(i=>document.getElementById(i).textContent).join('')")
    nama = await pg.evaluate("()=>[owTr('Hapus kampanye \"RC Utara\"?'),owTr('Shapefile gagal dibaca: vein.zip'),owTr('GC_03_RL250'),owTr('Slicing')]")
    g = await galat(pg, er); await ctx.close()
    ok = not sisa and len(teks) > 800 and kompas == 'NESW' and nama[0] == 'Delete campaign "RC Utara"?' and nama[1] == 'Could not read Shapefile: vein.zip' and nama[2:] == ['GC_03_RL250', 'Slice'] and not g
    return ok, {'sisa': sisa[:25], 'jumlah sisa': len(sisa), 'teks': len(teks), 'kompas': kompas, 'nama': nama, 'galat': g[:3]}


async def k15_kadar_utama(br, GC):
    c = tulis('ni_collar.csv', [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth'], ['LT_01', 1000, 2000, 250, 6]])
    a = tulis('ni_assay.csv', [['Hole_ID', 'From', 'To', 'Ni', 'Fe'], ['LT_01', 0, 2, 0.8, 45], ['LT_01', 2, 4, 1.9, 20], ['LT_01', 4, 6, 1.2, 12]])
    baca = "()=>({nm:UNM(),ns:UNS(),gtu:UGTU(),sat:USAT(' '),au:DS[0]?[...DS[0].holes[0].au]:[],opsi:document.getElementById('uel').options[0].textContent,kotak:['opun','opus','egus'].map(i=>document.getElementById(i).textContent),peta:DS[0]&&DS[0].raw?DS[0].raw.t.assay.map:[]})"
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900}); pg, er = await buka(ctx)
    await impor(pg, {'collar': c, 'assay': a}, 'Laterit')
    n = await pg.evaluate(baca); g = await galat(pg, er); await ctx.close()
    # data emas tidak berubah
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900}); pg, er = await buka(ctx)
    await impor(pg, GC, 'GC')
    e = await pg.evaluate(baca); g += await galat(pg, er); await ctx.close()
    ok = n['nm'] == 'Ni (%)' and n['ns'] == 'Ni' and n['gtu'] == '%·m' and n['sat'] == ' %' and n['au'] == [0.8, 1.9, 1.2] and n['opsi'] == 'Ni (kadar bawaan)' and n['peta'][3:] == ['au', 'el'] and n['kotak'] == ['Ni', '%', '%·m'] and e['kotak'] == ['Au', 'g/t', 'g/t·m'] \
        and e['nm'] == 'Au (g/t)' and e['ns'] == 'Au' and e['gtu'] == 'g/t·m' and e['opsi'] == 'Au (kadar bawaan)' and not g
    return ok, {'ni': n, 'emas': {k: e[k] for k in ('nm', 'ns', 'gtu', 'opsi', 'kotak')}, 'galat': g[:3]}


async def k12_kode_negatif(br):
    c = tulis('neg_collar.csv', [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth'], ['GC_90', 1000, 2000, 250, 10]])
    a = tulis('neg_assay.csv', [['Hole_ID', 'From', 'To', 'Au', 'Cu_ppm'], ['GC_90', 0, 2, 0.01, 5], ['GC_90', 2, 4, -1, -1],
                                ['GC_90', 4, 6, -2, 12], ['GC_90', 6, 8, -0.005, 3], ['GC_90', 8, 10, 1.5, 8]])
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900}); pg, er = await buka(ctx)
    await impor(pg, {'collar': c, 'assay': a}, 'Negatif')
    r = await pg.evaluate("()=>({v:DS[0].ael.GC_90.map(q=>q.v),au:[...DS[0].holes[0].au],dlx:DS[0].dlx,log:document.body.textContent.includes('dibaca sebagai kode tanpa assay: Au 2')})")
    g = await galat(pg, er); await ctx.close()
    harap = [{'Au': 0.01, 'Cu_ppm': 5}, {'Cu_ppm': 1}, {'Cu_ppm': 12}, {'Au': 0.005, 'Cu_ppm': 3}, {'Au': 1.5, 'Cu_ppm': 8}]
    ok = r['v'] == harap and r['au'] == [0.01, 0, 0, 0.005, 1.5] and r['dlx'] == {'Au': 0.005, 'Cu_ppm': 1} and r['log'] and not g
    # pilihan impor "Separuh batas deteksi": nilai di bawah deteksi = 1/2 DL, dlx tetap DL penuh, ikut saat Bangun ulang
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900}); pg, er = await buka(ctx)
    await pg.evaluate("()=>{document.getElementById('dsdl').value='half'}"); await impor(pg, {'collar': c, 'assay': a}, 'Separuh')
    h = await pg.evaluate("()=>({v:DS[0].ael.GC_90.map(q=>q.v),dlx:DS[0].dlx,raw:DS[0].raw&&DS[0].raw.dl,log:document.body.textContent.includes('dibaca sebagai ½ nilai DL: ')})")
    g2 = await galat(pg, er); await ctx.close()
    harap2 = [{'Au': 0.01, 'Cu_ppm': 5}, {'Cu_ppm': 0.5}, {'Cu_ppm': 12}, {'Au': 0.0025, 'Cu_ppm': 3}, {'Au': 1.5, 'Cu_ppm': 8}]
    ok = ok and h['v'] == harap2 and h['dlx'] == {'Au': 0.005, 'Cu_ppm': 1} and h['raw'] == 'half' and h['log'] and not g2
    return ok, {**r, 'galat': g, 'separuh': h, 'galat2': g2}


async def k13_desurvey(br):
    c = tulis('mc_collar.csv', [['Hole_ID', 'Easting', 'Northing', 'RL', 'Total_depth'], ['GC_91', 1000, 2000, 250, 90]])
    sv = tulis('mc_survey.csv', [['Hole_ID', 'Depth', 'Azimuth', 'Dip'], ['GC_91', 0, 45, -60], ['GC_91', 40.5, 47, -58.5], ['GC_91', 80, 50, -57]])
    a = tulis('mc_assay.csv', [['Hole_ID', 'From', 'To', 'Au'], ['GC_91', 0, 90, 1]])
    UJUNG = "()=>{const p=DS[0].holes[0].p,n=p.length;return {u:[0,1,2].map(j=>(p[n-3+j]-p[j])/10),ds:DS[0].raw&&DS[0].raw.ds||null}}"
    hasil = {}
    for nama, pilih in (('mc', 'mc'), ('tangent', '')):
        ctx = await br.new_context(viewport={'width': 1400, 'height': 900}); pg, er = await buka(ctx)
        if await pg.evaluate("()=>document.getElementById('dsds').value") != 'mc':
            hasil['bawaan'] = 'bukan mc'
        await pg.evaluate("v=>{document.getElementById('dsds').value=v}", pilih)
        await impor(pg, {'collar': c, 'survey': sv, 'assay': a}, nama)
        hasil[nama] = await pg.evaluate(UJUNG); hasil[nama]['galat'] = await galat(pg, er); await ctx.close()
    mc = [34.860107834886975, 31.831184328834702, -76.60006179768125]   # rumus baku minimum curvature, dihitung terpisah
    # tangent cara lama: selang 0-40.5 arah survey 0, 40.5-80 arah survey 40.5, 80-90 arah survey 80
    tg = [0.0, 0.0, 0.0]
    for L, dip, az in ((40.5, 60, 45), (39.5, 58.5, 47), (10, 57, 50)):
        i, z = math.radians(dip), math.radians(az)
        tg = [tg[0] + L * math.cos(i) * math.sin(z), tg[1] + L * math.cos(i) * math.cos(z), tg[2] - L * math.sin(i)]
    dekat = lambda u, v: all(abs(p - q) < 0.06 for p, q in zip(u, v))   # p disimpan per 0,1 m
    ok = ('bawaan' not in hasil and dekat(hasil['mc']['u'], mc) and hasil['mc']['ds'] == 'mc' and dekat(hasil['tangent']['u'], tg)
          and hasil['tangent']['ds'] is None and not dekat(mc, tg) and not hasil['mc']['galat'] and not hasil['tangent']['galat'])
    return ok, {**hasil, 'harap_mc': mc, 'harap_tangent': tg}


async def k14_komposit_xyz(br, GC):
    ctx = await br.new_context(viewport={'width': 1400, 'height': 900}); pg, er = await buka(ctx)
    await impor(pg, GC, 'GC')
    r = await pg.evaluate("()=>{document.getElementById('kmsave').click();return {xyz:KM.csvXyz(),csv:KM.csv(),tombol:!!document.getElementById('kmxyz')}}")
    g = await galat(pg, er); await ctx.close()
    brs = [l.split(',') for l in r['xyz'].strip().split('\r\n')]
    salah = []
    for b in brs[1:]:
        i = int(b[0].split('_')[1]); m = (float(b[1]) + float(b[2])) / 2   # lubang GC_i: dip -60, azimuth 90
        harap = [1000 + i * 12 + m * math.cos(math.radians(60)), 2000 + (i % 3) * 10, 250 - m * math.sin(math.radians(60))]
        if any(abs(float(b[3 + j]) - harap[j]) > 0.06 for j in range(3)):
            salah.append([b[:6], harap])
    ok = (r['tombol'] and brs[0][:7] == ['HoleID', 'From', 'To', 'X', 'Y', 'Z', 'Status'] and len(brs) > 8
          and len(brs) == len(r['csv'].strip().split('\r\n')) and not salah and not g)
    return ok, {'baris': len(brs), 'kepala': brs[0], 'salah': salah[:3], 'galat': g}


async def main():
    print(f'Uji regresi Ore Works: {HTML}')
    GC, EK = data_kampanye(); DR = data_drape(); BK = data_bukit()
    hasil = {}; t0 = time.time()
    async with async_playwright() as p:
        br = await p.chromium.launch(args=ARGS)
        ctx = await br.new_context(accept_downloads=True, viewport={'width': 1400, 'height': 900})
        jalur = [('1 aplikasi kosong tanpa galat', lambda: k1_kosong(ctx)),
                 ('2+3', lambda: k2_k3_kampanye(ctx, GC, EK)),
                 ('4 drape collar ke topografi', lambda: k4_drape(ctx, DR)),
                 ('5 label 3D di balik topografi', lambda: k5_label(ctx, BK)),
                 ('6 Layout: jejak bor tebal + warna kadar', lambda: k6_layout(ctx, GC)),
                 ('7 font 90 % + legenda kiri-atas tidak membeku', lambda: k7_zoom_legenda(br, GC)),
                 ('8 tema GC-Ex native bawaan, warna penampang asli', lambda: k8_tema(br, GC)),
                 ('9 layar mulai project kosong', lambda: k9_mulai(br, GC)),
                 ('10 tampilan ringkas', lambda: k10_ringkas(br, GC)),
                 ('11 bahasa Inggris lengkap', lambda: k11_inggris(br, GC)),
                 ('12 kadar negatif di atas kadar terkecil = kode tanpa assay', lambda: k12_kode_negatif(br)),
                 ('13 desurvey minimum curvature', lambda: k13_desurvey(br)),
                 ('14 komposit Ekspor XYZ', lambda: k14_komposit_xyz(br, GC)),
                 ('15 kadar utama mengikuti data (Ni %)', lambda: k15_kadar_utama(br, GC))]
        for nm, fn in jalur:
            try:
                r = await fn()
            except Exception as e:
                r = (False, {'pengecualian': traceback.format_exc(limit=3)[-600:]})
            if nm == '2+3' and isinstance(r, dict):
                hasil['2 impor dua kampanye (Au + Auppm, baris kosong)'] = r['k2']
                hasil['3 simpan->buka + Filter kadar Auppm'] = r['k3']
            elif nm == '2+3':
                hasil['2 impor dua kampanye (Au + Auppm, baris kosong)'] = r; hasil['3 simpan->buka + Filter kadar Auppm'] = r
            else:
                hasil[nm] = r
        await br.close()
    gagal = 0
    for nm, (ok, info) in hasil.items():
        print(('LULUS ' if ok else 'GAGAL ') + nm)
        if not ok:
            gagal += 1; print('      ' + json.dumps(info, ensure_ascii=False, default=str)[:1500])
    print(f'{len(hasil) - gagal}/{len(hasil)} lulus · {time.time() - t0:.0f} dtk')
    return 1 if gagal else 0


if __name__ == '__main__':
    sys.exit(asyncio.run(main()))
