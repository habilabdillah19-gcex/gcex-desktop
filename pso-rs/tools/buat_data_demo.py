# -*- coding: utf-8 -*-
"""Data latihan Demo langsung "Pushback pit" → pso-rs/data/demo/pushback.json.gz ({nama berkas: isi}).

Seluruhnya FIKTIF. Topografi dan pit final diambil dari tambang latihan Pit Studio (pitstudio-rs/data, sama dengan video Pit Studio);
dua vein, lubang bor dan kadarnya dibangkitkan di sini dengan benih tetap. Tidak ada data perusahaan.
Pakai: pip install numpy scipy triangle matplotlib; python pso-rs/tools/buat_data_demo.py
"""
import gzip, json, pathlib
import numpy as np
import triangle
from matplotlib.path import Path
from matplotlib.tri import LinearTriInterpolator, Triangulation
from scipy.ndimage import distance_transform_edt, gaussian_filter

RS = pathlib.Path(__file__).resolve().parents[1]
PS = RS.parent / 'pitstudio-rs' / 'data'
rng = np.random.default_rng(2027)
X0, X1, Y0, Y1 = 500350, 501330, 9100150, 9100950
NL = '\r\n'


def tulis_solid(nama, V, T):
    """pasangan STR + DTM ASCII Surpac (Y, X, Z)"""
    V = np.round(V, 3)
    a, b, c = (V[T[:, i], :2] for i in range(3))
    if not nama.startswith('vein'):  # segitiga pipih (luas denah ~0) dibuang
        T = T[abs(np.cross(np.c_[b - a, 0 * a[:, 0]], np.c_[c - a, 0 * a[:, 0]])[:, 2]) > 0.01]
    s = [f'{nama},28-Dec-26,,data latihan fiktif', '0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000']
    s += [f'1,{y:.3f},{x:.3f},{z:.3f},' for x, y, z in V] + ['0, 0.000, 0.000, 0.000,', '0, 0.000, 0.000, 0.000, END', '']
    d = [f'{nama}.str,', '0, 0.000, 0.000, 0.000, END', 'OBJECT, 1, ', 'TRISOLATION, 1, ']
    d += [f'{i + 1}, {a + 1}, {b + 1}, {c + 1}, 0, 0, 0,' for i, (a, b, c) in enumerate(T)] + ['END', '']
    return {f'{nama}.str': NL.join(s), f'{nama}.dtm': NL.join(d)}


def tin(garis):
    """TIN terkendala: setiap garis (n×3) menjadi breakline"""
    P, S, n = [], [], 0
    for g in garis:
        g = np.asarray(g, float)
        P.append(g); S += [(n + i, n + i + 1) for i in range(len(g) - 1)]; n += len(g)
    P = np.vstack(P)
    _, ui, inv = np.unique(np.round(P[:, :2], 2), axis=0, return_index=True, return_inverse=True)
    inv = inv.ravel(); Q = P[ui]
    S = np.unique(np.sort([(inv[a], inv[b]) for a, b in S if inv[a] != inv[b]], axis=1), axis=0)
    o = Q[:, :2].mean(0)
    R = triangle.triangulate({'vertices': Q[:, :2] - o, 'vertex_attributes': Q[:, 2:], 'segments': S}, 'pc')
    return np.column_stack([R['vertices'] + o, R['vertex_attributes'][:, 0]]), R['triangles']


def ke_z(V, T):
    f = LinearTriInterpolator(Triangulation(V[:, 0], V[:, 1], T), V[:, 2])
    return lambda x, y: np.ma.filled(f(x, y), np.nan)


