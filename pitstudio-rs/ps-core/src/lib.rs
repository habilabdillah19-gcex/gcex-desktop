//! Pit Studio — mesin inti (tanpa UI).
//! Model blok di atas grid kotak-hitung, pembentuk mesh 3D, dan raycast pemilihan blok.

pub mod berkas;
pub mod bm3d;
pub mod cadangan;
pub mod cadangan_pit;
pub mod digit;
pub mod gt_jalur;
pub mod hauling;
pub mod clipper;
pub mod desain;
pub mod ekspor_pit;
pub mod jadwal;
pub mod jalur;
pub mod jalur_alat;
pub mod kendali;
pub mod js;
pub mod jsmath;
pub mod laporan;
pub mod laporan_bm;
pub mod mdl;
pub mod permukaan_pit;
pub mod pitshell;
pub mod bentuk_blok;
pub mod catchment;
pub mod catchment_poligon;
pub mod pit_final;
pub mod proyek_pit;
pub mod rencana;
pub mod muka_jadwal;
pub mod rainbow;
pub mod sayatan;
pub mod shell_desain;
pub mod shell_ekspor;
pub mod layout;
pub mod orto;
pub mod layout_lapis;
pub mod topowarna;
pub mod trim_topo;
pub mod tin;
pub mod tin_pit;

use glam::{Vec2, Vec3};
use serde::Deserialize;
use std::collections::HashMap;

/// Satu blok tambang (bench k, strip s, blok b) seperti di Pit Studio HTML.
#[derive(Debug, Clone, Deserialize)]
pub struct Blok {
    pub key: String,
    pub k: i32,
    pub s: i32,
    pub b: i32,
    pub vol: f64,
    pub ore: f64,
    pub g: Option<f64>,
    /// Periode tambang dari jadwal otomatis (0 = tidak terjadwal).
    pub periode: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Periode {
    pub lab: String,
    pub ore: f64,
    pub n: u32,
    /// Kadar rata-rata ore periode.
    #[serde(default)]
    pub g: Option<f64>,
    /// Stripping ratio periode (BCM/t).
    #[serde(default)]
    pub sr: Option<f64>,
    /// Target kuncian meleset.
    #[serde(default)]
    pub meleset: bool,
    /// Pemakaian kapasitas fleet (%).
    #[serde(default)]
    pub pakai: Option<f64>,
}

/// Data proyek hasil ekspor dari Pit Studio HTML (format JSON sementara).
#[derive(Debug, Clone, Deserialize)]
pub struct Proyek {
    pub versi: String,
    pub nx: usize,
    pub ny: usize,
    pub bh: f64,
    /// Koordinat dunia sudut kotak: (nx+1)*(ny+1) pasang x,y.
    pub nodes: Vec<f64>,
    /// Elevasi topografi per kotak (nx*ny).
    pub topo: Vec<Option<f64>>,
    /// Elevasi lantai pit per kotak.
    pub lantai: Vec<Option<f64>>,
    pub strip: Vec<Option<i32>>,
    pub blokx: Vec<Option<i32>>,
    pub blok: Vec<Blok>,
    pub periode: Vec<Periode>,
    /// Data hitung cadangan (grid kotak hitung, permukaan presisi, aturan kadar) — sejak native 0.4.0.
    #[serde(default)]
    pub hitung: Option<cadangan::DataHitung>,
}

/// Penanda segitiga permukaan (bukan blok) di `Mesh::tri_blok`: klik tidak memilih blok.
pub const PERMUKAAN: u32 = u32::MAX;
/// `tri_blok` segitiga topografi asli: bukan blok, warnanya diatur [`topowarna::warnai`]
pub const TOPO: u32 = u32::MAX - 1;

impl Proyek {
    /// Proyek tanpa grid hitung & blok, hanya menentukan pusat / kamera untuk data berkas (project `.pit.json`
    /// yang belum dihitung generator pit, atau impor saja): satu kotak menutup rentang data.
    pub fn kosong(x0: f64, y0: f64, x1: f64, y1: f64, z0: f64, z1: f64) -> Self {
        Proyek {
            versi: String::new(),
            nx: 1,
            ny: 1,
            bh: 5.0,
            nodes: vec![x0, y0, x1, y0, x0, y1, x1, y1],
            topo: vec![Some((z0 + z1) / 2.0)],
            lantai: vec![None],
            strip: vec![None],
            blokx: vec![None],
            blok: Vec::new(),
            periode: Vec::new(),
            hitung: None,
        }
    }

