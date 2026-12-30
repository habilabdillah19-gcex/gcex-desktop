"""Uji emas batas permukaan (topografi & desain pit) untuk block model octree. Data rekaan; angka dihitung tanpa kode GC-Ex."""
import json, math, numpy as np
from scipy.spatial import Delaunay
import mdl_tulis
O = np.array([2000., 7000., 100.]); UK = np.array([160., 160., 40.]); MN = np.array([5., 5., 2.5]); IND = MN * 4
r = np.random.default_rng(2812)
def isi(c, q):
    d = ((c[:, 0] - O[0] - 80) * .85 - (c[:, 1] - O[1] - 80) * .5 - (c[:, 2] - 120) * .6)
    s = np.exp(-(d / 24) ** 2)
    return np.round(.15 + 3.9 * s * (1 + .5 * q[:, 0]) + .05 * (1 + q[:, 1]), 3), np.round(2.3 + .7 * s + .05 * q[:, 2], 2)
def kisi(u, x0, x1):
    n = [round(v) for v in (np.array([x1 - x0, 160, 40]) / u)]
    g = np.stack(np.meshgrid(*[np.arange(k) for k in n], indexing='ij'), -1).reshape(-1, 3)
    return O + [x0, 0, 0] + (g + .5) * u
A = kisi(IND, 0, 80); B = kisi(MN, 80, 160)                      # barat: induk 20x20x10 utuh; timur: sub-blok 5x5x2,5
C = np.vstack([A, B]); U = np.vstack([np.tile(IND, (len(A), 1)), np.tile(MN, (len(B), 1))])
au, sg = isi(C, r.uniform(-1, 1, (len(C), 3)))
# ---------- topografi: titik tak beraturan, menutup seluruh model + 15 m
gx, gy = np.meshgrid(np.arange(-15, 176, 19.), np.arange(-15, 176, 19.))
P = np.stack([gx.ravel(), gy.ravel()], 1); dl = (P[:, 0] > -15) & (P[:, 0] < 175) & (P[:, 1] > -15) & (P[:, 1] < 175)
P[dl] += r.uniform(-6, 6, (dl.sum(), 2))
tz = 125.932 + 6.5 * np.sin(P[:, 0] / 37) + 4.5 * np.cos(P[:, 1] / 29) + .035 * P[:, 0] + r.uniform(-.8, .8, len(P))
TOP = np.round(np.column_stack([P + O[:2], tz]), 3); TT = Delaunay(TOP[:, :2] - O[:2]).simplices
# ---------- desain pit: jenjang 10 m, lereng 60 derajat, berm 4 m, lantai RL 104,574, crest RL 144,574
def cincin(a, b, z, n=28):
    t = np.arange(n) * 2 * math.pi / n + .11
    return np.column_stack([83 + a * np.cos(t) + 4 * np.cos(2 * t), 78 + b * np.sin(t), np.full(n, float(z))])
R = []; a, b, z = 17., 14., 104.574   # RL digeser sedikit supaya tidak ada pusat blok yang jatuh tepat di permukaan
R.append(cincin(a, b, z))
for j in range(4):
    h = 10 / math.tan(math.radians(60)); a += h; b += h; z += 10; R.append(cincin(a, b, z))
    if j < 3: a += 4; b += 4; R.append(cincin(a, b, z))
PIT = np.vstack(R + [np.array([[83., 78., 104.574]])]); n = 28; PT = []
for k in range(len(R) - 1):
    for i in range(n):
        p, q, s, t = k * n + i, k * n + (i + 1) % n, (k + 1) * n + i, (k + 1) * n + (i + 1) % n
        PT += [(p, s, q), (q, s, t)]
PT += [(len(PIT) - 1, i, (i + 1) % n) for i in range(n)]
PIT = np.round(PIT + [O[0], O[1], 0], 3); PT = np.array(PT)
def ccw(V, T):
    a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]; m = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (b[:, 1] - a[:, 1]) * (c[:, 0] - a[:, 0]) < 0
    T = T.copy(); T[m] = T[m][:, [0, 2, 1]]; return T