berkas = {}
# ---------- topografi latihan + relief kecil (nol di dekat pit) ----------
pit = json.load(gzip.open(PS / 'ekspor' / 'keluaran_k.json.gz'))['jalan']
kontur = json.load(gzip.open(PS / 'proyek' / 'k.pit.json.gz'))['topo'][0]['L']
day = np.array(pit['dayMentah'][0])
zk = ke_z(*tin([np.array(g)[::2] if len(g) > 40 else g for g in kontur]))
gx, gy = np.meshgrid(np.arange(X0, X1 + 1, 8.0), np.arange(Y0, Y1 + 1, 8.0))
z = zk(gx, gy)
assert np.isfinite(z).all(), 'topografi latihan tidak menutup area'
z = gaussian_filter(z, 1.2)
dalam = Path(day[:, :2]).contains_points(np.c_[gx.ravel(), gy.ravel()]).reshape(gx.shape)
jauh = np.clip(distance_transform_edt(~dalam) * 8.0 / 90.0, 0, 1)
kasar = sum(a * gaussian_filter(rng.standard_normal(z.shape), s) * s * 3.5 for s, a in ((1.3, 0.45), (3.0, 1.3), (6.0, 2.2)))
z = z + (kasar - np.abs(gaussian_filter(rng.standard_normal(z.shape), 4)) * 22) * jauh
ny, nx = z.shape
i = (np.arange(nx - 1)[None, :] + nx * np.arange(ny - 1)[:, None]).ravel()
T = np.vstack([np.c_[i, i + 1, i + nx + 1], np.c_[i, i + nx + 1, i + nx]])
topoV = np.c_[gx.ravel(), gy.ravel(), z.ravel()]
berkas |= tulis_solid('topo_latihan', topoV, T)
zt = ke_z(topoV, T)

# ---------- pit eksisting: string bench + jalan + garis bibir ----------
g = [np.array(s['pts'])[:, :3] for s in pit['S'] if len(s['pts']) > 1]
batas = Path(day[:, :2])
g = [q[batas.contains_points(q[:, :2])] for q in g]
V, T = tin([day] + [q for q in g if len(q) > 1])
c = V[T].mean(1)
T = T[batas.contains_points(c[:, :2])]
pakai = np.unique(T); peta = -np.ones(len(V), int); peta[pakai] = np.arange(len(pakai))
berkas |= tulis_solid('pit_eksisting_latihan', V[pakai], peta[T])
zp = ke_z(V, T)

# ---------- dua vein (solid tertutup): sumbu di RL 240, kemiringan ke barat laut ----------
def tipis(s, k):  # tebal mengecil di ujung jurus
    return np.clip(np.minimum(s, 1 - s) * k, 0.25, 1)

VEIN = {
    # nama: (sumbu RL 240, dip ke barat laut, tebal, RL bawah, RL atas)
    'vein_utama': ([(500420, 9100290), (500530, 9100375), (500650.5, 9100465.3), (500739.5, 9100533.2), (500853.3, 9100574.2), (500929, 9100634.3), (501002.6, 9100662.7), (501110, 9100728), (501235, 9100790)], 82, 7.0, 205, 345),
    'vein_splay': ([(500690, 9100330), (500790, 9100392), (500900, 9100428), (501000, 9100480), (501105, 9100548)], 80, 6.0, 215, 345),
}


def sumbu(p, n):
    p = np.array(p, float); d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
    s = np.linspace(0, d[-1], n)
    q = np.c_[np.interp(s, d, p[:, 0]), np.interp(s, d, p[:, 1])]
    q[1:-1] = gaussian_filter(q, (2.5, 0), mode='nearest')[1:-1]
    t = np.gradient(q, axis=0); t /= np.hypot(*t.T)[:, None]
    return q, np.c_[-t[:, 1], t[:, 0]], s / d[-1], d[-1]     # normal kiri = barat laut


