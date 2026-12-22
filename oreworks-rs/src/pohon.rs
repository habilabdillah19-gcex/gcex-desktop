//! Folder Project Tree ala Leapfrog (HTML 0.35.0): folder **per kelompok** (bersarang), objek dipetakan ke folder
//! lewat kuncinya (`ds:nama`, `sf:nama`, `or:nama`, `wi:nama`, `ms:id`, `stb:id`, `stp:nama`, `pl:nama`, `gis:nama`),
//! folder aktif = tujuan objek baru + saringan Analisis / Studio. Disimpan di bagian `pohon` (HTML `st.pohon`) = `{f:[{id,g,nm,par}], m, n}`.
//! Kelompok Pemetaan memakai kolom Layer (`a.grup`) sebagai folder, jadi tidak disimpan di sini.

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// kelompok yang boleh berfolder: id → label (`GRP`)
pub const GRUP: [(&str, &str); 9] = [("bor", "Data bor"), ("sf", "Permukaan"), ("or", "Ortofoto"), ("wi", "Wireframe"), ("ms", "Solid Studio"), ("st:b", "Bidang struktur"), ("st:t", "Titik struktur"), ("pl", "Plan bor"), ("gis", "Arsip GIS")];

pub fn label(g: &str) -> &'static str {
    GRUP.iter().find(|x| x.0 == g).map(|x| x.1).unwrap_or("")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Folder {
    pub id: String,
    pub g: String,
    pub nm: String,
    pub par: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pohon {
    pub f: Vec<Folder>,
    /// kunci objek → id folder
    pub m: BTreeMap<String, String>,
    pub n: u64,
    /// folder aktif per kelompok (sesi, tidak disimpan)
    pub act: HashMap<String, String>,
}

impl Pohon {
    pub fn dari(v: Option<&Value>) -> Pohon {
        let Some(v) = v else { return Pohon { n: 1, ..Default::default() } };
        let f = v["f"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| {
                        Some(Folder { id: x["id"].as_str()?.to_string(), g: x["g"].as_str()?.to_string(), nm: x["nm"].as_str().unwrap_or("").to_string(), par: x["par"].as_str().map(String::from) })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let m = v["m"].as_object().map(|o| o.iter().filter_map(|(k, x)| Some((k.clone(), x.as_str()?.to_string()))).collect()).unwrap_or_default();
        Pohon { f, m, n: v["n"].as_u64().unwrap_or(1).max(1), act: HashMap::new() }
    }

    /// `st.pohon`; None bila kosong (HTML tidak menulisnya)
    pub fn json(&self) -> Option<Value> {
        if self.f.is_empty() && self.m.is_empty() {
            return None;
        }
        let f: Vec<Value> = self.f.iter().map(|x| json!({"id": x.id, "g": x.g, "nm": x.nm, "par": x.par})).collect();
        Some(json!({"f": f, "m": self.m, "n": self.n}))
    }

    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.f.iter().find(|x| x.id == id)
    }
    pub fn di_grup(&self, g: &str) -> Vec<&Folder> {
        self.f.iter().filter(|x| x.g == g).collect()
    }
    /// subfolder langsung (urut nama)
    pub fn anak(&self, g: &str, par: Option<&str>) -> Vec<&Folder> {
        let mut v: Vec<&Folder> = self.f.iter().filter(|x| x.g == g && x.par.as_deref() == par && x.par.as_deref() != Some(&x.id)).collect();
        v.sort_by(|a, b| a.nm.to_lowercase().cmp(&b.nm.to_lowercase()));
        v
    }
    /// fid berada di dalam anc (atau sama)
    pub fn di_dalam(&self, fid: Option<&str>, anc: &str) -> bool {
        let mut k = fid.map(String::from);
        for _ in 0..50 {
            match k {
                Some(ref x) if x == anc => return true,
                Some(x) => k = self.folder(&x).and_then(|f| f.par.clone()),
                None => return false,
            }
        }
        false
    }
    /// objek lolos saringan folder aktif kelompoknya (`__pfIn`)
    pub fn lolos(&self, g: &str, kunci: &str) -> bool {
        match self.act.get(g) {
            None => true,
            Some(a) => self.di_dalam(self.m.get(kunci).map(|s| s.as_str()), a),
        }
    }
    /// jumlah objek di folder (termasuk subfolder)
    pub fn isi(&self, fid: &str) -> usize {
        self.m.values().filter(|v| self.di_dalam(Some(v), fid)).count()
    }

    pub fn baru(&mut self, g: &str, nm: &str, par: Option<&str>) -> String {
        let id = format!("f{}", self.n.max(1));
        self.n = self.n.max(1) + 1;
        self.f.push(Folder { id: id.clone(), g: g.into(), nm: nm.into(), par: par.map(String::from) });
        id
    }
    pub fn ganti_nama(&mut self, id: &str, nm: &str) {
        if let Some(f) = self.f.iter_mut().find(|x| x.id == id) {
            f.nm = nm.into();
        }
    }
    /// hapus folder: subfolder & objeknya pindah ke induk (atau keluar folder); objek tidak dihapus
    pub fn hapus(&mut self, id: &str) {
        let Some(f) = self.folder(id).cloned() else { return };
        let up = f.par.clone();
        for x in self.f.iter_mut().filter(|x| x.par.as_deref() == Some(id)) {
            x.par = up.clone();
        }
        let ks: Vec<String> = self.m.iter().filter(|(_, v)| *v == id).map(|(k, _)| k.clone()).collect();
        for k in ks {
            match &up {
                Some(u) => {
                    self.m.insert(k, u.clone());
                }
                None => {
                    self.m.remove(&k);
                }
            }
        }
        self.f.retain(|x| x.id != id);
        if self.act.get(&f.g).map(|s| s.as_str()) == Some(id) {
            match up {
                Some(u) => self.act.insert(f.g.clone(), u),
                None => self.act.remove(&f.g),
            };
        }
    }
    /// pindahkan objek ke folder (None = keluar folder)
    pub fn pindah_objek(&mut self, kunci: &str, fid: Option<&str>) {
        match fid {
            Some(f) => self.m.insert(kunci.into(), f.into()),
            None => self.m.remove(kunci),
        };
    }
    /// pindahkan folder (tolak bila ke dirinya / turunannya)
    pub fn pindah_folder(&mut self, id: &str, ke: Option<&str>) -> bool {
        if let Some(k) = ke {
            if k == id || self.di_dalam(Some(k), id) {
                return false;
            }
        }
        match self.f.iter_mut().find(|x| x.id == id) {
            Some(f) => {
                f.par = ke.map(String::from);
                true
            }
            None => false,
        }
    }
    /// kunci objek berganti (ganti nama): pertahankan foldernya
    pub fn ganti_kunci(&mut self, lama: &str, baru: &str) {
        if let Some(f) = self.m.remove(lama) {
            self.m.insert(baru.into(), f);
        }
    }
    /// objek baru (kunci belum dikenal) masuk folder aktif kelompoknya
    pub fn masukkan_baru(&mut self, kunci: &str, g: &str) {
        if self.m.contains_key(kunci) {
            return;
        }
        if let Some(a) = self.act.get(g).cloned() {
            if self.folder(&a).is_some() {
                self.m.insert(kunci.into(), a);
            }
        }
    }
    /// jalur nama folder ("A / B")
    pub fn jalur(&self, id: &str) -> String {
        let mut v = Vec::new();
        let mut k = Some(id.to_string());
        for _ in 0..50 {
            let Some(x) = k else { break };
            let Some(f) = self.folder(&x) else { break };
            v.push(f.nm.clone());
            k = f.par.clone();
        }
        v.reverse();
        v.join(" / ")
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn folder_bersarang_simpan_buka_dan_hapus() {
        let mut p = Pohon::dari(None);
        let a = p.baru("wi", "Model vein 2026", None);
        let b = p.baru("wi", "Cabang", Some(&a));
        p.pindah_objek("wi:VS1.msh", Some(&b));
        p.pindah_objek("wi:VS2.msh", Some(&a));
        assert_eq!(p.isi(&a), 2);
        assert_eq!(p.jalur(&b), "Model vein 2026 / Cabang");
        // folder aktif menyaring
        p.act.insert("wi".into(), b.clone());
        assert!(p.lolos("wi", "wi:VS1.msh") && !p.lolos("wi", "wi:VS2.msh") && !p.lolos("wi", "wi:lain"));
        assert!(p.lolos("sf", "sf:topo"));
        // tidak boleh memindah folder ke turunannya
        assert!(!p.pindah_folder(&a, Some(&b)));
        // simpan → buka sama (act tidak ikut)
        let j = p.json().unwrap();
        assert_eq!(j["f"][1]["par"], json!(a));
        let q = Pohon::dari(Some(&j));
        assert_eq!((q.f.clone(), q.m.clone(), q.n), (p.f.clone(), p.m.clone(), p.n));
        // hapus folder induk: subfolder & objek naik ke luar folder
        p.hapus(&a);
        assert_eq!(p.folder(&b).unwrap().par, None);
        assert!(!p.m.contains_key("wi:VS2.msh"));
        assert_eq!(p.m["wi:VS1.msh"], b);
        // objek baru masuk folder aktif
        p.masukkan_baru("wi:VS3.msh", "wi");
        assert_eq!(p.m["wi:VS3.msh"], b);
        p.ganti_kunci("wi:VS3.msh", "wi:VS3b.msh");
        assert_eq!(p.m["wi:VS3b.msh"], b);
        assert!(Pohon::dari(None).json().is_none());
    }
}
