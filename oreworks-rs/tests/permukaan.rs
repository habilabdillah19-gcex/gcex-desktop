//! Uji regresi tahap 5a — permukaan: pembaca bertahap (`topoStream`), aturan bawaan + kontur (`sfBuild`/`sfKontur`),
//! gabung topografi periode (`sfGabung`) dan urutan triangulasi Delaunay (Delaunator v5 HTML).
//! Data **sintetis** dibuat oleh uji ini (generator deterministik); angka ACUAN_* dihitung oleh `app-ow/index.html`
//! (0.40.2) atas berkas yang sama (setel `OW_UJI_TULIS=<folder>` untuk menulis berkasnya, lalu jalankan skrip HTML).
use oreworks::impor::{baca_permukaan, origin_dari, topo_stream};
use oreworks::model::{JenisPermukaan, Permukaan};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// LCG deterministik (sama di JS bila perlu) → [0,1).
struct Acak(u64);
impl Acak {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn rl(e: f64, n: f64, gali: f64, pusat: (f64, f64), r: f64) -> f64 {
    let d = ((e - pusat.0).powi(2) + (n - pusat.1).powi(2)).sqrt();
    let g = if d < r { gali * (1.0 - d / r).min(0.6) / 0.6 } else { 0.0 };
    100.0 + 4.0 * (e / 37.0).sin() + 3.0 * (n / 29.0).cos() - g
}

/// STR teks bergaya pick-up: baris sepanjang E tiap `langkah` m, dipisah baris "0, …".
fn str_periode(seed: u64, e0: f64, e1: f64, n0: f64, n1: f64, langkah: f64, gali: f64) -> String {
    let mut a = Acak(seed);
    let mut s = String::from("topo,1-Jan-26,,\n0, 0.000, 0.000, 0.000,\n");
    let pusat = ((e0 + e1) / 2.0, (n0 + n1) / 2.0);
    let r = (e1 - e0).min(n1 - n0) / 2.0;
    let mut n = n0;
    while n <= n1 {
        let mut e = e0;
        while e <= e1 {
            let (ee, nn) = (e + (a.f() - 0.5) * 0.8, n + (a.f() - 0.5) * 0.8);
            let z = rl(ee, nn, gali, pusat, r) + (a.f() - 0.5) * 0.1;
            s += &format!("1,{nn:.3},{ee:.3},{z:.3}\n");
            e += langkah;
        }
        s += "0, 0.000, 0.000, 0.000,\n";
        n += langkah;
    }
    s += "0, 0.000, 0.000, 0.000, END\n";
    s
}

/// DXF LWPOLYLINE (kontur berelevasi) — untuk pembaca bertahap.
fn dxf_besar(seed: u64, n_garis: usize, n_titik: usize) -> String {
    let mut a = Acak(seed);
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for g in 0..n_garis {
        let z = 90.0 + g as f64 * 0.5;
        s += &format!("0\nLWPOLYLINE\n8\nK\n38\n{z:.2}\n");
        for i in 0..n_titik {
            let e = 500000.0 + g as f64 * 2.0 + (a.f() - 0.5) * 0.4;
            let n = 9100000.0 + i as f64 * 0.25;
            s += &format!("10\n{e:.3}\n20\n{n:.3}\n");
        }
    }
    s += "0\nENDSEC\n0\nEOF\n";
    s
}

fn folder() -> PathBuf {
    let d = match std::env::var("OW_UJI_TULIS") {
        Ok(d) => PathBuf::from(d),
        Err(_) => std::env::temp_dir().join(format!("ow_uji_permukaan_{}", std::process::id())),
    };
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn tulis(nm: &str, isi: &str) -> PathBuf {
    let p = folder().join(nm);
    std::fs::write(&p, isi).unwrap();
    p
}

/// Ditulis sekali: dua uji memakainya bersamaan, dan menulis ulang membuat yang lain membaca berkas setengah jadi.
static PERIODE: LazyLock<Vec<PathBuf>> = LazyLock::new(|| {
    vec![
        tulis("t1.str", &str_periode(1, 499900.0, 500100.0, 9099900.0, 9100060.0, 5.0, 0.0)),
        tulis("t2.str", &str_periode(2, 499960.0, 500060.0, 9099940.0, 9100020.0, 4.0, 6.0)),
        tulis("t3.str", &str_periode(3, 499990.0, 500040.0, 9099960.0, 9100000.0, 3.0, 10.0)),
    ]
});

fn permukaan(p: &Path, origin: &mut Option<[f64; 3]>) -> (Permukaan, [f64; 3]) {
    let im = baca_permukaan(p).unwrap();
    let o = *origin.get_or_insert(origin_dari(im.pusat));
    let mut s = Permukaan { nm: im.nm, jenis: JenisPermukaan::Topo, on: true, warna: [0; 3], opasitas: 0.7, warna_elev: false, max_e: 0.0, max_em: None, kt: None, tri: None, garis: im.garis, baru: None };
    oreworks::kontur::terapkan_bawaan(&mut s, o);
    (s, o)
}

/// Ringkasan garis: [jumlah garis, jumlah titik, ΣE, ΣN, ΣRL].
fn ringkas(l: &[Vec<[f64; 3]>]) -> [f64; 5] {
    let mut r = [l.len() as f64, 0.0, 0.0, 0.0, 0.0];
    for g in l {
        for q in g {
            r[1] += 1.0;
            r[2] += q[0];
            r[3] += q[1];
            r[4] += q[2];
        }
    }
    r
}

/// Sidik urutan indeks (h = (h·31 + v) mod 1e9+7), sama dengan skrip HTML.
fn sidik(v: impl IntoIterator<Item = u64>) -> u64 {
    v.into_iter().fold(0, |h, x| (h * 31 + x) % 1_000_000_007)
}

fn dekat(a: f64, b: f64, nm: &str) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0), "{nm}: rust {a} vs html {b}");
}