TT, PT = ccw(TOP, TT), ccw(PIT, PT)
def nilai(V, T, x, y):
    """Z permukaan segitiga di (x, y); nan di luar jangkauan DTM."""
    o = np.full(x.shape, np.nan)
    for a, b, c in V[T]:
        m = (x >= min(a[0], b[0], c[0])) & (x <= max(a[0], b[0], c[0])) & (y >= min(a[1], b[1], c[1])) & (y <= max(a[1], b[1], c[1]))
        if not m.any(): continue
        X, Y = x[m], y[m]; d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        u = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / d; v = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / d; w = 1 - u - v
        k = (u >= -1e-9) & (v >= -1e-9) & (w >= -1e-9); t = o[m]; t[k] = (u * a[2] + v * b[2] + w * c[2])[k]; o[m] = t
    return o
# ---------- hitungan
def pecah(Cn, Un, akhir):
    """sub-titik (induk, pusat) dengan ukuran akhir"""
    par, pus = [], []
    for i, (c, u) in enumerate(zip(Cn, Un)):
        k = np.maximum(1, np.rint(u / akhir)).astype(int); g = np.stack(np.meshgrid(*[np.arange(q) for q in k], indexing='ij'), -1).reshape(-1, 3)
        pus.append(c - u / 2 + (g + .5) * u / k); par.append(np.full(len(g), i))
    return np.concatenate(par), np.vstack(pus)
def lolos(p, mode):
    t = nilai(TOP, TT, p[:, 0], p[:, 1]); ok = p[:, 2] <= t; gap = np.nanmin(np.abs(p[:, 2] - t))
    if mode == 'pit':
        f = nilai(PIT, PT, p[:, 0], p[:, 1]); ok &= p[:, 2] >= f; gap = min(gap, np.nanmin(np.abs(p[:, 2] - f)))
    return ok, gap
V = U.prod(1)
def lapor(fr, pilih=None):
    w = fr * V * (1 if pilih is None else pilih); t = w * sg
    return dict(blok=int((w > 0).sum()), volume=float(w.sum()), ton=float(t.sum()), au=float((t * au).sum() / t.sum()) if t.sum() else 0.)
def kolom(m):
    """Z topografi & pit di pusat kolom berukuran 5 m / m (koordinat dunia)"""
    g = (np.arange(32 * m) + .5) * 5 / m; X, Y = np.meshgrid(O[0] + g, O[1] + g, indexing='ij'); return nilai(TOP, TT, X, Y), nilai(PIT, PT, X, Y)
def ke_blok(F):
    """proporsi per sel minimum (32 x 32 x 16) -> per blok model"""
    p, q = pecah(C, U, MN); i = np.floor((q - O) / MN).astype(int); return np.bincount(p, F[i[:, 0], i[:, 1], i[:, 2]], len(C)) / np.bincount(p, minlength=len(C))
def frac_titik(p, mode):
    """sub-blok minimum dibagi 2^p per sumbu, tiap sub-sel dinilai dari pusatnya (p = 0: aturan Surpac)"""
    m = 2 ** p; hi, lo = kolom(m); z = O[2] + (np.arange(16 * m) + .5) * 2.5 / m
    ok = (z <= hi[:, :, None]) & (True if mode == 'topo' else z >= lo[:, :, None]); return ke_blok(ok.reshape(32, m, 32, m, 16, m).mean((1, 3, 5)))
def frac_utuh(mode): return lolos(C, mode)[0] * 1.
def frac_eksak(mode, m=40):
    """kolom 0,125 m, selang Z tiap kolom dihitung analitis"""
    hi, lo = kolom(m); lo = np.full(hi.shape, -1e9) if mode == 'topo' else lo; F = np.zeros((32, 32, 16))
    for k in range(16):
        d = np.minimum(hi, O[2] + (k + 1) * 2.5) - np.maximum(lo, O[2] + k * 2.5)
        F[:, :, k] = (np.where(np.isnan(d), 0, np.clip(d, 0, 2.5)) / 2.5).reshape(32, m, 32, m).mean((1, 3))
    return ke_blok(F)