    pub fn dari_json(teks: &str) -> Result<Self, String> {
        let p: Proyek = serde_json::from_str(teks).map_err(|e| format!("JSON tidak valid: {e}"))?;
        let n = p.nx * p.ny;
        if p.nodes.len() != (p.nx + 1) * (p.ny + 1) * 2 {
            return Err("jumlah nodes tidak sesuai nx/ny".into());
        }
        for (nm, l) in [("topo", p.topo.len()), ("lantai", p.lantai.len()), ("strip", p.strip.len()), ("blokx", p.blokx.len())] {
            if l != n {
                return Err(format!("panjang {nm} = {l}, seharusnya {n}"));
            }
        }
        if !(p.bh > 0.0) {
            return Err("tinggi bench harus > 0".into());
        }
        Ok(p)
    }

    pub fn indeks_blok(&self) -> HashMap<(i32, i32, i32), usize> {
        self.blok.iter().enumerate().map(|(i, o)| ((o.k, o.s, o.b), i)).collect()
    }

    /// Titik pusat dunia (dipakai untuk menggeser koordinat UTM agar presisi f32 cukup).
    pub fn pusat(&self) -> [f64; 3] {
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for c in self.nodes.chunks(2) {
            x0 = x0.min(c[0]);
            x1 = x1.max(c[0]);
            y0 = y0.min(c[1]);
            y1 = y1.max(c[1]);
        }
        let mut z0 = f64::MAX;
        let mut z1 = f64::MIN;
        for z in self.topo.iter().flatten() {
            z0 = z0.min(*z);
            z1 = z1.max(*z);
        }
        [(x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0]
    }

    fn node(&self, i: usize, j: usize, o: &[f64; 3]) -> Vec2 {
        let q = (j * (self.nx + 1) + i) * 2;
        Vec2::new((self.nodes[q] - o[0]) as f32, (self.nodes[q + 1] - o[1]) as f32)
    }

    /// Rentang tinggi padat blok bench k pada kotak c (bawah, atas) — None bila kosong.
    pub fn rentang(&self, c: usize, k: i32) -> Option<(f64, f64)> {
        let (t, f) = (self.topo[c]?, self.lantai[c]?);
        let top = t.min((k + 1) as f64 * self.bh);
        let bot = f.max(k as f64 * self.bh);
        (top > bot + 1e-6).then_some((bot, top))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeWarna {
    Bench,
    OreWaste,
    Periode,
    Kadar,
}

/// Filter tampilan.
#[derive(Clone, Copy, Debug)]
pub struct Tampilan {
    pub warna: ModeWarna,
    /// Blok dengan periode 1..=sampai dianggap sudah ditambang dan disembunyikan (0 = tampilkan semua).
    pub sampai_periode: u32,
    pub bench_min: i32,
    pub bench_maks: i32,
}

/// Mesh siap kirim ke GPU: posisi, normal, warna per titik; segitiga berurutan.
#[derive(Default, Clone)]
pub struct Mesh {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub col: Vec<[f32; 3]>,
    /// Indeks blok pemilik setiap segitiga (untuk raycast).
    pub tri_blok: Vec<u32>,
    /// Segmen garis batas blok (pasangan titik).
    pub garis: Vec<[f32; 3]>,
}

impl Mesh {
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, rgb: [f32; 3], blok: u32) {
        let n = (b - a).cross(d - a).normalize_or_zero();
        for p in [a, b, c, a, c, d] {
            self.pos.push(p.to_array());
            self.nrm.push(n.to_array());
            self.col.push(rgb);
        }
        self.tri_blok.push(blok);
        self.tri_blok.push(blok);
    }
    /// Poligon cembung (kipas) dengan normal dari tiga titik pertama.
    fn poli(&mut self, v: &[Vec3], rgb: [f32; 3], blok: u32) {
        if v.len() < 3 {
            return;
        }
        let mut n = Vec3::ZERO;
        for i in 1..v.len() - 1 {
            n += (v[i] - v[0]).cross(v[i + 1] - v[0]);
        }
        let n = n.normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        for i in 1..v.len() - 1 {
            for p in [v[0], v[i], v[i + 1]] {
                self.pos.push(p.to_array());
                self.nrm.push(n.to_array());
                self.col.push(rgb);
            }
            self.tri_blok.push(blok);
        }
    }
    pub fn n_segitiga(&self) -> usize {
        self.pos.len() / 3
    }
}

/// Tambahkan permukaan TIN (topografi) ke mesh: warna gradasi elevasi hijau → cokelat → krem, id [`PERMUKAAN`].
pub fn tambah_permukaan(m: &mut Mesh, tin: &tin::Tin, o: &[f64; 3]) {
    let (mut z0, mut z1) = (f64::MAX, f64::MIN);
    for s in tin.segitiga() {
        for p in s {
            z0 = z0.min(p[2]);
            z1 = z1.max(p[2]);
        }
    }
    let rentang = (z1 - z0).max(1e-6);
    let warna = |z: f64| -> [f32; 3] {
        let t = ((z - z0) / rentang).clamp(0.0, 1.0) as f32;
        let (a, b, u) = if t < 0.5 { (hex(0x6b8f4e), hex(0xa58a5c), t * 2.0) } else { (hex(0xa58a5c), hex(0xe4d6b4), t * 2.0 - 1.0) };
        [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * u)
    };
    for s in tin.segitiga() {
        let v = s.map(|p| Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32));
        let mut n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        if n == Vec3::ZERO {
            continue;
        }
        let mut v = v;
        if n.z < 0.0 {
            v.swap(1, 2);
            n = -n;
        }
        let zc = (s[0][2] + s[1][2] + s[2][2]) / 3.0;
        let rgb = warna(zc);
        for p in v {
            m.pos.push(p.to_array());
            m.nrm.push(n.to_array());
            m.col.push(rgb);
        }
        m.tri_blok.push(TOPO);
    }
}

/// `tambah_segitiga` untuk topografi (id [`TOPO`], warna dari [`topowarna::warnai`])
pub fn tambah_topo(m: &mut Mesh, x: &[f64], y: &[f64], z: &[f64], t: &[u32], o: &[f64; 3]) {
    let n = m.tri_blok.len();
    tambah_segitiga(m, x, y, z, t, o, &|_| [0.7; 3]);
    m.tri_blok[n..].fill(TOPO);
}

/// Tambahkan segitiga terindeks (permukaan pit) ke mesh, id [`PERMUKAAN`]; `warna(z)` per segitiga dari rata-rata elevasi.
/// Normal diarahkan ke atas seperti [`tambah_permukaan`].
pub fn tambah_segitiga(m: &mut Mesh, x: &[f64], y: &[f64], z: &[f64], t: &[u32], o: &[f64; 3], warna: &dyn Fn(f64) -> [f32; 3]) {
    for q in t.chunks_exact(3) {
        let s = [q[0], q[1], q[2]].map(|i| i as usize);
        let mut v = s.map(|i| Vec3::new((x[i] - o[0]) as f32, (y[i] - o[1]) as f32, (z[i] - o[2]) as f32));
        let mut n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        if n == Vec3::ZERO {
            continue;
        }
        if n.z < 0.0 {
            v.swap(1, 2);
            n = -n;
        }
        let rgb = warna((z[s[0]] + z[s[1]] + z[s[2]]) / 3.0);
        for p in v {
            m.pos.push(p.to_array());
            m.nrm.push(n.to_array());
            m.col.push(rgb);
        }
        m.tri_blok.push(PERMUKAAN);
    }
}

/// Gradasi topografi (hijau → cokelat → krem) untuk elevasi `z` pada rentang `z0..z1`.
pub fn warna_topo(z: f64, z0: f64, z1: f64) -> [f32; 3] {
    let t = ((z - z0) / (z1 - z0).max(1e-6)).clamp(0.0, 1.0) as f32;
    let (a, b, u) = if t < 0.5 { (hex(0x6b8f4e), hex(0xa58a5c), t * 2.0) } else { (hex(0xa58a5c), hex(0xe4d6b4), t * 2.0 - 1.0) };
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * u)
}

/// Warna Pit Studio HTML (`pitMesh`): biru keabu-abuan, makin terang ke atas.
pub fn warna_pit(z: f64, z0: f64, z1: f64) -> [f32; 3] {
    let t = ((z - z0) / (z1 - z0).max(1.0)) as f32;
    [0.45 + 0.35 * t, 0.55 + 0.3 * t, 0.78 + 0.15 * t]
}

/// Warna hex sRGB → [r,g,b] 0..1.
pub fn hex(h: u32) -> [f32; 3] {
    [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
}

/// Gradasi periode Pit Studio HTML (R4 = #2b5fb4 → #33a86f → #eed64d → #db5438).
pub fn palet_periode(t: f32) -> [f32; 3] {
    let s = [hex(0x2b5fb4), hex(0x33a86f), hex(0xeed64d), hex(0xdb5438)];
    let u = t.clamp(0.0, 1.0) * 3.0;
    let i = (u.floor() as usize).min(2);
    let f = u - i as f32;
    let (a, b) = (s[i], s[i + 1]);
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f]
}

pub fn palet(t: f32) -> [f32; 3] {
    // gradasi biru → hijau → kuning → merah
    let s = [[0.18, 0.35, 0.85], [0.15, 0.7, 0.45], [0.95, 0.85, 0.2], [0.85, 0.2, 0.15]];
    let t = t.clamp(0.0, 1.0) * 3.0;
    let i = (t.floor() as usize).min(2);
    let f = t - i as f32;
    let (a, b) = (s[i], s[i + 1]);
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f]
}

