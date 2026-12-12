"""CLI: python -m pitshell {bangun|ultimate|bersarang|pushback|gabung} ..."""
import argparse
import json
from dataclasses import asdict
from pathlib import Path

import numpy as np
from scipy.ndimage import binary_opening

from . import __version__
from .blockmodel import muat_model, wilayah_poligon
from .floor_search import ParamLantai, cakram_lantai, cari_lantai
from .io_surpac import baca_str, tanggal_surpac, tulis_outline, tulis_str_dtm
from .mincut import shell_bersarang, siapkan
from .precedence import POLA_SILANG, pola_lereng
from .surface_export import cek_volume, gabung_permukaan, outline, permukaan_shell, triangulasi
from .value import Ekonomi, statistik

PERINGATAN = 'hasil optimasi, bukan desain pit (tanpa bench/berm/jalan/sudut geoteknik)'


def _argumen():
    umum = argparse.ArgumentParser(add_help=False)
    umum.add_argument('--model', required=True, help='model.npz (xc, yc, zc, B, frac, grade, topo, pit, [frac2, grade2])')
    umum.add_argument('--keluar', required=True, help='folder keluaran')
    umum.add_argument('--nama', default='PSO')
    umum.add_argument('--tanggal', default=None, help='dd-Mmm-yy untuk header Surpac (bawaan: hari ini)')
    d = Ekonomi()
    for k, h in [('harga', 'USD/oz'), ('recovery', '0-1'), ('cutoff', 'g/t'), ('proses', 'USD/t ore'),
                 ('tambang', 'USD/t batuan'), ('sg', 't/m3')]:
        umum.add_argument('--' + k, type=float, default=getattr(d, k), help=h)
    umum.add_argument('--skala', type=float, default=10.0, help='pembagi nilai sebelum dibulatkan ke integer')
    umum.add_argument('--pola', choices=['silang', 'lereng'], default='silang')
    umum.add_argument('--sudut', type=float, default=45.0, help='sudut lereng global (derajat), untuk --pola lereng')
    umum.add_argument('--level', type=int, default=6, help='jumlah level pola lereng')
    umum.add_argument('--tanpa-larang-tepi', action='store_true', help='izinkan blok yang kerucutnya keluar grid')
    umum.add_argument('--satuan-sr', choices=['bcmt', 'tt'], default='bcmt')
    p = argparse.ArgumentParser(prog='pitshell', description=f'Pit Shell Optimization {__version__} — {PERINGATAN}')
    sub = p.add_subparsers(dest='perintah', required=True)
    sub.add_parser('ultimate', parents=[umum], help='ultimate pit pada satu harga')
    b = sub.add_parser('bersarang', parents=[umum], help='shell bersarang per revenue factor')
    b.add_argument('--rf', default='0.5,0.6,0.7,0.8,0.9,1.0,1.1')
    q = sub.add_parser('pushback', parents=[umum], help='pushback dengan lantai minimum dan batas SR')
    q.add_argument('--wilayah', default=None, help='poligon .str atau masker .npy (NX×NY); kosong = seluruh grid')
    q.add_argument('--lebar-lantai', type=float, default=25.0)
    q.add_argument('--sr-maks', type=float, default=10.0)
    q.add_argument('--min-ore', type=int, default=2)
    q.add_argument('--maks-iter', type=int, default=10)
    g = sub.add_parser('gabung', parents=[umum], help='DTM gabungan (minimum) dari beberapa shell .npy')
    g.add_argument('--shell', nargs='+', required=True)
    _argumen_bangun(sub)
    return p


