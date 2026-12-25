//! Alat uji silang (alat/uji_silang_proyek.py), bukan bagian aplikasi.
//!   tulis_proyek tulis <folder proyek> <asal.prj> <folder keluar> <site baru>   simpan folder, n.prj, n.dh3d
//!   tulis_proyek periksa <folder proyek>                                        cetak site + rev
use bm_core::folder::{Folder, Hasil, Isi, Saya};
use bm_core::{prj, proyek::Proyek, waktu};
use std::{env, fs, path::Path, sync::Arc};

fn buka(d: &str) -> (Folder, Proyek) {
    let mut f = Folder::baru(Path::new(d), Saya { nama: "Native Sátu 測".into(), sesi: "native1".into(), perangkat: "native".into() }, Arc::new(waktu::sekarang));
    let Isi::Ada(i) = f.intip().unwrap() else { panic!("bukan folder proyek yang utuh") };
    let data = f.muat_data(&i).expect("data spasial");
    let p = f.pasang(i, data);
    (f, p)
}

fn main() {
    let a: Vec<String> = env::args().collect();
    let (mut f, mut p) = buka(&a[2]);
    if a[1] == "periksa" {
        println!("{}\n{}", p.site(), f.base);
        return;
    }
    let (asal, keluar) = (prj::Arsip::buka(Path::new(&a[3])).unwrap(), Path::new(&a[4]));
    let (n, ukuran) = asal.sumber().remove(0);
    let mut b = vec![];
    asal.salin(&format!("sumber/{n}"), &mut b).unwrap();
    let s = f.salin_sumber(&mut &b[..], ukuran, &n, &mut |_, _| true).unwrap();
    p.setel_site(&a[5]);
    f.ambil_alih();
    f.detak();
    assert_eq!(f.simpan(&p, true, "uji silang").unwrap(), Hasil::Tersimpan);
    f.lepas_kunci();
    // project dari folder tidak membawa blok (dibaca dari file sumber, tahap 2); .prj asal membawanya
    let mut p = asal.proyek().unwrap();
    p.setel_site(&a[5]);
    fs::write(keluar.join("n.dh3d"), p.ke_dh3d()).unwrap();
    prj::tulis(fs::File::create(keluar.join("n.prj")).unwrap(), &p, "Native", Some((&n, &s)), waktu::sekarang()).unwrap();
}