fn warna_blok(p: &Proyek, o: &Blok, t: &Tampilan, kr: (i32, i32), gmaks: f64) -> [f32; 3] {
    match t.warna {
        ModeWarna::Bench => {
            let r = (kr.1 - kr.0).max(1) as f32;
            palet((o.k - kr.0) as f32 / r)
        }
        ModeWarna::OreWaste => {
            if o.ore > 0.0 {
                [0.92, 0.66, 0.12]
            } else {
                [0.55, 0.52, 0.48]
            }
        }
        ModeWarna::Periode => {
            // sama dengan plColOf HTML: gradasi R4 biru → hijau → kuning → merah, belum terjadwal abu
            if o.periode == 0 { hex(0x868e96) } else { palet_periode((o.periode - 1) as f32 / (p.periode.len().max(2) - 1) as f32) }
        }
        ModeWarna::Kadar => match o.g {
            Some(g) if g > 0.0 => palet((g / gmaks) as f32),
            _ => [0.55, 0.52, 0.48],
        },
    }
}

/// Rentang bench (k min, k maks) dari semua blok.
pub fn rentang_bench(p: &Proyek) -> (i32, i32) {
    let k0 = p.blok.iter().map(|o| o.k).min().unwrap_or(0);
    let k1 = p.blok.iter().map(|o| o.k).max().unwrap_or(0);
    (k0, k1)
}

