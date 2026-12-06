# -*- coding: utf-8 -*-
"""Uji regresi Pit Studio (aturan pemilik 5 Des 2026: tes otomatis di repo + dijalankan CI, build berhenti bila gagal).

Data sintetis dibuat skrip ini di folder sementara (topografi dua cekungan, galian, ortofoto, world file);
jadwal otomatis memakai topografi + block model FIKTIF bawaan demo aplikasi. Tidak ada data nyata.
Kasus:
  1. Aplikasi kosong terbuka tanpa galat, cap versi = builder-ps.json.
  2. Impor dua topografi sintetis (.str) lewat form asli.
  3. Rainbow Contour: volume galian silinder (pi*80^2*5 m) terhitung benar.
  4. Catchment: dua cekungan simetris -> dua catchment ~50 %; poligon batas bersama (luas sama dengan grid);
     DXF berisi polyline tertutup sebanyak cincin; hapus titik menjaga luas total.
  5. Ortofoto PNG + world file: posisi & ukuran benar.
  6. Simpan -> buka project identik (topo, catchment + nama yang diganti, warna garis, ortofoto).
  7. Jadwal otomatis (demo bab O): dasar menjadwalkan semua blok; kuncian Grade tidak memperburuk;
     kuncian oksida / sulfida berjalan; pola loading dari Utara vs Selatan membalik urutan.
  8. Jendela mengambang tidak keluar dari area 3D (1280x700 dan 1650x910).
Pakai : python tools/uji/uji_regresi_ps.py [--html path/ke/index.html] [--cepat]   (--cepat = lewati kasus 7)
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL. Tambahkan kasus setiap perbaikan bug / fitur baru Pit Studio.
"""
import asyncio, json, math, os, pathlib, struct, sys, tempfile, time, traceback, zlib
from playwright.async_api import async_playwright

REPO = pathlib.Path(__file__).resolve().parents[2]
HTML = pathlib.Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else REPO / 'app-ps' / 'index.html').resolve()
CEPAT = '--cepat' in sys.argv
ARGS = ['--use-gl=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
TMP = pathlib.Path(tempfile.mkdtemp(prefix='uji_ps_'))
VER = json.loads((REPO / 'builder-ps.json').read_text(encoding='utf-8'))['extraMetadata']['version']

# ---------- data sintetis ----------
E0, N0, EC, NC = 500000.0, 9100000.0, 500300.0, 9100200.0  # koordinat rekaan


def z_dua_cekungan(e, n):
    """Dua mangkok simetris di EC-150 dan EC+150 (dasar RL 300, punggung di EC ±18 m)."""
    return 300 + 0.0008 * ((abs(e - EC) - 150) ** 2 + (n - NC) ** 2)


def z_galian(e, n):
    z = z_dua_cekungan(e, n)
    return z - 5 if (e - (EC - 150)) ** 2 + (n - NC) ** 2 <= 80 ** 2 else z


def tulis_str(nama, fz, d=5):
    L = [f'{nama},01-Dec-26,topografi sintetis,', '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000']
    for j in range(81):
        n = N0 + j * d
        for i in range(121):
            e = E0 + i * d
            L.append(f'1, {n:.3f}, {e:.3f}, {fz(e, n):.3f},')
        L.append('0, 0.000, 0.000, 0.000,')
    L.append('0, 0.000, 0.000, 0.000, END')
    p = TMP / f'{nama}.str'
    p.write_text('\r\n'.join(L) + '\r\n', encoding='ascii')
    return str(p)


def tulis_png(nama, w=150, h=100):
    raw = b''.join(b'\x00' + bytes(v for i in range(w) for v in (40 + i, 90 + (j % 50), 160)) for j in range(h))
    chunk = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b'')
    p = TMP / f'{nama}.png'; p.write_bytes(png)
    # world file: piksel 2 m, sudut kiri-atas (pusat piksel) di (E0+50, N0+350)
    (TMP / f'{nama}.pgw').write_text('2\n0\n0\n-2\n%.3f\n%.3f\n' % (E0 + 51, N0 + 349), encoding='ascii')
    return [str(p), str(TMP / f'{nama}.pgw')]


