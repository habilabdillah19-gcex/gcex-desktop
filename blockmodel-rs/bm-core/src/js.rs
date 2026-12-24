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

/// Angka untuk JSON seperti `JSON.stringify`: bilangan bulat tanpa pecahan, NaN dan tak hingga menjadi null.
pub fn nilai(v: f64) -> serde_json::Value {
    if v.fract() == 0.0 && v.abs() < 9e15 { (v as i64).into() } else { v.into() }
}
pub fn larik(v: &[f64]) -> Vec<serde_json::Value> {
    v.iter().map(|&x| nilai(x)).collect()
}
/// Pemisah ribuan titik.
pub fn ribuan(n: usize) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(c);
    }
    o
}
/// `toLocaleString('id-ID')` dengan `d` desimal; tak terdefinisi = "-"
pub fn ribuan_id(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "-".into();
    }
    let t = to_fixed(v.abs(), d);
    let (a, b) = t.split_once('.').unwrap_or((&t, ""));
    let koma = if b.is_empty() { String::new() } else { format!(",{b}") };
    let nol = t.chars().all(|c| "0.".contains(c));
    format!("{}{}{koma}", if v < 0.0 && !nol { "-" } else { "" }, ribuan(a.parse().unwrap_or(0)))
}
/// `Number(s)`
pub fn number(s: &str) -> f64 {
    let s = s.trim();
    match s {
        "" => 0.0,
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ => awal_angka(s).filter(|&n| n == s.len()).map_or(f64::NAN, |_| s.parse().unwrap_or(f64::NAN)),
    }
}
/// `parseFloat(s)`
pub fn parse_float(s: &str) -> f64 {
    let s = s.trim_start();
    awal_angka(s).map_or(f64::NAN, |n| s[..n].parse().unwrap_or(f64::NAN))
}
/// Panjang angka desimal di awal teks: `[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?`
pub fn awal_angka(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let digit = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let a = matches!(b.first(), Some(b'+' | b'-')) as usize;
    let mut i = digit(a);
    let mut ada = i > a;
    if b.get(i) == Some(&b'.') {
        let j = digit(i + 1);
        if ada || j > i + 1 {
            ada = true;
            i = j;
        }
    }
    if !ada {
        return None;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let e = i + 1 + matches!(b.get(i + 1), Some(b'+' | b'-')) as usize;
        let j = digit(e);
        if j > e {
            i = j;
        }
    }
    Some(i)
}
/// `+x.toPrecision(p)`: nilai tepat di tengah dibulatkan menjauhi nol, seperti JS.
pub fn r_precision(x: f64, p: usize) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let a = x.abs();
    // ekspansi desimal eksak tanpa nol di depan
    let full = format!("{a:.1100}");
    let (bulat, pecah) = full.split_once('.').unwrap();
    let semua = format!("{bulat}{pecah}");
    let nol = semua.len() - semua.trim_start_matches('0').len();
    let mut n: u64 = semua[nol..nol + p].parse().unwrap();
    if semua.as_bytes().get(nol + p).is_some_and(|&c| c >= b'5') {
        n += 1;
    }
    let e = bulat.len() as i64 - nol as i64 - p as i64;
    let v: f64 = format!("{n}e{e}").parse().unwrap();
    if x < 0.0 { -v } else { v }
}

#[cfg(test)]
mod uji {
    use super::*;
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
    #[test]
    fn angka_dari_teks() {
        assert_eq!([0.125, 125.0, 9.96, 0.00125, 1234.0].map(|v| r_precision(v, 2)), [0.13, 130.0, 10.0, 0.0013, 1200.0]);
        assert_eq!((parse_float("1.5abc"), parse_float(".5e"), number(""), number(" 2e1 ")), (1.5, 0.5, 0.0, 20.0));
        assert!(number("1a").is_nan() && parse_float(".").is_nan() && parse_float("-").is_nan());
        assert_eq!((ribuan(1234567), ribuan(999)), ("1.234.567".into(), "999".into()));
    }
}

/// `localeCompare` untuk teks biasa (urutan ICU bawaan): tanda baca, angka, huruf; huruf kecil sebelum besar hanya bila selebihnya sama
pub fn banding_lokal(a: &str, b: &str) -> std::cmp::Ordering {
    const TANDA: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    let utama = |c: char| -> u32 {
        match TANDA.chars().position(|t| t == c) {
            Some(i) => i as u32,
            None if c.is_ascii_digit() => 100 + c as u32,
            None if c.is_control() => 0,
            None => 1000 + c.to_lowercase().next().unwrap_or(c) as u32,
        }
    };
    a.chars().map(utama).cmp(b.chars().map(utama)).then_with(|| a.chars().map(char::is_uppercase).cmp(b.chars().map(char::is_uppercase)))
}
