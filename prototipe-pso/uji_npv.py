"""Uji Jadwal & NPV dan sensitivitas Pit Shell Optimization. Model sintetis (fiktif).
NPV dihitung ulang secara independen di Python dari data per bench tiap shell.
Jalankan: python uji_npv.py   (butuh: pip install playwright)"""
import math, os, re, sys, tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket)
    gagal += 0 if ok else 1


def dekat(a, b, rel=1e-6):
    return abs(a - b) <= rel * max(1.0, abs(a), abs(b))


def py_npv(benches, R, P, r, modal):
    """benches: [(tot, ore, v)] berurutan; arus kas merata selama waktu tambang bench (diskonto kontinu per tahun majemuk)"""
    t, npv = 0.0, -modal
    for tot, ore, v in benches:
        if not tot > 0: continue
        d = max(tot / R if R > 0 else 0, ore / P if P > 0 else 0)
        if not d > 0: continue
        f = ((1 + r) ** -t - (1 + r) ** -(t + d)) / (d * math.log(1 + r)) if r > 0 else 1
        npv += v * f; t += d
    return npv, t


def bench_list(b, prev=None):
    nz = len(b['tot']); g = lambda n, k: b[n][k] - (prev[n][k] if prev else 0)
    return [(g('tot', k), g('ore', k), g('rv', k) - g('pc', k) - g('tb', k)) for k in range(nz - 1, -1, -1)]


BANGKU = "__pso.hasil.shell.map(s=>({tot:Array.from(s.bangku.tot),ore:Array.from(s.bangku.ore),rv:Array.from(s.bangku.rv),pc:Array.from(s.bangku.pc),tb:Array.from(s.bangku.tb),st:s.st}))"

