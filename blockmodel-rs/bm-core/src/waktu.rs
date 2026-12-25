//! Jam seperti `Date` JavaScript: milidetik sejak 1970, teks ISO (UTC), dan cap nama berkas (jam setempat).
use chrono::{DateTime, Local, SecondsFormat, TimeZone, Utc};

pub fn sekarang() -> i64 {
    Utc::now().timestamp_millis()
}
/// `new Date(ms).toISOString()`
pub fn iso(ms: i64) -> String {
    Utc.timestamp_millis_opt(ms).unwrap().to_rfc3339_opts(SecondsFormat::Millis, true)
}
fn lokal(ms: i64) -> DateTime<Local> {
    Local.timestamp_millis_opt(ms).unwrap()
}
/// `FP.ts`: YYYYMMDD-HHMMSS
pub fn cap(ms: i64) -> String {
    lokal(ms).format("%Y%m%d-%H%M%S").to_string()
}
/// YYYY-MM-DD
pub fn tanggal(ms: i64) -> String {
    lokal(ms).format("%Y-%m-%d").to_string()
}
/// `strftime("%Y-%m-%d %H:%M:%S")`, waktu di gcex_proyek.db
pub fn db(ms: i64) -> String {
    lokal(ms).format("%Y-%m-%d %H:%M:%S").to_string()
}
/// Untuk dibaca pengguna: 24/12/2026 11.05.09
pub fn tampil(ms: i64) -> String {
    lokal(ms).format("%d/%m/%Y %H.%M.%S").to_string()
}
/// Teks ISO → tampilan setempat; teks lain dikembalikan apa adanya.
pub fn tampil_iso(s: &str) -> String {
    DateTime::parse_from_rfc3339(s).map_or_else(|_| s.to_string(), |d| tampil(d.timestamp_millis()))
}
/// YYMMDD, tanggal di nama dig block
pub fn ringkas(ms: i64) -> String {
    lokal(ms).format("%y%m%d").to_string()
}
/// D-Mmm-YY, tanggal di lembar PDF (`lyDateTxt`)
pub fn lembar(ms: i64) -> String {
    lokal(ms).format("%-d-%b-%y").to_string()
}
/// `toLocaleString('id-ID')`
pub fn id(ms: i64) -> String {
    lokal(ms).format("%-d/%-m/%Y, %H.%M.%S").to_string()
}
/// DD-Mmm-YY, kepala file string Surpac
pub fn surpac(ms: i64) -> String {
    lokal(ms).format("%d-%b-%y").to_string()
}
/// `Date.now().toString(36)` dan sejenisnya
pub fn basis36(mut n: u64) -> String {
    let mut r = vec![];
    loop {
        r.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    r.reverse();
    String::from_utf8(r).unwrap()
}
