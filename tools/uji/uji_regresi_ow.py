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

Pakai : python tools/uji/uji_regresi_ow.py [--html path/ke/index.html]
Perlu : playwright + chromium (python -m playwright install chromium).
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL.
Tambahkan kasus baru di sini setiap ada perbaikan bug Ore Works.
"""
import asyncio, csv, json, math, os, pathlib, random, sys, tempfile, time, traceback
from playwright.async_api import async_playwright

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
                 ('7 font 90 % + legenda kiri-atas tidak membeku', lambda: k7_zoom_legenda(br, GC))]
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