def _argumen_bangun(sub):
    from .estimasi import ParamIDW
    from .vein import ParamVein
    b = sub.add_parser('bangun', help='bangun model.npz dari bor, wireframe, topo, pit final, vein konseptual')
    b.add_argument('--keluar', required=True, help='folder keluaran (model.npz, laporan_model.json)')
    b.add_argument('--blok', type=float, default=10.0, help='ukuran blok kubus (m)')
    b.add_argument('--buffer', type=float, default=100.0, help='buffer grid XY dari wireframe (m)')
    b.add_argument('--kolom-kadar', default='Au')
    b.add_argument('--konvensi-dip', choices=['negBawah', 'posBawah'], default='negBawah')
    for s in ('gc', 'exp'):
        for k in ('collar', 'survey', 'assay'):
            b.add_argument(f'--{k}-{s}', default=None)
        b.add_argument(f'--wf-{s}', nargs='+', default=[], metavar='STR DTM', help='pasangan .str .dtm (boleh banyak)')
        b.add_argument(f'--sampel-{s}', choices=['semua', 'gc', 'exp'], default='semua', help='bor yang dipakai')
    b.add_argument('--topo', nargs=2, required=True, metavar=('STR', 'DTM'))
    b.add_argument('--pit', nargs=2, default=None, metavar=('STR', 'DTM'), help='pit final (opsional; tanpa = topo)')
    b.add_argument('--gabung', choices=['prioritas', 'logam'], default='prioritas')
    b.add_argument('--komposit', type=float, default=None, help='panjang komposit (m); kosong = tanpa komposit')
    b.add_argument('--sisa-komposit', type=float, default=50.0, help='sisa minimum komposit (%%)')
    d = ParamIDW()
    for k, t in [('nsub', int), ('pangkat', float), ('k', int), ('radius', float), ('min_sampel', int), ('cap_persen', float)]:
        b.add_argument('--' + k.replace('_', '-'), type=t, default=getattr(d, k))
    b.add_argument('--koridor', default=None, help='polyline STR garis tengah koridor vein; diisi = vein aktif')
    v = ParamVein()
    for k in ('koridor', 'cutoff', 'mmw', 'top', 'tebal_min', 'tebal_maks', 'bin', 'radius', 'k', 'min_sampel',
              'pangkat', 'jarak_min'):
        b.add_argument('--vein-' + k.replace('_', '-'), type=type(getattr(v, k)), default=getattr(v, k))
    b.add_argument('--vein-dalam-wf', action='store_true', help='pakai juga intercept di dalam wireframe')


def _bangun(a):
    from .bangun import bangun_model
    from .blockmodel import simpan_model
    from .estimasi import ParamIDW
    from .vein import ParamVein
    D = Path(a.keluar); D.mkdir(parents=True, exist_ok=True)
    cfg = {'blok': a.blok, 'buffer': a.buffer, 'kolom_kadar': a.kolom_kadar, 'konvensi': a.konvensi_dip,
           'bor': {}, 'wf': {}, 'topo': a.topo, 'pit': a.pit, 'gabung': a.gabung, 'komposit': a.komposit,
           'sisa_komposit': a.sisa_komposit, 'sampel': {'GC': a.sampel_gc, 'EXP': a.sampel_exp},
           'idw': ParamIDW(a.nsub, a.pangkat, a.k, a.radius, a.min_sampel, a.cap_persen), 'koridor': a.koridor}
    for s in ('gc', 'exp'):
        c, sv, asy = getattr(a, f'collar_{s}'), getattr(a, f'survey_{s}'), getattr(a, f'assay_{s}')
        if bool(c) != bool(asy):
            raise SystemExit(f'--collar-{s} dan --assay-{s} harus diberikan bersama.')
        if c:
            cfg['bor'][s.upper()] = (c, asy, sv)
        w = getattr(a, f'wf_{s}')
        if len(w) % 2:
            raise SystemExit(f'--wf-{s}: berikan pasangan .str .dtm.')
        cfg['wf'][s.upper()] = list(zip(w[::2], w[1::2]))
    if a.koridor:
        cfg['vein'] = ParamVein(**{k: getattr(a, 'vein_' + k) for k in (
            'koridor', 'cutoff', 'mmw', 'top', 'tebal_min', 'tebal_maks', 'bin', 'radius', 'k', 'min_sampel',
            'pangkat', 'jarak_min')}, luar_wf=not a.vein_dalam_wf)
    m, lap = bangun_model(cfg)
    simpan_model(m, D / 'model.npz')
    lap['versi'] = __version__
    (D / 'laporan_model.json').write_text(json.dumps(_f(lap), indent=1, ensure_ascii=False, allow_nan=False),
                                          encoding='utf-8')
    g = lap['grid']
    print(f"Grid {g['nx']}×{g['ny']}×{g['nz']} blok {g['B']} m → {D / 'model.npz'}")
    for s, L in lap['domain'].items():
        for l in L:
            print(f"{s} {l['nama']}: {l['volume']:.0f} m³, {l['sampel']} sampel, rata-rata {l['rata']:.2f}, "
                  f"top cut {l['cap']:.2f}, tidak terestimasi {100 * l['tidak_terestimasi']:.0f}%")
    if 'vein' in lap:
        print(lap['vein']['pesan'])
    return 0


