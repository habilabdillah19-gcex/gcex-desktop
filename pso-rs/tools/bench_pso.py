"""Uji performa PSO: versi HTML/JS (Chromium, mesin yang sama dengan Electron) vs native Rust, studi kasus SAMA.
Data SINTETIS (model bawaan, fiktif). Butuh: playwright, cargo.
Jalankan: python pso-rs/tools/bench_pso.py [--ulang 3] [--keluar hasil.json]
Tiap kasus: proses baru per versi; median dari N ulangan; memori = puncak (Rust VmHWM; Chromium jumlah PSS semua proses)."""
import os, sys, json, time, argparse, subprocess, threading, statistics
from pathlib import Path
from playwright.sync_api import sync_playwright

AKAR = Path(__file__).resolve().parents[2]
HTML = (AKAR / 'prototipe-pso' / 'Pit_Shell_Optimization.html').resolve().as_uri()
KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
BENCH = AKAR / 'pso-rs' / 'target' / 'release' / 'examples' / ('bench.exe' if os.name == 'nt' else 'bench')
UK = lambda nx, ny, nz: {'nx': nx, 'ny': ny, 'nz': nz}
KASUS = [
    ('S', 'Kecil 30×24×14', {**UK(30, 24, 14)}),
    ('M', 'Sedang 60×50×28', {**UK(60, 50, 28)}),
    ('L', 'Besar 100×80×40', {**UK(100, 80, 40)}),
    ('M-ult', 'Sedang, ultimate pit', {**UK(60, 50, 28), 'mode': 'ultimate'}),
    ('M-pb', 'Sedang, pushback lantai min.', {**UK(60, 50, 28), 'mode': 'pushback', 'lebarLantai': 30, 'minOreLantai': 2, 'srMaks': 10}),
]

JS = """async([o,ulang])=>{
 unduh=()=>{}; Object.assign(__pso.nilai,o); const T={}, c=(k,d)=>(T[k]=T[k]||[]).push(d/1000), now=()=>performance.now();
 const tunggu=()=>new Promise(r=>{const b=document.querySelector('#bJalan');
   const ob=new MutationObserver(()=>{if(!b.disabled){ob.disconnect();r();}}); ob.observe(b,{attributes:true});});
 let R=null;
 for(let u=0;u<ulang;u++){
  __pso.modelKotor(); let t=now(); await siapkanModel(); c('model',now()-t);
  t=now(); const w=tunggu(); __pso.jalankan(); await w; c('alur',now()-t); c('mesin',HASIL.detik*1000);
  t=now(); hitungNPV(); hitungSensitivitas(); c('npv',now()-t);
  t=now(); let nstr=0; const u0=unduh; unduh=(n,isi)=>{nstr+=(isi.size??isi.length);}; eksporStr(); c('strdtm',now()-t); await new Promise(r=>setTimeout(r,400)); /* .dtm diunduh 300 ms kemudian; teksnya sudah dibangun */
  t=now(); const r=bangunMdl(); c('mdl',now()-t); unduh=()=>{};
  t=now(); const u8=await tulisProyek(); c('simpan',now()-t);
  t=now(); await bacaProyek(u8); c('buka',now()-t);
  const M=MODEL,H=HASIL; R={blok:M.nx*M.ny*M.nz,shell:H.shell.length,simpul:H.simpul,tot:H.shell.map(s=>s.st.tot),nilai:H.shell.map(s=>s.st.nilai),
    mask:H.shell.map(s=>s.mask.reduce((a,b)=>a+b,0)),str_b:nstr,mdl_b:r.blob.size,owproj_b:u8.length};
 }
 return {t:T,hasil:R};}"""


def pss_chromium():
    tot = 0
    if not os.path.isdir('/proc'):   # Windows: memori tidak diukur
        return 0
    for p in os.listdir('/proc'):
        if not p.isdigit():
            continue
        try:
            if 'chrom' not in Path(f'/proc/{p}/cmdline').read_bytes().decode(errors='ignore').lower():
                continue
            for l in Path(f'/proc/{p}/smaps_rollup').read_text().splitlines():
                if l.startswith('Pss:'):
                    tot += int(l.split()[1])
        except OSError:
            pass
    return tot


