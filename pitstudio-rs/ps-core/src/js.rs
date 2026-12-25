//! Semantik angka JavaScript yang dibutuhkan agar keluaran teks identik dengan Pit Studio HTML.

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
        return format!("{x}");
    }
    let neg = x < 0.0;
    let a = x.abs();
    // nilai tepat di tengah hanya mungkin bila punya persis d + 1 digit biner pecahan; selain itu pembulatan Rust sama
    if d < 60 && (a * (1u64 << (d + 1)) as f64).fract() != 0.0 {
        return format!("{x:.d$}");
    }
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
    }
}
