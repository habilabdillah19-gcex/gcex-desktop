"""Rekam video demo per fitur (pemilik 8 Des 2026): caption ringkas, 1440x880.
Pakai: FROM=<indeks bab> [TO=<indeks+1>] [NAMA=T_catchment] [HTML=...] python rec_fitur.py
Persiapan otomatis di awal bab (mis. "Menyiapkan pit final") dipotong; video dimulai pada caption pertama bab itu.
PISAH=<awalan bagian caption> (bab A: "A · Perkenalan") → bagian itu jadi video tersendiri <NAMA_PISAH>.mp4."""
import asyncio, os, subprocess, time, glob, shutil
from playwright.async_api import async_playwright
FROM = int(os.environ['FROM']); TO = int(os.environ.get('TO', FROM + 1))
NAMA = os.environ.get('NAMA', 'bab%d' % FROM); OUT = os.environ.get('OUT', '/tmp/vid')
HTML = os.environ.get('HTML', '/mnt/user-data/outputs/Pit_Studio.html'); SPD = float(os.environ.get('SPD', '1'))
LEWATI = ('Menyiapkan', 'Pit final cepat'); PISAH = os.environ.get('PISAH', ''); NAMA_PISAH = os.environ.get('NAMA_PISAH', '00_perkenalan_menu')
async def main():
    vd = os.path.join(OUT, '_raw_' + NAMA); shutil.rmtree(vd, ignore_errors=True); os.makedirs(vd)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=['--use-angle=swiftshader', '--enable-unsafe-swiftshader'])
        ctx = await b.new_context(viewport={'width': 1440, 'height': 880}, record_video_dir=vd, record_video_size={'width': 1440, 'height': 880})
        t0 = time.time(); pg = await ctx.new_page(); pg.on('dialog', lambda d: asyncio.ensure_future(d.accept()))
        await pg.goto('file://' + HTML, timeout=120000); await pg.wait_for_timeout(1500)
        await pg.evaluate("()=>{document.getElementById('mbdemo').click();}"); await pg.wait_for_timeout(1500)
        await pg.evaluate("()=>{__PS3.demo.ringkas(true);__PS3.demo.spd(%s);}" % SPD)
        await pg.evaluate("()=>{void __PS3.demo.play(%d,%d);}" % (FROM, TO))
        mulai = None; akhir = None; lt = None; pisah = None; lihat = False
        for _ in range(40000):
            await pg.wait_for_timeout(250); st = await pg.evaluate('()=>__PS3.demo.st()')
            if st['ti'] != lt:
                lt = st['ti']; print('T', round(time.time() - t0, 1), lt, flush=True)
                if mulai is None and lt and not lt.startswith(LEWATI): mulai = time.time() - t0 - 0.6
                if PISAH and st.get('sec', '').startswith(PISAH): lihat = True
                if PISAH and pisah is None and lihat and not st.get('sec', '').startswith(PISAH): pisah = time.time() - t0 - 0.6
            if not st['on']: akhir = time.time() - t0; break
        await pg.wait_for_timeout(1500); await ctx.close(); await b.close()
    raw = glob.glob(vd + '/*.webm')[0]
    def potong(a, b, nama):
        dst = os.path.join(OUT, nama + '.mp4')
        subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-ss', '%.2f' % max(0, a), '-i', raw, '-t', '%.2f' % (b - a),
                        '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '24', '-pix_fmt', 'yuv420p', '-r', '25', '-an', dst], check=True)
        print('HASIL', dst, round(b - a, 1), 'dtk', flush=True)
    m = mulai or 0
    if pisah:
        potong(m, pisah + 0.4, NAMA_PISAH); potong(pisah, akhir + 1.5, NAMA)
    else:
        potong(m, akhir + 1.5, NAMA)
asyncio.run(main())
