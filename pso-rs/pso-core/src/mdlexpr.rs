//! Ekspresi atribut kalkulasi Surpac (`IIF(...)`, AND/OR/NOT, perbandingan) — setara `SA.mdlExpr`.
use crate::mdl::Atr;

#[derive(Debug, Clone)]
pub enum Nilai { N(f64), S(String), Nul }
impl Nilai {
    fn benar(&self) -> bool { match self { Nilai::N(x) => *x != 0.0 && !x.is_nan(), Nilai::S(s) => !s.is_empty(), Nilai::Nul => false } }
    fn angka(&self) -> f64 { match self { Nilai::N(x) => *x, Nilai::S(s) => { let t = s.trim(); if t.is_empty() { 0.0 } else { t.parse().unwrap_or(f64::NAN) } } Nilai::Nul => f64::NAN } }
    pub fn ke_teks(&self) -> String { match self { Nilai::N(x) => format!("{x}"), Nilai::S(s) => s.clone(), Nilai::Nul => "null".into() } }
}

#[derive(Debug, Clone)]
enum E { Num(f64), Str(String), Var(String), Un(char, Box<E>), Bin(&'static str, Box<E>, Box<E>), Iif(Box<E>, Box<E>, Box<E>) }

pub struct Fungsi { e: E }

fn longgar_sama(a: &Nilai, b: &Nilai) -> bool {
    match (a, b) {
        (Nilai::Nul, Nilai::Nul) => true,
        (Nilai::Nul, _) | (_, Nilai::Nul) => false,
        (Nilai::S(x), Nilai::S(y)) => x == y,
        _ => a.angka() == b.angka(),
    }
}
fn bandingkan(a: &Nilai, b: &Nilai) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (Nilai::S(x), Nilai::S(y)) => Some(x.cmp(y)),
        _ => a.angka().partial_cmp(&b.angka()),
    }
}

