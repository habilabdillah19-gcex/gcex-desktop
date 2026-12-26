# -*- coding: utf-8 -*-
"""Uji token backend pada aplikasi Electron SUNGGUHAN (Block Model, Drillhole, DB-Ex, Pit Studio).

Setiap aplikasi dibuka dari sumber bersama backend Python-nya, lalu diperiksa:
  1. halaman aplikasi tetap bisa memanggil backend (api, apiBin, fetch langsung, dan gambar <img>),
  2. program / halaman lain di komputer yang sama ditolak (401) dan berkas Excel tidak terbaca maupun berubah,
  3. token tidak terlihat oleh halaman, tidak tertulis di log, dan berbeda setiap aplikasi dibuka.
Data sintetis di folder sementara. Butuh node_modules/electron, playwright, dan backend/requirements.txt.
Pakai: python tools/uji/uji_token_backend.py [--app bm,dh,core,ps] [--electron path/ke/electron]
"""
import json, os, re, shutil, socket, subprocess, sys, tempfile, time, urllib.error, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
ARG = sys.argv[1:]
opsi = lambda k, d: ARG[ARG.index(k) + 1] if k in ARG else d
APPS = opsi('--app', 'bm,dh,core,ps').split(',')
NAMA = {'bm': 'GC-Ex Block Model', 'dh': 'GC-Ex Drillhole', 'core': 'DB-Ex', 'ps': 'Pit Studio'}
TMP = Path(tempfile.mkdtemp(prefix='uji_token_'))
WIN = os.name == 'nt'
gagal = []
KEPALA = ['Kode Poligon GC', 'Volume As-mined (BCM)']


def cek(nama, ok, ket=''):
    print(('LULUS  ' if ok else 'GAGAL  ') + nama + (' — ' + str(ket) if ket and not ok else ''), flush=True)
    if not ok: gagal.append(nama)


def port_bebas():
    with socket.socket() as s: s.bind(('127.0.0.1', 0)); return s.getsockname()[1]


def electron():
    e = opsi('--electron', None)
    if e: return e
    d = ROOT / 'node_modules' / 'electron'
    subprocess.run(['node', str(d / 'install.js')], check=True)          # tidak mengunduh ulang bila sudah ada
    return str(d / 'dist' / ('electron.exe' if WIN else 'electron'))


def minta(url, body=None, h=None):
    """Permintaan dari program lain di komputer yang sama: (status, isi)."""
    r = urllib.request.Request(url, None if body is None else json.dumps(body).encode(), dict({'Content-Type': 'application/json'}, **(h or {})))
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(r, timeout=20) as x: return x.status, x.read()
    except urllib.error.HTTPError as e: return e.code, e.read()


def data():
    from openpyxl import Workbook
    from PIL import Image
    f = TMP / ('register_%s.xlsx' % APPS[0]); wb = Workbook(); ws = wb.active; ws.title = 'GC_Polygon'
    for r in (KEPALA, ['UJI-1', 383]): ws.append(r)
    wb.save(f)
    d = TMP / 'foto' / 'UJI-01'; d.mkdir(parents=True)
    Image.new('RGB', (1200, 500), (120, 100, 80)).save(d / 'UJI-01_Box1_0.0-3.5.jpg')
    return f


def buka(exe, app, port):
    cfg = TMP / ('cfg_' + app + '_%d' % port)
    env = dict(os.environ, GCEX_APP=app, GCEX_PYTHON=sys.executable, XDG_CONFIG_HOME=str(cfg)); env.pop('ELECTRON_RUN_AS_NODE', None); env.pop('GCEX_TOKEN', None)
    akar = Path(os.environ['APPDATA']) if WIN else cfg
    for n in (NAMA[app], 'GC-Ex', 'gcex-desktop'):                       # syarat penggunaan dianggap sudah disetujui
        (akar / n).mkdir(parents=True, exist_ok=True); s = akar / n / 'settings.json'
        if not s.exists(): s.write_text('{"termsAccepted":"2099-01-01"}', encoding='utf-8')
    log = open(TMP / ('log_%s_%d.txt' % (app, port)), 'w+', encoding='utf-8', errors='replace')
    p = subprocess.Popen([exe, str(ROOT), '--remote-debugging-port=%d' % port] + ([] if WIN else ['--no-sandbox', '--disable-gpu']),
                         cwd=str(ROOT), env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=not WIN)
    return p, log


def tutup(p):
    if WIN: subprocess.run(['taskkill', '/pid', str(p.pid), '/T', '/F'], capture_output=True)
    else:
        import signal
        try: os.killpg(p.pid, signal.SIGKILL)
        except ProcessLookupError: pass
    p.wait(20)


