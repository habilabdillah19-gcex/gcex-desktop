//! Simpanan di komputer ini (pengganti IndexedDB peramban): preferensi + salinan setiap project yang pernah dibuka,
//! sehingga pekerjaan aman walau folder proyek di jaringan sedang tidak terjangkau.
use crate::folder::tulis_aman;
use crate::{json, proyek::Proyek, waktu};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Preferensi: berkas kecil, dipegang jendela. Terpisah dari `Lokal` supaya jendela tidak menunggu simpanan project.
#[derive(Clone)]
pub struct Pref {
    berkas: PathBuf,
    isi: Value,
}

pub struct Lokal {
    pub akar: PathBuf,
    /// yang terakhir ditulis: bagian besar hanya ditulis ulang bila berubah
    akhir: Option<(String, Arc<Value>, Arc<Value>)>,
    /// (nama, nomor perubahan) project milik sesi ini yang terakhir ditulis
    milik: Option<(String, u64)>,
}

pub fn akar(appdata: &Path) -> PathBuf {
    appdata.join("GC-Ex Block Model Native")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entri {
    pub nama: String,
    pub disimpan: i64,
    pub ket: String,
    pub folder: Option<PathBuf>,
}

fn id(nama: &str) -> String {
    Sha1::digest(nama.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

impl Pref {
    pub fn buka(akar: &Path) -> Pref {
        let berkas = akar.join("pengaturan.json");
        let isi = fs::read_to_string(&berkas).ok().and_then(|t| json::baca(&t).ok()).filter(Value::is_object).unwrap_or(json!({}));
        let mut l = Pref { berkas, isi };
        if l.teks("perangkat").is_empty() {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
            l.setel("perangkat", json!(format!("n{t:x}{:x}", std::process::id())));
        }
        l
    }
    pub fn teks(&self, k: &str) -> &str {
        json::teks(&self.isi, k)
    }
    /// Satu kali coba tanpa menunggu (dipanggil dari jendela); preferensi yang gagal ditulis tidak menghentikan aplikasi.
    pub fn setel(&mut self, k: &str, v: Value) {
        self.isi[k] = v;
        let tmp = self.berkas.with_extension("tmp");
        let _ = fs::create_dir_all(self.berkas.parent().unwrap());
        let _ = fs::write(&tmp, serde_json::to_string_pretty(&self.isi).unwrap()).and_then(|_| fs::rename(&tmp, &self.berkas));
    }
    /// Folder proyek sebuah project dan rev terakhir yang kita kenal.
    pub fn folder(&self, nama: &str) -> Option<(PathBuf, i64)> {
        let v = self.isi.get("folder")?.get(nama)?;
        Some((PathBuf::from(json::teks(v, "dir")), json::bulat(v, "rev")))
    }
    pub fn setel_folder(&mut self, nama: &str, dir: Option<(&Path, i64)>) {
        let mut f = self.isi.get("folder").cloned().filter(Value::is_object).unwrap_or(json!({}));
        let lama = f.clone();
        match dir {
            Some((d, rev)) => f[nama] = json!({"dir": d.to_string_lossy(), "rev": rev}),
            None => {
                f.as_object_mut().unwrap().shift_remove(nama);
            }
        }
        if f != lama {
            self.setel("folder", f);
        }
    }
}

impl Lokal {
    pub fn buka(akar: &Path) -> Lokal {
        Lokal { akar: akar.into(), akhir: None, milik: None }
    }

    // ---------- salinan project ----------
    fn dir(&self, nama: &str) -> PathBuf {
        self.akar.join("proyek").join(id(nama))
    }

    /// Simpan project; `nomor` = nomor perubahan yang tersimpan. Simpanan pertama sebuah project pada sesi ini mengamankan dulu
    /// project senama yang isinya berbeda dan belum masuk folder proyek; bila itu gagal, tidak ada yang ditimpa.
    /// Hasil: nama baru project lama yang diamankan.
    pub fn simpan(&mut self, p: &Proyek, nomor: u64) -> Result<Option<String>, String> {
        let geser = if self.milik.as_ref().is_some_and(|m| m.0 == p.nama) { None } else { self.amankan(p)? };
        let d = self.dir(&p.nama);
        fs::create_dir_all(&d).map_err(|e| format!("simpanan di komputer ini gagal: {e}"))?;
        self.milik = Some((p.nama.clone(), nomor));
        let _ = fs::remove_file(d.join("di_folder"));
        // berkas yang hilang (folder simpanan dihapus orang) ditulis lagi
        let akhir = self.akhir.take().filter(|a| a.0 == p.nama && d.join("data.json").exists() && (a.2.get("bx").is_none() || d.join("bm.json").exists()));
        if !akhir.as_ref().is_some_and(|a| Arc::ptr_eq(&a.1, &p.data)) {
            tulis_aman(&d.join("data.json"), json::tulis(&json!({"nama": p.nama, "tanggal": p.tanggal, "data": *p.data})).as_bytes())?;
        }
        if !akhir.as_ref().is_some_and(|a| a.2.get("bx") == p.work.get("bx")) {
            match p.work.get("bx") {
                Some(b) => tulis_aman(&d.join("bm.json"), json::tulis(b).as_bytes())?,
                None => {
                    let _ = fs::remove_file(d.join("bm.json"));
                }
            }
        }
        let mut w = (*p.work).clone();
        if let Some(o) = w.as_object_mut() {
            o.shift_remove("bx");
        }
        tulis_aman(&d.join("kerja.json"), json::tulis(&w).as_bytes())?;
        let ket = p.ringkasan().into_iter().filter(|(_, n)| n != "-" && n != "0").map(|(k, n)| format!("{k}: {n}")).collect::<Vec<_>>().join(" · ");
        tulis_aman(&d.join("info.json"), json::tulis(&json!({"nama": p.nama, "disimpan": waktu::sekarang(), "ket": ket})).as_bytes())?;
        self.akhir = Some((p.nama.clone(), p.data.clone(), p.work.clone()));
        Ok(geser)
    }

    /// Project ini baru dibuka: simpanan berikutnya memeriksa lagi project senama yang sudah ada.
    pub fn mulai(&mut self) {
        self.milik = None;
        self.akhir = None;
    }

    /// Perubahan `nomor` sudah ada di folder proyek. Diabaikan bila sesudahnya ada perubahan yang lebih baru.
    pub fn di_folder(&self, nama: &str, nomor: u64) {
        if self.milik.as_ref().is_some_and(|m| m.0 == nama && m.1 == nomor) {
            let _ = fs::write(self.dir(nama).join("di_folder"), "");
        }
    }

    fn amankan(&self, p: &Proyek) -> Result<Option<String>, String> {
        let d = self.dir(&p.nama);
        if !d.join("kerja.json").exists() || d.join("di_folder").exists() {
            return Ok(None);
        }
        if self.muat(&p.nama).is_ok_and(|q| q.data == p.data && q.kerja_folder() == p.kerja_folder()) {
            return Ok(None);
        }
        let cap = waktu::cap(waktu::sekarang());
        let mut baru = format!("{} (lokal {cap})", p.nama);
        for n in 2.. {
            if !self.dir(&baru).exists() {
                break;
            }
            baru = format!("{} (lokal {cap}-{n})", p.nama);
        }
        fs::rename(&d, self.dir(&baru)).map_err(|e| format!("salinan lama project senama tidak bisa diamankan ({e}), jadi tidak ditimpa"))?;
        let i = self.dir(&baru).join("info.json");
        let mut v = fs::read_to_string(&i).ok().and_then(|t| json::baca(&t).ok()).filter(Value::is_object).unwrap_or(json!({}));
        v["nama"] = baru.clone().into();
        tulis_aman(&i, json::tulis(&v).as_bytes())?;
        Ok(Some(baru))
    }

    pub fn muat(&self, nama: &str) -> Result<Proyek, String> {
        let d = self.dir(nama);
        let baca = |n: &str| fs::read_to_string(d.join(n)).map_err(|e| format!("simpanan \"{nama}\" tidak terbaca ({n}: {e})")).and_then(|t| json::baca(&t));
        let mut v = baca("data.json")?;
        let mut w = baca("kerja.json")?;
        if d.join("bm.json").exists() {
            w["bx"] = baca("bm.json")?;
        }
        Ok(Proyek::baru(nama.into(), json::teks(&v, "tanggal").into(), v["data"].take(), w))
    }

    /// Terbaru di atas.
    pub fn daftar(&self, pref: &Pref) -> Vec<Entri> {
        let mut l: Vec<Entri> = fs::read_dir(self.akar.join("proyek"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let v = json::baca(&fs::read_to_string(e.path().join("info.json")).ok()?).ok()?;
                let nama = json::teks(&v, "nama").to_string();
                Some(Entri { folder: pref.folder(&nama).map(|f| f.0), disimpan: json::bulat(&v, "disimpan"), ket: json::teks(&v, "ket").into(), nama })
            })
            .collect();
        l.sort_by_key(|e| std::cmp::Reverse(e.disimpan));
        l
    }

    /// Hapus salinan di komputer ini; folder proyek tidak disentuh.
    pub fn hapus(&mut self, nama: &str) -> Result<(), String> {
        fs::remove_dir_all(self.dir(nama)).map_err(|e| e.to_string())?;
        self.mulai();
        Ok(())
    }
}