/// Tinggi di titik sudut kotak = rata-rata kotak valid di sekitarnya (agar permukaan menyambung mulus,
/// tidak bergerigi per kotak 5 m). Mengembalikan (topo, lantai) per node.
fn tinggi_node(p: &Proyek) -> (Vec<f64>, Vec<f64>) {
    let (nx, ny) = (p.nx, p.ny);
    let mut ht = vec![f64::NAN; (nx + 1) * (ny + 1)];
    let mut hf = ht.clone();
    for nj in 0..=ny {
        for ni in 0..=nx {
            let (mut st, mut sf, mut n) = (0.0, 0.0, 0.0);
            for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (i, j) = (ni as i64 - di, nj as i64 - dj);
                if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                    continue;
                }
                let c = j as usize * nx + i as usize;
                if let (Some(t), Some(f), Some(_)) = (p.topo[c], p.lantai[c], p.strip[c]) {
                    st += t;
                    sf += f;
                    n += 1.0;
                }
            }
            if n > 0.0 {
                ht[nj * (nx + 1) + ni] = st / n;
                hf[nj * (nx + 1) + ni] = sf / n;
            }
        }
    }
    (ht, hf)
}

/// Potong poligon (x, y, h) pada h = lv; simpan sisi `atas` (h >= lv) atau bawah. Sutherland–Hodgman.
fn potong(p: &[(Vec2, f64)], lv: f64, atas: bool) -> Vec<(Vec2, f64)> {
    let ok = |h: f64| if atas { h >= lv } else { h <= lv };
    let mut r = Vec::with_capacity(p.len() + 2);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if ok(a.1) {
            r.push(a);
        }
        if ok(a.1) != ok(b.1) {
            let t = ((lv - a.1) / (b.1 - a.1)) as f32;
            r.push((a.0 + (b.0 - a.0) * t, lv));
        }
    }
    r
}

