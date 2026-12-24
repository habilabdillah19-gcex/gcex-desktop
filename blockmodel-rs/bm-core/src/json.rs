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
    serde_json::from_str(t.strip_prefix('\u{feff}').unwrap_or(t)).map_err(|e| format!("JSON tidak terbaca ({e})"))
}

/// Teks di `v[kunci]`, atau "" bila tidak ada.
pub fn teks<'a>(v: &'a Value, kunci: &str) -> &'a str {
    v.get(kunci).and_then(Value::as_str).unwrap_or("")
}
/// Bilangan bulat di `v[kunci]`, atau 0.
pub fn bulat(v: &Value, kunci: &str) -> i64 {
    v.get(kunci).and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64))).unwrap_or(0)
}
