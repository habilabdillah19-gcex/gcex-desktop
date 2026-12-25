//! Lisensi GC-Ex (salinan `pso-rs/pso-core/src/lisensi.rs`), port `electron/license.js` (format & berkas sama: kunci yang sudah diaktifkan aplikasi GC-Ex lain di
//! komputer yang sama langsung berlaku). Kunci = "GCEX1.<payload base64url>.<tanda tangan Ed25519 base64url>".
//! Hanya KUNCI PUBLIK di sini; kunci privat penerbit tidak pernah masuk repo (alat: tools/lisensi/GCEx_Pembuat_Lisensi.html).
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Kunci publik penerbit (SPKI DER base64, sama dengan `PUBKEY` di electron/license.js).
pub const PUBKEY_SPKI: &str = "MCowBQYDK2VwAyEA9r0X96ABXcPSrjl0edVsTn836jFZxwBDmFvX4aie0ug=";
pub const KODE_APP: &str = "bm";
pub const APPS: [(&str, &str); 6] = [("bm", "GC-Ex Block Model"), ("dh", "GC-Ex Drillhole"), ("core", "DB-Ex"), ("ow", "Ore Works"), ("ps", "Pit Studio"), ("pso", "Pit Shell Optimization")];
/// Versi teks legal-gcex/SYARAT_PENGGUNAAN.txt. Persetujuan versi ini atau yang lebih baru berlaku (seperti electron/syarat.js).
pub const VERSI_SYARAT: &str = "2026-11-27";
const B32: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn nama_app(k: &str) -> String { APPS.iter().find(|a| a.0 == k).map_or(k.to_string(), |a| a.1.to_string()) }

pub fn kunci_publik() -> VerifyingKey {
    let der = STANDARD.decode(PUBKEY_SPKI).expect("pubkey");
    VerifyingKey::from_bytes(der[der.len() - 32..].try_into().unwrap()).expect("pubkey")
}

/// ID Komputer dari string mentah (`guid:<MachineGuid>`): sha256("GC-Ex|"+mentah) → 16 karakter base32 → XXXX-XXXX-XXXX-XXXX.
pub fn id_dari_mentah(mentah: &str) -> String {
    let h = Sha256::digest(format!("GC-Ex|{mentah}").as_bytes());
    let (mut bits, mut val, mut s) = (0u32, 0u64, String::new());
    for b in h.iter() {
        if s.len() >= 16 { break; }
        val = ((val << 8) | *b as u64) & 0xFFFF_FFFF; bits += 8;
        while bits >= 5 && s.len() < 16 { s.push(B32[((val >> (bits - 5)) & 31) as usize] as char); bits -= 5; }
    }
    s.as_bytes().chunks(4).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("-")
}

/// String mentah mesin seperti `rawMachine()` di license.js (Windows: MachineGuid dari registry).
pub fn mentah_mesin() -> String {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(o) = std::process::Command::new("reg").args(["query", r"HKLM\SOFTWARE\Microsoft\Cryptography", "/v", "MachineGuid"]).creation_flags(0x0800_0000).output() {
            let t = String::from_utf8_lossy(&o.stdout);
            if let Some(c) = regex::Regex::new(r"MachineGuid\s+REG_SZ\s+([0-9a-fA-F-]{20,})").unwrap().captures(&t) { return format!("guid:{}", c[1].to_lowercase()); }
        }
    }
    let host = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default().to_lowercase();
    format!("host:{host}||")
}
pub fn id_komputer() -> String { id_dari_mentah(&mentah_mesin()) }