/// Bangun mesh blok yang tampak. Tiap kotak-hitung × bench menjadi prisma dengan sudut atas/bawah
/// mengikuti tinggi node (mulus); dinding hanya pada sisi yang tidak bertetangga (agar ringan).
/// Garis batas blok digambar di tepi atas yang tetangganya blok lain.
pub fn bangun_mesh(p: &Proyek, t: &Tampilan) -> Mesh {
    bangun_mesh_sembunyi(p, t, &std::collections::HashSet::new())
}

/// Sama dengan [`bangun_mesh`], tetapi blok dengan indeks di `sembunyi` ikut disembunyikan
/// (dipakai animasi alat: blok hilang begitu selesai digali).
pub fn bangun_mesh_sembunyi(p: &Proyek, t: &Tampilan, sembunyi: &std::collections::HashSet<usize>) -> Mesh {
    bangun_mesh_warna(p, t, sembunyi, None)
}

/// Sama dengan [`bangun_mesh_sembunyi`] dengan warna per blok (indeks blok proyek) menggantikan `t.warna`.
pub fn bangun_mesh_warna(p: &Proyek, t: &Tampilan, sembunyi: &std::collections::HashSet<usize>, khusus: Option<&[[f32; 3]]>) -> Mesh {
    let o = p.pusat();
    let idx = p.indeks_blok();
    let kr = rentang_bench(p);
    let gmaks = p.blok.iter().filter_map(|b| b.g).fold(0.0_f64, f64::max).max(1e-9);
    let (nx, ny) = (p.nx, p.ny);
    let (ht, hf) = tinggi_node(p);
    let tampak = |c: usize, k: i32| -> Option<usize> {
        if k < t.bench_min || k > t.bench_maks {
            return None;
        }
        let (s, b) = (p.strip[c]?, p.blokx[c]?);
        let &bi = idx.get(&(k, s, b))?;
        let ob = &p.blok[bi];
        if sembunyi.contains(&bi) {
            return None;
        }
        if t.sampai_periode > 0 && ob.periode > 0 && ob.periode <= t.sampai_periode {
            return None;
        }
        let (kb, kt) = (k as f64 * p.bh, (k + 1) as f64 * p.bh);
        let (i, j) = (c % nx, c / nx);
        let ada = p.rentang(c, k).is_some()
            || [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].iter().any(|&(a, b)| {
                let id = b * (nx + 1) + a;
                ht[id].min(kt) - hf[id].max(kb) > 1e-3
            });
        ada.then_some(bi)
    };
    let tetangga = |i: usize, j: usize, di: i64, dj: i64, k: i32| -> Option<usize> {
        let (ni, nj) = (i as i64 + di, j as i64 + dj);
        if ni < 0 || nj < 0 || ni >= nx as i64 || nj >= ny as i64 {
            return None;
        }
        tampak(nj as usize * nx + ni as usize, k)
    };
    let mut m = Mesh::default();
    let z = |v: f64| (v - o[2]) as f32;
    let eps = 1e-3;
    // sudut kotak (i,j): 0=(i,j) 1=(i+1,j) 2=(i+1,j+1) 3=(i,j+1)
    let nid = |i: usize, j: usize, n: usize| -> usize {
        let (a, b) = [(0, 0), (1, 0), (1, 1), (0, 1)][n];
        (j + b) * (nx + 1) + i + a
    };
    for j in 0..ny {
        for i in 0..nx {
            let c = j * nx + i;
            let (Some(tz), Some(fz)) = (p.topo[c], p.lantai[c]) else { continue };
            let (mut hmin, mut hmaks) = (fz, tz);
            for n in 0..4 {
                let id = nid(i, j, n);
                hmin = hmin.min(hf[id]);
                hmaks = hmaks.max(ht[id]);
            }
            let k0 = (hmin / p.bh).floor() as i32;
            let k1 = ((hmaks / p.bh).ceil() as i32) - 1;
            let q = [p.node(i, j, &o), p.node(i + 1, j, &o), p.node(i + 1, j + 1, &o), p.node(i, j + 1, &o)];
            for k in k0..=k1 {
                let Some(bi) = tampak(c, k) else { continue };
                let (kb, kt) = (k as f64 * p.bh, (k + 1) as f64 * p.bh);
                let mut zt = [0.0; 4];
                let mut zb = [0.0; 4];
                for n in 0..4 {
                    let id = nid(i, j, n);
                    zt[n] = ht[id].clamp(kb, kt);
                    zb[n] = hf[id].clamp(kb, kt).min(zt[n]);
                }
                if (0..4).all(|n| zt[n] - zb[n] < eps) {
                    continue;
                }
                let rgb = khusus.and_then(|w| w.get(bi).copied()).unwrap_or_else(|| warna_blok(p, &p.blok[bi], t, kr, gmaks));
                let v = |n: usize, h: f64| Vec3::new(q[n].x, q[n].y, z(h));
                // permukaan atas: bagian topografi di dalam rentang bench (dipotong tepat di kontur
                // elevasi bench → batas bench lurus, tidak bergerigi), plus bagian datar di elevasi
                // puncak bench bila bench di atasnya tidak tampak.
                let ada_atas = tampak(c, k + 1).is_some();
                let poly: Vec<(Vec2, f64)> = (0..4).map(|n| (q[n], ht[nid(i, j, n)])).collect();
                let pita = potong(&potong(&poly, kb, true), kt, false);
                let pv: Vec<Vec3> = pita.iter().map(|&(xy, h)| Vec3::new(xy.x, xy.y, z(h))).collect();
                m.poli(&pv, rgb, bi as u32);
                if !ada_atas {
                    let dt: Vec<Vec3> = potong(&poly, kt, true).iter().map(|&(xy, _)| Vec3::new(xy.x, xy.y, z(kt))).collect();
                    m.poli(&dt, rgb, bi as u32);
                }
                let atas = ada_atas && zt.iter().all(|&h| h > kt - eps);
                let bawah = tampak(c, k - 1).is_some() && zb.iter().all(|&h| h < kb + eps);
                if !bawah {
                    m.quad(v(0, zb[0]), v(3, zb[3]), v(2, zb[2]), v(1, zb[1]), rgb, bi as u32);
                }
                let sisi: [(usize, usize, i64, i64); 4] = [(0, 1, 0, -1), (1, 2, 1, 0), (2, 3, 0, 1), (3, 0, -1, 0)];
                let sh = [0.92_f32, 0.8, 0.92, 0.8];
                for (si, &(a, b, di, dj)) in sisi.iter().enumerate() {
                    let nb = tetangga(i, j, di, dj, k);
                    if nb.is_none() && (zt[a] - zb[a] > eps || zt[b] - zb[b] > eps) {
                        let r2 = [rgb[0] * sh[si], rgb[1] * sh[si], rgb[2] * sh[si]];
                        m.quad(v(a, zb[a]), v(b, zb[b]), v(b, zt[b]), v(a, zt[a]), r2, bi as u32);
                    }
                    // garis batas blok di tepi atas: hanya bila strip/blok tetangga berbeda
                    // (pergantian bench sudah terlihat dari warna, bukan garis)
                    let (ni, nj) = (i as i64 + di, j as i64 + dj);
                    let beda = ni < 0 || nj < 0 || ni >= nx as i64 || nj >= ny as i64 || {
                        let nc = nj as usize * nx + ni as usize;
                        (p.strip[nc], p.blokx[nc]) != (p.strip[c], p.blokx[c])
                    };
                    if !atas && beda {
                        let ang = 0.15;
                        m.garis.push(v(a, zt[a] + ang).to_array());
                        m.garis.push(v(b, zt[b] + ang).to_array());
                    }
                }
            }
        }
    }
    m
}

