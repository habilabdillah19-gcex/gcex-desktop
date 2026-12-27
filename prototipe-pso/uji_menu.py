"""Uji audit menu & project tree Pit Shell Optimization (0.1.14). Data FIKTIF / sintetis dibuat skrip ini.
Kasus: impor dari menu Data bekerja di setiap sumber data (dulu gagal "Berkas ini tidak dipakai…"), project tree tanpa simpul
ganda (Data masukan / Pemodelan / Optimasi / Hasil), simpul yang tidak berlaku disembunyikan, bilah alat tanpa tombol ganda,
status nonaktif menu (ekspor, wilayah, grup), Hapus wilayah tanpa wilayah, Berkas > Parameter (JSON).
Jalankan: python uji_menu.py   (butuh: pip install playwright)"""
import os, sys
from pathlib import Path
from playwright.sync_api import sync_playwright

KROM = {'executable_path': '/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
HTML = Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()
gagal = 0


def hasil(nama, ok, ket=''):
    global gagal
    print(('LULUS ' if ok else 'GAGAL ') + nama, ket, flush=True)
    gagal += 0 if ok else 1


POHON = "[...document.querySelectorAll('#tree .simpul')].map(s=>s.dataset.s)"
LABEL = "[...document.querySelectorAll('#tree .simpul')].map(s=>s.innerText.trim().split('\\n')[0])"
def bisa_pilih(pg, js):
    """True bila js membuka pemilih berkas dalam 2 detik."""
    try:
        with pg.expect_file_chooser(timeout=2000):
            pg.evaluate(js)
        return True
    except Exception:
        return False


NONAKTIF = "(()=>{tandaiMenu();return [...document.querySelectorAll('#menubar li[aria-disabled=\"true\"]')].map(l=>l.dataset.aksi||l.dataset.grup);})()"

with sync_playwright() as pw:
    b = pw.chromium.launch(**KROM)
    pg = b.new_page(viewport={'width': 1600, 'height': 950}, accept_downloads=True)
    err = []; pg.on('pageerror', lambda e: err.append(str(e)))
    pg.on('dialog', lambda d: d.accept())
    pg.goto(HTML); pg.wait_for_timeout(500)

    # ---- 1. impor dari menu Data: setiap item membuka pemilih berkas di setiap sumber data
    ids = pg.evaluate("[...new Set([...document.querySelectorAll('#menubar [data-impor]')].map(l=>l.dataset.impor))]")
    gagal_impor = []
    for sumber in ['sintetis', 'proyek', 'csv']:
        for i in ids:
            pg.evaluate("s=>{Object.assign(__pso.nilai,{sumber:s,modePit:'tidak',veinAktif:'tidak'});if(s==='sintetis')__pso.nilai.modeTopo='sintetis';__pso.bangunFormulir();}", sumber)
            if not bisa_pilih(pg, f"document.querySelector('#menubar [data-impor=\"{i}\"]').click()"):
                gagal_impor.append(f'{sumber}:{i}')
    hasil(f'menu Data: {len(ids)} item impor membuka pemilih berkas di sumber sintetis / proyek / csv', len(ids) >= 13 and not gagal_impor, ', '.join(gagal_impor[:8]))
    pg.evaluate("()=>{Object.assign(__pso.nilai,{sumber:'sintetis',modeTopo:'sintetis',modePit:'tidak'});__pso.bangunFormulir();}")
    ok = bisa_pilih(pg, "document.querySelector('#menubar [data-impor=\"dtmPit\"]').click()")
    hasil('impor Pit eksisting dari menu menyetel mode pit ke STR + DTM dan membuka grup Pit eksisting',
          ok and pg.evaluate("__pso.nilai.modePit") == 'dtm' and pg.inner_text('#judulProp') == 'Pit eksisting', pg.inner_text('#judulProp'))

    # ---- 2. project tree: satu simpul per konsep, simpul yang tidak berlaku disembunyikan
    pohon = {}
    for sumber in ['sintetis', 'proyek', 'csv']:
        pg.evaluate("s=>{Object.assign(__pso.nilai,{sumber:s,veinAktif:'ya'});__pso.bangunFormulir();}", sumber)
        pohon[sumber] = (pg.evaluate(POHON), pg.evaluate(LABEL))
    s_ids, s_lbl = pohon['sintetis']
    hasil('tree: cabang Data masukan / Pemodelan / Optimasi / Hasil, tanpa cabang Parameter',
          all(f in s_ids for f in ['data', 'model', 'optim', 'hasil']) and 'param' not in s_ids and 'Data masukan' in s_lbl, s_lbl[:6])
    grup = [x[5:] for x in s_ids if x.startswith('grup:')]
    hasil('tree: grup data (bor & wireframe, topografi, pit, CSV) tidak muncul lagi sebagai simpul parameter',
          not set(grup) & {'Data bor & wireframe', 'Permukaan', 'Topografi', 'Pit eksisting', 'Block model (CSV / .mdl)'}, grup)
    hasil('tree: label seragam (Pit eksisting, Model terbangun; tanpa Pit final / Block model CSV)',
          'Pit eksisting' in s_lbl and 'Model terbangun' in s_lbl and 'Pit final' not in s_lbl and 'Block model CSV' not in s_lbl, s_lbl)
    hasil('tree sintetis: tanpa Bor / Wireframe / Estimasi kadar / Vein konseptual',
          not {'data:bGC', 'data:wGC', 'grup:Estimasi kadar', 'grup:Vein konseptual'} & set(s_ids))
    p_ids = pohon['proyek'][0]
    hasil('tree proyek: Bor, Wireframe, Koridor vein, Estimasi kadar tampil; Block model CSV tidak',
          {'data:bGC', 'data:bEXP', 'data:wGC', 'data:wEXP', 'data:kor', 'grup:Estimasi kadar'} <= set(p_ids) and 'data:csv' not in p_ids)
    c_ids, c_lbl = pohon['csv']
    hasil('tree csv: simpul "Block model (CSV / .mdl)" tampil, Bor tidak', 'data:csv' in c_ids and 'Block model (CSV / .mdl)' in c_lbl and 'data:bGC' not in c_ids)
    pg.evaluate("()=>{Object.assign(__pso.nilai,{sumber:'sintetis',modeTopo:'sintetis',veinAktif:'tidak'});__pso.bangunFormulir();}")
    pg.evaluate("()=>{const s=document.querySelector('#tree .simpul[data-s=\"data:topo\"]');s&&s.click();}")
    hasil('klik simpul Topografi membuka grup Topografi (bukan Permukaan gabungan)', pg.inner_text('#judulProp') == 'Topografi'
          and pg.locator('#p_modeTopo').is_visible() and not pg.locator('#p_modePit').is_visible())

    # ---- 3. bilah alat & menu Berkas
    hasil('bilah alat tanpa tombol Parameter ×2 dan Demo', pg.locator('#bMuat, #bSimpan, #bDemo').count() == 0)
    hasil('bilah status tanpa teks tema', pg.locator('#infoTema').count() == 0)
    with pg.expect_download() as d:
        pg.evaluate("document.querySelector('#menubar [data-aksi=simpanParam]').click()")
    hasil('Berkas > Parameter (JSON) > Ekspor parameter mengunduh PSO_parameter.json', d.value.suggested_filename == 'PSO_parameter.json')
    hasil('Berkas > Parameter (JSON) > Impor parameter membuka pemilih berkas', bisa_pilih(pg, "document.querySelector('#menubar [data-aksi=muatParam]').click()"))

    # ---- 4. status nonaktif menu
    na = pg.evaluate(NONAKTIF)
    hasil('tanpa hasil: ekspor shell nonaktif; tanpa wilayah: Hapus & Ekspor wilayah nonaktif',
          {'eStr', 'eOutline', 'eBlok', 'eMdl', 'eRingkas', 'eWilayah', 'hapusWilayah'} <= set(na), na)
    hasil('sumber sintetis: Estimasi kadar / Vein / Block model konseptual nonaktif di menu Model',
          {'Estimasi kadar', 'Vein konseptual', 'Block model konseptual'} <= set(na) and 'Sumber & grid block model' not in na)
    pg.evaluate("document.querySelector('#menubar [data-aksi=hapusWilayah]').click()"); pg.evaluate("document.querySelector('#bHapusWilayah').click()")
    hasil('Hapus wilayah tanpa wilayah tidak menulis "Wilayah dihapus"', 'Wilayah dihapus' not in pg.inner_text('#log'))
    pg.evaluate("()=>{Object.assign(__pso.nilai,{sumber:'sintetis',modeTopo:'sintetis',modePit:'tidak'});__pso.bangunFormulir();__pso.modelKotor();}")
    pg.evaluate('__pso.jalankan()'); pg.wait_for_function('__pso.hasil&&__pso.hasil.shell.length', timeout=120000); pg.wait_for_timeout(300)
    na = pg.evaluate(NONAKTIF)
    hasil('sesudah optimasi: ekspor shell di menu aktif', not {'eStr', 'eMdl', 'eRingkas'} & set(na), na)
    pg.evaluate("()=>{__pso.wilayah={x1:10200,x2:10400,y1:20150,y2:20300};}")
    na = pg.evaluate(NONAKTIF)
    hasil('dengan wilayah: Hapus & Ekspor wilayah aktif', not {'eWilayah', 'hapusWilayah'} & set(na), na)
    hasil('tombol ekspor tab Data dan menu memakai syarat yang sama', pg.evaluate("document.querySelector('#eStr').disabled") is False)
    hasil('tanpa galat halaman', not err, err[:3])
    b.close()

sys.exit(1 if gagal else 0)