/// Tanggal UTC hari ini "YYYY-MM-DD" (seperti `new Date().toISOString().slice(0,10)`).
pub fn hari_ini() -> String {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    tanggal_dari_hari(d.div_euclid(86_400))
}
pub fn tanggal_dari_hari(z: i64) -> String {
    let z = z + 719_468; let era = z.div_euclid(146_097); let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + (m <= 2) as i64, m, d)
}
fn hari_dari_tanggal(s: &str) -> Option<i64> {
    let p: Vec<i64> = s.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if p.len() != 3 { return None; }
    let (y, m, d) = (if p[1] <= 2 { p[0] - 1 } else { p[0] }, p[1], p[2]);
    let era = y.div_euclid(400); let yoe = y - era * 400; let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info { pub id: String, pub n: String, pub o: String, pub e: String, pub i: String, pub a: Vec<String>, pub m: String }

#[derive(Debug, Clone, PartialEq)]
pub struct Hasil { pub ok: bool, pub alasan: String, pub info: Option<Info>, pub sisa_hari: Option<i64>, pub kedaluwarsa: bool, pub tidak_ada: bool, pub kunci: String }
impl Hasil {
    fn gagal(a: impl Into<String>, info: Option<Info>) -> Hasil { Hasil { ok: false, alasan: a.into(), info, sisa_hari: None, kedaluwarsa: false, tidak_ada: false, kunci: String::new() } }
}

fn unb64u(s: &str) -> Option<Vec<u8>> { URL_SAFE_NO_PAD.decode(s.trim_end_matches('=')).ok() }

/// `parseKey`: format + tanda tangan.
pub fn urai_kunci(kunci: &str, pk: &VerifyingKey) -> Result<(String, Value), String> {
    let k: String = kunci.chars().filter(|c| !c.is_whitespace()).collect();
    let p: Vec<&str> = k.split('.').collect();
    if p.len() != 3 || p[0] != "GCEX1" { return Err("Format kunci tidak dikenal. Kunci GC-Ex diawali \"GCEX1.\"".into()); }
    let data: Value = unb64u(p[1]).and_then(|b| serde_json::from_slice(&b).ok()).ok_or("Isi kunci rusak (salah salin?).")?;
    let sah = unb64u(p[2]).and_then(|s| Signature::from_slice(&s).ok()).is_some_and(|sig| pk.verify(format!("{}.{}", p[0], p[1]).as_bytes(), &sig).is_ok());
    if !sah { return Err("Tanda tangan kunci tidak sah (kunci diubah, terpotong, atau bukan dari penerbit GC-Ex).".into()); }
    Ok((k, data))
}

/// `verify`: kunci, kode aplikasi, tanggal terakhir terlihat, ID komputer & tanggal hari ini (diberikan agar dapat diuji).
pub fn periksa_dengan(kunci: &str, app: &str, terakhir: Option<&str>, mid: &str, hari: &str, pk: &VerifyingKey) -> Hasil {
    let (k, d) = match urai_kunci(kunci, pk) { Ok(x) => x, Err(e) => return Hasil::gagal(e, None) };
    let s = |x: &str| d.get(x).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let a: Vec<String> = d.get("a").and_then(|v| v.as_array()).map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let info = Info { id: s("id"), n: s("n"), o: s("o"), e: s("e"), i: s("i"), a: a.clone(), m: s("m") };
    if info.m.to_uppercase() != mid { return Hasil::gagal(format!("Kunci ini untuk komputer lain (ID {}). ID komputer ini: {mid}.", if info.m.is_empty() { "?" } else { &info.m }), Some(info)); }
    if !(a.iter().any(|x| x == "*" || x == app)) {
        let b: Vec<String> = a.iter().map(|x| if x == "*" { "semua aplikasi".into() } else { nama_app(x) }).collect();
        return Hasil::gagal(format!("Kunci ini tidak berlaku untuk {} (berlaku: {}).", nama_app(app), b.join(", ")), Some(info));
    }
    if !info.e.is_empty() {
        if let Some(l) = terakhir { if l > info.e.as_str() && hari < l { let mut h = Hasil::gagal(format!("Lisensi kedaluwarsa ({}); tanggal komputer lebih awal dari pemakaian terakhir ({l}). Minta kunci baru ke penerbit GC-Ex.", info.e), Some(info)); h.kedaluwarsa = true; return h; } }
        if hari > info.e.as_str() { let mut h = Hasil::gagal(format!("Lisensi kedaluwarsa sejak {}. Minta kunci baru ke penerbit GC-Ex.", info.e), Some(info)); h.kedaluwarsa = true; return h; }
    }
    let sisa = if info.e.is_empty() { None } else { hari_dari_tanggal(&info.e).zip(hari_dari_tanggal(hari)).map(|(a, b)| a - b) };
    Hasil { ok: true, alasan: String::new(), info: Some(info), sisa_hari: sisa, kedaluwarsa: false, tidak_ada: false, kunci: k }
}

/// Berkas lisensi bersama semua aplikasi GC-Ex: `<appData>/GC-Ex Lisensi/lisensi.json`.
pub struct Penyimpan { pub berkas: PathBuf, pub mid: String, pk: VerifyingKey, hari: Box<dyn Fn() -> String> }

pub fn folder_appdata() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config"))).unwrap_or_else(|| PathBuf::from("."))
}