with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    tmp = Path(tmp)
    b = pw.chromium.launch(**KROM)
    ctx = b.new_context(viewport={'width': 1500, 'height': 900}, accept_downloads=True)
    pg = ctx.new_page()
    err = []
    pg.on('pageerror', lambda e: err.append(str(e)))
    pg.on('console', lambda m: err.append(m.text) if m.type == 'error' and 'Failed to load resource' not in m.text else None)
    pg.goto(HTML); pg.wait_for_timeout(500)

    # ---- 1. rumus arus kas
    a = pg.evaluate("__pso.npv.alir([{tot:3e6,ore:0,v:100}],{kapTambang:3e6,kapProses:0,diskon:10,modal:0})")
    hasil('satu tahun, 10 %: NPV = 100·(1−1/1,1)/ln 1,1', dekat(a['npv'], 100 * (1 - 1 / 1.1) / math.log(1.1)) and dekat(a['tahun'], 1), a['npv'])
    a = pg.evaluate("__pso.npv.alir([{tot:3e6,ore:0,v:100},{tot:6e6,ore:0,v:-50}],{kapTambang:3e6,kapProses:0,diskon:0,modal:20})")
    hasil('diskonto 0: NPV = jumlah arus kas − modal; umur 3 tahun', dekat(a['npv'], 30) and dekat(a['tahun'], 3) and [round(x, 6) for x in a['tahunan']] == [100, -25, -25], a)
    a = pg.evaluate("__pso.npv.alir([{tot:1e6,ore:9e5,v:10}],{kapTambang:3e6,kapProses:3e5,diskon:0,modal:0})")
    hasil('kapasitas proses membatasi waktu (ore / kapasitas proses)', dekat(a['tahun'], 3), a['tahun'])

    # ---- 2. shell bersarang sintetis
    pg.evaluate("Object.assign(__pso.nilai,{mode:'bersarang',sumber:'sintetis'});__pso.bangunFormulir();__pso.jalankan()")
    pg.wait_for_function('__pso.hasil&&__pso.hasil.shell.length&&__pso.npv.data', timeout=180000); pg.wait_for_timeout(200)
    S = pg.evaluate(BANGKU)
    # ore & nilai per bench memakai klasifikasi harga dasar (RF 1); st.ore memakai klasifikasi pada RF shell itu
    ok = all(dekat(sum(s['tot']), s['st']['tot'])
             and dekat(sum(s['rv']) - sum(s['pc']) - sum(s['tb']), s['st']['nilaiDasar'], 1e-6) for s in S)
    rf1 = pg.evaluate("__pso.hasil.shell.findIndex(s=>s.rf===1)")
    hasil('data per bench menjumlah ke tonase & nilai harga dasar tiap shell (ore pada RF 1)', ok and len(S) == 7 and dekat(sum(S[rf1]['ore']), S[rf1]['st']['ore']))
    n = pg.evaluate('({...__pso.nilai})'); R, P, r, M0 = n['kapTambang'], n['kapProses'], n['diskon'] / 100, n['modal']
    app = pg.evaluate('__pso.npv.data')
    buruk = [py_npv(bench_list(s), R, P, r, M0) for s in S]
    baik = []
    for i in range(len(S)):
        L = []
        for j in range(i + 1): L += bench_list(S[j], S[j - 1] if j else None)
        baik.append(py_npv(L, R, P, r, M0)[0])
    hasil('NPV kasus terburuk = hitungan Python independen', all(dekat(app[i]['terburuk'], buruk[i][0]) and dekat(app[i]['tahun'], buruk[i][1]) for i in range(len(S))),
          [round(x[0] / 1e6, 2) for x in buruk])
    hasil('NPV kasus terbaik = hitungan Python independen', all(dekat(app[i]['terbaik'], baik[i]) for i in range(len(S))), [round(x / 1e6, 2) for x in baik])
    hasil('terbaik ≥ terburuk; shell pertama sama', dekat(app[0]['terbaik'], app[0]['terburuk']) and all(x['terbaik'] >= x['terburuk'] - 1 for x in app))
    th = pg.evaluate("[...document.querySelectorAll('#tShell thead th')].map(t=>t.textContent)")
    td = pg.evaluate("[...document.querySelectorAll('#tShell tbody tr:last-child td.npv')].map(t=>t.textContent)")
    hasil('tabel shell memuat NPV terbaik / terburuk / umur', th[-3:] == ['NPV terbaik', 'NPV terburuk', 'Umur thn'] and len(td) == 3 and td[0] != '–', td)
    # parameter NPV diubah tanpa menjalankan ulang optimasi
    h0 = pg.evaluate('__pso.hasil')['detik']
    pg.evaluate("__pso.pilihGrup('Jadwal & NPV')"); pg.fill('#p_diskon', '0'); pg.wait_for_timeout(150)
    app0 = pg.evaluate('__pso.npv.data')
    hasil('diskonto 0 (isian): NPV terburuk = nilai harga dasar, tanpa optimasi ulang',
          all(dekat(app0[i]['terburuk'], S[i]['st']['nilaiDasar'], 1e-6) for i in range(len(S))) and pg.evaluate('__pso.hasil')['detik'] == h0
          and pg.evaluate("!document.querySelector('#bJalan').disabled"))
    pg.fill('#p_diskon', '8'); pg.fill('#p_kapProses', '0'); pg.wait_for_timeout(150)
    hasil('kapasitas proses 0 = tanpa batas: umur = tonase / kapasitas tambang',
          all(dekat(x['tahun'], S[i]['st']['tot'] / R, 1e-9) for i, x in enumerate(pg.evaluate('__pso.npv.data'))))
    pg.fill('#p_kapProses', str(P)); pg.wait_for_timeout(150)
    # ---- 3. sensitivitas
    sens = pg.evaluate('__pso.npv.sensitivitas'); g = {x['id']: x['nilai'] for x in sens['garis']}
    tengah = all(dekat(v[3], sens['dasar']) for v in g.values())
    naik = all(g['harga'][j] < g['harga'][j + 1] for j in range(6)) and all(g[k][j] > g[k][j + 1] for k in ('proses', 'tambang', 'diskon') for j in range(6))
    hasil('sensitivitas: titik 0 % = NPV dasar; harga naik → NPV naik; biaya & diskonto naik → NPV turun', tengah and naik and sens['shell'] == 6)
    lin = [g['harga'][j] - g['harga'][3] for j in range(7)]
    hasil('harga: perubahan NPV linear (klasifikasi ore tetap)', all(dekat(lin[j], lin[4] * (j - 3), 1e-6) for j in range(7)))
    baris = pg.evaluate("[...document.querySelectorAll('#tSens tbody tr')].map(r=>[...r.cells].map(c=>c.textContent))")
    LBL = {'harga': 'Harga logam / recovery', 'proses': 'Biaya proses', 'tambang': 'Biaya tambang', 'diskon': 'Tingkat diskonto', 'kapasitas': 'Kapasitas tambang & proses'}
    urut = [LBL[k] for k in sorted(g, key=lambda k: -abs(g[k][5] - g[k][1]))]
    hasil('tabel sensitivitas di tab Data: 5 variabel diurutkan dari ayunan ±20 % terbesar', not pg.evaluate("document.querySelector('#blokSens').hidden") and [x[0] for x in baris] == urut, ([x[0] for x in baris], urut, {k: round(abs(g[k][5]-g[k][1])/1e6,2) for k in g}))
    pg.keyboard.press('Control+7'); pg.wait_for_timeout(200)
    hasil('Ctrl+7 membuka grafik sensitivitas', pg.evaluate("document.querySelector('#vpIsi').dataset.tampil") == 'sens' and pg.is_visible('#cSens'))
    pg.select_option('#kasusSens', 'terburuk'); pg.wait_for_timeout(100)
    hasil('pilihan kasus terburuk mengubah dasar sensitivitas', dekat(pg.evaluate('__pso.npv.sensitivitas.dasar'), app[6]['terburuk']))
    pg.select_option('#kasusSens', 'terbaik')
    pg.click('#pProp .tab[data-tab=data]'); pg.click('#tShell tbody tr >> nth=2'); pg.wait_for_timeout(150)
    hasil('memilih shell lain memperbarui sensitivitas', pg.evaluate('__pso.npv.sensitivitas.shell') == 2 and 'RF 0.7' in pg.inner_text('#judulSens'))
    # grafik shell (pit-by-pit) tidak melampaui panelnya (dulu kanvas memanjang dan label sumbu bawah terpotong)
    pg.evaluate("__pso.aturVp('grafik')"); pg.wait_for_timeout(300); pg.evaluate("__pso.aturVp('grafik')"); pg.wait_for_timeout(300)
    kv = pg.evaluate("(()=>{const c=document.querySelector('#grafik').getBoundingClientRect(),p=document.querySelector('#paneGrafik').getBoundingClientRect();return [c.bottom,p.bottom];})()")
    hasil('grafik shell muat di panel (label sumbu bawah terlihat)', kv[0] <= kv[1] + 1, kv)
    # ---- 4. ekspor & simpan
    with pg.expect_download() as dl:
        pg.click('#eRingkas')
    csv = Path(dl.value.path()).read_text().splitlines()
    hasil('ringkasan shell CSV memuat NPV', csv[0].endswith('npv_terbaik_usd,npv_terburuk_usd,umur_tahun') and len(csv[1].split(',')) == 14, csv[0])
    u = pg.evaluate('(async()=>Array.from(await __pso.tulisProyek()))()')
    sebelum = pg.evaluate('__pso.npv.data')
    pg.reload(); pg.wait_for_timeout(400)
    pg.evaluate('async a=>{await __pso.bacaProyek(new Uint8Array(a));__pso.npv.perbarui();}', u); pg.wait_for_timeout(200)
    sesudah = pg.evaluate('__pso.npv.data')
    hasil('simpan → buka .owproj: data per bench & NPV identik', sesudah == sebelum)
    # proyek lama tanpa parameter Jadwal & NPV: diisi bawaan
    pg.evaluate("""(async()=>{for(const k of ['kapTambang','kapProses','diskon','modal']) delete __pso.nilai[k];
      const u=await __pso.tulisProyek(); await __pso.bacaProyek(u);})()""")
    hasil('proyek lama tanpa parameter NPV memakai nilai bawaan', pg.evaluate('[__pso.nilai.kapTambang,__pso.nilai.diskon]') == [3000000, 8])
    # ---- 5. pushback: satu shell, terbaik = terburuk
    pg.evaluate("""Object.assign(__pso.nilai,{mode:'pushback',modePit:'sintetis',lebarLantai:30,srMaks:12});__pso.wilayah={x1:10200,x2:10450,y1:20150,y2:20350};
      __pso.bangunFormulir();__pso.modelKotor();__pso.jalankan()""")
    pg.wait_for_function("__pso.hasil&&__pso.hasil.param&&__pso.hasil.param.mode==='pushback'&&!document.querySelector('#bJalan').disabled", timeout=240000)
    d = pg.evaluate('__pso.npv.data')
    hasil('pushback: NPV terbaik = terburuk (satu shell)', len(d) == 1 and dekat(d[0]['terbaik'], d[0]['terburuk']) and d[0]['tahun'] > 0, d[0] if d else None)
    # ---- 6. bahasa Inggris
    pg.evaluate("__pso.aturBahasa('en')"); pg.wait_for_timeout(150)
    t = pg.inner_text('#tShell thead') + ' ' + pg.inner_text('#blokSens') + ' ' + pg.inner_text('#paneSens .alat')
    hasil('EN: NPV & sensitivitas berbahasa Inggris', 'NPV best' in t and 'Metal price / recovery' in t and 'Best (nested pushbacks)' in t
          and not re.search(r'\b(terbaik|terburuk|Biaya|Harga|Kasus|Variabel)\b', t), t[:200])
    pg.evaluate("__pso.aturBahasa('id')")
    hasil('tanpa galat halaman', not err, '; '.join(err[:3]))
    b.close()

print('SELESAI:', 'semua lulus' if not gagal else f'{gagal} gagal')
sys.exit(1 if gagal else 0)