for nm, (p, dip, tb, r0, r1) in VEIN.items():
    q, n, s, L = sumbu(p, max(8, int(sum(np.hypot(*np.diff(np.array(p, float), axis=0).T)) / 15)))
    rl = np.linspace(r0, r1, 11)
    sisi = []
    for tanda in (-1, 1):
        W = np.zeros((len(rl), len(q), 3))
        for a, z0 in enumerate(rl):
            geser = (240 - z0) / np.tan(np.radians(dip)) + 5 * np.sin(s * 9 + z0 / 31)
            t = tb * tipis(s, 9) * (1 + 0.22 * np.sin(s * 17 + z0 / 23)) / 2
            xy = q + n * (geser + tanda * t)[:, None]
            W[a] = np.c_[xy, np.minimum(np.full(len(q), z0), zt(xy[:, 0], xy[:, 1]) - 3 - (rl[-1] - z0) * 0.02)]
        sisi.append(W)
    m, k = len(rl), len(q); V = np.vstack([w.reshape(-1, 3) for w in sisi]); T = []
    id_ = lambda f, a, b: f * m * k + a * k + b
    for f in (0, 1):
        for a in range(m - 1):
            for b in range(k - 1):
                u = [id_(f, a, b), id_(f, a, b + 1), id_(f, a + 1, b + 1), id_(f, a + 1, b)]
                u = u if f == 0 else u[::-1]; T += [(u[0], u[1], u[2]), (u[0], u[2], u[3])]
    keliling = [(0, b) for b in range(k)] + [(a, k - 1) for a in range(1, m)] + [(m - 1, b) for b in range(k - 2, -1, -1)] + [(a, 0) for a in range(m - 2, 0, -1)]
    for (a, b), (c_, d_) in zip(keliling, keliling[1:] + keliling[:1]):
        T += [(id_(0, a, b), id_(1, a, b), id_(1, c_, d_)), (id_(0, a, b), id_(1, c_, d_), id_(0, c_, d_))]
    berkas |= tulis_solid(nm, V, np.array(T))

# ---------- bor eksplorasi: hanya di LUAR pit eksisting ----------
# pusat ore shoot: (vein, posisi jurus 0..1, RL, Au puncak, lebar jurus, lebar RL)
SHOOT = {'vein_utama': [(0.12, 262, 1.5, 0.09, 40), (0.91, 270, 2.6, 0.10, 45)], 'vein_splay': [(0.40, 285, 2.0, 0.20, 36), (0.76, 272, 1.5, 0.13, 32)]}
collar, survey, assay = ['HOLE_ID,EAST,NORTH,RL,EOH'], ['HOLE_ID,DEPTH,AZIMUTH,DIP'], ['HOLE_ID,FROM,TO,AU_PPM']
no = 0
garis = {nm: sumbu(v[0], 200) for nm, v in VEIN.items()}


def di_vein(P):
    """(nama, posisi jurus) bila titik di dalam vein, atau None"""
    for nm, (q, n, s, L) in garis.items():
        _, dip, tb, r0, r1 = VEIN[nm]
        j = np.argmin(np.hypot(*(q - P[:2]).T))
        geser = (240 - P[2]) / np.tan(np.radians(dip)) + 5 * np.sin(s[j] * 9 + P[2] / 31)
        if r0 < P[2] < r1 and abs((P[:2] - q[j]) @ n[j] - geser) < tb * tipis(s[j], 9) / 2 * 1.05 and 0.004 < s[j] < 0.996:
            return nm, s[j]
    return None