if __name__ == '__main__':
    J = {}
    for mode, nm in (('topo', 'S1 di bawah topografi'), ('pit', 'S2 di bawah topografi dan di atas desain pit')):
        a, b, e = frac_titik(0, mode), frac_utuh(mode), frac_eksak(mode); g1, g2 = lolos(pecah(C, U, MN)[1], mode)[1], lolos(C, mode)[1]
        print(nm, 'jarak pusat ke permukaan min', round(g1, 4), round(g2, 4)); assert min(g1, g2) > .002
        J[nm] = {'M1 pusat sub-blok minimum (aturan Surpac)': lapor(a), 'M2 pusat blok utuh, induk tidak dipecah (SALAH)': lapor(b)}
        for p in (1, 2, 3): J[nm]['M3 hitung sub-sel, presisi %d (minimum / %d)' % (p, 2 ** p)] = lapor(frac_titik(p, mode))
        J[nm]['M4 volume sebenarnya (eksak)'] = lapor(e)
        if mode == 'pit':
            J['S3 = S2 dengan au >= 1'] = {'M1 pusat sub-blok minimum (aturan Surpac)': lapor(a, au >= 1), 'M4 volume sebenarnya (eksak)': lapor(e, au >= 1)}
            w = np.arange(len(C)) < len(A)
            J['S4 = S2 hanya paruh barat (hanya blok induk yang termuat)'] = {'M1 pusat sub-blok minimum (aturan Surpac)': lapor(a, w), 'M2 pusat blok utuh, induk tidak dipecah (SALAH)': lapor(b, w), 'M4 volume sebenarnya (eksak)': lapor(e, w)}
            p, q = pecah(C, U, MN); ok, _ = lolos(q, 'pit'); bn = np.floor(q[:, 2] / 5).astype(int); v = MN.prod()
            J['S5 = S2 per bench 5 m (M1), volume dan ton'] = {'RL %d-%d' % (k * 5, k * 5 + 5): [float(v * (ok & (bn == k)).sum()), float((v * sg[p])[ok & (bn == k)].sum())] for k in sorted(set(bn[ok]))}
    json.dump(J, open('jawaban_permukaan.json', 'w'), indent=1); print(json.dumps(J, indent=1))
    blok = [(*c, *u, [a, s]) for c, u, a, s in zip(C.tolist(), U.tolist(), au.tolist(), sg.tolist())]
    at = [('au', 3, -99.), ('sg', 3, -99.)]
    mdl_tulis.tulis('uji_c.mdl', 'uji_c', O, MN, UK, at, blok)
    mdl_tulis.tulis('uji_c_barat.mdl', 'uji_c_barat', O, MN, UK, at, blok[:len(A)])   # hanya blok induk; header tetap minimum 5 x 5 x 2,5
    json.dump(dict(name='uji_c', n=len(C), x=C[:, 0].tolist(), y=C[:, 1].tolist(), z=C[:, 2].tolist(), sx=U[:, 0].tolist(), sy=U[:, 1].tolist(), sz=U[:, 2].tolist(), num=dict(au=au.tolist(), sg=sg.tolist()), cat={}), open('model_c.json', 'w'))
    for nm, W, T in (('uji_c_topo', TOP, TT), ('uji_c_pit', PIT, PT)):
        nol = '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000'; K = {}
        for i, t in enumerate(T):
            for j in range(3): K.setdefault(tuple(sorted((int(t[j]), int(t[(j + 1) % 3])))), []).append(i)
        s = [nm + ',28-Dec-26,,ssi_styles:styles.ssi', nol] + ['1, %.3f, %.3f, %.3f,' % (y, x, z) for x, y, z in W] + ['0, 0.000, 0.000, 0.000,', '0, 0.000, 0.000, 0.000, END']
        d = [nm + '.str,28-Dec-26,,ssi_styles:styles.ssi', nol, 'OBJECT, 1,', 'TRISOLATION, 1, neighbours=yes,validated=true,closed=no']
        for i, t in enumerate(T):
            nb = [next((q + 1 for q in K[tuple(sorted((int(t[j]), int(t[(j + 1) % 3]))))] if q != i), 0) for j in range(3)]
            d.append('%d, %d, %d, %d, %d, %d, %d,' % (i + 1, *(t + 1), *nb))
        open(nm + '.str', 'w', newline='').write('\r\n'.join(s) + '\r\n'); open(nm + '.dtm', 'w', newline='').write('\r\n'.join(d + ['END']) + '\r\n')