def _wilayah(arg, m):
    if not arg:
        return np.ones(m.shape[:2], bool)
    if arg.lower().endswith('.npy'):
        w = np.load(arg).astype(bool)
        if w.shape != m.shape[:2]:
            raise ValueError(f'Masker wilayah {w.shape} tidak sama dengan grid kolom {m.shape[:2]}.')
        return w
    seg = baca_str(arg)
    if not seg:
        raise ValueError('Poligon wilayah: tidak ada string di berkas STR.')
    luas = lambda P: abs(np.dot(P[:, 0], np.roll(P[:, 1], 1)) - np.dot(P[:, 1], np.roll(P[:, 0], 1))) / 2
    return wilayah_poligon(m, max(seg, key=luas)[:, :2])


def _f(x):
    if isinstance(x, dict):
        return {k: _f(v) for k, v in x.items()}
    if isinstance(x, (list, tuple)):
        return [_f(v) for v in x]
    if isinstance(x, (np.floating, np.integer)):
        x = x.item()
    if isinstance(x, float) and not np.isfinite(x):
        return None
    return x


def _ekspor(D, nama, m, add, tanggal, judul, rl=None):
    """Tulis permukaan + outline; kembalikan verifikasi."""
    Z, tergali = permukaan_shell(add, m)
    P, T = triangulasi(m, Z)
    tulis_str_dtm(D / f'{nama}_shell', P, T, f'{judul}; {PERINGATAN}', tanggal)
    tulis_outline(D / f'{nama}_outline.str', outline(m, tergali, Z, rl), f'Crest (str 1) dan lantai (str 2); {PERINGATAN}', tanggal)
    return {'indeks_segitiga': bool(len(T) == 0 or T.max() < len(P)), 'volume_kurang_1persen': bool(cek_volume(add, Z, m) < 0.01)}, Z


def _pratinjau(path, m, Z, judul):
    import matplotlib
    matplotlib.use('Agg')
    import matplotlib.pyplot as plt
    pit = np.where(np.isnan(m.pit), m.topo, m.pit)
    fig, ax = plt.subplots(1, 2, figsize=(12, 5))
    im = ax[0].imshow((pit - Z).T, origin='lower', extent=[m.xc[0], m.xc[-1], m.yc[0], m.yc[-1]], cmap='viridis')
    fig.colorbar(im, ax=ax[0], label='kedalaman galian (m)'); ax[0].set_title('Denah')
    j = int(np.nanargmax(np.nanmax(pit - Z, axis=0))) if np.isfinite(Z).any() else 0
    ax[1].plot(m.xc, m.topo[:, j], label='topo'); ax[1].plot(m.xc, pit[:, j], '--', label='pit acuan')
    ax[1].plot(m.xc, Z[:, j], label='shell'); ax[1].set_title(f'Penampang Y = {m.yc[j]:.1f}'); ax[1].legend()
    fig.suptitle(f'{judul}\n{PERINGATAN}', fontsize=9); fig.tight_layout(); fig.savefig(path, dpi=110); plt.close(fig)


