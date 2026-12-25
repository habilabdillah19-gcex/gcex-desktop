//! Kemasan berhash berkas folder proyek (`FP.pack` / `FP.unpack`): `{meta…,"hash":"…","body":<json>}`.
//! Hash dihitung dari teks body persis seperti tertulis, sehingga berkas terpotong atau rusak ketahuan.
use crate::json;
use serde_json::Value;

/// `FP.hash`: dua FNV atas unit UTF-16.
pub fn hash(s: &str) -> String {
    let n = s.encode_utf16().count() as u32;
    let (mut a, mut b) = (0x811c_9dc5u32, 0x0100_0193 ^ n);
    for c in s.encode_utf16() {
        a = (a ^ c as u32).wrapping_mul(16_777_619);
        b = (b ^ c as u32).wrapping_mul(2_246_822_507);
    }
    format!("{a:x}-{b:x}-{}", basis36(n))
}

pub fn basis36(mut n: u32) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

/// Meta (objek, tanpa hash) + teks body → teks berkas.
pub fn kemas(mut meta: Value, body: &str) -> String {
    meta["hash"] = hash(body).into();
    let m = json::tulis(&meta);
    format!("{},\"body\":{body}}}", &m[..m.len() - 1])
}

#[derive(Debug, Clone)]
pub struct Isi {
    pub meta: Value,
    pub body: Value,
}

const PISAH: &str = ",\"body\":";

pub fn buka(t: &str) -> Result<Isi, String> {
    let i = t.find(PISAH).ok_or("format file tidak dikenali")?;
    let meta = json::baca(&format!("{}}}", &t[..i])).map_err(|_| "format file tidak dikenali")?;
    let body = t.trim_end().strip_suffix('}').filter(|b| b.len() >= i + PISAH.len()).ok_or("file terpotong")?[i + PISAH.len()..].trim_end();
    let h = json::teks(&meta, "hash");
    if !h.is_empty() && hash(body) != h {
        return Err("isi file tidak cocok dengan hash (rusak / terpotong)".into());
    }
    Ok(Isi { body: json::baca(body)?, meta })
}

/// Meta saja, dari awal teks berkas (boleh terpotong sesudah `"body":`).
pub fn meta_saja(t: &str) -> Option<Value> {
    json::baca(&format!("{}}}", &t[..t.find(PISAH)?])).ok()
}

fn sulih(s: &str) -> String {
    // seperti /[^A-Za-z0-9_-]+/g → '_'
    let mut o = String::new();
    let mut lain = false;
    for c in s.chars() {
        let ok = c.is_ascii_alphanumeric() || c == '_' || c == '-';
        if ok {
            o.push(c);
        } else if !lain {
            o.push('_');
        }
        lain = !ok;
    }
    o
}
/// `FP.slug`: nama pengguna di nama berkas cadangan.
pub fn slug(s: &str) -> String {
    let o: String = sulih(s).chars().take(30).collect();
    if o.is_empty() { "x".into() } else { o }
}
/// `slug` prj.js: nama berkas `.prj`.
pub fn slug_prj(s: &str) -> String {
    let o = sulih(if s.is_empty() { "proyek" } else { s });
    let o = o.trim_matches('_');
    if o.is_empty() { "proyek".into() } else { o.into() }
}
/// Nama berkas `.dh3d` (`SA.downloadProj`).
pub fn slug_dh3d(s: &str) -> String {
    sulih(s)
}
