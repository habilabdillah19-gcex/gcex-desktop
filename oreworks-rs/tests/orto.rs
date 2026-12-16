//! Uji regresi tahap 5a — impor ortofoto: world file (`orWorld`), batas manual (`orxok`), GeoTIFF (`orTiff`:
//! georeferensi tag / .tfw, turun-resolusi ≤ 4.096 px bilinear, overview, abu-abu 16-bit, palet, tanpa georeferensi).
//! Berkas TIFF **sintetis** ditulis oleh uji ini (penulis TIFF minimal di bawah); ACUAN_* dihitung oleh
//! `app-ow/index.html` 0.40.2 atas berkas yang sama (setel `OW_UJI_TULIS=<folder>` untuk menulisnya).
use oreworks::orto::{aff_batas, baca_geotiff, src_jpeg, world};
use std::path::PathBuf;

struct Hal {
    w: u32,
    h: u32,
    spp: u16,
    bits: u16,
    foto: u16,
    data: Vec<u8>,
    tile: Option<u32>,
    sub: bool,
    peta: Option<Vec<u16>>,
}

struct Geo {
    tie: [f64; 6],
    skala: [f64; 3],
    kunci: Vec<(u16, u16)>,
}

/// Penulis TIFF klasik little-endian, tanpa kompresi.
fn tiff(hal: &[Hal], geo: Option<&Geo>) -> Vec<u8> {
    let mut b: Vec<u8> = b"II*\0\0\0\0\0".to_vec();
    let mut tautan = 4usize; // posisi penunjuk IFD berikutnya
    for (k, p) in hal.iter().enumerate() {
        let bpp = (p.spp as usize) * (p.bits as usize / 8);
        // potongan data
        let mut ofs = Vec::new();
        let mut cnt = Vec::new();
        match p.tile {
            Some(t) => {
                let (nx, ny) = (p.w.div_ceil(t), p.h.div_ceil(t));
                for ty in 0..ny {
                    for tx in 0..nx {
                        ofs.push(b.len() as u32);
                        for y in 0..t {
                            for x in 0..t {
                                let (gx, gy) = (tx * t + x, ty * t + y);
                                if gx < p.w && gy < p.h {
                                    let s = (gy as usize * p.w as usize + gx as usize) * bpp;
                                    b.extend_from_slice(&p.data[s..s + bpp]);
                                } else {
                                    b.extend(std::iter::repeat_n(0u8, bpp));
                                }
                            }
                        }
                        cnt.push((t * t) as u32 * bpp as u32);
                    }
                }
            }
            None => {
                let rps = 16u32;
                for y0 in (0..p.h).step_by(rps as usize) {
                    let rows = rps.min(p.h - y0) as usize;
                    let s = y0 as usize * p.w as usize * bpp;
                    let e = s + rows * p.w as usize * bpp;
                    ofs.push(b.len() as u32);
                    b.extend_from_slice(&p.data[s..e]);
                    cnt.push((e - s) as u32);
                }
            }
        }
        // entri: (tag, tipe, nilai-byte, jumlah)
        let mut ent: Vec<(u16, u16, Vec<u8>, u32)> = Vec::new();
        let short = |v: &[u16]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        let long = |v: &[u32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        let dbl = |v: &[f64]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        if p.sub {
            ent.push((254, 4, long(&[1]), 1));
        }
        ent.push((256, 4, long(&[p.w]), 1));
        ent.push((257, 4, long(&[p.h]), 1));
        ent.push((258, 3, short(&vec![p.bits; p.spp as usize]), p.spp as u32));
        ent.push((259, 3, short(&[1]), 1));
        ent.push((262, 3, short(&[p.foto]), 1));
        if p.tile.is_none() {
            ent.push((273, 4, long(&ofs), ofs.len() as u32));
        }
        ent.push((277, 3, short(&[p.spp]), 1));
        if p.tile.is_none() {
            ent.push((278, 4, long(&[16]), 1));
            ent.push((279, 4, long(&cnt), cnt.len() as u32));
        }
        ent.push((284, 3, short(&[1]), 1));
        if let Some(m) = &p.peta {
            ent.push((320, 3, short(m), m.len() as u32));
        }
        if let Some(t) = p.tile {
            ent.push((322, 4, long(&[t]), 1));
            ent.push((323, 4, long(&[t]), 1));
            ent.push((324, 4, long(&ofs), ofs.len() as u32));
            ent.push((325, 4, long(&cnt), cnt.len() as u32));
        }
        if p.spp == 4 {
            ent.push((338, 3, short(&[2]), 1));
        }
        if let (Some(g), 0) = (geo, k) {
            ent.push((33550, 12, dbl(&g.skala), 3));
            ent.push((33922, 12, dbl(&g.tie), 6));
            let mut kk = vec![1u16, 1, 0, g.kunci.len() as u16];
            for &(id, v) in &g.kunci {
                kk.extend_from_slice(&[id, 0, 1, v]);
            }
            ent.push((34735, 3, short(&kk), kk.len() as u32));
        }
        ent.sort_by_key(|e| e.0);
        // nilai panjang di luar IFD
        let mut luar = Vec::new();
        for e in ent.iter_mut() {
            if e.2.len() > 4 {
                if b.len() % 2 == 1 {
                    b.push(0);
                }
                luar.push(b.len() as u32);
                b.extend_from_slice(&e.2);
            } else {
                luar.push(u32::MAX);
            }
        }
        if b.len() % 2 == 1 {
            b.push(0);
        }
        let ifd = b.len() as u32;
        b[tautan..tautan + 4].copy_from_slice(&ifd.to_le_bytes());
        b.extend_from_slice(&(ent.len() as u16).to_le_bytes());
        for (e, l) in ent.iter().zip(&luar) {
            b.extend_from_slice(&e.0.to_le_bytes());
            b.extend_from_slice(&e.1.to_le_bytes());
            b.extend_from_slice(&e.3.to_le_bytes());
            if *l == u32::MAX {
                let mut v = e.2.clone();
                v.resize(4, 0);
                b.extend_from_slice(&v);
            } else {
                b.extend_from_slice(&l.to_le_bytes());
            }
        }
        tautan = b.len();
        b.extend_from_slice(&[0, 0, 0, 0]);
    }
    b
}

fn pola(w: u32, h: u32, spp: usize, alfa: bool) -> Vec<u8> {
    let mut v = Vec::with_capacity((w * h) as usize * spp);
    for y in 0..h {
        for x in 0..w {
            let px = [((x * 7 + y * 3) % 256) as u8, ((x / 3 * y / 5 + x) % 251) as u8, ((x ^ y) & 255) as u8, if alfa { 255 } else { 0 }];
            v.extend_from_slice(&px[..spp]);
        }
    }
    v
}

fn folder() -> PathBuf {
    let d = match std::env::var("OW_UJI_TULIS") {
        Ok(d) => PathBuf::from(d),
        Err(_) => std::env::temp_dir().join(format!("ow_uji_orto_{}", std::process::id())),
    };
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn geo(kunci: Vec<(u16, u16)>) -> Geo {
    Geo { tie: [0.0, 0.0, 0.0, 500000.0, 9100400.0, 0.0], skala: [0.5, 0.5, 0.0], kunci }
}

/// Tulis semua berkas uji; kembalikan (nama, world file opsional).
fn berkas() -> Vec<(String, Option<String>)> {
    let d = folder();
    let rgb = |w, h, tile, sub| Hal { w, h, spp: 3, bits: 8, foto: 2, data: pola(w, h, 3, false), tile, sub, peta: None };
    let mut out = Vec::new();
    let mut tulis = |nm: &str, isi: Vec<u8>, wf: Option<&str>| {
        std::fs::write(d.join(nm), isi).unwrap();
        if let Some(w) = wf {
            std::fs::write(d.join(nm.replace(".tif", ".tfw")), w).unwrap();
        }
        out.push((nm.to_string(), wf.map(String::from)));
    };
    tulis("a_rgb.tif", tiff(&[rgb(640, 400, None, false)], Some(&geo(vec![(3072, 32750)]))), None);
    tulis("b_tile.tif", tiff(&[rgb(4500, 700, Some(256), false)], Some(&geo(vec![(3072, 32750)]))), None);
    let g = Hal { w: 300, h: 300, spp: 1, bits: 8, foto: 1, data: pola(300, 300, 1, false), tile: None, sub: false, peta: None };
    tulis("c_gray.tif", tiff(&[g], None), Some("0.2\n0.01\n0.02\n-0.2\n499000.1\n9101000.1\n"));
    let rgba = |w, h, sub| Hal { w, h, spp: 4, bits: 8, foto: 2, data: pola(w, h, 4, true), tile: None, sub, peta: None };
    tulis("d_ovr.tif", tiff(&[rgba(4800, 300, false), rgba(4100, 256, true)], Some(&geo(vec![(3072, 32750)]))), None);
    let d16: Vec<u8> = (0..220 * 110u32).flat_map(|i| ((i.wrapping_mul(2654435761u32) >> 16) as u16).to_le_bytes()).collect();
    tulis("e_g16.tif", tiff(&[Hal { w: 220, h: 110, spp: 1, bits: 16, foto: 1, data: d16, tile: None, sub: false, peta: None }], Some(&geo(vec![(2048, 4326)]))), None);
    let peta: Vec<u16> = (0..768u32).map(|i| ((i * 977) % 65536) as u16).collect();
    tulis("f_pal.tif", tiff(&[Hal { w: 100, h: 80, spp: 1, bits: 8, foto: 3, data: pola(100, 80, 1, false), tile: None, sub: false, peta: Some(peta) }], Some(&geo(vec![]))), None);
    tulis("g_nogeo.tif", tiff(&[rgb(50, 50, None, false)], None), None);
    out
}

fn sidik(v: impl IntoIterator<Item = u64>) -> u64 {
    v.into_iter().fold(0, |h, x| (h * 31 + x) % 1_000_000_007)
}

include!("acuan_orto.in");

#[test]
fn geotiff_sama_dengan_html() {
    let d = folder();
    for ((nm, wf), a) in berkas().iter().zip(ACUAN_TIFF.iter()) {
        assert_eq!(nm, a.0);
        let aff = wf.as_deref().map(|t| world(t).unwrap());
        match baca_geotiff(&d.join(nm), aff) {
            Err(e) => assert_eq!(e.to_string(), a.5, "{nm}"),
            Ok(c) => {
                assert_eq!((c.w, c.h), (a.1, a.2), "{nm} ukuran");
                for k in 0..6 {
                    assert!((c.aff[k] - a.3[k]).abs() <= 1e-9 * a.3[k].abs().max(1.0), "{nm} aff[{k}] rust {} html {}", c.aff[k], a.3[k]);
                }
                assert_eq!(c.full.as_deref(), Some(a.4), "{nm} full");
                assert_eq!(c.note, a.5, "{nm} note");
                let p = c.rgba.as_raw();
                let jum: u64 = p.iter().map(|&v| v as u64).sum();
                let sd = sidik(p.iter().step_by(97).map(|&v| v as u64));
                assert_eq!((jum, sd), (a.6, a.7), "{nm} piksel");
            }
        }
    }
}

#[test]
fn world_file_dan_batas_manual() {
    assert_eq!(world("0.5\n0\n0\n-0.5\n500000.25\n9100399.75\n").unwrap(), [0.5, 0.0, 0.0, -0.5, 500000.25, 9100399.75]);
    assert_eq!(world(" 1e-1  2\t3 x 4 5 6 7").unwrap(), [0.1, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(world("1 2 3 4 5").unwrap_err().to_string(), "world file tidak lengkap");
    // orxok: px = (E1-E0)/w, py = (N1-N0)/h, aff = [px,0,0,-py,E0+px/2,N1-py/2]
    assert_eq!(aff_batas([100.0, 200.0, 140.0, 230.0], 400, 300).unwrap(), [0.1, 0.0, 0.0, -0.1, 100.05, 229.95]);
    assert!(aff_batas([100.0, 200.0, 90.0, 230.0], 4, 3).is_err());
}

#[test]
fn src_jpeg_turun_ke_4096() {
    let im = image::RgbaImage::from_pixel(5000, 100, image::Rgba([10, 200, 30, 255]));
    let s = src_jpeg(&im).unwrap();
    assert!(s.starts_with("data:image/jpeg;base64,"));
    use base64::Engine;
    let b = base64::engine::general_purpose::STANDARD.decode(&s[23..]).unwrap();
    let j = image::load_from_memory(&b).unwrap();
    assert_eq!((j.width(), j.height()), (4096, 82)); // Math.round(100·4096/5000) = 82
}

#[test]
fn simpan_ortofoto_tambah_setel_hapus() {
    use oreworks::model::Project;
    use oreworks::orto::{json_orto, Citra};
    use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
    let d = folder();
    let berkas = d.join("orto.owproj");
    let _ = std::fs::remove_file(&berkas);
    buat_owproj(&berkas, "orto", [0.0; 3], "2026-12-15T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let im = image::RgbaImage::from_pixel(40, 30, image::Rgba([200, 100, 50, 255]));
    let src = src_jpeg(&im).unwrap();
    let citra = |nm: &str, gt: Option<(u32, u32)>| Citra { nm: nm.into(), w: 40, h: 30, aff: [0.5, 0.0, 0.0, -0.5, 1000.25, 2000.75], rgba: image::RgbaImage::new(0, 0), full: None, note: String::new(), gt, alpha: false };
    let a = citra("a.jpg", None).ke_ortofoto(src.clone(), "flat".into(), 105.0);
    let b = citra("b.tif", Some((80, 60))).ke_ortofoto(src.clone(), "topo1".into(), f64::NAN);
    // urutan kunci orSave HTML
    let jb = json_orto(&b);
    let kunci: Vec<&str> = jb.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    assert_eq!(kunci, ["nm", "src", "w", "h", "aff", "tg", "op", "on", "shade", "mode", "gtW", "gtH"]);
    assert_eq!(json_orto(&a)["rl"], serde_json::json!(105));
    simpan_owproj(&berkas, &berkas, &[Tambal::Tambah { bagian: "orto", nilai: json_orto(&a) }, Tambal::Tambah { bagian: "orto", nilai: jb }]).unwrap();
    let p = Project::buka(&berkas).unwrap();
    let o: Vec<(&str, &str, Option<&str>, Option<(u32, u32)>)> = p.lap.orto.iter().map(|o| (o.nm.as_str(), o.target.as_str(), o.mode.as_deref(), o.gt)).collect();
    assert_eq!(o, [("a.jpg", "flat", None, None), ("b.tif", "topo1", Some("seimbang"), Some((80, 60)))]);
    assert_eq!(p.lap.orto[0].rl, 105.0);
    // sunting b, hapus a (hapus dikirim paling akhir)
    simpan_owproj(
        &berkas,
        &berkas,
        &[
            Tambal::Setel { bagian: "orto", jalur: &[], i: 1, kunci: "op", nilai: serde_json::json!(0.65) },
            Tambal::Setel { bagian: "orto", jalur: &[], i: 1, kunci: "mode", nilai: serde_json::json!("tajam") },
            Tambal::Hapus { bagian: "orto", jalur: &[], i: 0 },
        ],
    )
    .unwrap();
    let p = Project::buka(&berkas).unwrap();
    assert_eq!(p.lap.orto.len(), 1);
    assert_eq!((p.lap.orto[0].nm.as_str(), p.lap.orto[0].op, p.lap.orto[0].mode.as_deref()), ("b.tif", 0.65, Some("tajam")));
}