# ---------- pembantu ----------
async def buka(ctx):
    pg = await ctx.new_page(); er = []
    pg.on('pageerror', lambda e: er.append(str(e)[:300]))
    pg.on('dialog', lambda d: asyncio.ensure_future(d.accept()))
    await pg.goto(HTML.as_uri()); await pg.wait_for_timeout(1200)
    return pg, er


async def impor_topo(pg, path):
    await pg.set_input_files('#tpf', path); await pg.wait_for_timeout(5000)


async def simpan(pg, nama):
    async with pg.expect_download() as di:
        await pg.evaluate("()=>document.getElementById('pjs').click()")
    d = await di.value; p = TMP / nama; await d.save_as(p)
    return json.loads(p.read_text(encoding='utf-8')), str(p)


# ---------- kasus ----------
async def k1_kosong(ctx):
    pg, er = await buka(ctx)
    v = await pg.evaluate('()=>window.GCEX_VER')
    ok = v == VER and not er and await pg.evaluate('()=>!!window.__PS3')
    await pg.close()
    return ok, {'versi_html': v, 'versi_builder': VER, 'galat': er[:3]}


async def k2_sampai_k6(ctx, TA, TB, ORT):
    """Satu halaman untuk kasus 2-6; tiap tahap ditangkap sendiri supaya satu fitur yang rusak tidak menggagalkan yang lain."""
    H, V = {}, {}
    pg, er = await buka(ctx)

    async def tahap(k, fn):
        try:
            H[k] = await fn()
        except Exception:
            H[k] = (False, {'pengecualian': traceback.format_exc(limit=2)[-600:], 'galat': er[:3]})

    async def t2():
        await impor_topo(pg, TA); await impor_topo(pg, TB)
        S = await pg.evaluate("()=>window.__PS3.rb?__PS3.rb.surf():[]")
        nm = [x[1] for x in S]
        V['ida'] = next((x[0] for x in S if 'topo_a' in x[1]), None); V['idb'] = next((x[0] for x in S if 'topo_b' in x[1]), None)
        return (V['ida'] is not None and V['idb'] is not None and not er, {'permukaan': S, 'galat': er[:3]})

    async def t3():
        r = await pg.evaluate('([a,b])=>__PS3.rb.run(a,b,{})', [V['ida'], V['idb']])
        vol = abs(r['vp']) + abs(r['vn']); harap = math.pi * 80 ** 2 * 5
        await pg.evaluate('()=>__PS3.rb.clear()')
        return (abs(vol - harap) / harap < 0.05 and not er, {'volume': round(vol), 'harap': round(harap), 'galat': er[:3]})

    async def t4():
        cs = await pg.evaluate('()=>__PS3.ct.surf()')
        c = await pg.evaluate('(s)=>{__PS3.ct.open();return __PS3.ct.run(s,{fill:2,pts:[]})}', cs[0][0])
        luas = sorted((x['area'] for x in c['C']), reverse=True); tot = c['area']
        dua = len(luas) >= 2 and all(0.42 <= a / tot <= 0.58 for a in luas[:2])
        await pg.evaluate("()=>document.getElementById('cpmk').click()"); await pg.wait_for_timeout(800)
        pl = await pg.evaluate('()=>__PS3.ct.poly()')
        sg, sp = sum(x['grid'] for x in pl['C']), sum(x['poly'] for x in pl['C'])
        cincin = sum(x['rings'] for x in pl['C'])
        n_tutup = (await pg.evaluate('()=>__PS3.ct.dxf()')).count('\n70\n9\n')
        arcs = await pg.evaluate('()=>__PS3.ct.arcs()')
        mid = next((a['v'][len(a['v']) // 2] for a in arcs if len(a['v']) > 4), None)
        nv0 = sum(len(a['v']) for a in arcs)
        hapus = mid is not None and await pg.evaluate('(v)=>__PS3.ct.del(v)', mid)
        sp2 = sum(x['area'] for x in await pg.evaluate('()=>__PS3.ct.save().C'))
        nv1 = sum(len(a['v']) for a in await pg.evaluate('()=>__PS3.ct.arcs()'))
        await pg.evaluate("()=>__PS3.ct.rename(0,'Sump uji')")
        return (dua and abs(sp - sg) / sg < 0.005 and n_tutup == cincin and hapus and nv1 == nv0 - 1 and abs(sp2 - sp) / sp < 0.02 and not er,
                {'luas_2_terbesar_%': [round(100 * a / tot, 1) for a in luas[:2]], 'permukaan_catchment': cs, 'grid_vs_poligon_ha': [round(sg / 1e4, 3), round(sp / 1e4, 3)],
                 'dxf_tutup_vs_cincin': [n_tutup, cincin], 'hapus_titik': hapus, 'titik_sebelum_sesudah': [nv0, nv1], 'luas_setelah_hapus_ha': round(sp2 / 1e4, 3), 'galat': er[:3]})

    async def t5():
        await pg.evaluate('()=>__PS3.orto.open()'); await pg.set_input_files('#orf', ORT); await pg.wait_for_timeout(2500)
        o = await pg.evaluate('()=>__PS3.orto.list()')
        aff = o[0]['aff'] if o else None
        ok = len(o) == 1 and o[0]['w'] == 150 and o[0]['h'] == 100 and aff and abs(aff[0] - 2) < 1e-6 and o[0]['tri'] > 0
        return (bool(ok) and not er, {'orto': o, 'galat': er[:3]})

    async def t6():
        await pg.evaluate("()=>__PS3.warna.set('crest','#123456')")
        j1, p1 = await simpan(pg, 'uji1.pit.json')
        pg2, er2 = await buka(ctx)
        try:
            await pg2.set_input_files('#pjo', p1); await pg2.wait_for_timeout(9000)
            j2, _ = await simpan(pg2, 'uji2.pit.json')
            beda = sorted(k for k in set(j1) | set(j2) if json.dumps(j1.get(k), sort_keys=True) != json.dumps(j2.get(k), sort_keys=True))
            nama = await pg2.evaluate("()=>document.querySelector('#ctres .ctnm')?.textContent")
            warna = await pg2.evaluate("()=>(__PS3.warna.get()||{}).crest")
            o2 = await pg2.evaluate('()=>__PS3.orto.list()')
        finally:
            await pg2.close()
        return (not beda and nama == 'Sump uji' and warna == '#123456' and len(o2) == 1 and 'catch' in j1 and 'orto' in j1 and not er2,
                {'kunci_beda': beda, 'nama': nama, 'warna': warna, 'orto': len(o2), 'kunci': sorted(j1)[:30], 'galat': er2[:3]})

    for k, fn in (('2', t2), ('3', t3), ('4', t4), ('5', t5), ('6', t6)):
        await tahap(k, fn)
    await pg.close()
    return H


AP = r"""(o)=>{const A=__PS3.ap;A.set({tg:{lock:'sr',srmax:0,gmin:0,gmax:0,ore:0,oremax:0,sulf:30,sulftol:10,scut:0.8,sattr:'sxs'},sq:{dir:''},cal:{t:'bulan'}});A.set(o);
 let e=null;try{A.run();}catch(x){e=x.message;}const r=A.res(),P=e?[]:A.per(),S=e?[]:A.seq();
 const cor=f=>{if(!S.length)return 0;let n=S.length,mx=0,my=0;S.forEach(q=>{mx+=q[0];my+=f(q);});mx/=n;my/=n;let a=0,b=0,c=0;S.forEach(q=>{a+=(q[0]-mx)*(f(q)-my);b+=(q[0]-mx)**2;c+=(f(q)-my)**2;});return b&&c?a/Math.sqrt(b*c):0;};
 return {err:e,left:r&&r.left,stop:!!(r&&r.stop),okPct:r&&r.okPct,g:P.filter(q=>q.ore>0).map(q=>q.g),corS:cor(q=>q[1]),corB:cor(q=>q[2]),sum:(document.getElementById('apsum')||{}).textContent||''};}"""


async def k7_jadwal(ctx):
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(14,15);}')
    for _ in range(1500):
        await pg.wait_for_timeout(400)
        if await pg.evaluate("()=>!!document.getElementById('apsum')&&!!(window.__PS3.ap&&__PS3.ap.res())"):
            break
    else:
        await pg.close(); return False, {'alasan': 'panel jadwal otomatis demo bab O tidak siap', 'galat': er[:3]}
    await pg.evaluate('()=>{try{__PS3.demo.spd(0);}catch(_){}}'); await pg.wait_for_timeout(1500)
    d = await pg.evaluate(AP, {})
    lo, hi = 1.2, 1.8
    gr = await pg.evaluate(AP, {'tg': {'lock': 'grade', 'gmin': lo, 'gmax': hi}})
    dalam = lambda g: sum(1 for x in g if x is not None and lo * 0.98 <= x <= hi * 1.02)
    ox = await pg.evaluate(AP, {'tg': {'lock': 'oks', 'sulf': 30, 'sulftol': 10}})
    u = await pg.evaluate(AP, {'sq': {'dir': '0'}}); s = await pg.evaluate(AP, {'sq': {'dir': '180'}})
    balik = max(abs(u['corS'] - s['corS']), abs(u['corB'] - s['corB'])) > 0.5
    ok = (not d['err'] and d['left'] == 0 and not gr['err'] and dalam(gr['g']) >= dalam(d['g']) and not ox['err'] and 'sulfida' in ox['sum']
          and not u['err'] and not s['err'] and balik and 'Utara' in u['sum'] and not er)
    await pg.close()
    return ok, {'dasar_sisa': d['left'], 'periode_dalam_rentang_dasar_vs_kunci': [dalam(d['g']), dalam(gr['g'])], 'oks': [ox['err'], ox['sum'][:160]],
                'kor_utara_selatan': [round(u['corS'], 2), round(s['corS'], 2), round(u['corB'], 2), round(s['corB'], 2)], 'galat': er[:3]}


async def k8_jendela(ctx, TA):
    pg, er = await buka(ctx)
    await impor_topo(pg, TA)
    S = await pg.evaluate('()=>window.__PS3.ct?__PS3.ct.surf():[]')
    await pg.evaluate('(s)=>{for(const f of [()=>{__PS3.ct.open();__PS3.ct.run(s,{fill:2,pts:[]});},()=>__PS3.rb.open(),()=>__PS3.orto.open()])try{f();}catch(_){}}', S[0][0] if S else 'tp')
    await pg.evaluate("()=>document.getElementById('lytg')&&document.getElementById('lytg').click()"); await pg.wait_for_timeout(800)
    ids = await pg.evaluate("()=>[...document.querySelectorAll('#cv > .flw')].map(w=>w.id)"); bad = []
    for vw, vh in [(1280, 700), (1650, 910)]:
        await pg.set_viewport_size({'width': vw, 'height': vh}); await pg.wait_for_timeout(300)
        for i in ids:
            await pg.evaluate("(id)=>{document.querySelectorAll('#cv > .flw').forEach(w=>{if(!w.classList.contains('docked'))w.style.display='none';});const w=document.getElementById(id);if(!w.classList.contains('docked'))w.style.display='block';}", i)
            await pg.wait_for_timeout(100)
            o = await pg.evaluate('()=>__PS3.fit.out()')
            if o: bad.append([vw, o])
    await pg.close()
    return len(ids) >= 4 and not bad and not er, {'jendela': len(ids), 'di_luar': bad[:5], 'galat': er[:3]}


async def main():
    print(f'Uji regresi Pit Studio {VER}: {HTML}')
    TA = tulis_str('topo_a', z_dua_cekungan); TB = tulis_str('topo_b', z_galian); ORT = tulis_png('orto_uji')
    hasil = {}; t0 = time.time()
    nama = {'2': '2 impor dua topografi sintetis', '3': '3 Rainbow Contour: volume galian silinder', '4': '4 catchment dua cekungan + poligon + DXF + hapus titik',
            '5': '5 ortofoto PNG + world file', '6': '6 simpan -> buka project identik (catchment, warna, ortofoto)'}
    async with async_playwright() as p:
        br = await p.chromium.launch(args=ARGS)
        ctx = await br.new_context(accept_downloads=True, viewport={'width': 1440, 'height': 880})
        jalur = [('1 aplikasi kosong tanpa galat', lambda: k1_kosong(ctx)), ('2-6', lambda: k2_sampai_k6(ctx, TA, TB, ORT))]
        if not CEPAT:
            jalur.append(('7 jadwal otomatis: kuncian + arah loading', lambda: k7_jadwal(ctx)))
        jalur.append(('8 jendela tidak keluar area 3D', lambda: k8_jendela(ctx, TA)))
        for nm, fn in jalur:
            try:
                r = await fn()
            except Exception:
                r = (False, {'pengecualian': traceback.format_exc(limit=3)[-700:]})
            if nm == '2-6':
                for k, v in nama.items():
                    hasil[v] = r[k] if isinstance(r, dict) else r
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
