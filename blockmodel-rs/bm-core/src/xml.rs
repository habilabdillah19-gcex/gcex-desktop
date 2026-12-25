//! Pohon XML kecil untuk menyunting bagian workbook Excel: teks dan atribut disimpan apa adanya (masih ter-escape).
#[derive(Debug, Clone, PartialEq)]
pub enum Isi {
    El(Elemen),
    /// teks, komentar, CDATA, dan lainnya, apa adanya
    Teks(String),
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Elemen {
    pub nama: String,
    pub atr: Vec<(String, String)>,
    pub anak: Vec<Isi>,
}
/// Dokumen: pembuka (deklarasi, komentar) dan akarnya.
pub struct Dokumen {
    kepala: String,
    pub akar: Elemen,
}

pub fn lolos(t: &str) -> String {
    t.chars().filter(|c| *c >= ' ' || matches!(c, '\t' | '\n' | '\r')).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
pub fn buka_lolos(t: &str) -> String {
    let (mut o, mut s) = (String::new(), t);
    while let Some(i) = s.find('&') {
        o += &s[..i];
        s = &s[i..];
        let Some(j) = s.find(';') else { break };
        let k = &s[1..j];
        let c = match k {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => k.strip_prefix("#x").map(|h| u32::from_str_radix(h, 16)).or(k.strip_prefix('#').map(|d| d.parse())).and_then(|n| n.ok()).and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                o.push(c);
                s = &s[j + 1..];
            }
            None => {
                o.push('&');
                s = &s[1..];
            }
        }
    }
    o + s
}

impl Elemen {
    /// nama tanpa awalan ruang nama
    pub fn lokal(&self) -> &str {
        self.nama.rsplit(':').next().unwrap()
    }
    /// awalan ruang nama beserta titik duanya, atau kosong
    pub fn awalan(&self) -> &str {
        &self.nama[..self.nama.len() - self.lokal().len()]
    }
    pub fn baru(awalan: &str, nama: &str) -> Elemen {
        Elemen { nama: format!("{awalan}{nama}"), ..Default::default() }
    }
    pub fn a(&self, k: &str) -> Option<&str> {
        self.atr.iter().find(|x| x.0 == k).map(|x| x.1.as_str())
    }
    pub fn setel(&mut self, k: &str, v: &str) {
        let v = lolos(v);
        match self.atr.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 = v,
            None => self.atr.push((k.into(), v)),
        }
    }
    pub fn el(&self) -> impl Iterator<Item = &Elemen> {
        self.anak.iter().filter_map(|i| if let Isi::El(e) = i { Some(e) } else { None })
    }
    pub fn cari(&self, nama: &str) -> Option<&Elemen> {
        self.el().find(|e| e.lokal() == nama)
    }
    pub fn cari_mut(&mut self, nama: &str) -> Option<&mut Elemen> {
        self.anak.iter_mut().find_map(|i| if let Isi::El(e) = i { (e.lokal() == nama).then_some(e) } else { None })
    }
    /// Gabungan teks semua turunan `t`, kecuali di dalam `kecuali`
    pub fn teks_t(&self, kecuali: &str) -> String {
        let mut o = String::new();
        for e in self.el().filter(|e| e.lokal() != kecuali) {
            o += &if e.lokal() == "t" { e.teks() } else { e.teks_t(kecuali) };
        }
        o
    }
    pub fn teks(&self) -> String {
        self.anak
            .iter()
            .filter_map(|i| if let Isi::Teks(t) = i { Some(t) } else { None })
            .filter(|t| !t.starts_with("<!--"))
            .map(|t| t.strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")).map_or_else(|| buka_lolos(t), String::from))
            .collect()
    }
    fn tulis(&self, o: &mut String) {
        *o += "<";
        *o += &self.nama;
        for (k, v) in &self.atr {
            *o += &format!(" {k}=\"{v}\"");
        }
        if self.anak.is_empty() {
            *o += "/>";
            return;
        }
        *o += ">";
        for i in &self.anak {
            match i {
                Isi::El(e) => e.tulis(o),
                Isi::Teks(t) => *o += t,
            }
        }
        *o += &format!("</{}>", self.nama);
    }
}

pub fn baca(b: &[u8]) -> Result<Dokumen, String> {
    let g = || "XML di dalam workbook rusak".to_string();
    let s = std::str::from_utf8(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b)).map_err(|_| "XML di dalam workbook bukan UTF-8")?;
    let (mut i, mut kepala, mut tumpuk, mut akar) = (0, String::new(), Vec::<Elemen>::new(), None);
    while i < s.len() {
        let r = &s[i..];
        let khusus = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>"), ("<!", ">")].iter().find(|x| r.starts_with(x.0));
        let n = match khusus {
            Some((_, z)) => r.find(z).ok_or_else(g)? + z.len(),
            None if !r.starts_with('<') => r.find('<').unwrap_or(r.len()),
            None => 0,
        };
        if n > 0 {
            match tumpuk.last_mut() {
                Some(e) => e.anak.push(Isi::Teks(r[..n].into())),
                None if akar.is_none() => kepala += &r[..n],
                None => {}
            }
            i += n;
            continue;
        }
        if r.starts_with("</") {
            let j = r.find('>').ok_or_else(g)?;
            let e = tumpuk.pop().filter(|e| e.nama == r[2..j].trim()).ok_or_else(g)?;
            match tumpuk.last_mut() {
                Some(p) => p.anak.push(Isi::El(e)),
                None => akar = Some(e),
            }
            i += j + 1;
            continue;
        }
        let j = 1 + r[1..].find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>').ok_or_else(g)?;
        let mut e = Elemen { nama: r[1..j].into(), ..Default::default() };
        let mut k = j;
        let kosong = loop {
            k += r[k..].len() - r[k..].trim_start().len();
            let t = &r[k..];
            if t.starts_with("/>") {
                k += 2;
                break true;
            }
            if t.starts_with('>') {
                k += 1;
                break false;
            }
            let q = t.find('=').ok_or_else(g)?;
            let v = t[q + 1..].trim_start();
            let petik = v.chars().next().filter(|c| matches!(c, '"' | '\'')).ok_or_else(g)?;
            let u = v[1..].find(petik).ok_or_else(g)?;
            e.atr.push((t[..q].trim().into(), v[1..1 + u].replace('"', "&quot;")));
            k += t.len() - v.len() + u + 2;
        };
        i += k;
        if !kosong {
            tumpuk.push(e);
        } else {
            match tumpuk.last_mut() {
                Some(p) => p.anak.push(Isi::El(e)),
                None => akar = Some(e),
            }
        }
    }
    let akar = akar.filter(|_| tumpuk.is_empty()).ok_or_else(g)?;
    Ok(Dokumen { kepala, akar })
}
impl Dokumen {
    pub fn tulis(&self) -> Vec<u8> {
        let mut o = self.kepala.clone();
        self.akar.tulis(&mut o);
        o.into_bytes()
    }
}
