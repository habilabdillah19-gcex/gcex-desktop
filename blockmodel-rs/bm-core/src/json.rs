//! JSON gaya `JSON.stringify` (tanpa spasi, angka gaya JS), supaya teks dan hash isinya sama dengan GC-Ex HTML.
use crate::js;
use serde_json::Value;

pub fn tulis(v: &Value) -> String {
    let mut s = String::new();
    isi(v, &mut s);
    s
}

fn isi(v: &Value, s: &mut String) {
    match v {
        Value::Number(n) => match n.as_f64() {
            _ if n.is_i64() || n.is_u64() => s.push_str(&n.to_string()),
            Some(x) if x.is_finite() => s.push_str(&js::angka(x)),
            _ => s.push_str("null"),
        },
        Value::Array(a) => {
            s.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                isi(x, s);
            }
            s.push(']');
        }
        Value::Object(o) => {
            s.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&serde_json::to_string(k).unwrap());
                s.push(':');
                isi(x, s);
            }
            s.push('}');
        }
        // null, true / false, teks: aturan lolosnya sama dengan JSON.stringify
        _ => s.push_str(&serde_json::to_string(v).unwrap()),
    }
}

/// `JSON.parse(await file.text())`: BOM di depan diabaikan.
pub fn baca(t: &str) -> Result<Value, String> {
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    serde_json::from_str(t).or_else(|e| serde_json::from_str(&tanpa_surogat(t).ok_or(e)?)).map_err(|e| format!("JSON tidak terbaca ({e})"))
}

/// JS boleh menulis separuh emoji (`\ud83d` tanpa pasangannya, mis. nama yang terpotong 40 karakter); serde_json menolaknya.
/// Separuh itu diganti U+FFFD. `None` = tidak ada yang diganti.
fn tanpa_surogat(t: &str) -> Option<String> {
    let b = t.as_bytes();
    let kode = |i: usize| b.get(i..i + 6).filter(|s| s.starts_with(b"\\u")).and_then(|s| u16::from_str_radix(std::str::from_utf8(&s[2..]).ok()?, 16).ok());
    let (mut o, mut dari, mut i) = (String::new(), 0, 0);
    while i < b.len() {
        if b[i] != b'\\' {
            i += 1;
            continue;
        }
        match kode(i) {
            Some(0xD800..=0xDBFF) if matches!(kode(i + 6), Some(0xDC00..=0xDFFF)) => i += 12,
            Some(0xD800..=0xDFFF) => {
                o.push_str(&t[dari..i]);
                o.push_str("\\ufffd");
                i += 6;
                dari = i;
            }
            _ => i += 2,
        }
    }
    (dari > 0).then(|| o + &t[dari..])
}

/// Teks di `v[kunci]`, atau "" bila tidak ada.
pub fn teks<'a>(v: &'a Value, kunci: &str) -> &'a str {
    v.get(kunci).and_then(Value::as_str).unwrap_or("")
}
/// Bilangan bulat di `v[kunci]`, atau 0.
pub fn bulat(v: &Value, kunci: &str) -> i64 {
    v.get(kunci).and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64))).unwrap_or(0)
}
