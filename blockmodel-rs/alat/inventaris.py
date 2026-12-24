# -*- coding: utf-8 -*-
"""Inventaris fungsi GC-Ex Block Model HTML = ukuran "selesai" migrasi native.

    python alat/inventaris.py          kumpulkan dari aplikasi + sumber, periksa, tulis INVENTARIS.md
    python alat/inventaris.py --cek    periksa saja (juga gagal bila INVENTARIS.md basi)

Penugasan tahap & status disunting manusia di data/inventaris/tahap.tsv (jenis, id, judul, tahap, status).
Keluar 1 bila ada butir aplikasi tanpa penugasan, butir penugasan yang sudah tidak ada di aplikasi, atau isian tidak sah.

Jenis: node = Project Tree; menu = perintah menu / kartu / tambah pada node; panel = isi Properti (tab/sub/bagian);
perintah = fungsi yang dipanggil tombol; modul = berkas web-src; bagian = bab besar di gcex_base.html;
ekspor = panggilan jendela simpan; rute = layanan backend Python yang dipanggil halaman.
Id dinamis disatukan menjadi pola: bm.a.<atribut>, ref.models.<n>.<nama>, fl.<rl>.db.<id>, ...
"""
import collections, pathlib, re, sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from bm_html import ACUAN, REPO, RS, buka

TSV = RS / 'data' / 'inventaris' / 'tahap.tsv'
MD = RS / 'INVENTARIS.md'
KEPALA = ['jenis', 'id', 'judul', 'tahap', 'status']
TAHAP = [str(i) for i in range(1, 10)] + ['luar']
STATUS = ['belum', 'sebagian', 'selesai']
WS = REPO / 'web-src'

AMBIL = r"""()=>{PT.render(true);var N=PT.flatAll(PT.nodes).map(function(x){var m;try{m=(typeof x.menu==='function'?x.menu():x.menu)||[];}catch(e){m=[{t:'GALAT MENU '+e}];}
  var L=[].concat(m,(x.card&&x.card.acts)||[],x.add?(x.add.items||[{t:x.add.t}]):[]);
  return {id:x.id,t:String(x.t),tab:x.tab||'',sub:x.sub||'',foc:x.foc||'',m:L.filter(function(z){return z&&z.t;}).map(function(z){return String(z.t);})};});
  var P=[];document.querySelectorAll('[onclick]').forEach(function(e){if(!e.closest('#ptree'))P.push([e.getAttribute('onclick'),(e.title||e.textContent||'').trim().replace(/\s+/g,' ').slice(0,70)]);});
  return {N:N,P:P};}"""

# flitch berisi blok kadar tertinggi -> dig block otomatis -> disalin menjadi poligon as-mined, supaya node hasil kerja muncul
KERJA = r"""()=>{var m=BX.m,g=m.num.AU_GC,k=0;for(var i=1;i<m.n;i++)if(g[i]>g[k])k=i;
  var h=m.sz[k];lySet('fh',h);lyU().bot='';lySet('top',m.z[k]+h/2);lyApply();}"""


def pola(i):
    i = re.sub(r'^bm\.a\..+', 'bm.a.<atribut>', i)
    i = re.sub(r'^(ref\.\w+)\.\d+\..+', r'\1.<n>.<nama>', i)
    i = re.sub(r'^wf\.\d+\..+', 'wf.<n>.<nama>', i)
    i = re.sub(r'^reg\.fl\..+', 'reg.fl.<rl>', i)
    i = re.sub(r'^((?:am|dig|rep)\.fl)\.[^.]*\d.*', r'\1.<id>', i)
    m = re.match(r'^fl\.(?!2d$|list$)[^A-Za-z]+(?:\.(db|am)(\..+)?)?$', i)
    if m:
        i = 'fl.<rl>' + ('.' + m[1] if m[1] else '') + ('.<id>' if m[2] else '')
    return re.sub(r'^sv\.(?!\+)[^.]+', 'sv.<periode>', i)


def judul_pola(t):
    """Angka, RL, tanggal, dan nama data latihan di judul diganti '#' supaya inventaris tidak bergantung pada data."""
    return re.sub(r'\d+(?:[.,]\d+)*', '#', t).strip()


