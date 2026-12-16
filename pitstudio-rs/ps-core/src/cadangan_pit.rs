//! Cadangan otomatis project (port a99_cadangan.js): `n` cadangan terakhir, dibuat saat Simpan, sebelum membuka project
//! lain, otomatis tiap 3 menit bila project berubah, atau manual. HTML menyimpannya di IndexedDB; versi portabel
//! menyimpannya sebagai berkas `.pit.json` biasa di folder `PitStudio_cadangan` di samping exe (isi = isi Simpan,
//! jadi berkas cadangan juga bisa dibuka langsung). Waktu & sebab ada di nama berkas: `<ms>__<sebab>.pit.json`.
use std::path::{Path, PathBuf};

/// Selang cadangan otomatis (ms) dan jumlah cadangan yang disimpan, sama dengan HTML (`BK.iv`, `BK.n`).
pub const SELANG_MS: u64 = 180_000;
pub const JUMLAH: usize = 3;

#[derive(Clone, Debug)]
pub struct Entri {
    pub path: PathBuf,
    /// waktu dibuat (ms sejak epoch)
    pub t: u64,
    pub sebab: String,
    pub nama: String,
    pub ukuran: u64,
}

pub struct Gudang {
    pub dir: PathBuf,
    pub n: usize,
}

fn sebab_berkas(s: &str) -> String {
    s.chars().take(60).map(|c| if c.is_alphanumeric() || " .-()".contains(c) { c } else { '_' }).collect()
}

impl Gudang {
    pub fn baru(dir: impl Into<PathBuf>) -> Self {
        Gudang { dir: dir.into(), n: JUMLAH }
    }

    /// Semua cadangan, terbaru dulu.
    pub fn semua(&self) -> Vec<Entri> {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        let mut v: Vec<Entri> = rd
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                let nm = path.file_name()?.to_str()?.strip_suffix(".pit.json")?.to_string();
                let (t, sebab) = nm.split_once("__")?;
                let t: u64 = t.parse().ok()?;
                let ukuran = e.metadata().map(|m| m.len()).unwrap_or(0);
                let nama = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                    .and_then(|v| v["name"].as_str().map(str::to_string))
                    .unwrap_or_else(|| "project".into());
                Some(Entri { path, t, sebab: sebab.replace('_', " "), nama, ukuran })
            })
            .collect();
        v.sort_by(|a, b| b.t.cmp(&a.t).then(b.path.cmp(&a.path)));
        v
    }

    /// Simpan cadangan baru (`bkPut`): tidak dibuat bila isinya sama dengan cadangan terakhir. Lalu dipangkas ke `n`.
    /// Hasil: `true` bila cadangan baru dibuat.
    pub fn taruh(&self, teks: &str, sebab: &str, t_ms: u64) -> std::io::Result<bool> {
        let semua = self.semua();
        if semua.first().is_some_and(|e| std::fs::read_to_string(&e.path).is_ok_and(|s| s == teks)) {
            return Ok(false);
        }
        std::fs::create_dir_all(&self.dir)?;
        // waktu sama (dua cadangan dalam 1 ms): naikkan agar urutan tetap
        let t = semua.first().map_or(t_ms, |e| t_ms.max(e.t + 1));
        let p = self.dir.join(format!("{t}__{}.pit.json", sebab_berkas(sebab)));
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, teks)?;
        std::fs::rename(&tmp, &p)?;
        for e in self.semua().into_iter().skip(self.n) {
            let _ = std::fs::remove_file(&e.path);
        }
        Ok(true)
    }
}

/// Folder cadangan di samping exe (portabel).
pub fn folder_bawaan(exe: &Path) -> PathBuf {
    exe.parent().unwrap_or(Path::new(".")).join("PitStudio_cadangan")
}

/// Waktu sekarang (ms sejak epoch).
pub fn sekarang_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn simpan_pangkas_dan_lewati_yang_sama() {
        let dir = std::env::temp_dir().join(format!("ps_cadangan_uji_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let g = Gudang::baru(&dir);
        let pj = |n: i32| format!(r#"{{"app":"pit-studio","v":1,"name":"P{n}","O":[0,0,0]}}"#);
        assert!(g.taruh(&pj(1), "simpan", 1000).unwrap());
        // isi sama dengan cadangan terakhir -> tidak dibuat (bkPut: txt===BK.last)
        assert!(!g.taruh(&pj(1), "otomatis", 2000).unwrap());
        for i in 2..=5 {
            assert!(g.taruh(&pj(i), &format!("sebelum membuka a/b:{i}.pit.json"), 1000 * i as u64).unwrap());
        }
        let s = g.semua();
        assert_eq!(s.len(), 3, "dipangkas ke 3");
        assert_eq!(s.iter().map(|e| e.nama.as_str()).collect::<Vec<_>>(), ["P5", "P4", "P3"]);
        assert_eq!(s[0].sebab, "sebelum membuka a b 5.pit.json");
        assert_eq!(std::fs::read_to_string(&s[0].path).unwrap(), pj(5));
        // waktu bertabrakan tetap berurutan
        assert!(g.taruh(&pj(6), "manual", 10).unwrap());
        assert_eq!(g.semua()[0].nama, "P6");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