for nm, (q, n, s, L) in garis.items():
    for sj in np.arange(18, L - 10, 32):
        j = np.argmin(abs(s * L - sj))
        for sasaran in (318, 288, 258, 228):
            dip = 60 if sasaran > 240 else 65
            tuju = q[j] + n[j] * (240 - sasaran) / np.tan(np.radians(VEIN[nm][1]))
            # collar di sisi tenggara, menembak ke barat laut
            ada = None
            for mundur in np.arange(5, 170, 1.0):
                xy = tuju - n[j] * mundur
                if sasaran + mundur * np.tan(np.radians(dip)) >= zt(*xy)[()]:
                    ada = xy; break
            if ada is None or batas.contains_point(ada) or batas.contains_point(tuju) and sasaran > zp(*tuju)[()] - 5:
                continue
            ada = ada + rng.normal(0, 1.5, 2); no += 1; hid = f'LT{no:03d}'
            zc = float(zt(*ada)); az = np.degrees(np.arctan2(n[j][0], n[j][1])) % 360 + rng.normal(0, 1)
            eoh = float(np.ceil((mundur / np.cos(np.radians(dip)) + 26) / 2) * 2)
            collar.append(f'{hid},{ada[0]:.2f},{ada[1]:.2f},{zc:.2f},{eoh:.0f}')
            survey += [f'{hid},0,{az:.1f},{-dip}', f'{hid},{eoh:.0f},{az + 1.2:.1f},{-dip + 1.5:.1f}']
            v = np.array([np.sin(np.radians(az)) * np.cos(np.radians(dip)), np.cos(np.radians(az)) * np.cos(np.radians(dip)), -np.sin(np.radians(dip))])
            for a in np.arange(0, eoh, 2.0):
                P = np.array([*ada, zc]) + v * (a + 1)
                kena = di_vein(P)
                if kena:
                    m = 0.55 + sum(p * np.exp(-((kena[1] - s0) / ls) ** 2 - ((P[2] - r) / lr) ** 2) for s0, r, p, ls, lr in SHOOT[kena[0]])
                    au = m * np.exp(rng.normal(-0.08, 0.4))
                else:
                    au = 0.03 * np.exp(rng.normal(0, 0.8))
                assay.append(f'{hid},{a:.0f},{a + 2:.0f},{au:.2f}')
berkas |= {'collar_exp_latihan.csv': '\n'.join(collar) + '\n', 'survey_exp_latihan.csv': '\n'.join(survey) + '\n', 'assay_exp_latihan.csv': '\n'.join(assay) + '\n'}