impl Penyimpan {
    pub fn baru() -> Penyimpan { Penyimpan::dengan(&folder_appdata(), id_komputer(), kunci_publik(), Box::new(hari_ini)) }
    pub fn dengan(appdata: &Path, mid: String, pk: VerifyingKey, hari: Box<dyn Fn() -> String>) -> Penyimpan {
        Penyimpan { berkas: appdata.join("GC-Ex Lisensi").join("lisensi.json"), mid, pk, hari }
    }
    fn baca(&self) -> Value { std::fs::read(&self.berkas).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({})) }
    fn tulis(&self, v: &Value) -> std::io::Result<()> {
        if let Some(d) = self.berkas.parent() { std::fs::create_dir_all(d)?; }
        std::fs::write(&self.berkas, serde_json::to_string_pretty(v).unwrap_or_default())
    }
    /// `check`: tanggal terbesar yang pernah terlihat dicatat (juga saat gagal) supaya memundurkan jam tidak menghidupkan lisensi kedaluwarsa.
    pub fn periksa(&self, app: &str) -> Hasil {
        let mut st = self.baca();
        let Some(k) = st.get("key").and_then(|v| v.as_str()).map(String::from) else { let mut h = Hasil::gagal("Belum ada lisensi di komputer ini.", None); h.tidak_ada = true; return h; };
        let t = (self.hari)();
        let prev = st.get("last").and_then(|v| v.as_str()).map(String::from);
        if prev.as_deref().is_none_or(|l| t.as_str() > l) { st["last"] = json!(t); let _ = self.tulis(&st); }
        let last = st.get("last").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let acuan = if last.as_str() > t.as_str() { Some(last) } else { prev };
        periksa_dengan(&k, app, acuan.as_deref(), &self.mid, &t, &self.pk)
    }
    pub fn aktifkan(&self, kunci: &str, app: &str) -> Hasil {
        let st = self.baca();
        let t = (self.hari)();
        let r = periksa_dengan(kunci, app, st.get("last").and_then(|v| v.as_str()), &self.mid, &t, &self.pk);
        if r.ok {
            let at = format!("{t}T00:00:00.000Z");
            if let Err(e) = self.tulis(&json!({"key": r.kunci, "at": at, "last": t})) { return Hasil::gagal(format!("Lisensi sah tetapi tidak dapat disimpan: {e}"), r.info); }
        }
        r
    }
    pub fn hapus(&self) { let _ = std::fs::remove_file(&self.berkas); }
}

/// Persetujuan syarat penggunaan, disimpan di `<appData>/GC-Ex/settings.json` (berkas yang sama dengan
/// versi Electron; kunci lain di berkas itu dipertahankan).
pub fn berkas_setelan(appdata: &Path) -> PathBuf { appdata.join("GC-Ex").join("settings.json") }
pub fn syarat_disetujui(appdata: &Path) -> bool {
    std::fs::read(berkas_setelan(appdata)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_some_and(|v| v.get("termsAccepted").and_then(|x| x.as_str()).is_some_and(|t| t >= VERSI_SYARAT))
}
pub fn setujui_syarat(appdata: &Path, waktu_iso: &str) -> std::io::Result<()> {
    let f = berkas_setelan(appdata);
    let mut v: Value = std::fs::read(&f).ok().and_then(|b| serde_json::from_slice(&b).ok()).filter(|v: &Value| v.is_object()).unwrap_or(json!({}));
    v["termsAccepted"] = json!(VERSI_SYARAT); v["termsAcceptedAt"] = json!(waktu_iso);
    if let Some(d) = f.parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(f, serde_json::to_string(&v).unwrap_or_default())
}
