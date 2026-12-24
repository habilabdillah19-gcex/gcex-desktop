//! Preferensi per komputer (pengganti `localStorage` HTML: `ow.tema`, `ow.aksen`, `ow.lang`).
//! Berkas `pref.json` di %APPDATA%\OreWorks (Windows) / $XDG_CONFIG_HOME/oreworks / ~/.config/oreworks;
//! `OW_PREF` = jalur berkas lain (uji).

use serde_json::{json, Value as J};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Pref {
    pub tema: String,
    pub aksen: String,
    pub bahasa: String,
    /// skala tampilan bingkai 0,8–1,5 (HTML `owFsz`)
    pub skala: f32,
}

impl Default for Pref {
    fn default() -> Self {
        Pref { tema: "terang".into(), aksen: "teal".into(), bahasa: "id".into(), skala: 1.0 }
    }
}

pub fn jalur() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("OW_PREF") {
        return Some(PathBuf::from(p));
    }
    let dir = if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("OreWorks"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))).map(|d| d.join("oreworks"))
    }?;
    Some(dir.join("pref.json"))
}

impl Pref {
    pub fn dari(j: &J) -> Pref {
        let d = Pref::default();
        let s = |k: &str, b: String| j.get(k).and_then(|v| v.as_str()).map(String::from).unwrap_or(b);
        Pref { tema: s("tema", d.tema), aksen: s("aksen", d.aksen), bahasa: s("bahasa", d.bahasa), skala: j.get("skala").and_then(|v| v.as_f64()).map(|v| (v as f32).clamp(0.8, 1.5)).unwrap_or(1.0) }
    }
    pub fn json(&self) -> J {
        json!({"tema": self.tema, "aksen": self.aksen, "bahasa": self.bahasa, "skala": self.skala})
    }
    pub fn muat() -> Pref {
        jalur().map(|p| Pref::muat_dari(&p)).unwrap_or_default()
    }
    pub fn muat_dari(p: &std::path::Path) -> Pref {
        std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).map(|j| Pref::dari(&j)).unwrap_or_default()
    }
    pub fn simpan(&self) {
        if let Some(p) = jalur() {
            self.simpan_ke(&p);
        }
    }
    pub fn simpan_ke(&self, p: &std::path::Path) {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, serde_json::to_string_pretty(&self.json()).unwrap_or_default());
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn simpan_muat_dan_bawaan() {
        let f = std::env::temp_dir().join(format!("ow_pref_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        assert_eq!(Pref::muat_dari(&f), Pref::default());
        let p = Pref { tema: "ringkas".into(), aksen: "biru".into(), bahasa: "en".into(), skala: 1.3 };
        p.simpan_ke(&f);
        assert_eq!(Pref::muat_dari(&f), p);
        std::fs::write(&f, r#"{"skala": 9}"#).unwrap();
        assert_eq!(Pref::muat_dari(&f).skala, 1.5, "skala dibatasi 80–150 %");
        std::fs::write(&f, "rusak").unwrap();
        assert_eq!(Pref::muat_dari(&f), Pref::default());
        let _ = std::fs::remove_file(&f);
    }
}

/// langkah skala tampilan (Ctrl + / − / 0): 80 · 90 · 100 · 115 · 130 · 150 %
pub const SKALA: [f32; 6] = [0.8, 0.9, 1.0, 1.15, 1.3, 1.5];

/// skala berikutnya: `arah` > 0 naik, < 0 turun, 0 = kembali 100 %
pub fn skala_langkah(k: f32, arah: i32) -> f32 {
    match arah.signum() {
        0 => 1.0,
        1 => SKALA.iter().copied().find(|v| *v > k + 0.001).unwrap_or(1.5),
        _ => SKALA.iter().rev().copied().find(|v| *v < k - 0.001).unwrap_or(0.8),
    }
}

#[cfg(test)]
mod uji_skala {
    use super::*;
    #[test]
    fn langkah_skala_seperti_html() {
        assert_eq!(skala_langkah(1.0, 1), 1.15);
        assert_eq!(skala_langkah(1.5, 1), 1.5);
        assert_eq!(skala_langkah(1.0, -1), 0.9);
        assert_eq!(skala_langkah(0.8, -1), 0.8);
        assert_eq!(skala_langkah(1.2, -1), 1.15);
        assert_eq!(skala_langkah(1.3, 0), 1.0);
    }
}