# ---------- skenario naskah demo (urutan & kamera; lihat Skenario di pso-app/src/naskah_pushback.rs) ----------
G, E = 'Sumber & grid block model', 'Ekonomi'
berkas['skenario.json'] = json.dumps({
    'judul': ['Where should this pit grow next?', 'Ke mana pit ini harus melebar?'],
    'sub': ['Pushback optimization, from drillholes to a Surpac-ready shell', 'Optimasi pushback, dari data bor sampai shell siap pakai di Surpac'],
    'asal': ['Topography, then the existing pit, both as Surpac STR + DTM. All data in this demo is fictitious.', 'Topografi, lalu pit eksisting, keduanya Surpac STR + DTM. Semua data di demo ini fiktif.'],
    'tutup': ['Native Rust application · works offline · fictitious data', 'Aplikasi native Rust · bekerja offline · data fiktif'],
    'nama_proyek': ['Training pit · Pushback', 'Pit latihan · Pushback'], 'folder': 'Training',
    'set': 'EXP', 'bor_tampil': True,
    'topo': ['topo_latihan.str', 'topo_latihan.dtm'], 'pit': ['pit_eksisting_latihan.str', 'pit_eksisting_latihan.dtm'],
    'collar': 'collar_exp_latihan.csv', 'survey': 'survey_exp_latihan.csv', 'assay': 'assay_exp_latihan.csv',
    'wf': ['vein_utama.str', 'vein_utama.dtm', 'vein_splay.str', 'vein_splay.dtm'],
    'bor': [['teks', 'Kolom kadar di assay', 'AU_PPM']],
    'grid': [['grup', G], ['pilih', 'Sumber data', 'Data proyek (bor + wireframe)']] + [['isi', f'Ukuran blok {a}', '5'] for a in 'XYZ'],
    'estimasi': [['grup', 'Estimasi kadar'], ['isi', 'Jumlah sampel terdekat', '16'], ['isi', 'Radius pencarian', '45'], ['isi', 'Minimum sampel', '2'], ['isi', 'Top cut pada persentil', '99.5']],
    'lereng': [['grup', 'Lereng'], ['isi', 'Sudut lereng keseluruhan', '45'], ['grup', 'Jadwal & NPV'], ['isi', 'Kapasitas tambang (total)', '3000000'], ['isi', 'Kapasitas proses', '600000'], ['isi', 'Tingkat diskonto', '8']],
    'penuh': [['grup', 'Jenis optimasi'], ['pilih', 'Jenis', 'Shell bersarang (revenue factor)'], ['teks', 'Revenue factor', '0.4, 0.6, 0.8, 1.0, 1.1']],
    'ekonomi': [['grup', E], ['isi', 'Harga logam', '3000'], ['isi', 'Recovery proses', '80'], ['isi', 'Royalti', '0'], ['isi', 'Biaya proses', '25'], ['isi', 'Biaya tambang ore', '3'], ['isi', 'Biaya tambang waste', '3'],
                ['isi', 'Tambahan biaya per kedalaman', '0'], ['pilih', 'Cut-off', 'Manual'], ['isi', 'Densitas (bila tak ada di data)', '2.7'], ['isi', 'Dilusi', '0'], ['isi', 'Recovery tambang', '100']],
    'aturan': [['grup', 'Jenis optimasi'], ['pilih', 'Jenis', 'Pushback dengan lantai minimum'], ['isi', 'Lebar lantai minimum', '25'], ['isi', 'Stripping ratio maksimum', '10']],
    'kalimat_bor': ['Exploration collar, survey and assay. Each trace is coloured by gold grade; pink squares are the collars.', 'Collar, survey dan assay eksplorasi. Jejak lubang berwarna menurut kadar emas; kotak merah muda adalah collar.'],
    'kalimat_vein': ['Two vein solids, modelled from those holes. They lie below the ground, so they show through it.', 'Dua solid vein, dimodelkan dari lubang bor itu. Letaknya di bawah permukaan, jadi tampil tembus pandang.'],
    'kalimat_grid': ['Data source: drillholes and wireframes. The grid follows the wireframes; blocks of 5 × 5 × 5 m are small enough for a vein.', 'Sumber data: bor dan wireframe. Grid mengikuti wireframe; blok 5 × 5 × 5 m cukup kecil untuk vein.'],
    'kalimat_estimasi': ['Inverse distance inside each vein solid. Search radius, sample count and top cut are all in the open.', 'Inverse distance di dalam tiap solid vein. Radius pencarian, jumlah sampel dan top cut semuanya terbuka.'],
    'kalimat_ekonomi': ['USD 3,000/oz, 80% recovery, 0.5 g/t cut-off. Every block gets a value: ore pays, waste costs.', 'USD 3.000/oz, recovery 80%, cut-off 0,5 g/t. Setiap blok punya nilai: ore membayar, waste menjadi biaya.'],
    'pusat': [500830, 9100575, 290], 'jarak': 1.0,
    'wilayah': [
        {'nama': ['South-west', 'Barat daya'], 'p': [[500440, 9100235], [500590, 9100285], [500662, 9100440], [500560, 9100520], [500400, 9100400]], 'pusat': [500570, 9100420, 280], 'yaw': [0.55, 0.05], 'jarak': 0.52},
        {'nama': ['North-east', 'Timur laut'], 'p': [[501010, 9100600], [501265, 9100705], [501285, 9100860], [501065, 9100870], [500980, 9100760]], 'pusat': [501110, 9100700, 280], 'yaw': [-0.95, -0.35], 'jarak': 0.5}],
})

o = RS / 'data' / 'demo' / 'pushback.json.gz'
o.parent.mkdir(parents=True, exist_ok=True)
o.write_bytes(gzip.compress(json.dumps(berkas).encode(), 9, mtime=0))
print(o, o.stat().st_size // 1024, 'KB;', no, 'lubang,', len(assay) - 1, 'interval;', {k: len(v) // 1024 for k, v in berkas.items()})