/// Raycast: kembalikan (indeks blok, jarak) segitiga terdekat yang ditembus sinar.
pub fn raycast(m: &Mesh, asal: Vec3, arah: Vec3) -> Option<(u32, f32)> {
    let mut best: Option<(u32, f32)> = None;
    for (ti, tri) in m.pos.chunks_exact(3).enumerate() {
        let (a, b, c) = (Vec3::from(tri[0]), Vec3::from(tri[1]), Vec3::from(tri[2]));
        // Möller–Trumbore
        let e1 = b - a;
        let e2 = c - a;
        let pv = arah.cross(e2);
        let det = e1.dot(pv);
        if det.abs() < 1e-9 {
            continue;
        }
        let inv = 1.0 / det;
        let tv = asal - a;
        let u = tv.dot(pv) * inv;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let qv = tv.cross(e1);
        let w = arah.dot(qv) * inv;
        if w < 0.0 || u + w > 1.0 {
            continue;
        }
        let d = e2.dot(qv) * inv;
        if d > 1e-4 && best.is_none_or(|x| d < x.1) {
            best = Some((m.tri_blok[ti], d));
        }
    }
    best
}

#[cfg(test)]
mod uji {
    use super::*;

    fn demo() -> Proyek {
        Proyek::dari_json(include_str!("../../data/demo_k.json")).expect("demo valid")
    }

