//! Titik survey dari CSV / TXT (`SA.readSurvey`).
use crate::area::Area;
use crate::berkas::{TIMUR, UTARA, ELEV, kolom_angka, pangkal, tabel, teks_utf8};
use crate::bmcsv::{angka, cari};
use crate::spasial::TopoZ;
use indexmap::IndexMap;
use std::collections::HashSet;

const ID: &str = "POINT|POINT_ID|PTID|PT|ID|NAME|NAMA|STATION|STA|TITIK|NO|NOMOR|KODE_TITIK";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Titik {
    pub nama: String,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub id: Vec<String>,
    /// kolom teks (≤ 60 ragam) untuk mewarnai titik
    pub kategori: IndexMap<String, Vec<String>>,
    pub catatan: String,
}

/// Kolom koordinat atau ID yang namanya dipakai lebih dari satu kolom: pengguna yang memilih
#[derive(Debug, Clone, PartialEq)]
pub struct Kembar {
    pub untuk: &'static str,
    /// nomor kolom dan keterangannya (nama dan contoh isi)
    pub kolom: Vec<(usize, String)>,
}
struct Isi {
    judul: Vec<String>,
    r: Vec<Vec<String>>,
    /// X, Y, Z, ID menurut nama judulnya
    k: [Option<usize>; 4],
}
fn isi(u: &[u8], nama: &str) -> Result<Isi, String> {
    let mut r = tabel(&teks_utf8(u));
    r.retain(|b| b.iter().any(|v| !v.is_empty()));
    if r.is_empty() {
        return Err(format!("{nama}: file kosong"));
    }
    let ada_judul = r.len() > 1 && r[0].iter().any(|v| !v.is_empty() && angka(v).is_none());
    let judul = if ada_judul { r.remove(0) } else { (1..=r[0].len()).map(|i| format!("Kolom {i}")).collect() };
    let k = [TIMUR, UTARA, ELEV, ID].map(|al| cari(&judul, al).filter(|_| ada_judul));
    Ok(Isi { judul, r, k })
}
/// Pertanyaan kolom kembar untuk sebuah berkas, urut X, Y, Z, ID; kosong = tidak ada yang perlu ditanyakan
pub fn kembar(u: &[u8], nama: &str) -> Vec<Kembar> {
    let Ok(Isi { judul, r, k }) = isi(u, nama) else { return vec![] };
    if k[0].is_none() || k[1].is_none() {
        return vec![];
    }
    let contoh = |c: usize| {
        let l: Vec<String> = r.iter().filter_map(|b| b.get(c)).filter(|v| !v.is_empty()).take(3).map(|v| v.chars().take(24).collect()).collect();
        if l.is_empty() { "(kosong)".to_string() } else { l.join("; ") }
    };
    let tanya = |(untuk, c): (&'static str, Option<usize>)| {
        let n = crate::bmcsv::norm(&judul[c?]);
        let l: Vec<_> = (0..judul.len()).filter(|&i| crate::bmcsv::norm(&judul[i]) == n).map(|i| (i, format!("Kolom {} · {} · {}", i + 1, judul[i], contoh(i)))).collect();
        (l.len() > 1).then_some(Kembar { untuk, kolom: l })
    };
    ["Easting (X)", "Northing (Y)", "RL (Z)", "ID titik"].into_iter().zip(k).filter_map(tanya).collect()
}
pub fn baca(u: &[u8], nama: &str, a: &Area, topo: &TopoZ) -> Result<Titik, String> {
    baca_pilih(u, nama, a, topo, &[])
}
/// `pilih` = nomor kolom jawaban `kembar`, urutannya sama; kosong = kolom pertama
pub fn baca_pilih(u: &[u8], nama: &str, a: &Area, topo: &TopoZ, pilih: &[usize]) -> Result<Titik, String> {
    let Isi { judul, r, mut k } = isi(u, nama)?;
    if !pilih.is_empty() {
        for (q, c) in kembar(u, nama).iter().zip(pilih) {
            // satu kolom bisa menjawab dua pertanyaan, jadi cocokkan dengan pilihan semula
            if let Some(x) = k.iter_mut().find(|x| **x == Some(q.kolom[0].0)) {
                *x = Some(*c);
            }
        }
    }
    let [mut ix, mut iy, mut iz, mut ii] = k;
    if ix.is_none() || iy.is_none() {
        let n = kolom_angka(&r[0]);
        if n.len() < 2 {
            return Err(format!("{nama}: kolom X / Y tidak ditemukan"));
        }
        (ix, iy, iz) = (Some(n[0]), Some(n[1]), n.get(2).copied());
        if n[0] > 0 {
            ii = ii.or(Some(0));
        }
    }
    let (ix, iy) = (ix.unwrap(), iy.unwrap());
    let sel = |b: &[String], k: usize| b.get(k).cloned().unwrap_or_default();
    let mut o = Titik { nama: pangkal(nama).into(), ..Default::default() };
    let (mut kat, mut senama) = (vec![], Vec::<&str>::new());
    for (c, h) in judul.iter().enumerate() {
        if c == ix || c == iy || Some(c) == iz || Some(c) == ii || h.is_empty() {
            continue;
        }
        let isi: Vec<&str> = r.iter().filter_map(|b| b.get(c)).map(|v| v.as_str()).filter(|v| !v.is_empty()).collect();
        if isi.iter().any(|v| angka(v).is_none()) && isi.iter().collect::<HashSet<_>>().len() <= 60 {
            // judul kembar: "KODE", "KODE (2)", masing-masing berisi kolomnya sendiri
            let mut n = h.clone();
            let mut k = judul[..c].iter().filter(|j| *j == h).count() + 1;
            if k > 1 {
                loop {
                    n = format!("{h} ({k})");
                    k += 1;
                    if !judul.contains(&n) && !o.kategori.contains_key(&n) {
                        break;
                    }
                }
                if !senama.contains(&h.as_str()) {
                    senama.push(h);
                }
            }
            kat.push((c, n.clone()));
            o.kategori.insert(n, vec![]);
        }
    }
    let mut z = vec![];
    for b in &r {
        let (Some(x), Some(y)) = (b.get(ix).and_then(|v| angka(v)), b.get(iy).and_then(|v| angka(v))) else { continue };
        o.x.push(x);
        o.y.push(y);
        z.push(iz.and_then(|k| b.get(k)).and_then(|v| angka(v)));
        o.id.push(ii.map_or(String::new(), |k| sel(b, k)));
        kat.iter().for_each(|(c, n)| o.kategori[n].push(sel(b, *c)));
    }
    if o.x.is_empty() {
        return Err(format!("{nama}: tidak ada titik dengan koordinat valid"));
    }
    let n = o.x.len() as f64;
    let (cx, cy) = (o.x.iter().sum::<f64>() / n, o.y.iter().sum::<f64>() / n);
    let dalam = |x: f64, y: f64| {
        let (x, y) = (x - a.off[0], y - a.off[1]);
        x > a.g[0] - 3000.0 && x < a.g[1] + 3000.0 && y > a.g[2] - 3000.0 && y < a.g[3] + 3000.0
    };
    let mut cat = vec![];
    if !dalam(cx, cy) {
        if dalam(cy, cx) {
            std::mem::swap(&mut o.x, &mut o.y);
            cat.push("kolom X/Y tertukar, dibalik otomatis".to_string());
        } else {
            cat.push("tidak overlap dengan area proyek: cek koordinat".into());
        }
    }
    let kosong = z.iter().filter(|z| z.is_none()).count();
    let mut dari_topo = false;
    for (i, z) in z.into_iter().enumerate() {
        o.z.push(z.unwrap_or_else(|| match topo.z(o.x[i] - a.off[0], o.y[i] - a.off[1]) {
            Some(t) => {
                dari_topo = true;
                t
            }
            None => (a.g[4] + a.g[5]) / 2.0,
        }));
    }
    if kosong > 0 {
        cat.push(format!("{kosong} titik tanpa Z ({})", if dari_topo { "Z dari topografi" } else { "Z = elevasi rata-rata" }));
    }
    if !senama.is_empty() {
        cat.push(format!("kolom {} ada lebih dari satu, pilih di daftar warna", senama.join(", ")));
    }
    o.catatan = cat.join("; ");
    Ok(o)
}
