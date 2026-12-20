use serde::{Deserialize, Deserializer};

fn nan_dari_null<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f64>, D::Error> {
    let v: Vec<Option<f64>> = Vec::deserialize(d)?;
    Ok(v.into_iter().map(|x| x.unwrap_or(f64::NAN)).collect())
}
fn nan_opsi<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<f64>>, D::Error> {
    let v: Option<Vec<Option<f64>>> = Option::deserialize(d)?;
    Ok(v.map(|v| v.into_iter().map(|x| x.unwrap_or(f64::NAN)).collect()))
}

/// Satu domain bijih: fraksi volume bijih per blok (None = 1) dan kadar.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Domain {
    #[serde(default)]
    pub nama: String,
    pub frac: Option<Vec<f32>>,
    pub grade: Vec<f32>,
}

/// Block model (urutan indeks `i + nx*(j + ny*k)`, k = level dari bawah).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub x0: f64,
    pub y0: f64,
    pub z0: f64,
    /// RL topografi per kolom (NaN/null = di luar topografi).
    #[serde(default, deserialize_with = "nan_dari_null")]
    pub topo: Vec<f64>,
    #[serde(default, deserialize_with = "nan_opsi")]
    pub pit: Option<Vec<f64>>,
    #[serde(default)]
    pub dens: Option<Vec<f32>>,
    #[serde(default)]
    pub frac: Option<Vec<f32>>,
    #[serde(default)]
    pub grade: Vec<f32>,
    #[serde(default)]
    pub pusat_pit: Option<[f64; 2]>,
    /// Bila diisi, menggantikan `frac`/`grade` (multi-domain).
    #[serde(default)]
    pub dom: Vec<Domain>,
}
