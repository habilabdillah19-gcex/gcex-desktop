//! Semantik angka JavaScript yang dibutuhkan agar keluaran teks identik dengan GC-Ex Block Model HTML.

/// `Number.prototype.toFixed(d)` (|x| < 1e21). Beda dengan `format!("{:.d$}")` Rust hanya pada nilai biner yang TEPAT
/// di tengah: Rust membulatkan ke genap, JS memilih besaran yang lebih besar (mis. 0.0625 → JS "0.063", Rust "0.062").
/// −0 ditulis "0.000" seperti JS.
pub fn to_fixed(x: f64, d: usize) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".into()
        } else if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if x.abs() >= 1e21 {
        return angka(x);
    }
    let neg = x < 0.0;
    let a = x.abs();
    // ekspansi desimal eksak (f64 berhingga punya ekspansi desimal berhingga ≤ 1074 digit pecahan)
    let full = format!("{a:.1100}");
    let dot = full.find('.').unwrap();
    let sisa = &full[dot + 1 + d..];
    let seri = sisa.starts_with('5') && sisa[1..].bytes().all(|b| b == b'0');
    let s = if seri {
        // naikkan digit terakhir (bulat ke atas besaran)
        let mut digit: Vec<u8> = full[..dot + 1 + d].bytes().collect();
        let mut i = digit.len();
        let mut bawa = true;
        while bawa && i > 0 {
            i -= 1;
            if digit[i] == b'.' {
                continue;
            }
            if digit[i] == b'9' {
                digit[i] = b'0';
            } else {
                digit[i] += 1;
                bawa = false;
            }
        }
        let mut t = String::from_utf8(digit).unwrap();
        if bawa {
            t.insert(0, '1');
        }
        if d == 0 {
            t.pop(); // titik
        }
        t
    } else {
        format!("{a:.d$}")
    };
    if neg { format!("-{s}") } else { s }
}

/// `+x.toFixed(d)`
pub fn r_fixed(x: f64, d: usize) -> f64 {
    to_fixed(x, d).parse().unwrap_or(x)
}

/// Digit terpendek yang bolak-balik untuk x > 0, dan letak titik desimal dihitung dari kiri. Diambil dari penulis serde_json,
/// yang memilih digit genap bila nilai tepat di tengah, seperti V8 dan Python; `{:e}` Rust membulatkan ke atas.
pub fn digit(x: f64) -> (String, i32) {
    let s = serde_json::to_string(&x).unwrap();
    let (m, p) = s.split_once('e').unwrap_or((&s, "0"));
    let (bulat, pecah) = m.split_once('.').unwrap_or((m, ""));
    let semua = format!("{bulat}{pecah}");
    let inti = semua.trim_start_matches('0');
    let n = bulat.len() as i32 - (semua.len() - inti.len()) as i32 + p.trim_start_matches('+').parse::<i32>().unwrap();
    (inti.trim_end_matches('0').to_string(), n)
}

/// `String(x)` / `JSON.stringify(x)` untuk angka (JSON menulis NaN dan tak hingga sebagai `null`; itu urusan `json`).
pub fn angka(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    let (digit, n) = digit(x.abs());
    let k = digit.len() as i32;
    let s = if k <= n && n <= 21 {
        digit + &"0".repeat((n - k) as usize)
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digit[..n as usize], &digit[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digit}", "0".repeat(-n as usize))
    } else {
        let t = if k == 1 { digit } else { format!("{}.{}", &digit[..1], &digit[1..]) };
        format!("{t}e{}{}", if n > 0 { '+' } else { '-' }, (n - 1).abs())
    };
    if x < 0.0 { format!("-{s}") } else { s }
}

#[cfg(test)]
mod uji {
    use super::to_fixed;
    #[test]
    fn seperti_js() {
        assert_eq!(to_fixed(0.0625, 3), "0.063");
        assert_eq!(to_fixed(-0.0625, 3), "-0.063");
        assert_eq!(to_fixed(1.0005, 3), "1.000"); // 1.0005 biner < 1.0005
        assert_eq!(to_fixed(-0.0, 3), "0.000");
        assert_eq!(to_fixed(-0.0001, 3), "-0.000");
        assert_eq!(to_fixed(0.5, 0), "1");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(9.9995, 3), "9.999"); // biner di bawah tengah
        assert_eq!(to_fixed(999.9375, 3), "999.938");
        assert_eq!(to_fixed(9100465.552480625, 3), "9100465.552");
        assert_eq!(to_fixed(240.0, 1), "240.0");
        assert_eq!(to_fixed(1e21, 2), "1e+21");
    }
}
