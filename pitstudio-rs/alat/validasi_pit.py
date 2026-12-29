#!/usr/bin/env python3
"""Ukur ulang pit ekspor Pit Studio tanpa kode aplikasi (VALIDASI.md). Hanya numpy.

  cargo run --release --example validasi -- <folder>      buat kasus uji
  python3 alat/validasi_pit.py <folder> [--md hasil.md]   ukur semua kasus; keluar 1 bila ada yang melewati batas

Tiap kasus: pit.str (string terpotong topografi), pit_permukaan.dxf (3DFACE lapis PIT), topo.dxf (topografi utuh), info.json."""
import json, math, pathlib, sys
import numpy as np

BATAS = dict(vol=0.5, H=0.05, sudut=0.5, sudut95=2.0, berm=0.1, berm95=0.2, grade=0.5, lebar=0.2, lebar5=0.5)


def baca_str(p):
    """[(jenis, titik Nx3 [E,N,Z])]"""
    out, cur, jenis = [], [], ''
    for b in p.read_text().splitlines()[2:]:
        q = [x.strip() for x in b.split(',')]
        if q[0] == '0':
            if len(cur) > 1: out.append((jenis, np.array(cur)))
            cur = []
        else:
            cur.append((float(q[2]), float(q[1]), float(q[3]))); jenis = q[4]
    return out


def baca_dxf(p, lapis):
    """segitiga 3DFACE satu lapis: Mx3x3"""
    t = []
    for blok in p.read_text().split('\n3DFACE\n8\n')[1:]:
        q = blok.split('\n', 19)
        if q[0] == lapis:
            t.append([[float(q[2 + 6 * i]), float(q[4 + 6 * i]), float(q[6 + 6 * i])] for i in range(3)])
    return np.array(t)


def z_tin(T, P):
    """RL TIN `T` di titik `P` (NaN = di luar), lewat ember 10 m"""
    z = np.full(len(P), np.nan); o = T[:, :, :2].min((0, 1)); s = 10.0
    e = {}
    I = ((P - o) // s).astype(int)
    for k, (i, j) in enumerate(I): e.setdefault((i, j), []).append(k)
    e = {k: np.array(v) for k, v in e.items()}
    a = ((T[:, :, :2].min(1) - o) // s).astype(int); b = ((T[:, :, :2].max(1) - o) // s).astype(int)
    for t, (i0, j0), (i1, j1) in zip(T, a, b):
        k = [e[i, j] for i in range(i0, i1 + 1) for j in range(j0, j1 + 1) if (i, j) in e]
        if not k: continue
        k = np.concatenate(k); p = P[k]; (x0, y0, z0), (x1, y1, z1), (x2, y2, z2) = t
        d = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
        if abs(d) < 1e-12: continue
        u = ((y1 - y2) * (p[:, 0] - x2) + (x2 - x1) * (p[:, 1] - y2)) / d
        v = ((y2 - y0) * (p[:, 0] - x2) + (x0 - x2) * (p[:, 1] - y2)) / d
        m = (u >= -1e-9) & (v >= -1e-9) & (u + v <= 1 + 1e-9)
        z[k[m]] = (u * z0 + v * z1 + (1 - u - v) * z2)[m]
    return z


def volume(pit, topo):
    """integral (topografi − pit) atas segitiga pit; segitiga besar dibelah 4 sampai sisinya < 4 m"""
    T = pit
    sel = []
    while len(T):
        s = np.sqrt(((T[:, :, :2] - np.roll(T, 1, 1)[:, :, :2]) ** 2).sum(2)).max(1)
        sel.append(T[s <= 4]); T = T[s > 4]
        m = (T + np.roll(T, -1, 1)) / 2
        T = np.concatenate([np.stack(x, 1) for x in [(T[:, 0], m[:, 0], m[:, 2]), (T[:, 1], m[:, 1], m[:, 0]), (T[:, 2], m[:, 2], m[:, 1]), (m[:, 0], m[:, 1], m[:, 2])]]) if len(T) else T
    T = np.concatenate(sel)
    a = np.abs((T[:, 1, 0] - T[:, 0, 0]) * (T[:, 2, 1] - T[:, 0, 1]) - (T[:, 2, 0] - T[:, 0, 0]) * (T[:, 1, 1] - T[:, 0, 1])) / 2
    c = T.mean(1); zt = z_tin(topo, c[:, :2]); ok = np.isfinite(zt)
    return float((a[ok] * np.maximum(zt[ok] - c[ok, 2], 0)).sum()), float(a[~ok].sum() / a.sum())


def analitik(q, H, A, B, N):
    """jumlah limas terpancung segi-n beraturan (jari-jari dalam r) di topografi datar"""
    luas = lambda r: q['n'] * math.tan(math.pi / q['n']) * r * r
    a = H / math.tan(math.radians(A)); r = q['r']; V = 0.0; n = round((q['z1'] - q['z0']) / H); s = 1 if q['naik'] else -1
    for i in range(n):
        r2 = r + s * a
        V += H / 3 * (luas(r) + luas(r2) + math.sqrt(luas(r) * luas(r2))); r = r2
        # RL batas bench di atas bench ini; berm tiap N bench dihitung dari RL acuan
        if (i + 1) % N == 0: r += s * B
    return V


def sampel(p, d=2.0):
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(p[:, :2], axis=0).T))]
    if s[-1] < d: return p[:0]
    q = np.arange(d / 2, s[-1], d)
    return np.stack([np.interp(q, s, p[:, i]) for i in range(3)], 1)