def _baca_saya(D, a, ringkas):
    (D / 'BACA_SAYA.txt').write_text(
        f'Pit Shell Optimization {__version__} — perintah: {a.perintah}\n\n'
        f'PERHATIAN: {PERINGATAN}.\nShell adalah batas ekonomi dari block model, bukan desain tambang.\n\n'
        f'{ringkas}\n\nBerkas: shell*.npy (masker blok tergali), statistik.json, *_shell.str/.dtm (permukaan), '
        f'*_outline.str (crest = string 1, lantai = string 2), pratinjau.png.\n', encoding='utf-8')


def _ringkas(st, sat):
    return (f"total {st['tot'] / 1e3:,.0f} kt | ore {st['ore'] / 1e3:,.1f} kt @ {st['kadar']:.2f} | "
            f"SR {st['sr']:.2f} {'bcm/t' if sat == 'bcmt' else 't/t'} | nilai {st['nilai'] / 1e6:,.2f} juta USD")


def main(argv=None):
    a = _argumen().parse_args(argv)
    try:
        return _bangun(a) if a.perintah == 'bangun' else _optimasi(a)
    except (ValueError, OSError) as e:      # masukan salah / berkas tidak ada: pesan rapi, kode 2
        import sys
        print(f'Galat: {e}', file=sys.stderr)
        return 2


