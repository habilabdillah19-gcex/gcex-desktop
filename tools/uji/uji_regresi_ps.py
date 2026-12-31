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
     kuncian oksida / sulfida berjalan; pola loading dari Utara vs Selatan membalik urutan (strategi Titik muat dinamis).
  8. Jendela mengambang tidak keluar dari area 3D (1280x700 dan 1650x910).
  9. Berkas masukan aneh (kosong / biner / NaN / koordinat 1e300 / DXF terpotong) di 6 form impor: ditolak dengan pesan
     jelas, tanpa galat, halaman tetap hidup, topografi tidak bertambah                    (bug 0.1.22: 1e300 → geometri NaN).
 10. Project rusak (JSON terpotong, bukan Pit Studio, struktur salah, titik tidak sah): ditolak SEBELUM project yang
     terbuka dikosongkan                                                                    (bug 0.1.22: project lama hilang).
 11. Log galat: galat tak tertangani tercatat, nomor baris diterjemahkan ke berkas sumber web-src-ps/*.js (fitur 0.1.23).
 12. Cadangan otomatis: 3 versi terakhir, tanpa duplikat, Pulihkan, ikut saat Simpan        (fitur 0.1.23).
 13. Demo bab V (mode video, caption ringkas): berjalan sampai selesai, isian diketik huruf per huruf, dan TIDAK
     mengubah cadangan / log galat / warna milik pengguna                                     (fitur 0.1.25).
 14-20. Tombol Demo, optimasi pit shell (permukaan / garis hitam, desain dari lantai shell & pushback), kuncian Grade di 4
     tanggal mulai, ekspor shell, tampilan Industri, kartu demo, skala warna kadar.
     (bug 0.1.30–0.1.37: kuncian Grade + strategi Kejar ore berhenti di periode ke-2 — periode kupas berisi serpihan ore
     kadar rendah dihitung meleset dan sasaran tengah rentang menumpuk ore kaya di akhir; diperbaiki 0.1.38.)
 21. Tampilan Solid blok strip: tutupan topografi / lantai pit tidak ikut mesh pilih, Klik blok di 3D mengenai blok
     (tutupan tembus pandang saat memilih)                                                    (fitur 0.1.38).
 22. Laporan block model tanpa desain (di bawah topografi) + batas poligon: sama dengan hitung ulang terpisah (pusat blok,
     di luar DTM tidak dilaporkan), dalam + luar poligon = total, cara desain tetap jalan     (fitur 0.1.38).
 23. Blok induk octree 48 x 48 x 24 m dipecah ke sub-blok minimum: laporan di bawah topografi, desain, poligon = hitung ulang
     per sub-blok (bug 0.1.38: pusat blok induk diuji langsung, desain -33 %)                 (perbaikan 0.1.39).
 24. Pembaca .str rinci: nomor string + deskripsi, teks & biner; pembaca lama tetap           (fitur 0.1.39).
 31. String tertutup tanpa titik tetap tidak runtuh saat dihaluskan (bench melingkar hilang)   (perbaikan 0.1.48).
 32. Kunci bench yang bukan teratas: semua blok terjadwal tepat satu kali                     (perbaikan 0.1.48).
 33. Lini waktu jadwal: roda tetikus menggulir, klik periode tidak melompat ke awal            (perbaikan 0.1.48).
 38. Ramp di luar poligon tidak direkomendasikan bila jalannya berhenti di atas lantai       (perbaikan 0.1.49).
Pakai : python tools/uji/uji_regresi_ps.py [--html path/ke/index.html] [--cepat]   (--cepat = lewati kasus 7; --hanya 31,32 = kasus itu saja)
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL. Tambahkan kasus setiap perbaikan bug / fitur baru Pit Studio.
"""
import gzip, re
import asyncio, json, math, os, pathlib, struct, subprocess, sys, tempfile, time, traceback, zlib
from playwright.async_api import async_playwright

REPO = pathlib.Path(__file__).resolve().parents[2]
HTML = pathlib.Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else REPO / 'app-ps' / 'index.html').resolve()
CEPAT = '--cepat' in sys.argv
HANYA = sys.argv[sys.argv.index('--hanya') + 1].split(',') if '--hanya' in sys.argv else None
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


def tulis_aneh():
    """Berkas masukan rusak untuk kasus 9 dan 10."""
    rnd = __import__('random').Random(3); A = {}
    def w(n, b):
        (TMP / n).write_bytes(b); A[n] = str(TMP / n)
    w('kosong.str', b''); w('biner.str', bytes(rnd.randrange(256) for _ in range(40000))); w('biner.dxf', bytes(rnd.randrange(256) for _ in range(40000)))
    w('teks.str', b'halo\nbukan string surpac\n1,2\n')
    w('nan.str', b'x,01-Dec-26,,\n0, 0.000, 0.000, 0.000,\n1, abc, def, ghi,\n1, 9100000, 500000, NaN,\n0, 0, 0, 0,\n0, 0, 0, 0, END\n')
    w('raksasa.str', b'x,01-Dec-26,,\n0, 0.000, 0.000, 0.000,\n1, 1e300, 1e300, 1e300,\n1, -1e300, 5e299, 0,\n1, 9100010, 500010, 300\n1, 9100020, 500030, 301\n1, 9100000, 500040, 302\n1, 1e300, 1e300, 1e300,\n0, 0, 0, 0,\n0, 0, 0, 0, END\n')
    w('potong.dxf', b'0\nSECTION\n2\nENTITIES\n0\nPOLYLINE\n8\nA\n66\n1\n0\nVERTEX\n8\nA\n10\n500000\n20\n')
    w('kosong.json', b''); w('rusak.json', b'{"app":"pit-studio","v":1,"topo":[{"nm":"t","L":[[[1,2,3],[4,5')
    w('bukan_pit.json', b'{"app":"ore-works","v":1}')
    w('struktur.json', b'{"app":"pit-studio","v":1,"O":[500000,9100000,300],"topo":"bukan larik"}')
    w('struktur2.json', b'{"app":"pit-studio","v":1,"O":[500000,9100000,300],"topo":[{"nm":"t","L":[[[1,2,"x"],[null,5,6]]]}]}')
    return A


# ---------- pembantu ----------
async def buka(ctx):
    pg = await ctx.new_page(); er = []
    pg.on('pageerror', lambda e: er.append(str(e)[:300]))
    pg.on('dialog', lambda d: asyncio.ensure_future(d.accept()))
    # HTML ±7 MB + WebGL swiftshader: runner Windows 2-core bisa > 30 dtk (CI 6 Des 2026: Page.goto timeout) -> 120 dtk
    await pg.goto(HTML.as_uri(), timeout=120000); await pg.wait_for_timeout(1200)
    return pg, er


async def tunggu(pg, js, maks=60):
    """Tunggu sampai kondisi JS benar (runner CI lambat); hasil: True bila tercapai."""
    t = time.time()
    while time.time() - t < maks:
        try:
            if await pg.evaluate(js):
                return True
        except Exception:
            pass
        await pg.wait_for_timeout(400)
    return False


async def impor_topo(pg, path):
    n0 = await pg.evaluate('()=>__PS3.rb.surf().length')
    await pg.set_input_files('#tpf', path)
    await tunggu(pg, '()=>__PS3.rb.surf().length>%d' % n0); await pg.wait_for_timeout(500)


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
        await pg.close()  # satu jendela seperti pemakaian nyata; dua halaman WebGL bersamaan membuat runner CI kehabisan waktu memuat
        pg2, er2 = await buka(ctx)
        try:
            await pg2.set_input_files('#pjo', p1)
            await tunggu(pg2, "()=>!!document.querySelector('#ctres .ctnm')&&__PS3.orto.list().length===1"); await pg2.wait_for_timeout(1500)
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
    if not pg.is_closed():
        await pg.close()
    return H


AP = r"""(o)=>{const A=__PS3.ap;A.set({tg:{lock:'sr',srmax:0,gmin:0,gmax:0,ore:0,oremax:0,sulf:30,sulftol:10,scut:0.8,sattr:'sxs'},sq:{dir:'',prec:false,acc:false,ramp:false,lead2:0},cal:{t:'bulan'}});A.set(o);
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
    # pola loading dari arah = aturan strategi Titik muat dinamis ('lama'); sejak 0.1.30 strategi bawaan Kejar ore mengurutkan menurut jarak
    # ke zona ore (arah hanya pemecah seri), jadi pembalikan urutan diuji pada strategi 'lama'. Kuncian di atas memakai strategi bawaan.
    u = await pg.evaluate(AP, {'sq': {'dir': '0', 'str': 'lama'}}); s = await pg.evaluate(AP, {'sq': {'dir': '180', 'str': 'lama'}})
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
    await pg.evaluate('(s)=>{for(const f of [()=>{__PS3.ct.open();__PS3.ct.run(s,{fill:2,pts:[]});},()=>__PS3.rb.open(),()=>__PS3.orto.open(),()=>__PS3.galat.open(),()=>__PS3.bk.open()])try{f();}catch(_){}}', S[0][0] if S else 'tp')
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


TEKNIS = ('is not iterable', 'Invalid typed array', 'RangeTest', 'undefined', 'Cannot read', 'NaN')


async def k9_berkas_aneh(ctx, A):
    pg, er = await buka(ctx); al = []; nan = []
    pg.on('dialog', lambda d: al.append(d.message))
    pg.on('console', lambda m: m.type == 'error' and 'NaN' in m.text and nan.append(m.text[:120]))
    hasil = {}
    for iid in ('tpf', 'plf', 'epf', 'sff', 'secf', 'epff'):
        for nm in ('kosong.str', 'biner.str', 'teks.str', 'nan.str', 'raksasa.str', 'biner.dxf', 'potong.dxf'):
            n0, a0 = await pg.evaluate("()=>__PS3.rb.surf().length"), len(al)
            await pg.set_input_files('#' + iid, A[nm]); await pg.wait_for_timeout(700)
            try:
                hidup = await asyncio.wait_for(pg.evaluate('1+1'), 8) == 2
            except Exception:
                hidup = False
            pesan = al[a0] if len(al) > a0 else ''
            n1 = await pg.evaluate("()=>__PS3.rb.surf().length") if hidup else -1
            # raksasa.str: 4 titik 1e300 dilewati dengan pesan, 3 titik wajar boleh diimpor; berkas lain: ditolak, topografi tetap
            tambah_ok = n1 == n0 or (nm == 'raksasa.str' and 'tidak wajar' in pesan)
            if not (hidup and pesan and not any(t in pesan for t in TEKNIS) and tambah_ok):
                hasil[iid + ' ' + nm] = {'hidup': hidup, 'pesan': pesan[:140], 'topo': [n0, n1]}
    ok = not hasil and not er and not nan
    await pg.close()
    return ok, {'gagal': dict(list(hasil.items())[:8]), 'jumlah_gagal': len(hasil), 'geometri_NaN': nan[:2], 'galat': er[:3]}


async def k10_project_rusak(ctx, A, TA):
    pg, er = await buka(ctx); al = []
    pg.on('dialog', lambda d: al.append(d.message))
    await impor_topo(pg, TA)
    hasil = {}
    for nm in ('kosong.json', 'rusak.json', 'bukan_pit.json', 'struktur.json', 'struktur2.json', 'biner.str'):
        a0 = len(al)
        await pg.set_input_files('#pjo', A[nm]); await pg.wait_for_timeout(1500)
        pesan = al[a0] if len(al) > a0 else ''
        n = await pg.evaluate("()=>__PS3.rb.surf().length")
        if not (pesan and 'tidak diubah' in pesan and n == 1 and not any(t in pesan for t in TEKNIS[:5])):
            hasil[nm] = {'pesan': pesan[:200], 'topografi_tersisa': n}
    await pg.close()
    return not hasil and not er, {'gagal': hasil, 'galat': er[:3]}


async def k11_log_galat(ctx):
    pg, er = await buka(ctx); kon = []
    pg.on('console', lambda m: m.type == 'error' and '[Pit Studio galat]' in m.text and kon.append(m.text))
    if not await pg.evaluate('()=>!!(window.__PS3&&__PS3.galat)'):
        await pg.close(); return False, {'alasan': 'log galat tidak ada'}
    await pg.evaluate("()=>{__PS3.galat.kosong();setTimeout(()=>__PS3.ct.run('tidak-ada',{}),0);}"); await pg.wait_for_timeout(800)
    L = [e for e in await pg.evaluate('()=>__PS3.galat.list()') if e['k'] == 'galat']
    txt = L[-1]['txt'] if L else ''
    import re
    m = re.search(r'a97_catchment\.js:(\d+):\d+', txt)
    baris_ok = False
    if m:
        src = (REPO / 'web-src-ps' / 'a97_catchment.js').read_text(encoding='utf-8').split('\n')
        baris_ok = 'Pilih permukaan' in src[int(m.group(1)) - 1]
    unduh = await pg.evaluate('()=>__PS3.galat.teks()')
    ok = bool(L) and baris_ok and 'Pilih permukaan' in unduh and any('a97_catchment.js:' in k for k in kon) and 'index.html:' not in txt
    await pg.close()
    return ok, {'catatan': txt[:400], 'baris_sumber_benar': baris_ok, 'ke_konsol_electron': len(kon), 'galat_halaman': er[:2]}


async def k12_cadangan(br, TA, TB):
    ctx = await br.new_context(accept_downloads=True, viewport={'width': 1400, 'height': 860})  # IndexedDB bersih
    pg, er = await buka(ctx)
    if not await pg.evaluate('()=>!!(window.__PS3&&__PS3.bk)'):
        await ctx.close(); return False, {'alasan': 'cadangan otomatis tidak ada'}
    r = []
    await impor_topo(pg, TA); r.append(await pg.evaluate("()=>__PS3.bk.now('uji1')"))
    r.append(await pg.evaluate("()=>__PS3.bk.now('uji-sama')"))          # tanpa perubahan -> tidak menambah
    await impor_topo(pg, TB); r.append(await pg.evaluate("()=>__PS3.bk.now('uji2')"))
    await pg.evaluate("()=>__PS3.warna.set('crest','#225588')"); r.append(await pg.evaluate("()=>__PS3.bk.now('uji3')"))
    await impor_topo(pg, TA); r.append(await pg.evaluate("()=>__PS3.bk.now('uji4')"))
    L = await pg.evaluate('()=>__PS3.bk.all()')
    tiga = [e['why'] for e in L] == ['uji4', 'uji3', 'uji2'] and [e['topo'] for e in L] == [3, 2, 2]
    await pg.evaluate("()=>__PS3.warna.set('crest','#334455')")  # ubah dulu: keadaan sebelum memulihkan harus ikut dicadangkan
    await pg.evaluate('()=>__PS3.bk.pulih(2)'); await tunggu(pg, '()=>__PS3.rb.surf().length===2'); await pg.wait_for_timeout(1500)
    n = await pg.evaluate("()=>__PS3.rb.surf().length")
    L2 = await pg.evaluate('()=>__PS3.bk.all()')
    sebelum = L2[0]['why'].startswith('sebelum membuka') and L2[0]['topo'] == 3
    # daftar dibaca terus selama Simpan: jumlah cadangan TIDAK BOLEH sempat > 3 (CI 7 Des 2026, run 47821264523: terbaca 4,
    # karena tambah dan pangkas dulu dua transaksi terpisah)
    await pg.evaluate("()=>{window.__bkMax=0;window.__bkPantau=true;(async function f(){while(window.__bkPantau){const L=await __PS3.bk.all();if(L.length>__bkMax)__bkMax=L.length;}})();}")
    async with pg.expect_download() as di:
        await pg.evaluate("()=>{__PS3.warna.set('crest','#AA3300');document.getElementById('pjs').click();}")
    await di.value
    await tunggu(pg, "()=>__PS3.bk.all().then(L=>L[0]&&L[0].why==='simpan')", 30); await pg.wait_for_timeout(1500)
    maks = await pg.evaluate('()=>{window.__bkPantau=false;return window.__bkMax;}')
    L3 = await pg.evaluate('()=>__PS3.bk.all()')
    ok = r == [True, False, True, True, True] and tiga and n == 2 and sebelum and L3[0]['why'] == 'simpan' and len(L3) == 3 and maks <= 3 and not er
    await ctx.close()
    return ok, {'tambah': r, 'urutan': [(e['why'], e['topo']) for e in L], 'pulih_topo': n, 'sesudah_pulih': [(e['why'], e['topo']) for e in L2],
                'sesudah_simpan': [(e['why'], e['topo']) for e in L3], 'jumlah_terbanyak_selama_simpan': maks, 'galat': er[:3]}


async def k13_demo_video(br):
    ctx = await br.new_context(accept_downloads=True, viewport={'width': 1440, 'height': 880})
    pg, er = await buka(ctx)
    if not await pg.evaluate('()=>!!(window.__PS3&&__PS3.demo&&__PS3.demo.ringkas&&__PS3.bk)'):
        await ctx.close(); return False, {'alasan': 'mode video demo tidak ada'}
    # data milik pengguna sebelum demo: satu cadangan, satu catatan galat, warna crest
    await pg.evaluate("()=>{__PS3.galat.kosong();console.error('catatan pengguna');__PS3.warna.set('crest','#AB1234');}")
    TA = tulis_str('topo_v', z_dua_cekungan); await impor_topo(pg, TA); await pg.evaluate("()=>__PS3.bk.now('punya pengguna')")
    b0 = await pg.evaluate('()=>__PS3.bk.all()'); g0 = len(await pg.evaluate('()=>__PS3.galat.list()'))
    ketik = []
    await pg.expose_function('__catatKetik', lambda v: ketik.append(v))
    await pg.evaluate("()=>{document.addEventListener('input',e=>{try{if(e.target&&e.target.id==='pjo')return;window.__catatKetik(String(e.target.value||''));}catch(_){}},true);}")
    await pg.evaluate("()=>{document.getElementById('mbdemo').click();__PS3.demo.ringkas(true);__PS3.demo.spd(30);void __PS3.demo.play(21,22);}")
    caps = []
    t = time.time()
    while time.time() - t < 300:
        await pg.wait_for_timeout(300); st = await pg.evaluate('()=>__PS3.demo.st()')
        if not caps or caps[-1] != st['ti']: caps.append(st['ti'])
        if not st['on']: break
    b1 = await pg.evaluate('()=>__PS3.bk.all()'); g1 = await pg.evaluate('()=>__PS3.galat.list()')
    warna = await pg.evaluate("()=>(__PS3.warna.get()||{}).crest")
    galat_lain = [e for e in er if 'contoh galat untuk demo' not in e]
    ringkas = await pg.evaluate("()=>document.getElementById('dmoBar').classList.contains('rk')")
    ok = ('Cadangan & log galat' in caps and len(caps) >= 7 and ringkas and [x['why'] for x in b1] == [x['why'] for x in b0]
          and len(g1) == g0 and warna == '#AB1234' and not galat_lain)
    await ctx.close()
    return ok, {'caption': caps[-4:], 'jumlah_caption': len(caps), 'ringkas': ringkas, 'cadangan_sebelum_sesudah': [[x['why'] for x in b0], [x['why'] for x in b1]],
                'log_galat_sebelum_sesudah': [g0, len(g1)], 'warna_crest': warna, 'contoh_ketikan': ketik[-6:], 'galat': galat_lain[:3]}


async def k14_tombol_demo(ctx):
    # bug 0.1.25: daftar tombol Demo dibuat sebelum bab N–V terdaftar -> hanya A–N, tanpa Perkenalan menu
    pg, er = await buka(ctx)
    await pg.evaluate("()=>{const b=document.getElementById('mbdemo');if(b)b.click();}"); await pg.wait_for_timeout(500)
    tb = await pg.evaluate("()=>[...document.querySelectorAll('#dmoList [data-dmo]')].map(b=>b.textContent.replace(/[^A-Za-z]/g,''))")
    harap = [chr(c) for c in range(ord('A'), ord('W') + 1)]
    ok = all(h in tb for h in harap) and 'Menu' in tb and not er
    await pg.close()
    return ok, {'tombol': tb, 'galat': er[:2]}


async def k18_tampilan_akses(ctx):
    # 0.1.28: tema Industri (default) + aksesibilitas: tree keyboard, label pembaca layar, skala UI 90-150 %, kurangi gerakan, logo putih
    pg, er = await buka(ctx)
    await pg.wait_for_timeout(1700)
    d = await pg.evaluate("""async()=>{const t=document.getElementById('shtree'),R=()=>[...t.querySelectorAll('.shn')];
      const o={palet:document.body.dataset.palet,font:document.fonts.check('12px "IBM Plex Sans"'),role:t.getAttribute('role'),
        item:R().every(n=>n.getAttribute('role')==='treeitem'),tab0:R().filter(n=>n.tabIndex===0).length,
        ikon:R().filter(n=>n.querySelector('.ic')&&getComputedStyle(n.querySelector('.ic')).display!=='none').length,
        logoRect:document.querySelectorAll('#mbar .brand svg rect').length};
      const tanpaLabel=[...document.querySelectorAll('button')].filter(b=>b.offsetParent&&!/\\p{L}{2,}/u.test(b.textContent)&&!b.getAttribute('aria-label')&&b.title).length;o.tanpaLabel=tanpaLabel;
      const g=R().find(n=>n.dataset.g);g.focus();const ev=k=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:k,bubbles:true}));
      ev('ArrowDown');o.turun=document.activeElement!==g&&document.activeElement.classList.contains('shn');
      ev('ArrowLeft');o.induk=document.activeElement===g;ev('ArrowLeft');await new Promise(r=>setTimeout(r,50));
      const g2=R().find(n=>n.dataset.g===g.dataset.g);o.lipat=g2.getAttribute('aria-expanded')==='false';
      g2.focus();ev('ArrowRight');await new Promise(r=>setTimeout(r,50));o.buka=R().find(n=>n.dataset.g===g.dataset.g).getAttribute('aria-expanded')==='true';
      __PS3.fz.set(150);o.fz150=getComputedStyle(document.body).getPropertyValue('--ps-fz').trim();const lh=document.querySelector('#shL #lay .flh');o.zoomLapisan=lh?Math.round(lh.currentCSSZoom*100)/100:null;__PS3.fz.set(100);
      __PS3.akses.setRM(true);const c0=performance.now();await __PS3.akses.gerak(400,300);o.rmMs=Math.round(performance.now()-c0);o.rmCls=document.body.classList.contains('psRM');__PS3.akses.setRM(null);
      return o;}""")
    ok = (d['palet'] == 'industri' and d['font'] and d['role'] == 'tree' and d['item'] and d['tab0'] == 1 and d['ikon'] == 0
          and d['logoRect'] == 0 and d['tanpaLabel'] == 0 and d['turun'] and d['induk'] and d['lipat'] and d['buka']
          and d['fz150'] == '1.5' and d['zoomLapisan'] == 1.5 and d['rmCls'] and d['rmMs'] < 300 and not er)
    await pg.close()
    return ok, {'hasil': d, 'galat': er[:2]}


async def k19_kartu_demo_kamus(ctx):
    # 0.1.28: kartu demo ringkas, hanya di area 3D (tidak menutup panel / status bar), pindah bila tertutup; kamus EN/ES/SU teks baru
    pg, er = await buka(ctx)
    await pg.wait_for_timeout(1500)
    d = await pg.evaluate("""async()=>{const b=document.getElementById('dmoBar'),cv=document.getElementById('cv').getBoundingClientRect(),sb=document.getElementById('sbar').getBoundingClientRect();
      document.getElementById('dmoTi').textContent='Judul';document.getElementById('dmoTx').textContent='Teks keterangan langkah demo';b.style.display='block';
      const dalam=()=>{const r=b.getBoundingClientRect();return r.left>=cv.left-1&&r.right<=cv.right+1&&r.top>=cv.top-1&&r.bottom<=Math.min(cv.bottom,sb.top)+1;};
      __PS3.dmKartu.atur(true);await new Promise(r=>setTimeout(r,450));const p1=__PS3.dmKartu.posisi(),r1=b.getBoundingClientRect(),d1=dalam();
      const h=document.createElement('div');h.style.cssText='position:fixed;background:#000;left:'+(r1.left-5)+'px;top:'+(r1.top-5)+'px;width:'+(r1.width+10)+'px;height:'+(r1.height+10)+'px';document.body.appendChild(h);
      __PS3.dmKartu.atur(false);await new Promise(r=>setTimeout(r,450));const p2=__PS3.dmKartu.posisi(),r2=b.getBoundingClientRect(),d2=dalam();h.remove();
      const tumpang=!(r2.right<=r1.left-5||r2.left>=r1.right+5||r2.bottom<=r1.top-5||r2.top>=r1.bottom+5);
      const fs=parseFloat(getComputedStyle(document.getElementById('dmoTx')).fontSize);b.style.display='none';
      const T=(t,l)=>__PS3.i18t(t,l);
      return {p1,p2,d1,d2,tumpang,lebar:Math.round(r1.width),fs,
        en:[T('Kurangi gerakan','en'),T('⚙ Hitung shell','en'),T('Sudut lereng keseluruhan','en'),T('Terbesar · 150%','en')],
        es:T('Kurangi gerakan','es'),su:T('Kurangi gerakan','su')};}""")
    ok = (d['d1'] and d['d2'] and d['p2'] != d['p1'] and not d['tumpang'] and d['lebar'] <= 320 and 10 <= d['fs'] <= 12
          and d['en'] == ['Reduce motion', '⚙ Compute shell', 'Overall slope angle', 'Largest · 150%'] and d['es'] and d['su'] and not er)
    await pg.close()
    return ok, {'hasil': d, 'galat': er[:2]}


async def k20_skala_warna_kadar(ctx):
    # 0.1.28: kadar blok memakai viridis (gradien & 5 kelas), skema Block model 3D viridis/cividis (bawaan viridis), waste abu
    pg, er = await buka(ctx)
    await pg.wait_for_timeout(1200)
    d = await pg.evaluate("""async()=>{const W=__PS3.warnaKadar,hx=a=>'#'+a.map(v=>Math.round(v*255).toString(16).padStart(2,'0')).join('');
      const t=document.createElement('table');t.innerHTML='<tr><th>Nama</th><th>Ore kt</th></tr><tr><td>Fase 1</td><td>1.234</td></tr><tr><td>Fase 2</td><td>56,7</td></tr>';document.getElementById('side').appendChild(t);
      await new Promise(r=>setTimeout(r,1600));const c=t.rows[1].cells,h=t.rows[0].cells,tb=[getComputedStyle(c[0]).textAlign,getComputedStyle(c[1]).textAlign,getComputedStyle(h[1]).textAlign,/Plex Mono/.test(getComputedStyle(c[1]).fontFamily)];t.remove();
      return {tb,r0:hx(W.ramp(0)),r1:hx(W.ramp(1)),q:W.MBQ(),w:W.MBW(),b3:Object.keys(W.B3R()).slice(0,2),b3v:W.B3R().viridis[0],def:W.b3ramp()};}""")
    ok = (d['r0'] == '#440154' and d['r1'] == '#fde725' and d['q'][0] == '#440154' and d['q'][4] == '#fde725' and d['w'] == '#9aa0a6'
          and d['b3'] == ['viridis', 'cividis'] and d['b3v'] == '#440154' and d['def'] == 'viridis' and d['tb'] == ['start', 'right', 'right', True] and not er)
    await pg.close()
    return ok, {'hasil': d, 'galat': er[:2]}


def tulis_pit_kotak(nama):
    """Pit bertangga sintetis di tengah area: lantai RL 260 (setengah lebar 40 m), 8 bench 5 m, muka 70 derajat, berm 4 m."""
    L = [f'{nama},01-Dec-26,pit sintetis,', '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000']; hw, z = 40.0, 260.0
    def ring(h, zz):
        for a, b in [(-h, -h), (h, -h), (h, h), (-h, h), (-h, -h)]:
            L.append(f'1, {NC + b:.3f}, {EC + a:.3f}, {zz:.3f},')
        L.append('0, 0.000, 0.000, 0.000,')
    ring(hw, z)
    for k in range(8):
        hc = hw + 5 / math.tan(math.radians(70)); ring(hc, z + 5); hw = hc + 4; z += 5
        if k < 7:
            ring(hw, z)
    L.append('0, 0.000, 0.000, 0.000, END'); p = TMP / f'{nama}.str'; p.write_text('\r\n'.join(L) + '\r\n', encoding='ascii'); return str(p)


BLOK_SHELL = """(()=>{const x=[],y=[],z=[],vol=[],gr=[];for(let e=%f;e<%f;e+=5)for(let n=%f;n<%f;n+=5)for(let zz=180;zz<305;zz+=5){const xc=e+2.5,yc=n+2.5,zc=zz+2.5;x.push(xc);y.push(yc);z.push(zc);vol.push(125);
 const ore=(xc>%f&&xc<%f&&Math.abs(yc-%f)<45&&zc<290)||(Math.hypot(xc-%f,yc-%f)<22&&zc<255&&zc>215);gr.push(ore?3:0.1);}
 return {n:x.length,x:Float64Array.from(x),y:Float64Array.from(y),z:Float64Array.from(z),vol:Float64Array.from(vol),sg:null,gr:Float64Array.from(gr)};})()""" % (
    EC - 150, EC + 150, NC - 150, NC + 150, EC + 62, EC + 90, NC, EC, NC)


async def k15_pit_shell(ctx):
    pg, er = await buka(ctx)
    if not await pg.evaluate('()=>!!(window.__PS3&&__PS3.shell)'):
        await pg.close(); return False, {'alasan': 'modul optimasi pit shell tidak ada'}
    await impor_topo(pg, tulis_str('topo_shell', lambda e, n: 300 + 0.01 * (n - NC)))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_shell')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    await pg.evaluate("b=>__PS3.shell.blocks(eval(b))", BLOK_SHELL)
    await pg.evaluate("r=>__PS3.shell.poly(r)", [[[EC - 120, NC - 120], [EC + 120, NC - 120], [EC + 120, NC + 120], [EC - 120, NC + 120]]])
    # 1. rugi: biaya tambang sangat tinggi -> tidak ada shell, ada rekomendasi, desain tidak dibuat
    await pg.evaluate("()=>__PS3.shell.set({pshmn:400})")
    rugi = await pg.evaluate('()=>__PS3.shell.run()'); t_rugi = await pg.inner_text('#pshres')
    rugi_ok = rugi['best'] == -1 and 'Tidak ada perluasan yang untung' in t_rugi
    # 2. untung: kandidat terbaik = nilai terbesar dengan SR < batas; lalu shell -> desain (perdalam + push back)
    await pg.evaluate("()=>__PS3.shell.set({pshmn:3})")
    s = await pg.evaluate('()=>__PS3.shell.run()'); b = s['kand'][s['best']] if s['best'] >= 0 else None
    # 0.1.30: permukaan pit shell (warna = nilai) menggantikan garis tangga hitam; garis hitam kembali bila permukaan dimatikan
    await pg.evaluate("()=>{const e=document.getElementById('pshvw');e.checked=false;e.onchange&&e.onchange();}"); await pg.wait_for_timeout(300)
    garis_shell = await pg.evaluate('()=>__PS3.warnaKadar && __PS3.warnaKadar.shell()')
    terbaik = b is not None and all(b['val'] >= x['val'] - 1e-6 for x in s['kand'] if x['ore'] > 0 and x['sr'] < 4)
    # 0.1.30: cara bawaan = pit final dibangun dari lantai shell ('bawah'); cara lama pushback + pendalaman tetap tersedia ('push')
    d = await pg.evaluate('()=>__PS3.shell.design()')
    await pg.evaluate("()=>{const e=document.getElementById('pshdm');e.value='push';e.dispatchEvent(new Event('change'));}")
    d2 = await pg.evaluate('()=>__PS3.shell.design()')
    ok = (rugi_ok and terbaik and garis_shell == ['#111111', 1] and b['g'] > 2.9 and d.get('ulang') and d['eval']['ore'] > 0.5 * b['ore']
          and (d2.get('deep') or d2.get('push')) and d2['eval']['ore'] > 0.5 * b['ore'] and not er)
    await pg.close()
    return ok, {'rugi': rugi_ok, 'kandidat_terbaik': b and {k: b[k] for k in ('rl', 'n', 'ore', 'g', 'sr', 'val')}, 'desain_lantai': d, 'desain_pushback': d2, 'garis_shell': garis_shell, 'galat': er[:2]}


async def k16_kunci_grade_tanggal(ctx):
    # bug 0.1.25: kuncian Grade mengambil ore berkadar tinggi utuh -> kadar periode meleset, jadwal berhenti dini; pada tanggal mulai
    # tertentu periode dalam rentang lebih SEDIKIT daripada tanpa kunci. Diperiksa di 4 tanggal mulai yang dulu gagal.
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(14,15);}')
    if not await tunggu(pg, "()=>!!document.getElementById('apsum')&&!!(window.__PS3.ap&&__PS3.ap.res())", 600):
        await pg.close(); return False, {'alasan': 'panel jadwal otomatis demo bab O tidak siap'}
    await pg.evaluate('()=>{try{__PS3.demo.spd(0);}catch(_){}}'); await pg.wait_for_timeout(1500)
    lo, hi = 1.2, 1.8
    dalam = lambda g: sum(1 for x in g if x is not None and lo * 0.98 <= x <= hi * 1.02)
    hasil, ok = {}, True
    for t in ('2026-12-02', '2026-12-13', '2026-12-16', '2027-02-10'):
        d = await pg.evaluate(AP, {'cal': {'start': t}})
        g = await pg.evaluate(AP, {'cal': {'start': t}, 'tg': {'lock': 'grade', 'gmin': lo, 'gmax': hi}})
        hasil[t] = [dalam(d['g']), dalam(g['g']), g['left']]
        ok = ok and not d['err'] and not g['err'] and dalam(g['g']) >= dalam(d['g']) and g['left'] == 0
    ok = ok and not er
    await pg.close()
    return ok, {'dalam_rentang_dasar_kunci_sisa': hasil, 'galat': er[:2]}


async def k17_shell_ekspor_project(ctx):
    """Optimasi pit shell tahap 2: ekspor STR/DTM + outline (indeks segitiga sah, selisih volume < 1 %), simpan -> buka project
    memulihkan poligon, parameter, tabel kandidat dan shell terpilih."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_shell2', lambda e, n: 300 + 0.01 * (n - NC)))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_shell2')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    await pg.evaluate("b=>__PS3.shell.blocks(eval(b))", BLOK_SHELL)
    await pg.evaluate("r=>__PS3.shell.poly(r)", [[[EC - 120, NC - 120], [EC + 120, NC - 120], [EC + 120, NC + 120], [EC - 120, NC + 120]]])
    await pg.evaluate("()=>__PS3.shell.set({pshlv:2})")
    s = await pg.evaluate('()=>__PS3.shell.run()')
    if s['best'] < 0:
        await pg.close(); return False, {'alasan': 'tidak ada kandidat terbaik'}
    x = await pg.evaluate('()=>__PS3.shell.ekspor()')
    pt = [l for l in x['str'].split('\r\n') if l.startswith('1, ')]
    tri = [l for l in x['dtm'].split('\r\n') if re.fullmatch(r'\d+, \d+, \d+, \d+, 0, 0, 0,', l)]
    idx_ok = all(1 <= int(v) <= len(pt) for l in tri for v in l.split(', ')[1:4])
    ekspor_ok = (x['nPt'] == len(pt) and x['nTri'] == len(tri) > 0 and idx_ok and x['dv'] < 0.01 and x['crest'] >= 1 and x['lantai'] >= 1
                 and x['str'].endswith('END\r\n') and x['dtm'].startswith(x['nm'] + '.str,') and 'TRISOLATION' in x['dtm'])
    sv = await pg.evaluate('()=>__PS3.shell.save()')
    await pg.close()
    pg, er2 = await buka(ctx)
    await pg.evaluate('o=>__PS3.shell.restore(o)', sv)
    r = await pg.evaluate('()=>__PS3.shell.sum()')
    lv = await pg.evaluate("()=>document.getElementById('pshlv').value")
    x2 = await pg.evaluate('()=>__PS3.shell.ekspor()')
    pulih_ok = (r and r['best'] == s['best'] and len(r['kand']) == len(s['kand']) and lv == '2'
                and abs(r['kand'][r['best']]['val'] - s['kand'][s['best']]['val']) < 1e-6 and x2['nTri'] == x['nTri'] and x2['dv'] < 0.01)
    ok = ekspor_ok and pulih_ok and not er and not er2
    await pg.close()
    return ok, {'ekspor': {k: x[k] for k in ('nPt', 'nTri', 'dv', 'crest', 'lantai')}, 'indeks_ok': idx_ok, 'pulih': pulih_ok, 'galat': (er + er2)[:2]}


async def siap_jadwal(ctx):
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(14,15);}')
    if not await tunggu(pg, "()=>!!document.getElementById('apsum')&&!!(window.__PS3.ap&&__PS3.ap.res())", 600):
        return pg, er, False
    await pg.evaluate('()=>{try{__PS3.demo.spd(0);}catch(_){}}'); await pg.wait_for_timeout(1500)
    return pg, er, True


async def k21_solid_klik(ctx):
    """Fitur 0.1.38: tampilan Solid blok strip mining. Tutupan topografi di luar strip & lantai pit TIDAK boleh ikut mesh yang dipilih
    (dulu klik pada tutupan = tidak ada blok, blok di belakangnya tidak bisa dipilih); saat Klik blok aktif tutupan tembus pandang."""
    pg, er, ok0 = await siap_jadwal(ctx)
    if not ok0 or not await pg.evaluate('()=>!!(window.__PS3&&__PS3.solid)'):
        await pg.close(); return False, {'alasan': 'jadwal demo / modul solid tidak siap', 'galat': er[:3]}
    vw = await pg.evaluate("()=>__PS3.solid.vw('solid')"); await pg.wait_for_timeout(600)
    await pg.evaluate('()=>__PS3.solid.pick(true)'); await pg.wait_for_timeout(600)
    s = await pg.evaluate('()=>__PS3.solid.stat()')
    pt = await pg.evaluate('()=>__PS3.solid.titik()'); q0 = s['q'] if s else 0
    if pt:
        await pg.mouse.move(pt[0], pt[1]); await pg.mouse.down(); await pg.mouse.up(); await pg.wait_for_timeout(600)
    s2 = await pg.evaluate('()=>__PS3.solid.stat()')
    await pg.evaluate('()=>__PS3.solid.pick(false)'); await pg.wait_for_timeout(400)
    s3 = await pg.evaluate('()=>__PS3.solid.stat()')
    ok = (vw == 'solid' and s and s['bad'] == 0 and s['ok'] == s['tri'] and s['fill'] and s['fillOp'] < 0.5 and s['fillDW'] is False and s['hit'] > 50
          and pt is not None and s2['q'] == q0 + 1 and s3['fillOp'] == 1 and not er)
    await pg.close()
    return ok, {'vw': vw, 'pilih': s, 'klik_antrean': [q0, s2 and s2['q']], 'lepas': s3 and {k: s3[k] for k in ('fillOp', 'fillDW')}, 'galat': er[:3]}


async def k22_laporan_bm_topo(ctx):
    """Fitur 0.1.38: laporan block model TANPA desain (di bawah topografi) + batas poligon, aturan Surpac / GC-Ex Block Model:
    pusat blok <= TIN topografi, blok di luar cakupan DTM tidak dilaporkan, poligon dinilai dari pusat blok (dalam + luar = total)."""
    pg, er, ok0 = await siap_jadwal(ctx)
    if not ok0 or not await pg.evaluate('()=>!!(window.__PS3&&__PS3.bmTopo&&__PS3.bmTopo.file())'):
        await pg.close(); return False, {'alasan': 'block model demo / modul laporan topo tidak siap', 'galat': er[:3]}
    await pg.evaluate('()=>__PS3.bmTopo.open()')
    a = await pg.evaluate("()=>__PS3.bmTopo.run({md:'topo'})")
    c = await pg.evaluate('()=>__PS3.bmTopo.cek(null)')
    T = await pg.evaluate('()=>__PS3.bmTopo.topo()')
    cx, cy, h = (T['x0'] + T['x1']) / 2, (T['y0'] + T['y1']) / 2, min(T['x1'] - T['x0'], T['y1'] - T['y0']) / 6
    poly = [[cx - h, cy - h], [cx + h, cy - h], [cx + h, cy + h], [cx - h, cy + h]]
    di = await pg.evaluate("(p)=>__PS3.bmTopo.run({md:'topo',poly:p})", poly)
    lu = await pg.evaluate("(p)=>__PS3.bmTopo.run({md:'topo',poly:p,out:true})", poly)
    cd = await pg.evaluate('(p)=>__PS3.bmTopo.cek(p)', poly)
    pr = await pg.evaluate("()=>__PS3.bmTopo.run({md:'topo',rule:'prop'})")
    de = await pg.evaluate("()=>__PS3.bmTopo.run({md:'des'})")
    dekat = lambda x, y: abs(x - y) <= 1e-6 * max(1.0, abs(x), abs(y))
    ok = (not a.get('err') and a['topo'] and c and a['nIn'] == c['n'] and dekat(a['vol'], c['vol']) and c['ext'] > 0 and 'di luar cakupan DTM' in a['sum']
          and not di.get('err') and not lu.get('err') and di['nIn'] == cd['n'] and di['nIn'] + lu['nIn'] == a['nIn'] and dekat(di['ton'] + lu['ton'], a['ton'])
          and not pr.get('err') and abs(pr['vol'] - a['vol']) / a['vol'] < 0.02 and not de.get('err') and not de['topo'] and 0 < de['nIn'] < a['nIn'] and not er)
    await pg.close()
    return ok, {'topo': {k: a.get(k) for k in ('nIn', 'vol', 'ton', 'err')}, 'cek': c, 'poligon_dalam_luar': [di.get('nIn'), lu.get('nIn'), cd and cd['n']],
                'proporsional_vol': pr.get('vol'), 'desain_nIn': de.get('nIn'), 'galat': er[:3]}


def tulis_mdl_induk(nama):
    """Block model Surpac .mdl (Version 4.0) sintetis bergaya octree: blok INDUK 48 x 48 x 24 m (level 2) memenuhi kotak
    192 x 192 x 96 m di tengah area, kecuali satu blok induk terdalam yang dipecah habis menjadi sub-blok minimum 6 x 6 x 3 m
    (level 5). Atribut au (induk 2,0; sub-blok 0,5) dan sg 2,5. Hasil: (path, daftar blok (pusat, ukuran), ukuran minimum)."""
    L5, mn = 5, (6.0, 6.0, 3.0)
    RT = tuple(v * 2 ** L5 for v in mn)
    O = (EC - RT[0] / 2, NC - RT[1] / 2, 212.0)
    i32, f64 = (lambda v: struct.pack('>i', v)), (lambda v: struct.pack('>d', v))
    H = [b'### Block Model ###\nVersion 4.0\n', b'\0', nama.encode() + b'.mdl', b'\0', b'\0', bytes(12)]
    for v in O + RT + RT:
        H.append(f64(v))
    H += [i32(0), i32(2)]
    for n, d in (('au', 0.0), ('sg', 2.6)):
        H += [n.encode(), b'\0', i32(0), i32(2), i32(2), f64(d), b'\0']
    H.append(i32(0)); out = bytearray(b''.join(H)); B = []

    def rec(lv, ix, iy, iz, au):
        dg = ixb = 0
        for l in range(1, lv + 1):
            b = lv - l; d = (((ix >> b) & 1) << 2) | (((iy >> b) & 1) << 1) | ((iz >> b) & 1)
            if l <= 3:
                dg |= d << (3 * (l - 1))
            else:
                ixb |= d << (3 * (l - 4))
        out.extend(struct.pack('>II', (ixb << 14) | (dg << 5) | lv, 0) + f64(au) + f64(2.5))
        s = [RT[a] * 2.0 ** -lv for a in range(3)]
        B.append(((O[0] + (ix + .5) * s[0], O[1] + (iy + .5) * s[1], O[2] + (iz + .5) * s[2]), s))
    for ix in range(4):
        for iy in range(4):
            for iz in range(4):
                if (ix, iy, iz) == (0, 0, 0):
                    for jx in range(8):
                        for jy in range(8):
                            for jz in range(8):
                                rec(5, jx, jy, jz, 0.5)
                else:
                    rec(2, ix, iy, iz, 2.0)
    out += b'\xff' * 8 + bytes(16)
    p = TMP / f'{nama}.mdl'; p.write_bytes(bytes(out)); return str(p), B, mn


async def k23_blok_induk(ctx):
    """Bug 0.1.38 (umpan balik Mine Design Accuracy): laporan block model menguji PUSAT blok induk octree (48 x 48 x 24 m) langsung,
    sehingga blok induk yang terpotong permukaan dihitung utuh atau hilang utuh (contoh nyata: 41.668 bcm terbaca dari +-96.850 bcm).
    Sekarang blok induk dipecah ke sub-blok minimum dan tiap sub-blok dinilai dari pusatnya (cara Surpac). Diperiksa terhadap hitung ulang
    per sub-blok minimum di Python (permukaan dari aplikasi): mode di bawah topografi, mode desain (pit bertangga), batas poligon."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_induk', lambda e, n: 290 + 0.04 * (e - E0 - 200)))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_induk')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    mdl, B, mn = tulis_mdl_induk('bm_induk')
    await pg.evaluate('()=>__PS3.bmTopo.open()'); await pg.set_input_files('#gtf', mdl)
    if not await tunggu(pg, '()=>__PS3.bmTopo.file()', 30):
        await pg.close(); return False, {'alasan': 'block model .mdl sintetis tidak termuat', 'galat': er[:3]}
    kunci = lambda c, s, i, j: (round(c[0] - s[0] / 2 + (i + .5) * mn[0], 3), round(c[1] - s[1] / 2 + (j + .5) * mn[1], 3))
    kol = sorted({kunci(c, s, i, j) for c, s in B for i in range(round(s[0] / mn[0])) for j in range(round(s[1] / mn[1]))})
    Z = dict(zip(kol, await pg.evaluate('(p)=>__PS3.bmTopo.zz(p)', [list(k) for k in kol])))
    poly = [[EC - 50, NC - 70], [EC + 60, NC - 70], [EC + 60, NC + 40], [EC - 50, NC + 40]]

    def dalam(x, y):
        c = False
        for a in range(4):
            (x1, y1), (x2, y2) = poly[a], poly[(a + 1) % 4]
            if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
                c = not c
        return c

    def harap(mode, pol=False):
        v = 0.0
        for c, s in B:
            nx, ny, nz = (round(s[a] / mn[a]) for a in range(3))
            for i in range(nx):
                for j in range(ny):
                    k = kunci(c, s, i, j); zt, zd = Z[k]
                    if zt is None or (pol and not dalam(*k)) or (mode == 'des' and zd is None):
                        continue
                    for q in range(nz):
                        z = c[2] - s[2] / 2 + (q + .5) * mn[2]
                        if z <= zt and (mode == 'topo' or z >= zd):
                            v += mn[0] * mn[1] * mn[2]
        return v
    # dua panggilan beruntun: panggilan kedua jatuh saat hitungan sebelumnya (GT.busy) masih berjalan -> harus menunggu,
    # bukan membaca GT.dres yang masih kosong (CI Windows 20 Des 2026: "Cannot read properties of null (reading 'out')")
    ganda = await pg.evaluate("""()=>{const p=__PS3.bmTopo.run({md:'des'});
      return __PS3.bmTopo.run({md:'topo'}).then(r=>p.then(q=>[q,r]),e=>p.then(q=>[q,{err:String(e&&e.message||e)}]));}""")
    a = await pg.evaluate("()=>__PS3.bmTopo.run({md:'topo'})")
    d = await pg.evaluate("()=>__PS3.bmTopo.run({md:'des'})")
    p = await pg.evaluate("(p)=>__PS3.bmTopo.run({md:'topo',poly:p})", poly)
    lama = await pg.evaluate('()=>__PS3.bmTopo.cek(null)')
    hT, hD, hP = harap('topo'), harap('des'), harap('topo', True)
    dekat = lambda x, y: x is not None and abs(x - y) <= 1e-6 * max(1.0, abs(y))
    vd = d.get('vol') - d.get('unc', 0) if d.get('vol') is not None else None
    ok = (not ganda[0].get('err') and not ganda[1].get('err') and dekat(ganda[1].get('vol'), hT) and not a.get('err') and not d.get('err') and not p.get('err') and dekat(a.get('vol'), hT) and dekat(vd, hD)
          and dekat(p.get('vol'), hP) and hD > 0 and not er)
    await pg.close()
    return ok, {'di_bawah_topo_app_harap': [a.get('vol'), hT], 'desain_app_harap': [vd, hD], 'poligon_app_harap': [p.get('vol'), hP],
                'cara_lama_pusat_induk': lama and lama.get('vol'), 'galat': er[:3] or [a.get('err'), d.get('err'), p.get('err')], 'panggilan_beruntun': [x.get('err') or x.get('vol') for x in ganda]}


def tulis_mdl_gabungan(nama, kepala, lvmin=10):
    """Block model .mdl sintetis berisi blok GABUNGAN 384 x 384 x 192 m (level 2 dari kotak 1536 x 1536 x 768 m); sub-blok minimum model
    1,5 x 1,5 x 0,75 m (level 10). Empat blok bertemu di (EC - 20, NC - 20), jadi pusatnya > 170 m dari tengah area. Ukuran minimum
    diketahui dari header (kepala=True) atau dari satu blok minimum di sudut terjauh model (kepala=False)."""
    RT, O = (1536.0, 1536.0, 768.0), (EC - 788.0, NC - 788.0, 212.0)
    i32, f64 = (lambda v: struct.pack('>i', v)), (lambda v: struct.pack('>d', v))
    H = [b'### Block Model ###\nVersion 4.0\n', b'\0', nama.encode() + b'.mdl', b'\0', b'\0', i32(1) + i32(min(9, lvmin)) + i32(lvmin) if kepala else bytes(12)]
    H += [f64(v) for v in O + RT + RT] + [i32(0), i32(2)]
    for n, d in (('au', 0.0), ('sg', 2.6)):
        H += [n.encode(), b'\0', i32(0), i32(2), i32(2), f64(d), b'\0']
    H.append(i32(0)); out = bytearray(b''.join(H))

    def rec(lv, ix, iy, iz):
        dg = ixb = lo = 0
        for l in range(1, lv + 1):
            b = lv - l; d = (((ix >> b) & 1) << 2) | (((iy >> b) & 1) << 1) | ((iz >> b) & 1)
            if l <= 3:
                dg |= d << (3 * (l - 1))
            elif l <= 9:
                ixb |= d << (3 * (l - 4))
            else:
                lo |= d << (3 * (l - 10))
        out.extend(struct.pack('>II', (ixb << 14) | (dg << 5) | lv, lo) + f64(1.5) + f64(2.5))
    for q in range(64):
        if kepala or q != 63:
            rec(2, q >> 4, (q >> 2) & 3, q & 3)
    if not kepala:
        rec(10, 1023, 1023, 1023)
    out += b'\xff' * 8 + bytes(16)
    p = TMP / f'{nama}.mdl'; p.write_bytes(bytes(out)); return str(p), O


async def k45_blok_gabungan(ctx):
    """Bug 0.1.53 (audit dengan block model nyata, 30 Des 2026): blok gabungan ratusan meter dibuang bila PUSATNYA di luar jendela baca,
    ukuran sub-blok minimum diambil dari blok terkecil yang kebetulan termuat, dan satu blok dipecah paling banyak 65.536 bagian.
    Volume laporan harus sama dengan hitung ulang per sub-blok minimum model (1,5 x 1,5 x 0,75 m)."""
    info, ok = {}, True
    for kepala in (True, False):
        pg, er = await buka(ctx)
        await impor_topo(pg, tulis_str('topo_gabungan', lambda e, n: 290 + 0.04 * (e - E0 - 200)))
        await pg.set_input_files('#epf', tulis_pit_kotak('pit_gabungan')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
        mdl, O = tulis_mdl_gabungan('bm_gabungan', kepala)
        await pg.evaluate('()=>__PS3.bmTopo.open()'); await pg.set_input_files('#gtf', mdl); await tunggu(pg, '()=>__PS3.bmTopo.file()', 30)
        poly = [[EC - 31, NC - 33], [EC + 29, NC - 30], [EC + 30, NC + 31], [EC - 32, NC + 28]]
        K = [(O[0] + (i + .5) * 1.5, O[1] + (j + .5) * 1.5) for i in range(1024) for j in range(1024)
             if abs(O[0] + (i + .5) * 1.5 - EC) < 120 and abs(O[1] + (j + .5) * 1.5 - NC) < 120]
        Z = await pg.evaluate('(p)=>__PS3.bmTopo.zz(p)', K)

        def dalam(x, y):
            c = False
            for a in range(4):
                (x1, y1), (x2, y2) = poly[a], poly[(a + 1) % 4]
                if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
                    c = not c
            return c
        n = lambda z: max(0, math.floor((z - O[2]) / .75 - .5) + 1)  # jumlah pusat sub-blok di bawah / pada z
        hP = sum(n(zt) for k, (zt, zd) in zip(K, Z) if zt is not None and dalam(*k)) * 1.6875
        hD = sum(n(zt) - n(zd - 1e-9) for k, (zt, zd) in zip(K, Z) if zt is not None and zd is not None and zd < zt) * 1.6875
        p = await pg.evaluate("(p)=>__PS3.bmTopo.run({md:'topo',poly:p})", poly)
        d = await pg.evaluate("()=>__PS3.bmTopo.run({md:'des'})")
        vd = d['vol'] - d['unc'] if not d.get('err') else None
        dekat = lambda x, y: x is not None and y > 0 and abs(x - y) <= 1e-6 * y
        ok = ok and dekat(p.get('vol'), hP) and dekat(vd, hD) and d.get('unc') == 0 and not er
        info['header' if kepala else 'blok terjauh'] = {'poligon_app_harap': [p.get('vol') or p.get('err'), hP], 'desain_app_harap': [vd or d.get('err'), hD],
                                                        'tanpa_blok': d.get('unc'), 'galat': er[:3]}
        await pg.close()
    return ok, info


async def k46_shell_blok_gabungan(ctx):
    """Bug 0.1.53: optimasi pit shell menaruh satu blok utuh ke satu voxel menurut pusatnya, sehingga blok gabungan ratusan meter hilang dari
    grid (pusatnya di luar) atau menumpuk di satu sel. Model uji seluruhnya ore 1,5 g/t dengan SG 2,5: tiap sel shell harus berisi ore penuh,
    kecuali bagian di atas topografi (< 2 %)."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_shell_g', lambda e, n: 300 + 0.01 * (n - NC)))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_shell_g')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    mdl, _ = tulis_mdl_gabungan('bm_shell_g', True)
    await pg.evaluate('()=>__PS3.bmTopo.open()'); await pg.set_input_files('#gtf', mdl); await tunggu(pg, '()=>__PS3.bmTopo.file()', 30)
    await pg.evaluate("r=>__PS3.shell.poly(r)", [[[EC - 100, NC - 100], [EC + 100, NC - 100], [EC + 100, NC + 100], [EC - 100, NC + 100]]])
    await pg.evaluate("()=>__PS3.shell.set({pshb:5,pshmn:3,pshd:40,pshsg:2.5})")
    try:
        s = await pg.evaluate('()=>__PS3.shell.run()')
    except Exception as e:
        await pg.close(); return False, {'optimasi_gagal': str(e)[:300]}
    K = [{'rasio_ore': k['ore'] / (k['n'] * 125 * 2.5), 'waste': k['wv'], 'n': k['n']} for k in s['kand'] if k.get('n')]
    ok = bool(K) and s['best'] >= 0 and all(0.9 < k['rasio_ore'] <= 1 + 1e-6 and abs(k['waste']) < 0.02 * 125 * k['n'] for k in K) and not er
    await pg.close()
    return ok, {'kandidat': K[:3], 'terbaik': s['best'], 'galat': er[:2]}


async def k48_proporsional_blok_gabungan(ctx):
    """Bug 0.1.55: aturan proporsional menilai blok gabungan dari 4 x 4 kolom untuk seluruh blok, dengan poligon dan bench menurut pusatnya.
    Laporan harus sama dengan model yang sama yang dipecah ke blok minimum (6 x 6 x 3 m), dan volumenya = ruang antara kedua permukaan."""
    pg, er = await buka(ctx); info, ok = {}, True
    await impor_topo(pg, tulis_str('topo_prop', lambda e, n: 290 + 0.04 * (e - E0 - 200)))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_prop')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    mdl, O = tulis_mdl_gabungan('bm_prop', True, 8)
    await pg.evaluate('()=>__PS3.bmTopo.open()'); await pg.set_input_files('#gtf', mdl); await tunggu(pg, '()=>__PS3.bmTopo.file()', 30)
    K = [(O[0] + (i + .5) * 1.5, O[1] + (j + .5) * 1.5) for i in range(1024) for j in range(1024)
         if abs(O[0] + (i + .5) * 1.5 - EC) < 120 and abs(O[1] + (j + .5) * 1.5 - NC) < 120]
    ruang = sum(max(0, zt - zd) for zt, zd in await pg.evaluate('(p)=>__PS3.bmTopo.zz(p)', K) if zt is not None and zd is not None) * 2.25
    poly = [[EC - 31, NC - 33], [EC + 29, NC - 30], [EC + 30, NC + 31], [EC - 32, NC + 28]]
    JS = """async([o,c])=>{const G=__PS3.gt.S,hit=async()=>{const r=await __PS3.bmTopo.run(o);if(r.err)return r;const b={},R=G.dres;for(let i=0;i<R.vol.length;i++){const k=R.B[R.out[7*i]].lab;b[k]=(b[k]||0)+R.vol[i];}return {b,vol:r.vol,unc:r.unc};};
      __PS3.px.S.on=o.px;const a=await hit(),m=G.m;if(a.err)return a;
      const s=[6,6,3],P=[[],[],[]],I=[],L=[m.sx,m.sy,m.sz],C=[m.x,m.y,m.z];
      for(let b=0;b<m.n;b++){const n=s.map((v,k)=>Math.round(L[k][b]/v)),q=(k,i)=>C[k][b]-L[k][b]/2+(i+.5)*s[k];
        for(let i=0;i<n[0];i++){const x=q(0,i);if(Math.abs(x-c[0])>130)continue;for(let j=0;j<n[1];j++){const y=q(1,j);if(Math.abs(y-c[1])>130)continue;for(let k=0;k<n[2];k++){P[0].push(x);P[1].push(y);P[2].push(q(2,k));I.push(b);}}}}
      const num={};for(const k in m.num)num[k]=Float32Array.from(I,b=>m.num[k][b]);const F=v=>new Float32Array(I.length).fill(v);
      G.m={n:I.length,x:Float64Array.from(P[0]),y:Float64Array.from(P[1]),z:Float64Array.from(P[2]),sx:F(6),sy:F(6),sz:F(3),num,mdl:m.mdl};const p=await hit(),nk=G.m.n;G.m=m;return {a,p,n:[m.n,nk]};}"""
    for nm, o in (('desain TIN', {'md': 'des', 'px': True}), ('desain raster', {'md': 'des', 'px': False}), ('desain poligon', {'md': 'des', 'poly': poly, 'px': True}),
                  ('desain luar poligon', {'md': 'des', 'poly': poly, 'out': 1, 'px': True}), ('topografi poligon', {'md': 'topo', 'poly': poly, 'px': True})):
        r = await pg.evaluate(JS, [{**o, 'rule': 'prop'}, [EC, NC]])
        if r.get('err'):
            ok, info[nm] = False, r; continue
        a, p = r['a'], r['p']
        # tanpa desain: model terpecah hanya memuat 130 m di sekitar pusat, cukup untuk poligonnya
        beda = max(abs(a['b'].get(k, 0) - p['b'].get(k, 0)) for k in {*a['b'], *p['b']}); ok = ok and len(p['b']) > 2 and beda <= 1e-6 * p['vol']
        info[nm] = {'volume': [round(a['vol'], 3), round(p['vol'], 3)], 'beda_bench_terbesar': beda, 'blok': r['n'], 'tanpa_blok': a['unc']}
        if nm == 'desain TIN':
            info[nm]['ruang'] = ruang; ok = ok and a['unc'] == 0 and abs(a['vol'] - ruang) <= 1e-6 * ruang
    await pg.close()
    return ok and not er, {**info, 'galat': er[:3]}


async def k47_topo_rapat_lantai_lebar(ctx):
    """Bug 0.1.53 (audit data MDA nyata, 30 Des 2026): (1) topografi yang sebagian titiknya sangat rapat kehilangan hampir seluruh permukaan
    presisinya, karena batas buang segitiga = 8 x median sisi; laporan kurang 98 % tanpa peringatan. (2) raster desain impor membuang SEMUA
    segitiga > 30 m, jadi lantai lebar dan ruas string panjang berlubang. Acuan: bidang topografi dan pit kotak yang rumusnya diketahui."""
    ft = lambda e, n: 290 + 0.04 * (e - E0 - 200)
    p = pathlib.Path(tulis_str('topo_rapat', ft)); s = p.read_text(encoding='ascii').splitlines(); ujung = s.index('0, 0.000, 0.000, 0.000, END')
    rapat = []
    for j in range(200):
        rapat += [f'1, {N0 + 2 + j * .2:.3f}, {E0 + 2 + i * .2:.3f}, {ft(E0 + 2 + i * .2, 0):.3f},' for i in range(200)] + ['0, 0.000, 0.000, 0.000,']
    p.write_text('\n'.join(s[:ujung] + rapat + s[ujung:]), encoding='ascii')
    pit = tulis_pit_kotak('pit_rapat'); mdl, _ = tulis_mdl_gabungan('bm_rapat', True); galat = []
    m = 5 / math.tan(math.radians(70))

    def fd(e, n):  # RL pit kotak: lantai 80 x 80 m, 8 bench 5 m
        h = max(abs(e - EC), abs(n - NC)) - 40; k, r = divmod(max(h, 0), m + 4)
        return 260 + 5 * k + min(5, r / m * 5) if h > 0 else 260
    harap = sum(max(0, ft(x, 0) - fd(x, y)) for x in (EC - 100 + i + .5 for i in range(200)) for y in (NC - 100 + j + .5 for j in range(200)))
    h = {}
    for nm, masuk, on in (('presisi', '#epf', True), ('raster pit final', '#sff', False)):
        pg, er = await buka(ctx); await impor_topo(pg, str(p)); await pg.set_input_files(masuk, pit); await pg.wait_for_timeout(2500)
        await pg.evaluate('()=>__PS3.bmTopo.open()'); await pg.set_input_files('#gtf', mdl); await tunggu(pg, '()=>__PS3.bmTopo.file()', 30)
        await pg.evaluate('v=>{__PS3.px.S.on=v}', on); d = await pg.evaluate("()=>__PS3.bmTopo.run({md:'des'})"); h[nm] = d.get('vol') or d.get('err'); galat += er
        await pg.close()
    ok = all(isinstance(v, (int, float)) and abs(v / harap - 1) < 0.02 for v in h.values()) and not galat
    return ok, {'harap': harap, **h, 'galat': galat[:2]}


def tulis_str_rinci():
    """Desain bulanan sintetis: string 1 (crest, deskripsi 2 kolom), dua string 8 (batas desain, satu berdeskripsi, satu tanpa),
    lalu string 3 yang langsung menyusul string 8 tanpa record pemisah. Versi teks dan biner (record panjang berubah-ubah)."""
    S = [(1, [(EC + i * 10, NC, 300 - i) for i in range(3)], ['crest', 'B300']),
         (8, [(EC - 40, NC - 40, 260), (EC + 40, NC - 40, 260), (EC + 40, NC + 40, 260), (EC - 40, NC + 40, 260), (EC - 40, NC - 40, 260)], ['batas', 'SEP26', '']),
         (8, [(EC - 20, NC - 20, 255), (EC + 20, NC - 20, 255), (EC + 20, NC + 20, 255), (EC - 20, NC - 20, 255)], []),
         (3, [(EC, NC + 60, 270), (EC + 5, NC + 65, 271)], ['toe'])]
    hd = 'desain_bulanan,15-Dec-26,uji pembaca rinci,'
    T = [hd, '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000']
    bb = bytearray((hd + '\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\n').encode('ascii'))
    for k, (sn, P, D) in enumerate(S):
        for x, y, z in P:
            T.append(', '.join([str(sn), f'{y:.3f}', f'{x:.3f}', f'{z:.3f}'] + D))
            bb += struct.pack('>i3d', sn, y, x, z) + ','.join(D).encode('ascii') + b'\0'
        if k != 2:  # string 3 menyusul string 8 tanpa pemisah
            T.append('0, 0.000, 0.000, 0.000,')
            bb += struct.pack('>i3d', 0, 0, 0, 0) + b'\0'
    T.append('0, 0.000, 0.000, 0.000, END')
    bb += struct.pack('>i3d', 0, 0, 0, 0) + b'END\0'
    harap = [{'sn': sn, 'n': len(P), 'd': [x for x in D if x]} for sn, P, D in S]
    return '\r\n'.join(T).encode('ascii') + b'\r\n', bytes(bb), harap


async def k24_str_rinci(ctx):
    """Fitur 0.1.39 (umpan balik Mine Design Accuracy): pembaca .str BARU menyimpan nomor string (string 8 = batas desain) dan deskripsi
    D1..Dn, untuk teks maupun biner berdeskripsi; segmen baru saat nomor string berganti. Pembaca lama tetap ada dan tetap
    membaca koordinat yang sama (tidak diubah)."""
    pg, er = await buka(ctx)
    teks, biner, harap = tulis_str_rinci()
    hasil = {}
    for nm, b in (('desain.str', teks), ('desain_biner.str', biner)):
        hasil[nm] = await pg.evaluate('([b,nm])=>__PS3.strRinci(b,nm)', [list(b), nm])
    def cocok(r):
        B = r['baru']
        return (len(B) == len(harap) and all(s['sn'] == h['sn'] and len(s['p']) == h['n'] and all(d == h['d'] for d in s['d'])
                                             for s, h in zip(B, harap))
                and abs(B[1]['p'][0][0] - (EC - 40)) < 1e-6 and abs(B[1]['p'][0][1] - (NC - 40)) < 1e-6 and B[1]['p'][0][2] == 260)
    lama_sama = all(sum(len(l) for l in r['lama']) == sum(h['n'] for h in harap) for r in hasil.values())
    ok = all(cocok(r) for r in hasil.values()) and lama_sama and not er
    await pg.close()
    return ok, {nm: [(s['sn'], len(s['p']), s['d'][0] if s['d'] else None) for s in r['baru']] for nm, r in hasil.items()} | {
        'lama_titik': [sum(len(l) for l in r['lama']) for r in hasil.values()], 'galat': er[:3]}


BLOK_SUSUT = """(()=>{const x=[],y=[],z=[],vol=[],gr=[];for(let e=%f;e<%f;e+=5)for(let n=%f;n<%f;n+=5)for(let zz=180;zz<305;zz+=5){const xc=e+2.5,yc=n+2.5,zc=zz+2.5;x.push(xc);y.push(yc);z.push(zc);vol.push(125);
 gr.push(Math.hypot(xc-%f,yc-%f)<15&&zc>280&&zc<300?3:0.1);}
 return {n:x.length,x:Float64Array.from(x),y:Float64Array.from(y),z:Float64Array.from(z),vol:Float64Array.from(vol),sg:null,gr:Float64Array.from(gr)};})()""" % (
    EC - 150, EC + 150, NC - 150, NC + 150, EC, NC)


async def k25_kaji_ulang_susut(ctx):
    """Kaji ulang pit final (shrinkage): block model terbaru hanya menyisakan ore dangkal di tengah pit final. Mode Pushback + pendalaman
    tidak bisa mengecil (tidak ada perluasan yang untung); mode Kaji ulang menilai ulang sisa pit final di bawah topografi as-built
    sehingga desain baru LEBIH KECIL dari pit final. Tombol berlabel 'Jadikan desain baru (dari lantai shell)'."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_susut', lambda e, n: 300 + 0.01 * (n - NC)))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_susut')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    await pg.evaluate("b=>__PS3.shell.blocks(eval(b))", BLOK_SUSUT)
    await pg.evaluate("r=>__PS3.shell.poly(r)", [[[EC - 120, NC - 120], [EC + 120, NC - 120], [EC + 120, NC + 120], [EC - 120, NC + 120]]])
    await pg.evaluate("()=>__PS3.shell.set({pshmn:3})")
    push = await pg.evaluate('()=>__PS3.shell.run()')
    lab_push = (await pg.inner_text('#pshds')).strip()
    await pg.evaluate("()=>{const e=document.getElementById('pshmd');e.value='ulang';e.dispatchEvent(new Event('change'));}")
    ul = await pg.evaluate('()=>__PS3.shell.run()')
    lab_ul = (await pg.inner_text('#pshds')).strip()
    d = await pg.evaluate('()=>__PS3.shell.design()') if ul['best'] >= 0 else {}
    susut = bool(d.get('ulang')) and d['eval']['ton'] < 0.8 * d['final']['ton'] and d['eval']['ore'] > 0
    ok = (ul['best'] >= 0 and susut and lab_ul == '⇲ Jadikan desain baru (dari lantai shell)'
          and lab_ul != lab_push and not er)
    await pg.close()
    return ok, {'push_best': push['best'], 'ulang_best': ul['best'], 'label_push': lab_push, 'label_ulang': lab_ul,
                'desain': d and {k: d.get(k) and {q: d[k].get(q) for q in ('ton', 'ore', 'g')} for k in ('eval', 'final')}, 'galat': er[:2]}


async def k26_catchment_urungkan(ctx):
    """0.1.41: catchment bisa diurungkan. Hitung (tombol) → hapus titik batas → ganti nama; Urungkan (tombol & Ctrl+Z) mengembalikan
    nama, titik batas, lalu hasil kosong; project baru mengosongkan riwayat."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_ctun', z_dua_cekungan))
    await pg.evaluate("()=>{__PS3.ct.open();document.getElementById('ctfl').value='2';}")
    await pg.click('#ctgo'); await pg.wait_for_timeout(500)
    await pg.evaluate("()=>document.getElementById('cpmk').click()"); await pg.wait_for_timeout(800)
    if not await pg.evaluate("()=>!!document.getElementById('ctun')"):
        await pg.close(); return False, {'alasan': 'tombol Urungkan catchment tidak ada', 'galat': er[:2]}
    arcs = await pg.evaluate('()=>__PS3.ct.arcs()'); nv0 = sum(len(a['v']) for a in arcs)
    mid = next((a['v'][len(a['v']) // 2] for a in arcs if len(a['v']) > 4), None)
    hapus = mid is not None and await pg.evaluate('(v)=>__PS3.ct.del(v)', mid)
    await pg.evaluate("()=>__PS3.ct.rename(0,'Sump uji')"); n = await pg.evaluate('()=>__PS3.ct.nUndo()')
    await pg.focus('#ctun'); await pg.keyboard.press('Control+z'); await pg.wait_for_timeout(300)
    nm = await pg.evaluate('()=>__PS3.ct.save().C[0].nm')
    await pg.click('#ctun'); await pg.wait_for_timeout(300)
    nv = sum(len(a['v']) for a in await pg.evaluate('()=>__PS3.ct.arcs()'))
    await pg.click('#ctun'); await pg.wait_for_timeout(300)
    kosong = await pg.evaluate('()=>__PS3.ct.save()===null')
    habis = await pg.evaluate("()=>document.getElementById('ctun').disabled")
    ok = hapus and n == 3 and nm != 'Sump uji' and nv == nv0 and kosong and habis and not er
    await pg.close()
    return ok, {'langkah': n, 'nama_setelah_ctrl_z': nm, 'titik': [nv0, nv], 'kosong': kosong, 'tombol_mati': habis, 'galat': er[:2]}


async def k27_demo_w_kaji_ulang(ctx):
    """0.1.41: demo bab W memperagakan Kaji ulang pit final (langkah 13), lalu mode kembali ke Pushback; tanpa galat."""
    pg, er = await buka(ctx)
    await pg.evaluate("""()=>{window.__SEC=[];new MutationObserver(()=>{const t=document.getElementById('dmoTi').textContent;
      const s=document.getElementById('dmoSec').textContent+' | '+t;if(window.__SEC[window.__SEC.length-1]!==s)window.__SEC.push(s);})
      .observe(document.getElementById('dmoTi'),{childList:true,characterData:true,subtree:true});window.__DSELESAI=false;
      __PS3.demo.spd(8);__PS3.demo.play(22,23).then(()=>{window.__DSELESAI=true;},e=>{window.__DGAGAL=String(e);window.__DSELESAI=true;});}""")
    selesai = await tunggu(pg, '()=>window.__DSELESAI', 900)
    sec = await pg.evaluate('()=>window.__SEC'); md = await pg.evaluate("()=>document.getElementById('pshmd').value")
    gagal = await pg.evaluate('()=>window.__DGAGAL||null')
    l13 = [x for x in sec if x.startswith('W · Optimasi pit shell 13')]
    ok = selesai and any('Kaji ulang pit final' in x for x in l13) and any('Jadikan desain baru' in x for x in l13) and md == 'push' and not gagal and not er
    await pg.close()
    return ok, {'selesai': selesai, 'langkah_13': l13, 'mode_akhir': md, 'jumlah_langkah': len(sec), 'gagal': gagal, 'galat': er[:3]}


async def k28_aturan_tambang(ctx):
    """0.1.42 (pemilik: "berfikir sebagai mine planner"): jadwal otomatis bawaan tidak lagi membuka bench sebagai lubang di tengah pit.
    Konfigurasi baru menyalakan bench atas dulu + akses + drop cut dari jalan + lantai kerja ≥ 3 blok. Pada demo bab U: setiap bench
    dibuka di dekat jalan angkut desain, bench di atasnya sudah tergali ≥ 3 blok (atau < 3 bila memang hanya sebanyak itu), tanpa
    pelonggaran; dengan aturan mati (perilaku lama) ada bench yang dibuka jauh dari jalan dan sebelum bench atas melebar."""
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(20,21);}')
    if not await tunggu(pg, "()=>!!(window.__PS3.ap&&__PS3.ap.res())", 900):
        await pg.close(); return False, {'alasan': 'jadwal otomatis demo bab U tidak siap'}
    await pg.evaluate('()=>{try{__PS3.demo.spd(0);}catch(_){}}'); await pg.wait_for_timeout(1500)
    def jalan(sq):
        return pg.evaluate("sq=>{__PS3.ap.set({sq});__PS3.ap.run();return {buka:__PS3.ap.buka(),relax:__PS3.ap.relax(),res:__PS3.ap.res()};}", sq)
    baru = await jalan({'prec': True, 'acc': True, 'ramp': True, 'lead2': 3})
    lama = await jalan({'prec': False, 'acc': False, 'ramp': False, 'lead2': 0})
    bk = baru['buka']
    ok_baru = (len(bk) > 3 and all(b['ramp'] is not False for b in bk) and all(b['atas'] >= min(3, b['adaAtas']) for b in bk)
               and baru['relax'] == 0 and baru['res']['left'] == 0)
    lama_buruk = any(b['ramp'] is False for b in lama['buka']) or any(b['atas'] < min(3, b['adaAtas']) for b in lama['buka'])
    ok = ok_baru and lama_buruk and not er
    await pg.close()
    return ok, {'bench_dibuka': [(b['k'], b['ramp'], b['atas'], b['adaAtas']) for b in bk], 'relax': baru['relax'], 'sisa': baru['res']['left'],
                'lama_dibuka': [(b['k'], b['ramp'], b['atas']) for b in lama['buka']], 'galat': er[:2]}


async def k29_demo_j_atas_ke_bawah(ctx):
    """0.1.43 (pemilik, gambar referensi: lubang/sumur di tengah pit): demo bab J (Klik blok) dulu menggali parit tangga dari
    jalan angkut sampai dasar pit sebelum bench atas dilebarkan. Kini urutan klik bench demi bench: bench k baru dimulai
    setelah semua blok bench di atasnya, dan tiap bench dimulai dari kolom ramp (drop cut)."""
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(9,10);}')
    ok = await tunggu(pg, "()=>!!(window.__PS3._urutJ)", 600)
    u = await pg.evaluate('()=>window.__PS3._urutJ||[]') if ok else []
    try:
        await pg.evaluate('()=>__PS3.demo.stop&&__PS3.demo.stop()')
    except Exception:
        pass
    naik = sum(1 for a, b in zip(u, u[1:]) if b > a)
    await pg.close()
    return (len(u) > 50 and naik == 0 and not er), {'blok': len(u), 'naik_bench': naik, 'awal': u[:12], 'galat': er[:2]}


async def k30_demo_bahasa_inggris(ctx):
    """0.1.44 (pemilik: "Teks keterangan Inggris tidak ada di aplikasi"): dengan bahasa English, demo Rainbow (bab Q) tampil
    dengan keterangan Inggris dan antarmuka Inggris; selesai demo bahasa tetap English. Dulu demo memaksa semua ke Indonesia."""
    pg, er = await buka(ctx)
    await pg.evaluate("()=>{__PS3.lang('en');__PS3.demo.spd(8);void __PS3.demo.play(16,17);}")
    ok_ti = await tunggu(pg, "()=>document.getElementById('dmoTi').textContent.trim()==='1 · Topography before − after'", 600)
    await pg.wait_for_timeout(1500)
    ui = await pg.evaluate("()=>document.body.innerText.includes('Surface A')")
    tx = await pg.evaluate("()=>document.getElementById('dmoTx').textContent")
    try:
        await pg.evaluate('()=>__PS3.demo.stop&&__PS3.demo.stop()')
    except Exception:
        pass
    selesai = await tunggu(pg, "()=>!__PS3.demo.st().on", 900)
    lang = await pg.evaluate("()=>__PS3.lang()")
    await pg.close()
    return (ok_ti and ui and 'mined volume' in tx and lang == 'en' and not er), {'judul_en': ok_ti, 'ui_en': ui, 'teks': tx[:90], 'lang_akhir': lang, 'galat': er[:2]}


async def k31_cincin_halus(ctx):
    """0.1.48: penghalusan string tertutup tanpa titik tetap (bench melingkar penuh, garis potong topografi). Dulu penyederhanaan
    garis mengukur jarak ke ruas titik awal -> titik akhir yang panjangnya nol: semua titik dibuang dan cincin tinggal satu garis."""
    pg, er = await buka(ctx)
    d = await pg.evaluate("""()=>{const L=P=>{let a=0;for(let i=1;i<P.length;i++)a+=P[i-1][0]*P[i][1]-P[i][0]*P[i-1][1];return Math.abs(a/2);};
      return [[10,45,35],[24,80,80],[6,60,40]].map(([n,a,b])=>{const P=[];for(let i=0;i<=n;i++){const w=(i%n)*2*Math.PI/n;P.push([500000+a*Math.cos(w),9100000+b*Math.sin(w),260]);}
        const Q=P.map(p=>[p[0]-500000,p[1]-9100000]),r=__PS3.sm.line(P,3,null,true,true);if(!r)return {n:0,rasio:1,geser:0,tutup:true};
        const Z=r.Z.map(p=>[p[0]-500000,p[1]-9100000]);let g=0;for(const p of r.P){let m=1e9;for(let i=1;i<Z.length;i++){const u=Z[i-1],v=Z[i],dx=v[0]-u[0],dy=v[1]-u[1],q=[p[0]-500000,p[1]-9100000];
          const t=Math.max(0,Math.min(1,((q[0]-u[0])*dx+(q[1]-u[1])*dy)/((dx*dx+dy*dy)||1)));m=Math.min(m,Math.hypot(u[0]+dx*t-q[0],u[1]+dy*t-q[1]));}g=Math.max(g,m);}
        return {n:Z.length,rasio:L(Z)/L(Q),geser:g,tutup:Math.hypot(Z[0][0]-Z[Z.length-1][0],Z[0][1]-Z[Z.length-1][1])<1e-9};});}""")
    ok = all(q['n'] > 5 and 0.95 < q['rasio'] < 1.01 and q['geser'] < 3.1 and q['tutup'] for q in d) and not er
    await pg.close()
    return ok, {'cincin': d, 'galat': er[:2]}


async def k32_kunci_bench_dalam(ctx):
    """0.1.48: mengunci bench yang bukan teratas ke satu periode. Dulu bench teratas kolom itu tidak pernah terjadwal dan blok yang
    dikunci bisa tergali dua kali. Kini semua blok terjadwal tepat satu kali dan blok terkunci selesai pada periodenya."""
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(14,15);}')
    if not await tunggu(pg, "()=>!!document.getElementById('apsum')&&!!(window.__PS3.ap&&__PS3.ap.res())", 600):
        await pg.close(); return False, {'alasan': 'panel jadwal otomatis demo bab O tidak siap', 'galat': er[:3]}
    await pg.evaluate('()=>{try{__PS3.demo.spd(0);}catch(_){}}'); await pg.wait_for_timeout(1500)
    d = await pg.evaluate("""()=>{const A=__PS3.ap,hit=()=>{const B=A.blok(),r=A.res();return {n:B.length,sisa:B.filter(q=>q.p==null).map(q=>q.key),bukan1:B.filter(q=>Math.abs(q.f-1)>1e-4).map(q=>[q.key,+q.f.toFixed(3)]),stop:r.stop||null};};
      A.set({tg:{lock:'sr',srmax:0,gmin:0,gmax:0,ore:0,oremax:0,bcm:0}});A.kunci([]);A.run();const dasar=hit(),B=A.blok(),K=new Map();for(const q of B){const c=q.s+'|'+q.b;(K.get(c)||K.set(c,[]).get(c)).push(q);}
      const kol=[...K.values()].sort((a,b)=>b.length-a.length)[0].sort((a,b)=>a.k-b.k),uji=[];
      for(const [nm,q] of [['terbawah',kol[0]],['kedua dari atas',kol[kol.length-2]]]){A.kunci([[q.key,3]]);A.run();const h=hit();h.nm=nm;h.kunci=q.key;h.p=A.blok().find(x=>x.key===q.key).p;uji.push(h);}
      A.kunci([]);return {tinggi:kol.length,dasar,uji};}""")
    baik = lambda h: not h['sisa'] and not h['bukan1'] and not h['stop']
    ok = d['tinggi'] > 2 and baik(d['dasar']) and all(baik(h) and h['p'] == 3 for h in d['uji']) and not er
    await pg.close()
    return ok, {**d, 'galat': er[:2]}


async def k33_lini_waktu_gulir(ctx):
    """0.1.48: lini waktu jadwal bisa digulir dengan roda tetikus, tidak melompat ke awal saat periode diklik, dan periode terpilih
    selalu terlihat (tombol ▶| / putar). Dulu roda tidak berpengaruh dan setiap klik mengembalikan guliran ke 0."""
    pg, er = await buka(ctx)
    await pg.evaluate('()=>{__PS3.demo.spd(8);void __PS3.demo.play(14,15);}')
    if not await tunggu(pg, "()=>!!document.getElementById('apsum')&&!!(window.__PS3.ap&&__PS3.ap.res())", 600):
        await pg.close(); return False, {'alasan': 'panel jadwal otomatis demo bab O tidak siap', 'galat': er[:3]}
    await pg.evaluate('()=>{try{__PS3.demo.spd(0);}catch(_){}}'); await pg.wait_for_timeout(1500)
    # jadwal harian disusun di sini: di mesin lambat (CI) demo bisa baru sampai jadwal mingguan 15 periode, lini waktunya terlalu pendek
    n = await pg.evaluate("()=>{const A=__PS3.ap;A.set({cal:{t:'hari'},tg:{lock:'sr',srmax:0,gmin:0,gmax:0,ore:0,oremax:0,bcm:0}});A.kunci([]);A.run();return A.res().n;}")
    await pg.evaluate("()=>{document.getElementById('pltl').lastElementChild.scrollLeft=0}"); await pg.wait_for_timeout(200)
    S = """()=>{const d=document.getElementById('pltl').lastElementChild,r=d.getBoundingClientRect(),t=[...d.children],c=t.find(x=>x.style.borderTopWidth&&x.style.borderLeftWidth==='2px'),q=c&&c.getBoundingClientRect();
      return {sl:d.scrollLeft,maks:d.scrollWidth-d.clientWidth,x:r.left+200,y:r.top+20,pilih:c?+c.dataset.tp:-1,tampak:!!q&&q.left>=r.left-1&&q.right<=r.right+1};}"""
    a = await pg.evaluate(S)
    await pg.mouse.move(a['x'], a['y']); await pg.mouse.wheel(0, 600); await pg.wait_for_timeout(400); b = await pg.evaluate(S)
    await pg.evaluate("()=>{document.getElementById('pltl').lastElementChild.scrollLeft=600}"); await pg.wait_for_timeout(200)
    await pg.mouse.click(a['x'], a['y']); await pg.wait_for_timeout(400); c = await pg.evaluate(S)
    for _ in range(12):
        await pg.click('#pltl [data-tk="next"]')
    await pg.wait_for_timeout(300); d = await pg.evaluate(S)
    ok = (n > 40 and a['maks'] > 1000 and b['sl'] - a['sl'] > 300 and abs(c['sl'] - 600) < 2 and c['pilih'] > 3 and c['tampak']
          and d['pilih'] == c['pilih'] + 12 and d['tampak'] and not er)
    await pg.close()
    return ok, {'periode': n, 'awal': a, 'roda': b, 'klik': c, 'maju_12': d, 'galat': er[:2]}


async def k34_volume_pit_impor(ctx):
    """0.1.49: volume pit impor sejak pertama dibuka. Dulu segitiga bersisi > 40 m dibuang saat impor, sehingga lantai lebar
    (80 x 80 m) hilang dari volume sampai pit diedit atau project dibuka ulang."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_volimp', lambda e, n: 300.0))
    await pg.set_input_files('#epf', tulis_pit_kotak('pit_volimp')); await tunggu(pg, '()=>__PS3.shell.floor()===260', 30)
    vol = await pg.evaluate('()=>__PS3.ed().base.vol.tot')
    # volume pasti: lantai RL 260 selebar 80 m, 8 bench 5 m muka 70 derajat (limas terpancung), berm 4 m, topografi rata RL 300
    hw, pasti = 40.0, 0.0
    for _ in range(8):
        hc = hw + 5 / math.tan(math.radians(70)); a, b = (2 * hw) ** 2, (2 * hc) ** 2
        pasti += 5 / 3 * (a + b + math.sqrt(a * b)); hw = hc + 4
    await pg.close()
    return abs(vol / pasti - 1) < 0.01 and not er, {'volume': vol, 'pasti': pasti, 'galat': er[:2]}


async def k35_rl_penghubung(ctx):
    """0.1.49: jalan penghubung dua lantai yang digambar mengambil RL lantai dari area terdekat. Dulu RL-nya kosong dan jalan tidak berpengaruh."""
    pg, er = await buka(ctx)
    kotak = lambda e, n: [[e - 30, n - 30], [e + 30, n - 30], [e + 30, n + 30], [e - 30, n + 30]]
    pj = {'app': 'pit-studio', 'v': 1, 'name': 'uji penghubung', 'O': [EC, NC, 250], 'topo': [], 'prm': {}, 'rOn': True, 'dir': '1', 'ovr': [], 'sect': [], 'mode': 'new',
          'base': {'kind': 'poly', 'mode': 'bot', 'z': 200, 'src': kotak(EC - 80, NC), 'extra': [{'kind': 'poly', 'z': 230, 'src': kotak(EC + 80, NC)}]}}
    f = TMP / 'penghubung.pit.json'; f.write_text(json.dumps(pj), encoding='utf-8')
    await pg.set_input_files('#pjo', str(f)); await pg.wait_for_timeout(1500)
    z = await pg.evaluate("([a,b])=>{const o=[];for(const [p,q] of [[a,b],[b,a]]){__PS3.lnk.set(p,q);o.push(__PS3.lnk.st().z0);}return o;}", [[EC - 50, NC + 7], [EC + 50, NC + 7]])
    await pg.close()
    return z == [200, 230] and not er, {'rl': z, 'galat': er[:2]}


async def edit_pit(ctx, nama, baris, klik):
    """Pit impor dari `baris` (.str) di topografi rata RL 300 -> tombol edit ditekan -> hasil edit."""
    pg, er = await buka(ctx)
    await impor_topo(pg, tulis_str('topo_' + nama, lambda e, n: 300.0))
    p = TMP / f'{nama}.str'; p.write_text('\r\n'.join(baris) + '\r\n', encoding='ascii')
    await pg.set_input_files('#epf', str(p)); await pg.wait_for_function('()=>__PS3.dbg.ed()?.base', timeout=30000)
    r = await pg.evaluate("""async klik=>{const v0=__PS3.dbg.ed().base.vol.tot,n0=__PS3.dbg.ed().base.S.length;for(const [id,v] of klik){const e=document.getElementById(id);if(v===null)e.click();else e.value=v;}
      for(let i=0;i<300&&!__PS3.dbg.ed().out;i++)await new Promise(r=>setTimeout(r,100));const o=__PS3.dbg.ed().out;
      const zf=Math.min(...__PS3.dbg.ed().base.S.map(s=>s.z)),A=[],B=[];/* celah = ujung tepi jalan bawah ke ujung tepi jalan atas di RL lantai lama */
      for(const s of o?o.S:[]){const p=s.pts[0],q=s.pts[s.pts.length-1];if(s.closed||(s.t!=='road'&&s.t!=='old')||Math.abs(p[2]-q[2])<.5)continue;for(const [u,w] of [[p,q],[q,p]])if(Math.abs(u[2]-zf)<.05)(w[2]>zf?A:B).push(u);}
      const celah=A.length&&B.length?Math.max(...B.map(p=>Math.min(...A.map(q=>Math.hypot(p[0]-q[0],p[1]-q[1]))))):null;
      return {celah,v0,n0,vol:o?o.vol.tot:null,zmin:o?o.zmin:null,jalan:o?o.S.filter(s=>s.t==='road').length:0,
        berm:o?(()=>{const L=s=>Math.abs(s.pts.reduce((a,p,i)=>{const q=s.pts[(i+1)%s.pts.length],c=s.pts[0];return a+(p[0]-c[0])*(q[1]-c[1])-(q[0]-c[0])*(p[1]-c[1]);},0)/2),m={};for(const s of o.S)if(s.t!=='floor'&&s.pts.length>3&&s.pts.every(p=>Math.abs(p[2]-s.pts[0][2])<.02))(m[Math.round(s.pts[0][2])]??=[]).push(L(s));return Object.keys(m).filter(z=>Math.max(...m[z])-Math.min(...m[z])>200).map(Number);})():[]};}""", klik)
    await pg.close()
    r['galat'] = er[:2]; return r


async def k36_pita_jalan(ctx):
    """0.1.49: jalan pit impor yang disimpan sebagai pita tertutup (ekspor "Tutup string") terbaca sebagai jalan lama dan diteruskan
    saat pit diperdalam. Dulu dilewati, sehingga bench baru tanpa jalan."""
    L = pathlib.Path(tulis_pit_kotak('pit_pita')).read_text(encoding='ascii').splitlines()[:-1]
    # ramp 10%, lebar 12 m, dari lantai RL 260 menyusuri dinding utara ke timur 40 m
    a = [(EC - 30 + 5 * i, NC + 40, 260 + .5 * i) for i in range(13)]; b = [(e, n - 12, z) for e, n, z in a]
    L += [f'2, {n:.3f}, {e:.3f}, {z:.3f},' for e, n, z in a + b[::-1] + a[:1]] + ['0, 0.000, 0.000, 0.000,', '0, 0.000, 0.000, 0.000, END']
    r = await edit_pit(ctx, 'pit_pita', L, [['edz', '250'], ['edgo', None]])
    return r['zmin'] == 250 and r['jalan'] >= 2 and not r['galat'], r


async def k37_pushback_terbuka(ctx):
    """0.1.49: Push Back pit yang semua string-nya terbuka (sisi timurnya disambung pit lain). Dulu permukaannya kosong, volume 0."""
    L = pathlib.Path(tulis_pit_kotak('pit_buka')).read_text(encoding='ascii').splitlines()[:2]; hw, z = 40.0, 260.0
    def busur(h, zz):
        for i in range(25):
            s = i / 24 * 6 * h  # sisi atas -> kiri -> bawah, terbuka di timur
            e, n = (h - s, h) if s <= 2 * h else (-h, 3 * h - s) if s <= 4 * h else (s - 5 * h, -h)
            L.append(f'1, {NC + n:.3f}, {EC + e:.3f}, {zz:.3f},')
        L.append('0, 0.000, 0.000, 0.000,')
    busur(hw, z)
    for k in range(8):
        hc = hw + 5 / math.tan(math.radians(70)); busur(hc, z + 5); hw = hc + 4; z += 5
        if k < 7:
            busur(hw, z)
    r = await edit_pit(ctx, 'pit_buka', L + ['0, 0.000, 0.000, 0.000, END'], [['erd', '10'], ['epush', None]])
    return bool(r['vol']) and r['vol'] > r['v0'] > 0 and not r['galat'], r


async def k39_berm_pit_impor(ctx):
    """0.1.50: berm terbawah pit impor hilang saat pit diperdalam (RL-nya menjadi RL acuan, yang dikecualikan isBerm), dan lantai lama
    di RL berm tersambung langsung ke dinding baru: dinding 45 m tanpa berm padahal rencana 15 m."""
    L = [f'pit_berm3,01-Dec-26,pit sintetis,', '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000']; hw, z = 40.0, 240.0
    def ring(h, zz):
        L.extend(f'1, {NC + b:.3f}, {EC + a:.3f}, {zz:.3f},' for a, b in [(-h, -h), (h, -h), (h, h), (-h, h), (-h, -h)]); L.append('0, 0.000, 0.000, 0.000,')
    ring(hw, z)
    for k in range(1, 13):  # bench 5 m, muka 65 derajat, berm 4 m tiap 3 bench: RL 255, 270, 285
        z += 5; hw += 5 / math.tan(math.radians(65)); ring(hw, z)
        if k % 3 == 0 and k < 12:
            hw += 4; ring(hw, z)
    r = await edit_pit(ctx, 'pit_berm3', L + ['0, 0.000, 0.000, 0.000, END'], [['pH', '5'], ['pA', '65'], ['pB', '4'], ['pN', '3'], ['edz', '225'], ['edgo', None]])
    return r['zmin'] == 225 and {240, 255, 270, 285} <= set(r['berm']) and not r['galat'], r


async def k38_ramp_luar_buntu(ctx):
    """0.1.49: "ramp di luar" direkomendasikan padahal jalannya berhenti jauh di atas lantai (yang diperiksa hanya bibir pit).
    Desain dibandingkan sungguhan; lalu hasil yang sama dengan jalan yang diputus di atas lantai."""
    h = TMP / 'ps_kait.html'; subprocess.run([sys.executable, str(REPO / 'pitstudio-rs/alat/buat_html_uji.py'), str(HTML), str(h)], check=True, stdout=subprocess.DEVNULL)
    d = json.loads(gzip.decompress((REPO / 'pitstudio-rs/data/proyek/k.pit.json.gz').read_bytes()))
    src = [[500820, 9100560], [500990, 9100540], [501010, 9100650], [500900, 9100700], [500810, 9100660]]
    d.update(rOn=True, base={'kind': 'poly', 'src': src, 'z': 330, 'zBot': 290, 'mode': 'top', 'extra': []})
    f = TMP / 'ramp_luar.pit.json'; f.write_text(json.dumps(d), encoding='utf-8')
    p, err = await ctx.new_page(), []
    p.on('pageerror', lambda e: err.append(str(e))); p.on('dialog', lambda x: asyncio.ensure_future(x.accept()))
    await p.goto(h.as_uri()); await p.wait_for_timeout(1500); await p.set_input_files('#pjo', str(f)); await p.wait_for_timeout(3500)
    r = await p.evaluate("""()=>window.__T(`(()=>{runNew();const c=roRun(),s=/Rekomendasi:/.test(roHtml(c)),B=curR().B,zs=[...new Set(B.map(b=>b.zt))].sort((a,b)=>a-b);
      const P=B.map(b=>b.zt<zs[3]?Object.assign({},b,{roads:[]}):b),ada=typeof roBuntu==='function',z=ada?roBuntu(P):null;
      const c2=Object.assign({},c,{bO:z,warn:['Lantai belum punya akses jalan']});return {ada,utuh:ada&&roBuntu(B)===null,putus:z===zs[3],saran:s,saranPutus:/Rekomendasi:/.test(roHtml(c2))};})()`)""")
    await p.close()
    return r['saran'] and not r['saranPutus'] and r['utuh'] and r['putus'] and not err, {**r, 'galat': err[:2]}


async def k40_batas_topo_lereng(ctx):
    """0.1.51: mode Batas topo di topografi miring — berm mengikuti RL (dulu mengikuti jarak dari batas, hilang/pindah di sisi yang
    permukaannya berbeda) dan sudut muka bench di batuan sama dengan rencana di semua sisi (dulu menyimpang belasan derajat)."""
    h = TMP / 'ps_kait.html'; subprocess.run([sys.executable, str(REPO / 'pitstudio-rs/alat/buat_html_uji.py'), str(HTML), str(h)], check=True, stdout=subprocess.DEVNULL)
    d = json.loads(gzip.decompress((REPO / 'pitstudio-rs/data/proyek/k.pit.json.gz').read_bytes()))
    src = [[500830, 9100560], [500990, 9100560], [500990, 9100680], [500830, 9100680]]
    d.update(rOn=False, ovr=[], base={'kind': 'poly', 'src': src, 'z': 300, 'zBot': 325, 'mode': 'topo', 'extra': []})
    f = TMP / 'topo_miring.pit.json'; f.write_text(json.dumps(d), encoding='utf-8')
    p, err = await ctx.new_page(), []
    p.on('pageerror', lambda e: err.append(str(e))); p.on('dialog', lambda x: asyncio.ensure_future(x.accept()))
    await p.goto(h.as_uri()); await p.wait_for_timeout(1500); await p.set_input_files('#pjo', str(f)); await p.wait_for_timeout(3500)
    r = await p.evaluate("""()=>window.__T(`(()=>{for(const [k,v] of [['pH',5],['pA',65],['pB',4],['pN',3],['pss',0]])if($(k))$(k).value=v;
      topoZ=(x,y)=>345+0.15*(x-500910)+0.1*(y-9100620);BASE._ta=null;runNew();const B=curR().B.slice().sort((a,b)=>a.zt-b.zt);
      const toW=q=>[q.X/CS+O[0],q.Y/CS+O[1]],J=(q,R)=>{let d=1e9;for(const r of R)for(let i=0;i<r.length;i++){const a=toW(r[i]),b=toW(r[(i+1)%r.length]),u=[b[0]-a[0],b[1]-a[1]],l=u[0]*u[0]+u[1]*u[1]||1,t=Math.max(0,Math.min(1,((q[0]-a[0])*u[0]+(q[1]-a[1])*u[1])/l));d=Math.min(d,Math.hypot(a[0]+t*u[0]-q[0],a[1]+t*u[1]-q[1]));}return d;};
      /* 8 titik tengah sisi lurus tiap ring, hanya yang batuannya masih >= 1 m di atas RL yang diukur */
      const T=R=>{const o=[];for(const r of R)for(let i=0;i<r.length;i++){const a=toW(r[i]),b=toW(r[(i+1)%r.length]),l=Math.hypot(b[0]-a[0],b[1]-a[1]);if(l>8)for(const t of [.35,.5,.65])o.push([a[0]+t*(b[0]-a[0]),a[1]+t*(b[1]-a[1])]);}return o;};
      const sudut=[],berm={};for(let i=0;i<B.length;i++){for(const q of T(B[i].toe))if(topoZ(q[0],q[1])>B[i].zc+3)sudut.push(Math.atan2(B[i].zc-B[i].zt,J(q,B[i].crest))*180/Math.PI);
       if(B[i+1])for(const q of T(B[i].crest))if(topoZ(q[0],q[1])>B[i].zc+3)(berm[B[i].zc]=berm[B[i].zc]||[]).push(J(q,B[i+1].toe));}
      return {n:sudut.length,dari:Math.min(...sudut),sampai:Math.max(...sudut),berm:Object.fromEntries(Object.entries(berm).map(([z,v])=>[z,[Math.min(...v),Math.max(...v)].map(x=>+x.toFixed(2))]))};})()`)""")
    await p.close()
    ok = r['n'] > 20 and r['dari'] > 63 and r['sampai'] < 67 and len(r['berm']) >= 4 and not err
    for z, (a, b) in r['berm'].items():
        w = 4 if (float(z) - 300) % 15 == 0 else 0  # berm hanya di RL 330, 345, … di semua sisi
        ok = ok and abs(a - w) < 0.3 and abs(b - w) < 0.3
    return ok, {**r, 'galat': err[:2]}


async def k41_ramp_luar_tepi_pendek(ctx):
    """0.1.51: "Bandingkan ramp di luar poligon" berhenti dengan galat bila tepi luar jalan punya titik lebih sedikit dari tepi dalam."""
    h = TMP / 'ps_kait.html'; subprocess.run([sys.executable, str(REPO / 'pitstudio-rs/alat/buat_html_uji.py'), str(HTML), str(h)], check=True, stdout=subprocess.DEVNULL)
    d = json.loads(gzip.decompress((REPO / 'pitstudio-rs/data/proyek/k.pit.json.gz').read_bytes()))
    src = [[500820, 9100560], [500990, 9100540], [501010, 9100650], [500900, 9100700], [500810, 9100660]]
    d.update(rOn=True, base={'kind': 'poly', 'src': src, 'z': 330, 'zBot': 305, 'mode': 'top', 'extra': []})
    f = TMP / 'tepi_pendek.pit.json'; f.write_text(json.dumps(d), encoding='utf-8')
    p, err = await ctx.new_page(), []
    p.on('pageerror', lambda e: err.append(str(e))); p.on('dialog', lambda x: asyncio.ensure_future(x.accept()))
    await p.goto(h.as_uri()); await p.wait_for_timeout(1500); await p.set_input_files('#pjo', str(f)); await p.wait_for_timeout(3500)
    r = await p.evaluate("""()=>window.__T(`(()=>{runNew();let n=0;for(const b of curR().B)for(const r of b.roads||[])if(r.in&&r.out&&r.out.length>3){r.out.pop();n++;}
      try{const x=roRunB();return {n,ring:!!(x&&x.ring)};}catch(e){return {n,galat:e.message};}})()`)""")
    await p.close()
    return r['n'] > 0 and r.get('ring') and not err, {**r, 'halaman': err[:2]}


async def k42_jalan_perdalam_menyambung(ctx):
    """0.1.52: ujung bawah jalan lama dan ujung atas jalan baru bertemu di RL lantai lama saat pit diperdalam. Dulu bergeser satu lebar jalan (+ berm)."""
    L = pathlib.Path(tulis_pit_kotak('pit_sambung')).read_text(encoding='ascii').splitlines()[:-1]
    a = [(EC - 30 + 5 * i, NC + 40, 260 + .5 * i) for i in range(13)]; b = [(e, n - 12, z) for e, n, z in a]
    for q in (a, b):
        L += [f'2, {n:.3f}, {e:.3f}, {z:.3f},' for e, n, z in q] + ['0, 0.000, 0.000, 0.000,']
    L += ['0, 0.000, 0.000, 0.000, END']
    r = await edit_pit(ctx, 'pit_sambung', L, [['edz', '250'], ['edgo', None]])
    return r['zmin'] == 250 and r['celah'] is not None and r['celah'] < 1 and not r['galat'], r


async def buka_kait(ctx, nama, ubah):
    """demo K + `ubah` dibuka di HTML berkait `__T`; mengembalikan (halaman, galat)"""
    h = TMP / f'ps_kait_{nama}.html'; subprocess.run([sys.executable, str(REPO / 'pitstudio-rs/alat/buat_html_uji.py'), str(HTML), str(h)], check=True, stdout=subprocess.DEVNULL)
    d = json.loads(gzip.decompress((REPO / 'pitstudio-rs/data/proyek/k.pit.json.gz').read_bytes())); d.update(ubah)
    f = TMP / f'{nama}.pit.json'; f.write_text(json.dumps(d), encoding='utf-8')
    p, err = await ctx.new_page(), []
    p.on('pageerror', lambda e: err.append(str(e))); p.on('dialog', lambda x: asyncio.ensure_future(x.accept()))
    await p.goto(h.as_uri()); await p.wait_for_timeout(1500); await p.set_input_files('#pjo', str(f)); await p.wait_for_timeout(3500)
    return p, err


async def k43_lereng_azimut(ctx):
    """0.1.53: sudut muka dan berm tiap dinding mengikuti sektor azimutnya (dari dasar dan Batas topo), dengan dan tanpa transisi."""
    src = [[500780, 9100540], [500980, 9100540], [500980, 9100680], [500780, 9100680]]
    # sisi utara menghadap selatan (180°), timur menghadap barat (270°), barat menghadap timur (90°); sisi selatan ikut umum
    saz = [dict(nm='Utara', az0=135, az1=225, A=45, B=8, z0=None, z1=None), dict(nm='Timur', az0=225, az1=315, A=70, B=5), dict(nm='Barat', az0=45, az1=135, A=55)]
    p, err = await buka_kait(ctx, 'azimut', dict(rOn=False, ovr=[], sect=[], saz=saz, sazl=20))
    r = await p.evaluate("""s=>window.__T(`(()=>{for(const [k,v] of [['pH',5],['pA',65],['pB',4],['pN',3],['pss',0],['psb',0],['ptf',0],['pZmax','']])if($(k))$(k).value=v;
      const S=${JSON.stringify(s)},out={};topoZ=()=>340;topoMask=()=>[toC([[0,0],[1e6,0],[1e6,1e7],[0,1e7]])];topoAbove=()=>[];
      const ukur=()=>{const B=curR().B.slice().sort((a,b)=>a.zt-b.zt),W=q=>[q.X/CS+O[0],q.Y/CS+O[1]],J=(q,R)=>{let d=1e9;for(const r of R)for(let i=0;i<r.length;i++){const a=W(r[i]),b=W(r[(i+1)%r.length]),u=[b[0]-a[0],b[1]-a[1]],l=u[0]*u[0]+u[1]*u[1]||1,t=Math.max(0,Math.min(1,((q[0]-a[0])*u[0]+(q[1]-a[1])*u[1])/l));d=Math.min(d,Math.hypot(a[0]+t*u[0]-q[0],a[1]+t*u[1]-q[1]));}return d;};
       const m={u:[[],[]],t:[[],[]],s:[[],[]],b:[[],[]]};
       B.forEach((b,i)=>{for(const r of b.crest){for(let k=0;k<r.length;k++){const a=W(r[k]),c=W(r[(k+1)%r.length]),dx=c[0]-a[0],dy=c[1]-a[1],l=Math.hypot(dx,dy);if(l<20||Math.min(Math.abs(dx),Math.abs(dy))>0.02*l)continue;
         const q=[(a[0]+c[0])/2,(a[1]+c[1])/2],K=Math.abs(dx)>Math.abs(dy)?(q[1]>9100610?'u':'s'):(q[0]>500880?'t':'b');m[K][0].push(Math.atan2(b.zc-b.zt,J(q,b.toe))*180/Math.PI);if(B[i+1]){const e=J(q,B[i+1].toe);if(e>0.5)m[K][1].push(e);}}}});
       const md=v=>{v.sort((x,y)=>x-y);return v.length?+v[v.length>>1].toFixed(2):null;};return Object.fromEntries(Object.entries(m).map(([k,v])=>[k,v.map(md)]));};
      for(const [nm,mode,z] of [['dasar','bot',300],['topo','topo',300]])for(const L of [0,20]){BASE={kind:'poly',src:S,z,mode,extra:[]};BASE._ta=null;baseApply();if(typeof AZL!=='undefined')AZL=L;runNew();out[nm+L]=ukur();}
      out.baris=document.querySelectorAll('#azl .lrow').length;out.csv=typeof azCSV==='function'?azCSV(curR()).split(String.fromCharCode(13,10)).filter(x=>/^Azimut;[UTB]/.test(x)):[];return out;})()`)""", src)
    await p.close()
    ok = r['baris'] == 3 and len(r['csv']) == 3 and not err
    for k in ('dasar0', 'dasar20', 'topo0', 'topo20'):
        for s, (a, b) in dict(u=(45, 8), t=(70, 5), s=(65, 4), b=(55, 4)).items():
            x = r[k][s]; ok = ok and x[0] is not None and x[1] is not None and abs(x[0] - a) < 0.7 and abs(x[1] - b) < 0.2
    return ok, {**r, 'galat': err[:2]}


async def k44_isian_kosong_dibuka_ulang(ctx):
    """0.1.53: isian kosong tersimpan sebagai `null` dan dulu terbaca 0 saat project dibuka lagi — zona tanpa batas RL tidak berlaku,
    aturan per bench yang hanya mengisi sudut mendapat berm 0 m."""
    zona = [dict(nm='Zona A', ring=[[500000, 9100000], [501600, 9100000], [501600, 9101200], [500000, 9101200]], A=45, B=None, N=None, z0=None, z1=None)]
    p, err = await buka_kait(ctx, 'isian_kosong', dict(rOn=False, sect=zona, ovr=[dict(z0=300, z1=305, A=55, B=None, N=None, bench=True, bt='', zn='')]))
    r = await p.evaluate("""()=>window.__T(`(()=>({zona:secAt(320).length,berm:prmAt(302).B,umum:+$('pB').value}))()`)""")
    await p.close()
    return r['zona'] == 1 and r['berm'] == r['umum'] and not err, {**r, 'galat': err[:2]}


async def main():
    print(f'Uji regresi Pit Studio {VER}: {HTML}')
    TA = tulis_str('topo_a', z_dua_cekungan); TB = tulis_str('topo_b', z_galian); ORT = tulis_png('orto_uji'); AN = tulis_aneh()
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
        jalur += [('9 berkas masukan aneh ditolak dengan pesan jelas', lambda: k9_berkas_aneh(ctx, AN)),
                  ('10 project rusak ditolak, project terbuka utuh', lambda: k10_project_rusak(ctx, AN, TA)),
                  ('11 log galat: baris diterjemahkan ke berkas sumber', lambda: k11_log_galat(ctx)),
                  ('12 cadangan otomatis 3 versi + Pulihkan', lambda: k12_cadangan(br, TA, TB)),
                  ('13 demo video bab V tidak mengubah data pengguna', lambda: k13_demo_video(br)),
                  ('14 tombol Demo memuat semua bab A–W + Perkenalan menu', lambda: k14_tombol_demo(ctx)),
                  ('15 optimasi pit shell (pencarian lantai pitshell): rugi = tanpa shell + saran; untung = shell -> desain', lambda: k15_pit_shell(ctx)),
                  ('16 kuncian Grade tidak lebih buruk dari tanpa kunci di 4 tanggal mulai', lambda: k16_kunci_grade_tanggal(ctx)),
                  ('17 optimasi pit shell: ekspor STR/DTM + outline, cek volume, simpan -> buka project', lambda: k17_shell_ekspor_project(ctx)),
                  ('18 tampilan Industri + aksesibilitas: tree keyboard, label, skala 150 %, kurangi gerakan, logo putih', lambda: k18_tampilan_akses(ctx)),
                  ('19 kartu demo ringkas di area 3D kosong + kamus EN/ES/SU teks baru', lambda: k19_kartu_demo_kamus(ctx)),
                  ('20 skala warna kadar viridis/cividis, waste abu, angka tabel rata kanan mono', lambda: k20_skala_warna_kadar(ctx)),
                  ('21 tampilan Solid: klik blok tidak terhalang tutupan topografi', lambda: k21_solid_klik(ctx)),
                  ('22 laporan block model di bawah topografi + batas poligon (aturan Surpac)', lambda: k22_laporan_bm_topo(ctx)),
                  ('23 blok induk octree dipecah ke sub-blok minimum (di bawah topografi, desain, poligon)', lambda: k23_blok_induk(ctx)),
                  ('24 pembaca .str rinci: nomor string + deskripsi (teks & biner)', lambda: k24_str_rinci(ctx)),
                  ('25 kaji ulang pit final: shrinkage -> desain baru lebih kecil, label tombol', lambda: k25_kaji_ulang_susut(ctx)),
                  ('26 catchment bisa diurungkan (tombol & Ctrl+Z)', lambda: k26_catchment_urungkan(ctx)),
                  ('27 demo bab W memperagakan kaji ulang pit final', lambda: k27_demo_w_kaji_ulang(ctx)),
                  ('28 aturan tambang jadwal otomatis: drop cut dari jalan, lantai kerja, tanpa lubang', lambda: k28_aturan_tambang(ctx)),
                  ('29 demo J Klik blok: bench demi bench dari atas, tanpa parit tangga', lambda: k29_demo_j_atas_ke_bawah(ctx)),
                  ('30 demo berbahasa Inggris: keterangan & antarmuka EN', lambda: k30_demo_bahasa_inggris(ctx)),
                  ('31 string tertutup (bench melingkar) tidak runtuh saat dihaluskan', lambda: k31_cincin_halus(ctx)),
                  ('32 kunci bench yang bukan teratas: semua blok terjadwal tepat sekali', lambda: k32_kunci_bench_dalam(ctx)),
                  ('33 lini waktu jadwal: roda tetikus, tidak melompat, periode terpilih terlihat', lambda: k33_lini_waktu_gulir(ctx)),
                  ('34 volume pit impor benar sejak dibuka (lantai lebar ikut dihitung)', lambda: k34_volume_pit_impor(ctx)),
                  ('35 jalan penghubung mengambil RL lantai area terdekat', lambda: k35_rl_penghubung(ctx)),
                  ('36 jalan pit impor berbentuk pita tertutup diteruskan saat diperdalam', lambda: k36_pita_jalan(ctx)),
                  ('37 Push Back pit yang string-nya terbuka', lambda: k37_pushback_terbuka(ctx)),
                  ('38 ramp di luar tidak direkomendasikan bila jalannya tidak sampai lantai', lambda: k38_ramp_luar_buntu(ctx)),
                  ('39 berm pit impor tetap ada saat diperdalam', lambda: k39_berm_pit_impor(ctx)),
                  ('40 Batas topo di topografi miring: berm per RL dan sudut muka sesuai rencana', lambda: k40_batas_topo_lereng(ctx)),
                  ('41 ramp di luar poligon: tepi luar jalan lebih pendek dari tepi dalam', lambda: k41_ramp_luar_tepi_pendek(ctx)),
                  ('42 jalan baru menyambung ujung jalan lama saat pit diperdalam', lambda: k42_jalan_perdalam_menyambung(ctx)),
                  ('43 lereng menurut azimut: sudut muka dan berm tiap arah dinding sesuai sektornya', lambda: k43_lereng_azimut(ctx)),
                  ('44 isian geoteknik kosong tetap kosong setelah project dibuka ulang', lambda: k44_isian_kosong_dibuka_ulang(ctx)),
                  ('45 blok gabungan ratusan meter: volume laporan = hitung ulang per sub-blok minimum model', lambda: k45_blok_gabungan(ctx)),
                  ('46 optimasi pit shell: blok gabungan dibagi ke semua sel yang diisinya', lambda: k46_shell_blok_gabungan(ctx)),
                  ('47 topografi bertitik rapat dan lantai pit lebar: permukaan laporan utuh', lambda: k47_topo_rapat_lantai_lebar(ctx)),
                  ('48 aturan proporsional: blok gabungan = model terpecah ke blok minimum', lambda: k48_proporsional_blok_gabungan(ctx))]
        if HANYA:
            jalur = [j for j in jalur if j[0].split()[0] in HANYA]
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