def ruas(L):
    a = [p[:-1, :2] for p in L]; b = [p[1:, :2] for p in L]
    return (np.concatenate(a), np.concatenate(b)) if a else (np.zeros((0, 2)), np.zeros((0, 2)))


def ruas_buka(L):
    """ruas + tanda ujung string terbuka: (A, B, ujung di A, ujung di B)"""
    A, B = ruas(L); a, b = np.zeros(len(A), bool), np.zeros(len(A), bool); k = 0
    for p in L:
        n = len(p) - 1
        if np.hypot(*(p[0, :2] - p[-1, :2])) > 0.05: a[k] = b[k + n - 1] = True
        k += n
    return A, B, a, b


def jarak(P, R):
    """jarak mendatar titik ke ruas terdekat; NaN bila titik terdekatnya ujung string terbuka (string habis di topografi / jalan)"""
    A, B = R[:2]
    if not len(A) or not len(P): return np.full(len(P), np.inf)
    o = np.empty(len(P)); d = B - A; l = np.maximum((d ** 2).sum(1), 1e-12)
    for i in range(0, len(P), 500):
        w = P[i:i + 500, None, :2] - A[None]; t = np.clip((w * d).sum(2) / l, 0, 1)
        q = np.sqrt(((w - t[..., None] * d) ** 2).sum(2)); k = q.argmin(1); n = np.arange(len(k)); x = q[n, k]
        if len(R) == 4: x = np.where((R[2][k] & (t[n, k] <= 0)) | (R[3][k] & (t[n, k] >= 1)), np.nan, x)
        o[i:i + 500] = x
    return o


