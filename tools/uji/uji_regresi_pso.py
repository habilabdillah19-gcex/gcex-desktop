# -*- coding: utf-8 -*-
"""Uji regresi Pit Shell Optimization (aturan pemilik 5 Des 2026: dijalankan CI sebelum installer dibangun).

Semua data SINTETIS / fiktif, dibuat oleh skrip uji di folder sementara (tidak ada data nyata di repo).
Kasus:
  A. Cap versi: app-pso/index.html = hasil bangun prototipe + window.GCEX_VER = builder-pso.json.
  B. Halaman aplikasi: terbuka tanpa galat, judul & Tentang memuat versi, tanda hak cipta di bilah status.
  C. Rangkaian uji fungsi (masing-masing mencetak LULUS / GAGAL per kasus), dijalankan pada app-pso/index.html:
       uji_optimasi.py         optimasi bersarang / ultimate per sektor / pushback, dicek terhadap max-flow scipy
       uji_data_proyek.py      block model dari data proyek (bor, wireframe, topografi, pit final)
       uji_vein_komposit.py    komposit downhole & domain vein konseptual
       uji_pushback_ekspor.py  pushback + ekspor STR / DTM / outline
       uji_owproj.py           nama proyek, simpan -> buka .owproj identik
       uji_demo.py             Demo terpandu dengan proyek demo .owproj (fiktif dibuat skrip): pilih sekali & diingat, 16 langkah, pushback, Esc, berkas tak sah (0.1.2); kursor + ketik huruf demi huruf, kamera zoom halus, tanpa sorotan, kartu 50 % tidak menutupi / diseret / menepi, roda tetikus (0.1.3)
       uji_wilayah_digitasi.py digitasi poligon wilayah di peta: klik / Backspace / klik ganda / Enter / Esc, lantai pushback di dalam poligon, ekspor & impor STR, simpan .owproj (0.1.2)
       uji_tampilan.py         bahasa Indonesia / English (cakupan teks, pulih persis, tersimpan), latar grafik hitam / putih, mode presentasi, layar penuh F11, laju Demo 0,5–3× (0.1.3)
       uji_mulai_kosong.py     jendela tampilan kosong saat mulai, hillshade topografi di peta, kanvas 3D mengikuti ukurannya (0.1.11)
       uji_3d.py               viewport 3D WebGL 2: lapisan, jumlah blok ore, orbit / geser / zoom / pandangan awal, eksagerasi, pilihan shell, pit & wilayah, latar, bahasa Inggris (0.1.5)
       uji_npv.py              Jadwal & NPV: rumus arus kas, NPV terbaik / terburuk = hitungan Python independen, isian tanpa optimasi ulang, sensitivitas, CSV, .owproj, pushback, bahasa Inggris (0.1.6)
       uji_mdl.py              Impor .mdl Surpac (pembaca GC-Ex), sub-blok, Lengkapi grid, ekspor .mdl (dibaca ulang pembaca Python backend GC-Ex), .owproj (0.1.8)
       uji_kbm.py              Block model konseptual dari bor (tanpa wireframe / block model): kadar & selubung tiap blok = IDW Python independen, shell, .owproj, bahasa Inggris (0.1.9)
       uji_menu.py             Audit menu & project tree: impor menu Data di setiap sumber data, tree tanpa simpul ganda, status nonaktif menu, Berkas > Parameter (JSON) (0.1.14)

Pakai : python tools/uji/uji_regresi_pso.py [--html path/ke/index.html] [--cepat]
        --cepat hanya menjalankan A, B dan uji_owproj.py.
Perlu : playwright + chromium, numpy, scipy.
Keluar: 0 bila semua LULUS, 1 bila ada yang GAGAL.
Setiap perbaikan bug / fitur baru Pit Shell Optimization menambah kasus di salah satu skrip di atas.
"""
import json, os, pathlib, re, subprocess, sys, time

