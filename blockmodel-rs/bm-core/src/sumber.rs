//! Baca block model dari file sumbernya: import baru, dan membaca ulang dengan pilihan yang tercatat (`FP.loadSrc`).
use crate::bmcsv::{self, Tabel};
use crate::js;
use crate::mdl::{self, KepalaMdl, OpsiMdl};
use crate::model::Model;
use crate::permukaan::{Cakupan, Grid, garis};
use serde_json::{Value, json};
use std::fs::File;
use std::path::Path;

pub fn mdl_kah(nama: &str) -> bool {
    nama.to_lowercase().ends_with(".mdl")
}
/// Buka dan baca kepala. `.mdl` yang ternyata teks CSV menghasilkan `None`.
pub fn kepala(p: &Path) -> Result<Option<KepalaMdl>, String> {
    use std::io::Read;
    let nama = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut f = File::open(p).map_err(|e| crate::folder::galat_io(&e))?;
    let mut awal = [0u8; 15];
    if !mdl_kah(&nama) || f.read(&mut awal).is_err() || &awal != b"### Block Model" {
        return Ok(None);
    }
    mdl::baca_kepala(&mut f, &nama).map(Some)
}

/// Pilihan import `.mdl` (`m.src.st`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saring {
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    pub pit: bool,
    pub topo: bool,
    pub atribut: Vec<String>,
}
impl Saring {
    pub fn dari_json(v: &Value) -> Saring {
        Saring {
            lo: v["lo"].as_f64(),
            hi: v["hi"].as_f64(),
            pit: v["pit"] == true,
            topo: v["topo"] == true,
            atribut: v["keep"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(Into::into)).collect(),
        }
    }
}

/// `lapor(teks)`; `false` = batalkan
pub type Lapor<'a> = &'a mut dyn FnMut(String) -> bool;

pub fn baca_mdl(p: &Path, k: &KepalaMdl, s: &Saring, data: &Value, lapor: Lapor) -> Result<Model, String> {
    let permukaan = |ya: bool, kunci: &str, c: Cakupan, galat: &str| if ya { Grid::dari(&garis(data.get(kunci)), c).ok_or(galat.to_string()).map(Some) } else { Ok(None) };
    lapor("Menyiapkan…".into());
    let pit = permukaan(s.pit, "pitData", Cakupan::Crest, "Desain pit tidak berisi titik.")?;
    let topo = permukaan(s.topo, "topoData", Cakupan::Selubung, "Topografi tidak berisi titik.")?;
    let semua = s.atribut.is_empty() || k.atribut.iter().all(|a| s.atribut.contains(&a.nama));
    let o = OpsiMdl { z_min: s.lo, z_maks: s.hi, atribut: (!semua).then(|| s.atribut.clone()), pit: pit.as_ref(), topo: topo.as_ref(), maks_blok: None };
    let mut f = File::open(p).map_err(|e| crate::folder::galat_io(&e))?;
    let mut m = mdl::baca_mdl(&mut f, k, &o, &mut |persen, simpan, baca| lapor(format!("Membaca {}: {persen}% · {} blok dibaca, {} lolos filter", k.berkas, js::ribuan(baca), js::ribuan(simpan))))?;
    let keep: Vec<&String> = if semua { k.atribut.iter().map(|a| &a.nama).collect() } else { s.atribut.iter().collect() };
    m.src = json!({"kind": "mdl", "name": k.berkas, "size": k.ukuran, "st": {"lo": s.lo.map(js::nilai), "hi": s.hi.map(js::nilai), "pit": s.pit, "topo": s.topo, "keep": keep}});
    Ok(m)
}

pub fn baca_csv(p: &Path) -> Result<Tabel, String> {
    let b = std::fs::read(p).map_err(|e| crate::folder::galat_io(&e))?;
    Tabel::baca(&b, &p.file_name().unwrap_or_default().to_string_lossy())
}

/// Baca ulang dengan pilihan tercatat di `src`.
pub fn muat(p: &Path, src: &Value, data: &Value, lapor: Lapor) -> Result<Model, String> {
    if src["kind"] == "mdl" {
        let k = kepala(p)?.ok_or_else(|| format!("{}: bukan file block model Surpac (.mdl).", p.display()))?;
        return baca_mdl(p, &k, &Saring::dari_json(&src["st"]), data, lapor);
    }
    lapor(format!("Membaca {}…", p.file_name().unwrap_or_default().to_string_lossy()));
    let t = baca_csv(p)?;
    bmcsv::bangun(&t, &bmcsv::Atur::dari_json(&src["cfg"]))
}