def ukur_js(par, ulang):
    with sync_playwright() as p:
        b = p.chromium.launch(**KROM)
        pg = b.new_page(); gal = []
        pg.on('pageerror', lambda e: gal.append(str(e)))
        t0 = time.perf_counter(); pg.goto(HTML); pg.wait_for_function('window.__pso'); muat = time.perf_counter() - t0
        pg.wait_for_timeout(800)
        dasar = pss_chromium(); puncak = [dasar]; jalan = [True]
        def sampel():
            while jalan[0]:
                puncak[0] = max(puncak[0], pss_chromium()); time.sleep(0.05)
        th = threading.Thread(target=sampel); th.start()
        try:
            d = pg.evaluate(JS, [par, ulang])
        finally:
            jalan[0] = False; th.join()
        b.close()
        assert not gal, gal
        d['mem_kb'] = puncak[0]; d['mem_dasar_kb'] = dasar; d['muat_s'] = muat
        return d


def ukur_rs(par, ulang):
    out = subprocess.run([str(BENCH), json.dumps(par), str(ulang)], capture_output=True, text=True, check=True).stdout
    d = json.loads(out); d['mem_kb'] = d.pop('vmhwm_kb'); return d


def main():
    ap = argparse.ArgumentParser(); ap.add_argument('--ulang', type=int, default=3); ap.add_argument('--keluar', default=str(AKAR / 'pso-rs' / 'tools' / 'bench_hasil.json'))
    a = ap.parse_args()
    subprocess.run(['cargo', 'build', '--release', '--example', 'bench', '-q'], cwd=AKAR / 'pso-rs', check=True)
    semua = []
    for kid, judul, par in KASUS:
        js, rs = ukur_js(par, a.ulang), ukur_rs(par, a.ulang)
        hj, hr = js['hasil'], rs['hasil']
        sama = hj['shell'] == hr['shell'] and hj['mask'] == hr['mask'] and all(abs(x - y) <= 1e-6 * max(1, abs(x)) for x, y in zip(hj['tot'] + hj['nilai'], hr['tot'] + hr['nilai']))
        med = lambda d: {k: statistics.median(v) for k, v in d['t'].items()}
        r = {'id': kid, 'judul': judul, 'par': par, 'blok': hr['blok'], 'shell': hr['shell'], 'paritas': sama,
             'js': {**med(js), 'mem_kb': js['mem_kb'], 'mem_dasar_kb': js['mem_dasar_kb'], 'muat_s': js['muat_s'], 'mentah': js['t']},
             'rs': {**med(rs), 'mem_kb': rs['mem_kb'], 'mentah': rs['t']},
             'ukuran': {k: [hj[k], hr[k]] for k in ('str_b', 'mdl_b', 'owproj_b')}}
        semua.append(r)
        print(f"{kid:6} {r['blok']:>7} blok  mesin JS {r['js']['mesin']:.3f}s  RS {r['rs']['mesin']:.3f}s  x{r['js']['mesin']/r['rs']['mesin']:.1f}  "
              f"mem JS {r['js']['mem_kb']/1024:.0f} MB RS {r['rs']['mem_kb']/1024:.0f} MB  paritas {'SAMA' if sama else 'BEDA'}", flush=True)
    meta = {'tanggal': time.strftime('%Y-%m-%d'), 'cpu': next((l.split(':', 1)[1].strip() for l in open('/proc/cpuinfo') if l.startswith('model name')), '?'),
            'inti': os.cpu_count(), 'os': ' '.join(os.uname()[i] for i in (0, 2)), 'ulang': a.ulang,
            'chromium': subprocess.run(['/opt/pw-browsers/chromium', '--version'], capture_output=True, text=True).stdout.strip() if KROM else '?',
            'rustc': subprocess.run(['rustc', '--version'], capture_output=True, text=True).stdout.strip()}
    Path(a.keluar).write_text(json.dumps({'meta': meta, 'kasus': semua}, indent=1, ensure_ascii=False))
    print('->', a.keluar)


if __name__ == '__main__':
    main()