REPO = pathlib.Path(__file__).resolve().parents[2]
HTML = pathlib.Path(sys.argv[sys.argv.index('--html') + 1] if '--html' in sys.argv else REPO / 'app-pso' / 'index.html').resolve()
CEPAT = '--cepat' in sys.argv
KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
SKRIP = ['uji_optimasi.py', 'uji_data_proyek.py', 'uji_vein_komposit.py', 'uji_pushback_ekspor.py', 'uji_owproj.py', 'uji_demo.py', 'uji_wilayah_digitasi.py', 'uji_tampilan.py', 'uji_3d.py', 'uji_npv.py', 'uji_mdl.py', 'uji_kbm.py', 'uji_menu.py', 'uji_mulai_kosong.py']
if CEPAT:
    SKRIP = ['uji_owproj.py']

gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket, flush=True)
    gagal += 0 if ok else 1


# ---------- A. cap versi ----------
ver = json.loads((REPO / 'builder-pso.json').read_text(encoding='utf-8'))['extraMetadata']['version']
isi = HTML.read_text(encoding='utf-8')
m = re.search(r"window\.GCEX_VER='([^']*)'", isi)
hasil('A1 cap versi = builder-pso.json', bool(m) and m.group(1) == ver, (m and m.group(1), ver))
r = subprocess.run([sys.executable, str(REPO / 'web-src-pso' / 'bangun_pso.py'), '--cek'], capture_output=True, text=True)
hasil('A2 app-pso/index.html sesuai prototipe (bangun_pso.py --cek)', r.returncode == 0, (r.stdout + r.stderr).strip())

# ---------- B. halaman aplikasi ----------
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1600, 'height': 950})
    err = []
    pg.on('pageerror', lambda e: err.append(str(e)))
    pg.on('console', lambda m: err.append(m.text) if m.type == 'error' else None)
    pg.goto(HTML.as_uri()); pg.wait_for_timeout(500)
    hasil('B1 terbuka tanpa galat', not err, err)
    judul = pg.title()
    hasil('B2 judul jendela memuat versi, tanpa "prototipe"', ver in judul and 'prototipe' not in judul, judul)
    cpy = pg.evaluate("()=>{const e=document.querySelector('#bilahStatus .cpy');return e&&e.offsetParent!==null?e.textContent:''}")
    hasil('B3 tanda hak cipta tampil di bilah status', 'Copyright' in cpy and 'Habil Abdillah' in cpy, cpy)
    pg.keyboard.press('Escape')
    pg.evaluate("()=>{const b=[...document.querySelectorAll('[data-aksi=\"tentang\"]')][0];b&&b.click();}")
    pg.wait_for_timeout(200)
    t = pg.evaluate("()=>{const d=document.querySelector('#dlg');return d&&d.open?d.innerText:''}")
    hasil('B4 dialog Tentang memuat versi & hak cipta', ver in t and 'Habil Abdillah' in t, t[:120])
    b.close()

# ---------- C. uji fungsi pada halaman aplikasi ----------
env = dict(os.environ, PSO_HTML=str(HTML), PYTHONIOENCODING='utf-8')
for s in SKRIP:
    t0 = time.time()
    print('--- ' + s, flush=True)
    r = subprocess.run([sys.executable, str(REPO / 'prototipe-pso' / s)], env=env, capture_output=True, text=True, encoding='utf-8', errors='replace')
    keluaran = r.stdout + r.stderr
    for baris in keluaran.splitlines():
        print('    ' + baris)
    n_lulus = sum(1 for x in keluaran.splitlines() if x.startswith('LULUS '))
    n_gagal = sum(1 for x in keluaran.splitlines() if x.startswith('GAGAL '))
    hasil('C %s (%d lulus, %d gagal, %.0f s)' % (s, n_lulus, n_gagal, time.time() - t0), r.returncode == 0 and n_lulus > 0 and n_gagal == 0)

print('\n%s: %d kasus gagal' % ('GAGAL' if gagal else 'LULUS', gagal))
sys.exit(1 if gagal else 0)