    fn semua(p: &Proyek) -> Tampilan {
        let (a, b) = rentang_bench(p);
        Tampilan { warna: ModeWarna::Bench, sampai_periode: 0, bench_min: a, bench_maks: b }
    }

    #[test]
    fn muat_demo() {
        let p = demo();
        assert_eq!((p.nx, p.ny, p.blok.len()), (62, 57, 631));
        assert_eq!(p.bh, 10.0);
        assert!(p.blok.iter().all(|o| o.periode as usize <= p.periode.len()));
    }

    #[test]
    fn json_rusak_ditolak() {
        assert!(Proyek::dari_json("{}").is_err());
    }

    #[test]
    fn semua_blok_bervolume_tampak() {
        let p = demo();
        // blok di dalam massa tertutup tetangga (wajar tak digambar), jadi periksa per bench:
        // pada tampilan satu bench, setiap blok yang punya sel padat harus tampak.
        let (k0, k1) = rentang_bench(&p);
        let mut ada = std::collections::HashSet::new();
        for k in k0..=k1 {
            let m = bangun_mesh(&p, &Tampilan { bench_min: k, bench_maks: k, ..semua(&p) });
            ada.extend(m.tri_blok.iter().copied());
        }
        let m = bangun_mesh(&p, &semua(&p));
        let idx = p.indeks_blok();
        let mut perlu = std::collections::HashSet::new();
        for c in 0..p.nx * p.ny {
            let (Some(s), Some(b)) = (p.strip[c], p.blokx[c]) else { continue };
            for o in &p.blok {
                if o.s == s && o.b == b && p.rentang(c, o.k).is_some() {
                    perlu.insert(idx[&(o.k, o.s, o.b)] as u32);
                }
            }
        }
        assert!(!perlu.is_empty());
        let hilang: Vec<_> = perlu.difference(&ada).collect();
        assert!(hilang.is_empty(), "blok hilang dari mesh: {}", hilang.len());
        assert_eq!(m.pos.len(), m.n_segitiga() * 3);
        assert_eq!(m.tri_blok.len(), m.n_segitiga());
    }

