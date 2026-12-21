"""Render video infografis laporan performa PSO (HTML/JS vs native Rust) dari bench_hasil.json.
Jalankan: python pso-rs/tools/video_bench/render_video.py [--hasil ...] [--keluar video.mp4] [--fps 30] [--cuplik 10,30]
Tiap bingkai digambar deterministik lewat window.render(t) lalu dikirim ke ffmpeg (H.264, 1920x1080)."""
import os, json, argparse, subprocess
from pathlib import Path
from playwright.sync_api import sync_playwright

DIR = Path(__file__).resolve().parent
KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
# ukuran berkas Release (GitHub Release v0.46.14, 21 Des 2026)
PAKET = {'tag': 'v0.46.14', 'electron': 121204182, 'electron_nama': 'Pit-Shell-Optimization-Setup-0.1.10.exe',
         'native': 6111027, 'native_nama': 'Pit-Shell-Optimization-Native-Setup-0.1.2.exe', 'portabel': 8266900}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--hasil', default=str(DIR.parent / 'bench_hasil.json'))
    ap.add_argument('--keluar', default='laporan_performa_pso.mp4')
    ap.add_argument('--fps', type=int, default=30)
    ap.add_argument('--cuplik', default='', help='hanya simpan PNG pada detik ini (pemeriksaan), mis. 10,30')
    a = ap.parse_args()
    data = json.loads(Path(a.hasil).read_text()); data['paket'] = PAKET
    with sync_playwright() as p:
        b = p.chromium.launch(**KROM)
        pg = b.new_page(viewport={'width': 1920, 'height': 1080}, device_scale_factor=1)
        gal = []; pg.on('pageerror', lambda e: gal.append(str(e)))
        pg.add_init_script(f'window.DATA={json.dumps(data, ensure_ascii=False)};')
        pg.goto((DIR / 'video.html').as_uri()); pg.evaluate('document.fonts.ready')
        assert not gal, gal
        if a.cuplik:
            for t in a.cuplik.split(','):
                pg.evaluate(f'render({float(t)})'); pg.screenshot(path=f'{a.keluar}_{t}.png')
            return
        total = pg.evaluate('TOTAL'); n = int(total * a.fps)
        ff = subprocess.Popen(['ffmpeg', '-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', str(a.fps), '-i', '-',
                               '-c:v', 'libx264', '-preset', 'slow', '-crf', '20', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', a.keluar], stdin=subprocess.PIPE)
        for i in range(n):
            pg.evaluate(f'render({i / a.fps})')
            ff.stdin.write(pg.screenshot(type='png'))
            if i % (a.fps * 10) == 0:
                print(f'{i / a.fps:.0f}/{total} s', flush=True)
        ff.stdin.close(); ff.wait(); b.close()
        assert ff.returncode == 0 and not gal, gal
        print('->', a.keluar)


if __name__ == '__main__':
    main()