JS = """async (a) => { const G = window.gcexDesktop, st = await G.backend(), o = {st, kunci: JSON.stringify([st, await G.info()])};
  const c = async (k, f) => { try { o[k] = await f(); } catch (e) { o[k] = 'GALAT ' + e.message; } };
  await c('api', async () => (await G.api('/info')).version);
  await c('baca', async () => JSON.stringify(await G.api('/excel/read', {path: a.xlsx})).includes('UJI-1'));
  await c('bin', async () => { const r = await G.apiBin('/excel/register', {headers: ['A'], rows: [[1]]}); return new Uint8Array(r.buf)[0] === 0x50; });
  await c('fetch', async () => (await fetch(st.url + '/info')).status);
  await c('img', async () => { const p = await G.api('/core/open', {folder: a.foto, by: 'UJI'}), r = await G.api('/core/rows', {folder: a.foto});
    return await new Promise(res => { const i = new Image(); i.onload = () => res(i.naturalWidth); i.onerror = () => res(0);
      i.src = st.url + '/core/img?w=200&id=' + r.rows[0].id + '&folder=' + encodeURIComponent(a.foto); }); });
  return o; }"""


def uji(pw, exe, app, port, xlsx):
    n = NAMA[app]; p, log = buka(exe, app, port)
    try:
        br = None
        for _ in range(90):
            try: br = pw.chromium.connect_over_cdp('http://127.0.0.1:%d' % port); break
            except Exception: time.sleep(1)
        cek(n + ': aplikasi Electron terbuka', br is not None)
        if br is None: return
        hal = None
        for _ in range(60):
            hal = next((q for c in br.contexts for q in c.pages if '/index.html' in q.url), None)
            if hal: break
            time.sleep(1)
        o = hal.evaluate(JS, {'xlsx': str(xlsx), 'foto': str(TMP / 'foto')})
        u = o['st']['url']
        cek(n + ': halaman memanggil backend (api, Excel, data biner)', o['baca'] is True and o['bin'] is True and not str(o['api']).startswith('GALAT'), o)
        cek(n + ': fetch langsung dari halaman diterima', o['fetch'] == 200, o['fetch'])
        cek(n + ': foto <img> tampil', o['img'] == 200, o['img'])
        asal = xlsx.read_bytes()
        s1 = [minta(u + '/info')[0], minta(u + '/info', h={'Origin': 'null'})[0], minta(u + '/excel/read', {'path': str(xlsx)})[0],
              minta(u + '/excel/append', {'path': str(xlsx), 'sheet': 'GC_Polygon', 'headers': KEPALA, 'rows': [['SUSUPAN', 1]]})[0], minta(u + '/info', h={'X-GCEX-Token': 'a' * 64})[0]]
        cek(n + ': permintaan program lain ditolak', s1 == [401] * 5, s1)
        cek(n + ': berkas Excel tidak berubah', xlsx.read_bytes() == asal)
        if xlsx.read_bytes() != asal: xlsx.write_bytes(asal)
        # halaman web asing (asal "null", mis. iframe sandbox) di browser biasa
        b2 = pw.chromium.launch(); q = b2.new_page()
        r = q.evaluate("async u => { try { const r = await fetch(u + '/info'); return [r.status, await r.text()]; } catch (e) { return [0, String(e)]; } }", u)
        b2.close()
        cek(n + ': halaman web di browser lain ditolak', r[0] in (0, 401), r)
        tk = None
        if not WIN:                                                      # token nyata diambil dari proses backend untuk memeriksa kebocoran
            anak = subprocess.run(['pgrep', '-f', 'run_backend.py --port ' + u.rsplit(':', 1)[1]], capture_output=True, text=True).stdout.split()
            for a in anak:
                m = re.search(rb'(?:^|\0)GCEX_TOKEN=([^\0]*)', Path('/proc/%s/environ' % a).read_bytes()); tk = m.group(1).decode() if m else tk
            cek(n + ': token acak >= 32 huruf', bool(tk) and len(tk) >= 32, tk and len(tk))
            log.flush(); isi = Path(log.name).read_text(encoding='utf-8', errors='replace')
            cek(n + ': token tidak terlihat halaman dan tidak tertulis di log', bool(tk) and tk not in o['kunci'] and tk not in isi)
        return tk
    finally:
        tutup(p); log.close()


def main():
    exe = electron(); xlsx = data()
    with sync_playwright() as pw:
        for a in APPS:
            t1 = uji(pw, exe, a, port_bebas(), xlsx)
            if a == APPS[0] and not WIN:
                t2 = uji(pw, exe, a, port_bebas(), xlsx)
                cek('Token berbeda setiap aplikasi dibuka', bool(t1) and t1 != t2)
    mj = (ROOT / 'electron' / 'main.js').read_text(encoding='utf-8')
    cek('Proses utama Electron memanggil backend hanya lewat pembantu bertoken', len(re.findall(r'fetch\(backend\.url', mj)) == 1 and 'function backendFetch' in mj)
    if not gagal: shutil.rmtree(TMP, ignore_errors=True)
    print('\nSEMUA LULUS' if not gagal else '\nGAGAL: %d kasus (log: %s)' % (len(gagal), TMP)); sys.exit(1 if gagal else 0)


if __name__ == '__main__': main()