// ---- acuan dari HTML (diisi oleh skrip paritas) ----
include!("acuan_permukaan.in");

#[test]
fn delaunay_urutan_sama_dengan_html() {
    let mut a = Acak(7);
    let mut c = Vec::new();
    for _ in 0..3000 {
        c.push((a.f() * 400.0).round() / 4.0); // grid 0.25 → banyak titik kolinear / kosirkular
        c.push((a.f() * 400.0).round() / 4.0);
    }
    let t = oreworks::delaunay::triangulasi(&c);
    let h = sidik(t.triangles.iter().map(|&v| v as u64));
    let hull = sidik(t.hull.iter().map(|&v| v as u64));
    assert_eq!((t.triangles.len(), h, t.hull.len(), hull), ACUAN_DELAUNAY);
}

#[test]
fn topo_stream_sama_dengan_html() {
    let p = tulis("besar.dxf", &dxf_besar(11, 60, 500));
    let kasus: [(usize, Option<[f64; 4]>); 3] = [(600000, None), (12000, None), (8000, Some([500020.0, 500080.0, 9100020.0, 9100090.0]))];
    for (i, (cap, kotak)) in kasus.into_iter().enumerate() {
        let r = topo_stream(&p, kotak, cap).unwrap().unwrap();
        let s = ringkas(&r.garis);
        let a = ACUAN_ALIRAN[i];
        assert_eq!((r.dibaca, r.di_area, r.dipakai), (a.0, a.1, a.2), "kasus {i}");
        dekat(r.tol, a.3, "tol");
        for k in 0..5 {
            dekat(s[k], a.4[k], &format!("kasus {i} ringkas[{k}]"));
        }
    }
}

#[test]
fn kontur_bawaan_sama_dengan_html() {
    let mut o = None;
    for (i, p) in PERIODE.iter().enumerate() {
        let (s, org) = permukaan(p, &mut o);
        let t = oreworks::tin::tin(&s, org).unwrap();
        let k = oreworks::kontur::kontur_permukaan(&s, &t).expect("kt.on");
        let a = ACUAN_KONTUR[i];
        dekat(s.max_e, a.0, "maxE");
        assert_eq!(s.max_em.as_deref(), a.1, "maxEm {i}");
        assert_eq!(t.t.len(), a.2, "nT {i}");
        assert_eq!(k.k.len(), a.3, "poligon {i}");
        let n: usize = k.k.iter().map(|c| c.pts.len()).sum();
        assert_eq!(n, a.4, "titik kontur {i}");
        let sz: f64 = k.k.iter().map(|c| c.z).sum();
        dekat(sz, a.5, "Σz kontur");
        let sx: f64 = k.k.iter().flat_map(|c| c.pts.iter().map(|q| q[0])).sum();
        dekat(sx, a.6, "Σx kontur");
        // urutan titik ikut terkunci (titik awal tiap poligon)
        let sw = sidik(k.k.iter().map(|c| (c.pts[0][0] * 1000.0).round() as u64 % 1_000_000));
        assert_eq!(sw, a.7, "titik awal poligon {i}");
    }
}

#[test]
fn gabung_periode_sama_dengan_html() {
    let mut o = None;
    let mut list = Vec::new();
    for p in PERIODE.iter() {
        list.push(permukaan(p, &mut o).0);
    }
    let r: Vec<&Permukaan> = list.iter().collect();
    for (i, buf) in [1.5, 0.0, 6.0].into_iter().enumerate() {
        let g = oreworks::gabung::gabung(&r, buf, o.unwrap()).unwrap();
        let a = &ACUAN_GABUNG[i];
        assert_eq!(g.tri.len(), a.0, "tri buf {buf}");
        assert_eq!(sidik(g.tri.iter().map(|&v| v as u64)), a.1, "urutan tri buf {buf}");
        let st: Vec<(usize, usize)> = g.st.iter().map(|s| (s.dipakai, s.dibuang)).collect();
        assert_eq!(st, a.2, "st buf {buf}");
        let s = ringkas(&g.garis);
        for k in 0..5 {
            dekat(s[k], a.3[k], &format!("buf {buf} ringkas[{k}]"));
        }
    }
}