def kumpul():
    B = collections.OrderedDict()

    def tambah(jenis, i, judul):
        B.setdefault((jenis, i), re.sub(r'\s+', ' ', judul).strip())

    with buka() as pg:
        A = [pg.evaluate(AMBIL)]
        pg.evaluate(KERJA)
        pg.wait_for_timeout(1500)
        dig = pg.evaluate('()=>{dbAuto();return DG.S.length;}')
        am = pg.evaluate('()=>{amBndFromDig();return amD().bnd.length;}')
        if not dig or not am:
            raise SystemExit('persiapan gagal: %d dig block, %d poligon as-mined' % (dig, am))
        pg.wait_for_timeout(800)
        A.append(pg.evaluate(AMBIL))
    print('node tree: %d kosong hasil kerja, %d dengan %d dig block + %d poligon as-mined' % (len(A[0]['N']), len(A[1]['N']), dig, am))
    for a in A:
        for n in a['N']:
            i = pola(n['id'])
            dinamis = '<' in i
            tambah('node', i, i if dinamis else judul_pola(n['t'].split(': ')[0] if i == 'proj' else n['t']))
            for t in n['m']:
                t = judul_pola(re.sub(r'^RL .*', 'RL #', t))
                tambah('menu', i + ' > ' + t, t)
            sub = n['sub'] if isinstance(n['sub'], str) else ' / '.join(n['sub'])
            if n['tab']:
                p = ' / '.join(x for x in (n['tab'], sub, n['foc']) if x)
                tambah('panel', p, p)
        for kode, t in a['P']:
            kode = re.sub(r"'(?:[^'\\]|\\.)*'", "''", kode)  # isi teks (mis. pesan confirm) bukan pemanggilan
            for f in re.findall(r'(?<![\w.$])((?:[A-Z]\w*\.)?[a-z]\w*)\s*\(', kode):
                if f not in ('if', 'function', 'confirm', 'alert', 'setTimeout', 'return'):
                    tambah('perintah', f, judul_pola(t))
    # sumber
    for f in sorted(x.name for x in WS.iterdir() if x.suffix in ('.js', '.css')):
        s = (WS / f).read_text(encoding='utf-8')[:1500]
        k = re.search(r'/\*[\s=\-]*([^*\n]{5,140})', s)
        tambah('modul', f, (k[1].strip(' =-') if k else f)[:110])
    base = (WS / 'gcex_base.html').read_text(encoding='utf-8')
    for t in re.findall(r'^/\* ={5,} ?(.+?)(?: ={5,}.*)?$', base, re.M):
        t = t.replace('*/', '').strip(' =')
        tambah('bagian', re.sub(r'\s*[(—:].*', '', t).strip() or t, t[:110])
    for f in [WS / 'gcex_base.html'] + [WS / k[1] for k in list(B) if k[0] == 'modul' and k[1].endswith('.js')]:
        s = f.read_text(encoding='utf-8')
        for m in re.finditer(r'(?<!function )\b(?:gxSimpan|dgDl|gsDl)\(', s):
            # nama fungsi bernama terdekat di atas panggilan
            d = re.findall(r'^\s{0,4}(?:async\s+)?function\s+(\w+)\s*\(|^\s{0,4}(?:var\s+)?([\w.$]+)\s*=\s*(?:async\s+)?function\s*\(', s[max(0, m.start() - 30000):m.start()], re.M)
            nama = ((d[-1][0] or d[-1][1]) if d else '?').replace('window.', '')
            if len(nama) > 2 and nama not in ('gxSimpan', 'dgDl', 'gsDl'):
                tambah('ekspor', f.name + ' : ' + nama, 'jendela simpan dari ' + nama)
    html = (REPO / 'app' / 'index.html').read_text(encoding='utf-8')
    for r in sorted(set(re.findall(r"""['"](/(?:mdl|excel|proj|access)/[a-z/_-]+)""", html))):
        tambah('rute', r, r)
    return B


def baca_tsv():
    T, salah = collections.OrderedDict(), []
    if TSV.exists():
        L = TSV.read_text(encoding='utf-8').splitlines()
        if not L or L[0].split('\t') != KEPALA:
            raise SystemExit('kepala tahap.tsv harus: ' + ' '.join(KEPALA))
        for n, l in enumerate(L[1:], 2):
            k = l.split('\t')
            if len(k) != 5:
                salah.append('baris %d: %d kolom, harus 5' % (n, len(k)))
                continue
            if (k[0], k[1]) in T:
                salah.append('baris %d: kembar %s %s' % (n, k[0], k[1]))
            if k[3] not in TAHAP:
                salah.append('baris %d: tahap "%s" tidak sah (%s)' % (n, k[3], k[1]))
            if k[4] not in STATUS:
                salah.append('baris %d: status "%s" tidak sah (%s)' % (n, k[4], k[1]))
            T[k[0], k[1]] = k[2:]
    return T, salah


def dokumen(T):
    o = ['# Inventaris fungsi GC-Ex Block Model (acuan HTML %s)' % ACUAN, '',
         'Dibuat `alat/inventaris.py`; jangan disunting. Tahap dan status diubah di `data/inventaris/tahap.tsv`.',
         'Migrasi selesai bila semua butir di luar tahap "luar" berstatus **selesai**.', '',
         '| Tahap | Butir | Belum | Sebagian | Selesai |', '|---|---|---|---|---|']
    for t in TAHAP:
        S = [v[2] for v in T.values() if v[1] == t]
        o.append('| %s | %d | %s |' % (t, len(S), ' | '.join(str(S.count(s)) for s in STATUS)))
    for t in TAHAP:
        o += ['', '## ' + ('Tahap ' + t if t != 'luar' else 'Di luar cakupan'), '', '| Jenis | Id | Judul | Status |', '|---|---|---|---|']
        o += ['| %s | `%s` | %s | %s |' % (k[0], k[1].replace('|', '\\|'), v[0].replace('|', '\\|'), v[2]) for k, v in T.items() if v[1] == t]
    return '\n'.join(o) + '\n'


if __name__ == '__main__':
    B = kumpul()
    T, salah = baca_tsv()
    salah += ['belum ditugaskan: %s\t%s\t%s' % (k + (v,)) for k, v in B.items() if k not in T]
    salah += ['tidak ada lagi di aplikasi: %s\t%s' % k for k in T if k not in B]
    if not salah:
        d = dokumen(T)
        if '--cek' not in sys.argv:
            MD.write_text(d, encoding='utf-8', newline='\n')
        elif not MD.exists() or MD.read_text(encoding='utf-8') != d:
            salah.append('INVENTARIS.md basi: jalankan alat/inventaris.py')
    for s in salah:
        print('GAGAL ' + s)
    print('%s  %d butir: %s' % ('GAGAL' if salah else 'LULUS', len(B), dict(collections.Counter(k[0] for k in B))))
    sys.exit(1 if salah else 0)
