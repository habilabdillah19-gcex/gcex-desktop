//! As-mined dengan tata letak pick-up lapangan (30 Des 2026). Datanya fiktif, susunannya meniru berkas nyata: satu
//! tanggal ACT berisi beberapa flitch, dan PROG hari itu setinggi ATAP flitch yang baru digali keesokan harinya.
mod umum;
use bm_core::asmined::hitung::{self, Bahan, Hasil, Kisi};
use bm_core::asmined::register::Konteks;
use bm_core::asmined::{AsMined, impor, sampel};
use bm_core::model::Model;
use bm_core::pilih::Atur;
use bm_core::setelan::Setelan;
use serde_json::{Value, json};
use std::io::Cursor;

const RUMUS: &str = r#"IIF(AU<0.3,"WASTE", IIF(AU>=0.3 AND AU<0.40,"MO", IIF(sxs>0.6 AND AU>=0.4 AND AU <0.6,"PO", IIF(AU>=0.40 AND AU<1,"LG",IIF(AU>=1 AND AU<3,"HG",IIF(AU>=3,"SG","material_type"))))))"#;

/// 30 × 30 m, RL 90–99, blok 6 × 6 × 3 m; satu blok di pojok dipecah 1,5 × 1,5 × 0,75 m supaya kisinya sehalus itu
fn model(au: f32, stot: f32, sxs: f32) -> Model {
    let mut m = Model::default();
    let mut tambah = |c: [f64; 3], s: [f32; 3]| {
        m.x.push(1000.0 + c[0]);
        m.y.push(2000.0 + c[1]);
        m.z.push(90.0 + c[2]);
        m.sx.push(s[0]);
        m.sy.push(s[1]);
        m.sz.push(s[2]);
    };
    for i in 0..5 {
        for j in 0..5 {
            for k in 0..3 {
                let o = [i as f64 * 6.0, j as f64 * 6.0, k as f64 * 3.0];
                if (i, j, k) != (0, 0, 0) {
                    tambah([o[0] + 3.0, o[1] + 3.0, o[2] + 1.5], [6.0, 6.0, 3.0]);
                    continue;
                }
                for q in 0..64 {
                    let f = |n: usize, d: f64| (n as f64 + 0.5) * d;
                    tambah([f(q % 4, 1.5), f(q / 4 % 4, 1.5), f(q / 16, 0.75)], [1.5, 1.5, 0.75]);
                }
            }
        }
    }
    m.n = m.x.len();
    for (k, v) in [("AU", au), ("SG", 2.0), ("stot", stot), ("sxs", sxs)] {
        m.num.insert(k.into(), vec![v; m.n]);
    }
    m.mdl = json!({"expr": {"material_type": RUMUS, "mat_ss": r#"IIF(AU<0.3,"BLANK", IIF(AU>=0.3 AND stot <0.6,"OX", IIF(AU>=0.3 AND stot>=0.6, "SF", "mat_ss")))"#}});
    m.hitung_batas();
    m
}
/// persegi x, y [9,5; 20,5]: tepinya memotong blok 6 m
const TEPI: [[f64; 2]; 4] = [[1009.5, 2009.5], [1020.5, 2009.5], [1020.5, 2020.5], [1009.5, 2020.5]];
const LUAS: f64 = 121.0;
fn csv(z: f64) -> Vec<u8> {
    let mut t = String::new();
    let mut n = 0;
    for a in 0..4 {
        for s in 0..3 {
            let (p, q) = (TEPI[a], TEPI[(a + 1) % 4]);
            let f = s as f64 / 3.0;
            n += 1;
            t += &format!("{n},{:.3},{:.3},{z:.3},204\n", p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f);
        }
    }
    t.into_bytes()
}
struct Uji {
    m: Model,
    u: Atur,
    am: AsMined,
    n: usize,
}
impl Uji {
    fn baru(m: Model, simpan: Value) -> Uji {
        let mut v = Atur::bawaan(&m).ke_json();
        v.as_object_mut().unwrap().extend(simpan.as_object().unwrap().clone());
        let mut u = Atur::dari_json(&v, &m);
        u.siapkan(&m);
        u.sg_kol = "SG".into();
        let am = AsMined::dari(&u, &m, "sxs", "2026-12-28");
        Uji { m, u, am, n: 0 }
    }
    fn act(&mut self, nama: &str, z: f64) {
        let n = &mut self.n;
        let r = self.am.impor_boundary(&csv(z), nama, true, [96.0, 94.5], &mut || {
            *n += 1;
            format!("x{n}")
        });
        assert_eq!(r.baru.len(), 1, "{}", r.teks);
    }
    fn prog(&mut self, nama: &str, z: f64) {
        self.am.impor_titik(&csv(z), nama, true, false).unwrap();
    }
    fn hitung(&mut self, b: [f64; 2], surpac: bool) -> Hasil {
        let s = sampel::susun(&mut self.am.data, &self.am.par);
        hitung::hitung(&mut self.am, &Bahan { m: &self.m, u: &self.u, zix: None, kisi: Kisi::baru(&self.m), sampel: &s, surpac, mesh: &[] }, b, None, 0).unwrap()
    }
    /// (kode ore, tujuan) semua poligon
    fn kode(&self) -> Vec<(String, String)> {
        let s = Setelan::dari(&self.u, &self.m);
        let sm = sampel::Sampel::default();
        let k = Konteks { am: &self.am, m: &self.m, u: &self.u, s: &s, zona: "Z", mesh: &[], hasil: &[], sampel: &sm, kisi: Kisi::baru(&self.m), jam: 0 };
        k.semua().iter().map(|i| (i.ore.clone(), i.tujuan.clone())).collect()
    }
}
#[track_caller]
fn dekat(ket: &str, a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6 * b.abs().max(1.0), "{ket}: {a} ≠ {b}");
}

#[test]
fn surpac_tidak_menambah_sel_yang_sudah_dimiliki_blok_model() {
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    u.act("ACT_SO261228OB_99_96_Z9.csv", 99.0);
    u.prog("PROG261229ORE_Z9.csv", 96.0);
    let r = u.hitung([99.0, 96.0], true);
    // titik tengah blok di 9, 15, 21 m: hanya satu blok yang titik tengahnya di dalam persegi
    assert_eq!(r.sel.iter().filter(|c| c.blok.is_none()).count(), 0, "sel 'di luar model' padahal di dalam sebaran model");
    dekat("volume", r.jum.vol, 6.0 * 6.0 * 3.0);
}
#[test]
fn surpac_tetap_menghitung_sel_di_luar_sebaran_model() {
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    // buang blok-blok kolom x 12–18, y 12–18: di situ tidak ada model sama sekali
    let ada: Vec<bool> = (0..u.m.n).map(|i| !(u.m.x[i] == 1015.0 && u.m.y[i] == 2015.0)).collect();
    let sisa = |v: &mut Vec<f64>| { let mut a = ada.iter(); v.retain(|_| *a.next().unwrap()) };
    [&mut u.m.x, &mut u.m.y, &mut u.m.z].into_iter().for_each(sisa);
    let sisa = |v: &mut Vec<f32>| { let mut a = ada.iter(); v.retain(|_| *a.next().unwrap()) };
    [&mut u.m.sx, &mut u.m.sy, &mut u.m.sz].into_iter().chain(u.m.num.values_mut()).for_each(sisa);
    u.m.n = u.m.x.len();
    u.act("ACT_SO261228OB_99_96_Z9.csv", 99.0);
    u.prog("PROG261229ORE_Z9.csv", 96.0);
    let r = u.hitung([99.0, 96.0], true);
    assert!(r.sel.iter().all(|c| c.blok.is_none()));
    dekat("volume", r.jum.vol, 6.0 * 6.0 * 3.0);
}

#[test]
fn lantai_dari_prog_pertama_yang_sudah_di_bawah_atap() {
    // PROG 29 masih setinggi atap; lantainya PROG 30; PROG 31 sudah milik flitch di bawahnya
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    u.act("ACT_SO261229OB_96_94-5_Z9.csv", 95.8);
    for (n, z) in [("PROG261228ORE_Z9.csv", 95.2), ("PROG261229ORE_Z9.csv", 95.9), ("PROG261230ORE_Z9.csv", 94.3), ("PROG261231ORE_Z9.csv", 93.0)] {
        u.prog(n, z);
    }
    dekat("volume", u.hitung([96.0, 94.5], false).jum.vol, LUAS * (95.8 - 94.3));
}
#[test]
fn lantai_tanpa_tanggal_sesudahnya_memakai_yang_terbaru() {
    // boundary digitasi bertanggal hari ini, PROG-nya lebih lama
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    u.act("ACT_SO261229OB_96_94-5_Z9.csv", 96.0);
    u.prog("PROG261220ORE_Z9.csv", 95.2);
    u.prog("PROG261227ORE_Z9.csv", 94.6);
    dekat("volume", u.hitung([96.0, 94.5], false).jum.vol, LUAS * (96.0 - 94.6));
}
#[test]
fn atap_flitch_lain_dan_hari_lain_tidak_ikut() {
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    u.act("ACT_SO261229OB_96_94-5_Z9.csv", 95.8);
    // titik atap flitch di atasnya (RL 97) ada di pita elevasi; titik hari lain di flitch yang sama juga
    u.am.impor_titik(&csv(97.0), "ACT_SO261229OB_97-5_96_Z9.csv", true, true).unwrap();
    u.am.impor_titik(&csv(95.4), "ACT_SO261227OB_96_94-5_Z9.csv", true, true).unwrap();
    u.prog("PROG261230ORE_Z9.csv", 94.5);
    dekat("volume", u.hitung([96.0, 94.5], false).jum.vol, LUAS * (95.8 - 94.5));
}

#[test]
fn lantai_flitch_atas_memakai_atap_flitch_di_bawahnya() {
    // dua flitch digali di hari yang sama; PROG hari itu sudah di bawah keduanya. Atap flitch bawah 95,8
    for (tgl, lantai) in [("29", 95.8), ("28", 95.5)] {
        let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
        u.act("ACT_SO261229OB_97-5_96_Z9.csv", 97.5);
        u.act(&format!("ACT_SO2612{tgl}OB_96_94-5_Z9.csv"), 95.8);
        u.prog("PROG261229ORE_Z9.csv", 95.5);
        u.prog("PROG261230ORE_Z9.csv", 94.5);
        dekat(&format!("flitch bawah tanggal {tgl}"), u.hitung([97.5, 96.0], false).jum.vol, LUAS * (97.5 - lantai));
    }
}
#[test]
fn di_luar_flitch_bawah_lantainya_tetap_pick_up() {
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    u.act("ACT_SO261229OB_97-5_96_Z9.csv", 97.5);
    u.act("ACT_SO261229OB_96_94-5_Z9.csv", 95.8);
    // flitch bawah hanya separuh barat
    u.am.data.poligon[1].titik = vec![TEPI[0], [1015.0, 2009.5], [1015.0, 2020.5], TEPI[3]];
    u.prog("PROG261229ORE_Z9.csv", 95.5);
    let v = u.hitung([97.5, 96.0], false).jum.vol;
    // kisi 1,5 m: garis batas di 1015 jatuh di dalam satu kolom sel
    assert!((v - 11.0 * (5.5 * 1.7 + 5.5 * 2.0)).abs() <= 11.0 * 0.75 * 0.3 + 1e-6, "{v}");
    // flitch bawah dimatikan sesudah dihitung: hasilnya harus ditandai kedaluwarsa
    let basi = |u: &Uji| {
        let (s, sm) = (Setelan::dari(&u.u, &u.m), sampel::Sampel::default());
        Konteks { am: &u.am, m: &u.m, u: &u.u, s: &s, zona: "Z", mesh: &[], hasil: &[], sampel: &sm, kisi: Kisi::baru(&u.m), jam: 0 }.semua()[0].lama
    };
    u.hitung([97.5, 96.0], true);
    assert!(!basi(&u));
    u.am.data.poligon[1].aktif = false;
    assert!(basi(&u));
}

#[test]
fn kelas_bersyarat_hanya_bila_syaratnya_terpenuhi() {
    for (sxs, harap) in [(0.0, "LGOX"), (0.9, "POOX")] {
        let mut u = Uji::baru(model(0.5, 0.3, sxs), json!({}));
        u.act("ACT_SO261228OB_96_94-5_Z9.csv", 96.0);
        u.hitung([96.0, 94.5], false);
        assert_eq!(u.kode()[0].0, harap, "sxs {sxs}");
    }
}
#[test]
fn oksida_transisi_sulfida() {
    for (stot, harap) in [(0.59, "HGOX"), (0.6, "HGTR"), (0.7, "HGTR"), (0.8, "HGTR"), (0.81, "HGSF")] {
        let mut u = Uji::baru(model(1.5, stot, 0.0), json!({}));
        u.act("ACT_SO261228OB_96_94-5_Z9.csv", 96.0);
        u.hitung([96.0, 94.5], false);
        assert_eq!(u.kode()[0], (harap.to_string(), "ROM".to_string()), "stot {stot}");
    }
}
#[test]
fn tujuan_waste_dan_kelas_dari_block_model() {
    let u = Uji::baru(model(0.5, 0.3, 0.0), json!({}));
    for (o, t) in [("WSOX", "WD"), ("WSTR", "WD"), ("SGOX", "ROM"), ("SGSF", "ROM"), ("HGOX", "ROM"), ("POSF", "SPL"), ("LGSF", "SPL"), ("LGTR", "ROM"), ("MOTR", "SPL"), ("POTR", "SPL"), ("HGTR", "ROM"), ("POOX", "SPO"), ("LGOX", "SPO")] {
        assert_eq!(u.am.reg.tujuan_untuk(o).map(|t| t.kode.as_str()), Some(t), "{o}");
    }
}
/// setelan dan poligon seperti disimpan versi sebelumnya
fn proyek_lama(kunci: bool) -> Value {
    let dst = [["SG*", "ROM"], ["HG*", "ROM"], ["LGSF", "SPL"], ["MOSF", "SPL"], ["*OX", "SPO"], ["WS*", "WD"]].map(|q| json!({"o": q[0], "d": q[1], "l": q[1], "j": ""}));
    let cls = [("MO", 0.3, json!(0.4)), ("PO", 0.4, json!(0.6)), ("LG", 0.4, json!(1)), ("HG", 1.0, json!(3)), ("SG", 3.0, json!(""))].map(|q| json!({"m": q.0, "lo": q.1, "hi": q.2, "n": 1, "c": "#111111"}));
    let pol = |id: &str, tgl: &str, g: f64, sx: f64| json!({"id": id, "name": id, "top": 96, "bot": 94.5, "pts": TEPI, "on": true, "date": tgl, "shift": "DS", "ore": "", "dest": "", "st": {"n": 9, "ne": 0, "v": 10, "t": 20, "tu": 0, "cm": "surpac", "key": "surpac|", "sgM": 2, "gA": g, "gO": g, "ag": 1, "sx": sx, "attr": "AU", "sxA": "stot"}});
    let lock = if kunci { json!({"2026-12-20|DS": {"t": "2026-12-20T00:00:00Z", "ids": ["a", "b"], "n": 2, "ton": 40, "via": "CSV"}}) } else { json!({}) };
    json!({"am": {"attr": "AU", "reg": {"cls": cls, "dst": dst, "clsCek": 2, "clsSrc": "aturan kolom material_type di block model", "sxs": "sxs", "sxsThr": 0.8, "sdef": "surpac", "floor": "pickup", "roof": "pickup"}},
        "amData": {"bnd": [pol("a", "2026-12-20", 0.5, 0.7), pol("b", "2026-12-20", 0.1, 0.3), pol("c", "2026-12-21", 0.5, 0.7), pol("d", "2026-12-21", 0.1, 0.3)], "lock": lock}})
}
#[test]
fn proyek_lama_ikut_aturan_baru_tetapi_yang_terkunci_tetap() {
    let baru = [("LGTR", "ROM"), ("WSOX", "WD")].map(|q| (q.0.to_string(), q.1.to_string()));
    let lama = [("POOX", "SPO"), ("WSOX", "SPO")].map(|q| (q.0.to_string(), q.1.to_string()));
    let u = Uji::baru(model(0.5, 0.7, 0.0), proyek_lama(true));
    assert_eq!(u.am.reg.sulfida, "stot", "kolom oksidasi mengikuti rumus OX / SF block model");
    assert_eq!(u.kode(), [&lama[..], &baru[..]].concat(), "terkunci tetap, yang belum terkunci ikut aturan baru");
    // tersimpan: dibuka lagi tidak berubah
    let mut a = u.u.clone();
    u.am.catat(&mut a);
    let mut v = Uji::baru(model(0.5, 0.7, 0.0), json!({}));
    v.am = AsMined::dari(&a, &v.m, "sxs", "2026-12-28");
    assert_eq!(v.kode(), u.kode());
    // menyamakan kelas lagi tidak menghapus kode yang sudah dilaporkan
    impor::pakai_kelas_model(&v.m, "AU", &mut v.am.reg, &mut v.am.data);
    assert_eq!(v.kode()[..2], lama);
}
#[test]
fn hasil_versi_lama_ditandai_kedaluwarsa() {
    let mut u = Uji::baru(model(0.8, 0.3, 0.0), json!({}));
    u.act("ACT_SO261228OB_96_94-5_Z9.csv", 96.0);
    u.hitung([96.0, 94.5], true);
    let k = &u.am.data.poligon[0].st.as_ref().unwrap().kunci;
    assert!(k.ends_with("|v2"), "{k}");
}

#[test]
fn mdl_asmined_minimal_sepuluh_tingkat() {
    // berkas induk 4 tingkat: Surpac hanya membaca 1 blok bila tingkatnya kurang dari 10
    let m = umum::model_fiktif(&umum::b64(&umum::json("blok/impor_k.json")["mdl"]));
    let mut u = Atur::bawaan(&m);
    u.siapkan(&m);
    let s = Setelan::dari(&u, &m);
    let mut am = AsMined::dari(&u, &m, "", "2026-12-28");
    let c = [(m.ext[0] + m.ext[1]) / 2.0, (m.ext[2] + m.ext[3]) / 2.0];
    let b = [(m.ext[4] + m.ext[5]) / 2.0 + 4.0, (m.ext[4] + m.ext[5]) / 2.0 - 4.0];
    let p = [[-25.0, -25.0], [25.0, -25.0], [25.0, 25.0], [-25.0, 25.0]].map(|q| [c[0] + q[0], c[1] + q[1], f64::NAN]);
    am.tambah(&p, "P", &Default::default(), b, "p".into()).unwrap();
    let sm = sampel::susun(&mut am.data, &am.par);
    let kisi = Kisi::baru(&m);
    let r = hitung::hitung(&mut am, &Bahan { m: &m, u: &u, zix: None, kisi, sampel: &sm, surpac: true, mesh: &[] }, b, None, 0).unwrap();
    let hasil = [r];
    let kx = Konteks { am: &am, m: &m, u: &u, s: &s, zona: "Z", mesh: &[], hasil: &hasil, sampel: &sm, kisi, jam: 0 };
    let (_, isi) = kx.mdl().unwrap();
    let h = bm_core::mdl::baca_kepala(&mut Cursor::new(&isi), "a.mdl").unwrap();
    let t = |i: usize| i32::from_be_bytes(h.mentah[h.nm.1 + 2 + 4 * i..][..4].try_into().unwrap());
    assert_eq!((t(1), t(2)), (10, 10));
    dekat("root = sel terkecil × 2^10", h.root[0], kisi.d[0] * 1024.0);
    let o = umum::model_fiktif(&isi);
    assert_eq!(o.n, hasil[0].sel.len());
    let pusat = |x: f64, y: f64, z: f64| [x, y, z].map(|v| (v * 1000.0).round() as i64);
    let mut a: Vec<_> = (0..o.n).map(|i| pusat(o.x[i], o.y[i], o.z[i])).collect();
    let mut e: Vec<_> = hasil[0].sel.iter().map(|q| pusat(q.p[0], q.p[1], q.p[2])).collect();
    a.sort();
    e.sort();
    assert_eq!(a, e);
}