def ukur(d):
    g = json.loads((d / 'info.json').read_text()); f = lambda k: float(g['prm'][k])
    H, A, B, N, W, G = f('pH'), f('pA'), f('pB'), int(f('pN')), f('rW'), f('rG')
    S = baca_str(d / 'pit.str'); r = dict(nama=g['nama'], H=H, A=A, B=B, N=N, W=W, G=G, jalan=g['jalan'], cek=[])
    def cek(nm, nilai, rencana, lulus, sat=''): r['cek'].append((nm, nilai, rencana, bool(lulus), sat))
    v, luar = volume(baca_dxf(d / 'pit_permukaan.dxf', 'PIT'), baca_dxf(d / 'topo.dxf', 'TOPO')); r['luar'] = luar
    e = 100 * (g['volume'] - v) / v; cek('Volume vs ukur ulang', g['volume'], v, abs(e) <= BATAS['vol'], f'{e:+.2f} %')
    if g['analitik']:
        va = analitik(g['analitik'], H, A, B, N); e = 100 * (g['volume'] - va) / va
        cek('Volume vs analitik', g['volume'], va, abs(e) <= BATAS['vol'], f'{e:+.2f} %')
    lv = {}
    for j, p in S:
        if j in ('crest', 'toe') and np.ptp(p[:, 2]) < 0.02: lv.setdefault((j, round(float(p[0, 2]), 2)), []).append(p)
    jl = [p for j, p in S if j == 'jalan']
    def jauh(P, z):  # buang sampel di sekitar jalan (dinding & berm sengaja berubah di sana)
        dekat = [p for p in jl if p[:, 2].max() > z - 2 * H and p[:, 2].min() < z + 2 * H]
        return P[jarak(P, ruas(dekat)) > 1.5 * W] if dekat and len(P) else P
    rl = sorted({z for _, z in lv}); atas = lambda z: lv.get(('crest', z)) or lv['toe', z]; bawah = lambda z: lv.get(('toe', z)) or lv['crest', z]
    # muka bench: dari tepi bawah (garis dalam) tegak lurus ke tepi atas (garis luar). RL tanpa berm hanya punya satu string.
    dz = np.diff(rl); su = []
    for a, b in zip(rl, rl[1:]):
        P = jauh(np.concatenate([sampel(p) for p in bawah(a)]), a)
        if len(P): x = jarak(P, ruas_buka(atas(b))); su.append(np.degrees(np.arctan2(b - a, x[np.isfinite(x)])))
    # berm: dari crest (garis dalam) ke toe (garis luar) di RL yang sama
    be, zb = [], [rl[0]]
    for z in rl[1:]:
        if ('crest', z) not in lv or ('toe', z) not in lv: continue
        P = jauh(np.concatenate([sampel(p) for p in lv['crest', z]]), z)
        x = jarak(P, ruas_buka(lv['toe', z])); x = x[np.isfinite(x)]
        if len(x) and np.median(x) > 0.3: be.append(x); zb.append(z)
    cek('Tinggi bench', float(np.median(dz)), H, max(abs(dz - H)) <= BATAS['H'], f'maks. selisih {max(abs(dz - H)):.3f} m')
    t = max(np.diff(zb + [rl[-1]])); cek('Dinding tanpa berm (maks.)', float(t), N * H, t <= N * H + BATAS['H'], 'RL berm ' + ', '.join(f'{z:g}' for z in zb[1:]))
    if su:
        s = np.concatenate(su); m = float(np.median(s)); p = float(np.percentile(abs(s - A), 95))
        cek('Sudut muka bench', m, A, abs(m - A) <= BATAS['sudut'] and p <= BATAS['sudut95'], f'95 % dalam ±{p:.2f}°, {len(s)} sampel')
    if be:
        s = np.concatenate(be); m = float(np.median(s)); p = float(np.percentile(s, 5))
        cek('Lebar berm', m, B, abs(m - B) <= BATAS['berm'] and p >= B - BATAS['berm95'], f'5 % tersempit {p:.2f} m, {len(s)} sampel')
    if jl:
        L = lambda p: np.r_[0, np.cumsum(np.hypot(*np.diff(p[:, :2], axis=0).T))]
        def lereng(p):
            s = L(p); q = np.arange(0, s[-1] - 10 + 1e-9, 2.0); f = lambda t: np.interp(t, s, p[:, 2]); return 100 * abs(f(q + 10) - f(q)) / 10
        tepi = [p for p in jl if L(p)[-1] > 1.5 * W or np.ptp(p[:, 2]) > 0.3]  # tanpa garis melintang (datar, selebar jalan)
        gr = np.concatenate([lereng(p) for p in tepi if L(p)[-1] >= 10]); w, sb, pakai = [], [], set()
        for i, p in enumerate(tepi):  # pasangan tepi A-B: rentang RL sama, terdekat
            c = [(np.median(jarak(sampel(p), ruas([o]))), k) for k, o in enumerate(tepi) if k != i and abs(o[:, 2].min() - p[:, 2].min()) < 1 and abs(o[:, 2].max() - p[:, 2].max()) < 1]
            c = [x for x in c if x[0] < 1.5 * W]
            if not c: continue
            k = min(c)[1]; x = jarak(sampel(p), ruas_buka([tepi[k]])); w.append(x[np.isfinite(x)])
            if (k, i) in pakai or np.ptp(p[:, 2]) < 1: continue
            pakai.add((i, k)); q = np.linspace(0, 1, 60)  # garis tengah = titik tengah kedua tepi pada RL yang sama
            z0, z1 = max(p[:, 2].min(), tepi[k][:, 2].min()), min(p[:, 2].max(), tepi[k][:, 2].max()); zz = z0 + (z1 - z0) * q
            m = []
            for o in (p, tepi[k]):
                o = o if o[0, 2] < o[-1, 2] else o[::-1]; y = np.maximum.accumulate(o[:, 2]) + np.arange(len(o)) * 1e-9
                m.append(np.stack([np.interp(zz, y, o[:, i]) for i in (0, 1)] + [zz], 1))
            m = (m[0] + m[1]) / 2
            if L(m)[-1] >= 10: sb.append(lereng(m))
        p = float(np.percentile(gr, 95)); cek('Kemiringan jalan, tepi (95 %)', p, G, p <= G + BATAS['grade'], f'median {np.median(gr):.2f} %, maks. {gr.max():.2f} %')
        if sb: s = np.concatenate(sb); p = float(np.percentile(s, 95)); cek('Kemiringan jalan, garis tengah (95 %)', p, G, p <= G + BATAS['grade'], f'median {np.median(s):.2f} %, maks. {s.max():.2f} %')
        s = np.concatenate(w); m = float(np.median(s)); p = float(np.percentile(s, 5)); cek('Lebar jalan', m, W, abs(m - W) <= BATAS['lebar'] and p >= W - BATAS['lebar5'], f'5 % tersempit {p:.2f} m')
    r['lereng'] = g['lereng_curam']; return r


if __name__ == '__main__':
    akar = pathlib.Path(sys.argv[1]); from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(3) as ex: R = list(ex.map(ukur, sorted(x.parent for x in akar.glob('*/info.json'))))
    L = ['| Kasus | Besaran | Pit Studio | Acuan | Rincian | Hasil |', '|---|---|---:|---:|---|---|']; gagal = 0
    for r in R:
        for nm, a, b, ok, s in r['cek']:
            gagal += not ok; f = (lambda x: f'{x:,.0f}') if 'Volume' in nm else (lambda x: f'{x:.2f}')
            L.append(f"| {r['nama']} | {nm} | {f(a)} | {f(b)} | {s} | {'LULUS' if ok else '**DI LUAR BATAS**'} |")
    t = '\n'.join(L); print(t); print(f"\n{sum(len(r['cek']) for r in R) - gagal} lulus, {gagal} di luar batas"); print('luar topo', [round(r['luar'], 4) for r in R])
    if '--md' in sys.argv: pathlib.Path(sys.argv[sys.argv.index('--md') + 1]).write_text(t + '\n')
    sys.exit(1 if gagal else 0)
