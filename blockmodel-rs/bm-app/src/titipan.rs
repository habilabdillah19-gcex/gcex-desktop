//! Satu jendela per komputer (seperti `requestSingleInstanceLock` Electron). Jendela kedua menitipkan nama berkasnya ke jendela
//! pertama lewat `buka.txt`, lalu berhenti.
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};

pub struct Titipan {
    surat: PathBuf,
    _kunci: Option<File>,
}

impl Titipan {
    /// `Err` = jendela lain sudah terbuka. `Ok(None)` = sistem berkas tidak mendukung kunci; aplikasi tetap jalan.
    pub fn pegang(akar: &Path) -> Result<Option<Titipan>, Titipan> {
        let _ = fs::create_dir_all(akar);
        let surat = akar.join("buka.txt");
        let Ok(f) = File::options().create(true).truncate(false).write(true).open(akar.join("aplikasi.kunci")) else { return Ok(None) };
        match f.try_lock() {
            Ok(()) => {
                let _ = fs::remove_file(&surat);
                Ok(Some(Titipan { surat, _kunci: Some(f) }))
            }
            Err(TryLockError::WouldBlock) => Err(Titipan { surat, _kunci: None }),
            Err(_) => Ok(None),
        }
    }
    pub fn titip(&self, p: Option<&Path>) {
        let tmp = self.surat.with_extension("tmp");
        let _ = fs::write(&tmp, p.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()).and_then(|_| fs::rename(&tmp, &self.surat));
    }
    /// Nama berkas titipan; kosong = hanya minta jendelanya ditampilkan.
    pub fn ambil(&self) -> Option<PathBuf> {
        let t = fs::read_to_string(&self.surat).ok()?;
        fs::remove_file(&self.surat).ok()?;
        Some(t.into())
    }
}