def _optimasi(a):
    D = Path(a.keluar); D.mkdir(parents=True, exist_ok=True)
    tanggal = a.tanggal or tanggal_surpac()
    m = muat_model(a.model)
    e = Ekonomi(harga=a.harga, recovery=a.recovery, cutoff=a.cutoff, proses=a.proses, tambang=a.tambang, sg=a.sg)
    pola = POLA_SILANG if a.pola == 'silang' else pola_lereng(a.sudut, m.B, a.level)
    larang_tepi = not a.tanpa_larang_tepi
    par = {**asdict(e), 'skala': a.skala, 'pola': a.pola, 'sudut': a.sudut, 'level': a.level,
           'larang_tepi': larang_tepi, 'satuan_sr': a.satuan_sr, 'perintah': a.perintah}
    hasil = {'versi': __version__, 'peringatan': PERINGATAN, 'parameter': par}
    ver = {}

    if a.perintah == 'gabung':
        sh = [np.load(f) for f in a.shell]
        for f, s in zip(a.shell, sh):
            if s.shape != m.shape:
                raise ValueError(f'{f}: bentuk shell {s.shape} tidak sama dengan block model {m.shape}.')
        Zs = [permukaan_shell(s, m)[0] for s in sh]
        Zg = gabung_permukaan(Zs, np.where(np.isnan(m.pit), m.topo, m.pit))
        P, T = triangulasi(m, Zg)
        tulis_str_dtm(D / f'{a.nama}_gabungan', P, T, f'Gabungan {len(Zs)} shell; {PERINGATAN}', tanggal)
        ver['indeks_segitiga'] = bool(len(T) == 0 or T.max() < len(P))
        hasil['shell'] = [str(f) for f in a.shell]
        print(f'Gabungan {len(Zs)} shell: {len(P)} titik, {len(T)} segitiga.')

    elif a.perintah == 'bersarang':
        rf = [float(x) for x in a.rf.replace(';', ',').split(',') if x.strip()]
        if not rf:
            raise ValueError('--rf kosong: berikan minimal satu revenue factor, mis. 0.8,1.0.')
        sh = shell_bersarang(m, e, rf, pola, larang_tepi, a.skala, a.satuan_sr)
        hasil['shell'] = []
        for s in sh:
            tag = f"rf{s['rf']:.2f}"
            np.save(D / f'shell_{tag}.npy', s['mask'])
            v, Z = _ekspor(D, f'{a.nama}_{tag}', m, s['mask'], tanggal, f"Shell RF {s['rf']:.2f}")
            ver.update({f'{k}_{tag}': x for k, x in v.items()})
            hasil['shell'].append({'rf': s['rf'], 'harga': s['harga'], **s['st']})
            print(f"RF {s['rf']:.2f}: {_ringkas(s['st'], a.satuan_sr)}")
        _pratinjau(D / 'pratinjau.png', m, Z, f'Shell RF {sh[-1]["rf"]:.2f}')
        _baca_saya(D, a, '\n'.join(f"RF {s['rf']:.2f}: {_ringkas(s['st'], a.satuan_sr)}" for s in sh))

    else:
        _, _, _, nb, pm = siapkan(m, e, pola, larang_tepi, a.skala)
        if a.perintah == 'ultimate':
            add = pm.selesaikan()
            st = statistik(add, m, e, nb, a.satuan_sr); rl = None; judul = f'Ultimate pit USD {e.harga:g}'
            hasil['terbaik'] = st
        else:
            wil = _wilayah(a.wilayah, m)
            prm = ParamLantai(cakram=cakram_lantai(a.lebar_lantai, m.B), sr_maks=a.sr_maks, satuan_sr=a.satuan_sr,
                              min_ore=a.min_ore, maks_iter=a.maks_iter)
            par.update({'lebar_lantai': a.lebar_lantai, 'sr_maks': a.sr_maks, 'min_ore': a.min_ore, 'maks_iter': a.maks_iter,
                        'wilayah': a.wilayah})
            terbaik, kand = cari_lantai(m, e, nb, pm, wil, prm)
            hasil['kandidat'] = [{'rl': k.rl, 'komp': k.komp, 'sel': k.sel, **k.st} for k in kand]
            if terbaik is None:
                hasil['terbaik'] = None
                hasil['pesan'] = (f'tidak ada lantai dengan SR < batas ({a.sr_maks}); '
                                  f'{len(kand)} kandidat diperiksa' + (f", SR terendah {min(k.st['sr'] for k in kand):.2f}" if kand else ''))
                print(hasil['pesan'])
                (D / 'statistik.json').write_text(json.dumps(_f(hasil), indent=2, ensure_ascii=False, allow_nan=False), encoding='utf-8')
                _baca_saya(D, a, hasil['pesan'])
                return 0
            add, st, rl = terbaik.mask, terbaik.st, terbaik.rl
            judul = f'Pushback lantai RL {rl:.1f} USD {e.harga:g}'
            hasil['terbaik'] = {'rl': rl, 'komp': terbaik.komp, 'sel': terbaik.sel, **st}
            k0 = int(np.nonzero(add)[2].min()); F = add[:, :, k0]
            # lantai boleh menyambung lantai pit eksisting (aturan cari_lantai: opening(cand | terbuka) & cand)
            terbuka0 = m.zc[k0] > np.where(np.isnan(m.pit), m.topo, m.pit)
            ver['lantai_lolos_opening'] = bool(((binary_opening(F | terbuka0, structure=prm.cakram) & F) == F).all())
            ver['sr_di_bawah_batas'] = bool(st['sr'] < a.sr_maks)
        np.save(D / 'shell.npy', add)
        v, Z = _ekspor(D, a.nama, m, add, tanggal, judul, rl)
        ver.update(v)
        _pratinjau(D / 'pratinjau.png', m, Z, judul)
        print(f'{judul}: {_ringkas(st, a.satuan_sr)}')
        _baca_saya(D, a, f'{judul}\n{_ringkas(st, a.satuan_sr)}' + (f'\nNilai negatif pada harga ini.' if st['nilai'] < 0 else ''))

    hasil['verifikasi'] = ver
    (D / 'statistik.json').write_text(json.dumps(_f(hasil), indent=2, ensure_ascii=False, allow_nan=False), encoding='utf-8')
    gagal = [k for k, x in ver.items() if not x]
    if gagal:
        print('VERIFIKASI GAGAL: ' + ', '.join(gagal))
        return 1
    return 0
