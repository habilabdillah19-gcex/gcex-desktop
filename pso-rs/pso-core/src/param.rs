use serde::Deserialize;

/// Parameter ekonomi, lereng, dan mode optimasi (objek `nilai` pada HTML; hanya kunci yang dipakai mesin).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Param {
    pub sat_kadar: String,
    pub sat_harga: String,
    pub harga: f64,
    pub recovery: f64,
    pub royalti: f64,
    pub biaya_proses: f64,
    pub biaya_tambang_ore: f64,
    pub biaya_tambang_waste: f64,
    pub biaya_kedalaman: f64,
    pub rl_acuan: f64,
    pub mode_cutoff: String,
    pub cutoff: f64,
    pub gabung_domain: String,
    pub densitas: f64,
    pub dilusi: f64,
    pub rec_tambang: f64,
    pub mode_lereng: String,
    pub sudut: f64,
    pub sektor: String,
    pub level_pola: f64,
    pub mode: String,
    /// Daftar revenue factor "0.6, 0.8, 1.0" (mode bersarang).
    pub rf: serde_json::Value,
    pub lebar_lantai: f64,
    pub min_ore_lantai: f64,
    pub maks_iter: f64,
    pub sr_maks: f64,
    pub sr_satuan: String,
}

impl Param {
    pub fn rf_teks(&self) -> String {
        match &self.rf {
            serde_json::Value::String(s) => s.clone(),
            v => v.to_string(),
        }
    }
}
