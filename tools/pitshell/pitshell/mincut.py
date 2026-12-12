"""Max-closure lewat min-cut (scipy maximum_flow, dinic), graf persis solve() opt3.py; shell bersarang."""
import numpy as np
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import breadth_first_order, maximum_flow

from .blockmodel import masker
from .precedence import busur
from .value import nilai_blok, statistik

INF = 2 ** 30


class Pemecah:
    def __init__(self, keep, inpit, air, val, a, b, skala=10.0, larang_tetap=None):
        self.keep, self.inpit, self.air = keep, inpit, air
        self.a, self.b, self.skala = a, b, skala
        self.n = int(keep.sum())
        self.ids = np.arange(self.n)
        self.larang_tetap = larang_tetap
        self.layak = True
        self.terlarang = self._terlarang()
        self.ganti_nilai(val)

    def _terlarang(self):
        """Blok yang penutup precedence-nya (transitif) memuat blok larang_tetap: tidak bisa digali / dijadikan lantai."""
        t = np.zeros(self.keep.shape, bool)
        if self.larang_tetap is None:
            return t
        bad = self.larang_tetap[self.keep].copy()
        while True:
            baru = bad.copy()
            np.logical_or.at(baru, self.a, bad[self.b])
            if (baru == bad).all():
                break
            bad = baru
        t[self.keep] = bad
        return t

    def ganti_nilai(self, val):
        v = np.round(val[self.keep] / self.skala)
        # kapasitas maximum_flow int32: total nilai positif atau negatif harus jauh di bawah INF agar tidak
        # terbaca sebagai tak hingga (dan arus total tidak meluap)
        if min(v[v > 0].sum(), -v[v < 0].sum()) >= INF or np.abs(v).max(initial=0) >= INF:
            raise ValueError(f'Nilai blok terlalu besar untuk min-cut int32 (skala {self.skala:g}); '
                             'perbesar --skala, mis. ×10.')
        self.v = v.astype(np.int64)

    def selesaikan(self, paksa=None, larang=None):
        shape = self.keep.shape
        paksa = np.zeros(shape, bool) if paksa is None else paksa
        larang = np.zeros(shape, bool) if larang is None else larang
        if self.larang_tetap is not None:
            larang = larang | self.larang_tetap
        n, ids, v, S, T = self.n, self.ids, self.v, self.n, self.n + 1
        rows, cols, caps = [], [], []
        pos = v > 0
        rows.append(np.full(pos.sum(), S)); cols.append(ids[pos]); caps.append(v[pos])
        neg = v < 0
        rows.append(ids[neg]); cols.append(np.full(neg.sum(), T)); caps.append(-v[neg])
        f = (self.inpit | paksa)[self.keep]
        rows.append(np.full(f.sum(), S)); cols.append(ids[f]); caps.append(np.full(f.sum(), INF))
        fb = larang[self.keep] & ~f
        rows.append(ids[fb]); cols.append(np.full(fb.sum(), T)); caps.append(np.full(fb.sum(), INF))
        rows.append(self.a); cols.append(self.b); caps.append(np.full(len(self.a), INF))
        r = np.concatenate(rows); c = np.concatenate(cols)
        cp = np.minimum(np.concatenate(caps), INF).astype(np.int32)
        G = csr_matrix((cp, (r, c)), shape=(n + 2, n + 2))
        res = maximum_flow(G, S, T, method='dinic')
        # paksa yang bertabrakan dengan larang (mis. kerucut lantai menyentuh blok tepi) membuat min-cut tak hingga:
        # himpunan hasil BFS tidak lagi tertutup. Tandai tak layak agar pemanggil membuang solusinya.
        fv = int(res.flow_value)
        self.layak = 0 <= fv < INF
        Rr = (G - res.flow).tocsr()
        Rr.data = np.where(Rr.data > 0, Rr.data, 0)
        Rr.eliminate_zeros()
        order = breadth_first_order(Rr, S, directed=True, return_predecessors=False)
        inc = np.zeros(n + 2, bool); inc[order] = True
        pit = np.zeros(shape, bool); pit[self.keep] = inc[:n]
        hasil = pit & ~self.inpit & ~self.air
        if (paksa & self.keep & ~self.inpit & ~hasil).any():
            self.layak = False
        return hasil


def siapkan(m, e, pola, larang_tepi, skala=10.0):
    """Masker, nilai blok, dan Pemecah untuk model m. Mengembalikan (air, inpit, terbuka, nb, pemecah)."""
    air, inpit, terbuka = masker(m)
    keep = ~air
    a, b, tepi = busur(keep, keep & ~inpit, pola, larang_tepi)
    nb = nilai_blok(m, e, inpit)
    return air, inpit, terbuka, nb, Pemecah(keep, inpit, air, nb.val, a, b, skala, tepi if larang_tepi else None)


def shell_bersarang(m, e, rf, pola, larang_tepi=True, skala=10.0, satuan_sr='bcmt'):
    """Shell per revenue factor (naik); shell sebelumnya dipaksa tergali."""
    rf = sorted(rf)
    air, inpit, _, _, pm = siapkan(m, e.skala(rf[0]), pola, larang_tepi, skala)
    out, prev = [], None
    for f in rf:
        ef = e.skala(f)
        nb = nilai_blok(m, ef, inpit)
        pm.ganti_nilai(nb.val)
        mask = pm.selesaikan(paksa=prev)
        # statistik pada harga dasar (rf 1) agar shell bisa dibandingkan
        out.append({'rf': f, 'harga': ef.harga, 'mask': mask,
                    'st': statistik(mask, m, e, nilai_blok(m, e, inpit), satuan_sr)})
        prev = mask
    return out