    #[test]
    fn periode_menyembunyikan_blok_tertambang() {
        let p = demo();
        let mut t = semua(&p);
        let n0 = bangun_mesh(&p, &t).tri_blok.iter().collect::<std::collections::HashSet<_>>().len();
        t.sampai_periode = p.periode.len() as u32;
        let m = bangun_mesh(&p, &t);
        // semua blok terjadwal hilang; yang tersisa hanya periode 0
        assert!(m.tri_blok.iter().all(|&b| p.blok[b as usize].periode == 0));
        assert!(m.tri_blok.iter().collect::<std::collections::HashSet<_>>().len() < n0);
    }

    #[test]
    fn raycast_dari_atas_kena_bench_teratas() {
        let p = demo();
        let m = bangun_mesh(&p, &semua(&p));
        let o = p.pusat();
        // cari kotak dengan blok, tembak dari atas ke tengah kotak
        let c =
            (0..p.nx * p.ny).find(|&c| p.strip[c].is_some() && p.topo[c].is_some() && p.lantai[c].map_or(false, |f| p.topo[c].unwrap() - f > 15.0)).unwrap();
        let (i, j) = (c % p.nx, c / p.nx);
        let ctr = (p.node(i, j, &o) + p.node(i + 1, j + 1, &o)) * 0.5;
        let (bi, _) = raycast(&m, Vec3::new(ctr.x, ctr.y, 5000.0), Vec3::NEG_Z).expect("harus kena");
        let ob = &p.blok[bi as usize];
        let ktop = ((p.topo[c].unwrap() / p.bh).ceil() as i32) - 1;
        assert_eq!((ob.k, ob.s, ob.b), (ktop, p.strip[c].unwrap(), p.blokx[c].unwrap()));
    }
}

#[cfg(test)]
mod uji_potong {
    use super::*;
    #[test]
    fn potong_kotak_di_kontur() {
        // kotak 1×1 dengan h naik searah x dari 0 ke 10; potong h>=5 → separuh kanan
        let p = vec![(Vec2::new(0., 0.), 0.0), (Vec2::new(1., 0.), 10.0), (Vec2::new(1., 1.), 10.0), (Vec2::new(0., 1.), 0.0)];
        let r = potong(&p, 5.0, true);
        assert_eq!(r.len(), 4);
        assert!(r.iter().all(|v| v.0.x >= 0.5 - 1e-6 && v.1 >= 5.0 - 1e-9));
        let r2 = potong(&p, 5.0, false);
        assert!(r2.iter().all(|v| v.0.x <= 0.5 + 1e-6));
        assert!(potong(&p, 20.0, true).is_empty());
    }
}