impl Fungsi {
    pub fn eval(&self, r: &dyn Fn(&str) -> Nilai) -> Nilai { ev(&self.e, r) }
}
fn ev(e: &E, r: &dyn Fn(&str) -> Nilai) -> Nilai {
    match e {
        E::Num(x) => Nilai::N(*x),
        E::Str(s) => Nilai::S(s.clone()),
        E::Var(n) => r(n),
        E::Un('!', a) => Nilai::N(if ev(a, r).benar() { 0.0 } else { 1.0 }),
        E::Un(_, a) => Nilai::N(-ev(a, r).angka()),
        E::Iif(c, a, b) => { let (va, vb) = (ev(a, r), ev(b, r)); if ev(c, r).benar() { va } else { vb } }
        E::Bin(op, a, b) => {
            let (va, vb) = (ev(a, r), ev(b, r));
            match *op {
                "&&" => if !va.benar() { va } else { vb },
                "||" => if va.benar() { va } else { vb },
                "==" => Nilai::N(longgar_sama(&va, &vb) as i32 as f64),
                "!=" => Nilai::N(!longgar_sama(&va, &vb) as i32 as f64),
                "<" => Nilai::N(matches!(bandingkan(&va, &vb), Some(std::cmp::Ordering::Less)) as i32 as f64),
                ">" => Nilai::N(matches!(bandingkan(&va, &vb), Some(std::cmp::Ordering::Greater)) as i32 as f64),
                "<=" => Nilai::N(matches!(bandingkan(&va, &vb), Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)) as i32 as f64),
                ">=" => Nilai::N(matches!(bandingkan(&va, &vb), Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)) as i32 as f64),
                "+" => match (&va, &vb) { (Nilai::S(_), _) | (_, Nilai::S(_)) => Nilai::S(format!("{}{}", va.ke_teks(), vb.ke_teks())), _ => Nilai::N(va.angka() + vb.angka()) },
                "-" => Nilai::N(va.angka() - vb.angka()),
                "*" => Nilai::N(va.angka() * vb.angka()),
                _ => Nilai::N(va.angka() / vb.angka()),
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum T { Num(f64), Str(String), Var(String), Iif, Op(&'static str), Lp, Rp, Koma }

pub fn kompilasi(ex: &str, attrs: &[Atr]) -> Result<Fungsi, String> {
    let c: Vec<char> = ex.chars().collect();
    let (mut t, mut i) = (Vec::<T>::new(), 0usize);
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() { i += 1; continue; }
        if ch == '"' || ch == '\'' {
            let j = c[i + 1..].iter().position(|&x| x == ch).ok_or("string tidak tertutup")? + i + 1;
            t.push(T::Str(c[i + 1..j].iter().collect()));
            i = j + 1;
            continue;
        }
        if ch.is_ascii_digit() || (ch == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let mut j = i;
            while j < c.len() && c[j].is_ascii_digit() { j += 1; }
            if j < c.len() && c[j] == '.' && c.get(j + 1).is_some_and(|d| d.is_ascii_digit()) { j += 1; while j < c.len() && c[j].is_ascii_digit() { j += 1; } }
            if j < c.len() && (c[j] == 'e' || c[j] == 'E') {
                let mut k = j + 1;
                if k < c.len() && (c[k] == '+' || c[k] == '-') { k += 1; }
                let k0 = k;
                while k < c.len() && c[k].is_ascii_digit() { k += 1; }
                if k > k0 { j = k; }
            }
            t.push(T::Num(c[i..j].iter().collect::<String>().parse().map_err(|_| "angka tidak sah")?));
            i = j;
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_alphanumeric() || c[j] == '_') { j += 1; }
            let w: String = c[i..j].iter().collect();
            let lw = w.to_lowercase();
            i = j;
            match lw.as_str() {
                "iif" => t.push(T::Iif),
                "and" => t.push(T::Op("&&")),
                "or" => t.push(T::Op("||")),
                "not" => t.push(T::Op("!")),
                _ => match attrs.iter().find(|a| a.name.to_lowercase() == lw) { Some(a) => t.push(T::Var(a.name.clone())), None => return Err(format!("nama tidak dikenal: {w}")) },
            }
            continue;
        }
        let dua: String = c[i..(i + 2).min(c.len())].iter().collect();
        match dua.as_str() {
            ">=" => { t.push(T::Op(">=")); i += 2; continue; }
            "<=" => { t.push(T::Op("<=")); i += 2; continue; }
            "<>" | "!=" => { t.push(T::Op("!=")); i += 2; continue; }
            "==" => { t.push(T::Op("==")); i += 2; continue; }
            _ => {}
        }
        match ch {
            '<' => t.push(T::Op("<")), '>' => t.push(T::Op(">")), '+' => t.push(T::Op("+")), '-' => t.push(T::Op("-")), '*' => t.push(T::Op("*")), '/' => t.push(T::Op("/")),
            '(' => t.push(T::Lp), ')' => t.push(T::Rp), ',' => t.push(T::Koma), '=' => t.push(T::Op("==")),
            _ => return Err(format!("karakter tidak dikenal: {ch}")),
        }
        i += 1;
    }
    let mut ps = Parser { t, p: 0 };
    let e = ps.or()?;
    if ps.p != ps.t.len() { return Err("ekspresi tidak lengkap".into()); }
    Ok(Fungsi { e })
}

struct Parser { t: Vec<T>, p: usize }
impl Parser {
    fn lihat(&self) -> Option<&T> { self.t.get(self.p) }
    fn op(&mut self, ops: &[&'static str]) -> Option<&'static str> {
        if let Some(T::Op(o)) = self.lihat() { if ops.contains(o) { let o = *o; self.p += 1; return Some(o); } }
        None
    }
    fn bin(&mut self, ops: &[&'static str], turun: fn(&mut Parser) -> Result<E, String>) -> Result<E, String> {
        let mut a = turun(self)?;
        while let Some(o) = self.op(ops) { let b = turun(self)?; a = E::Bin(o, Box::new(a), Box::new(b)); }
        Ok(a)
    }
    fn or(&mut self) -> Result<E, String> { self.bin(&["||"], Parser::and) }
    fn and(&mut self) -> Result<E, String> { self.bin(&["&&"], Parser::eq) }
    fn eq(&mut self) -> Result<E, String> { self.bin(&["==", "!="], Parser::rel) }
    fn rel(&mut self) -> Result<E, String> { self.bin(&["<", ">", "<=", ">="], Parser::add) }
    fn add(&mut self) -> Result<E, String> { self.bin(&["+", "-"], Parser::mul) }
    fn mul(&mut self) -> Result<E, String> { self.bin(&["*", "/"], Parser::un) }
    fn un(&mut self) -> Result<E, String> {
        if let Some(o) = self.op(&["!", "-", "+"]) { let a = self.un()?; return Ok(match o { "!" => E::Un('!', Box::new(a)), "-" => E::Un('-', Box::new(a)), _ => a }); }
        self.prim()
    }
    fn prim(&mut self) -> Result<E, String> {
        let t = self.t.get(self.p).cloned().ok_or("ekspresi tidak lengkap")?;
        self.p += 1;
        match t {
            T::Num(x) => Ok(E::Num(x)),
            T::Str(s) => Ok(E::Str(s)),
            T::Var(v) => Ok(E::Var(v)),
            T::Lp => { let e = self.or()?; if self.lihat() != Some(&T::Rp) { return Err("kurung tidak tertutup".into()); } self.p += 1; Ok(e) }
            T::Iif => {
                if self.lihat() != Some(&T::Lp) { return Err("IIF butuh kurung".into()); }
                self.p += 1;
                let c = self.or()?;
                if self.lihat() != Some(&T::Koma) { return Err("IIF butuh 3 argumen".into()); }
                self.p += 1;
                let a = self.or()?;
                if self.lihat() != Some(&T::Koma) { return Err("IIF butuh 3 argumen".into()); }
                self.p += 1;
                let b = self.or()?;
                if self.lihat() != Some(&T::Rp) { return Err("kurung tidak tertutup".into()); }
                self.p += 1;
                Ok(E::Iif(Box::new(c), Box::new(a), Box::new(b)))
            }
            _ => Err("ekspresi tidak sah".into()),
        }
    }
}
