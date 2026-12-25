//! Berkas `.prj`: arsip ZIP standar berisi manifest, `proyek.dh3d`, dan (opsional) file sumber block model (`prj.js`).
use crate::{json, proyek::Proyek, waktu};
use flate2::{Compression, Crc, read::DeflateDecoder, write::DeflateEncoder};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const APP: &str = "GC-Ex Block Model";
const MAKS: u64 = 4_290_000_000;

pub struct Berkas {
    pub nama: String,
    cara: u16,
    ukuran_arsip: u64,
    pub ukuran: u64,
    letak: u64,
    crc: u32,
    /// catatannya di direktori arsip, apa adanya
    pusat: Vec<u8>,
}

pub struct Arsip {
    f: File,
    pub berkas: Vec<Berkas>,
    pub manifest: Value,
}

fn u16_(b: &[u8], i: usize) -> Result<u16, String> {
    b.get(i..i + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap())).ok_or("direktori arsip rusak".into())
}
fn u32_(b: &[u8], i: usize) -> Result<u32, String> {
    b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).ok_or("direktori arsip rusak".into())
}
fn io(e: std::io::Error) -> String {
    format!("file tidak terbaca ({e})")
}

/// Teks project di memori dibatasi; arsip kecil yang mengembang tanpa batas ditolak, bukan menghabiskan memori.
/// HTML sendiri tidak bisa membuka teks sebesar ini (batas teks peramban ±512 MB).
const TEKS_MAKS: usize = 1 << 30;
struct Terbatas(Vec<u8>);
impl Write for Terbatas {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.0.len() + b.len() > TEKS_MAKS {
            return Err(std::io::Error::other("isi proyek lebih dari 1 GB"));
        }
        self.0.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Arsip {
    pub fn buka(p: &Path) -> Result<Arsip, String> {
        let mut a = Self::buka_zip(p)?;
        let m = a.teks("gcex_prj.json").ok().and_then(|t| json::baca(&t).ok()).filter(|m| json::teks(m, "format") == "gcex-prj");
        a.manifest = m.ok_or("bukan file proyek GC-Ex (.prj)")?;
        let app = json::teks(&a.manifest, "app");
        if !app.is_empty() && app != APP {
            return Err(format!("file ini proyek {app}. Buka dengan aplikasi {app}."));
        }
        Ok(a)
    }
    /// Daftar isi zip apa saja, tanpa memeriksa manifesnya.
    pub fn buka_zip(p: &Path) -> Result<Arsip, String> {
        let mut f = File::open(p).map_err(io)?;
        let n = f.metadata().map_err(io)?.len();
        let ekor = n.min(66_000);
        f.seek(SeekFrom::Start(n - ekor)).map_err(io)?;
        let mut b = vec![0; ekor as usize];
        f.read_exact(&mut b).map_err(io)?;
        let i = (0..(b.len() + 1).saturating_sub(22)).rev().find(|&i| b[i..].starts_with(b"PK\x05\x06")).ok_or("bukan arsip .prj / zip yang valid")?;
        let (jml, uk, awal) = (u16_(&b, i + 10)?, u32_(&b, i + 12)? as u64, u32_(&b, i + 16)? as u64);
        if awal + uk > n {
            return Err("direktori arsip rusak".into());
        }
        f.seek(SeekFrom::Start(awal)).map_err(io)?;
        let mut c = vec![0; uk as usize];
        f.read_exact(&mut c).map_err(io)?;
        let (mut p, mut berkas) = (0usize, vec![]);
        for _ in 0..jml {
            if u32_(&c, p)? != 0x0201_4b50 {
                return Err("direktori arsip rusak".into());
            }
            let (nl, xl, cl) = (u16_(&c, p + 28)? as usize, u16_(&c, p + 30)? as usize, u16_(&c, p + 32)? as usize);
            let nama = c.get(p + 46..p + 46 + nl).ok_or("direktori arsip rusak")?;
            berkas.push(Berkas {
                nama: String::from_utf8_lossy(nama).into_owned(),
                cara: u16_(&c, p + 10)?,
                crc: u32_(&c, p + 16)?,
                ukuran_arsip: u32_(&c, p + 20)? as u64,
                ukuran: u32_(&c, p + 24)? as u64,
                letak: u32_(&c, p + 42)? as u64,
                pusat: c.get(p..p + 46 + nl + xl + cl).ok_or("direktori arsip rusak")?.to_vec(),
            });
            p += 46 + nl + xl + cl;
        }
        Ok(Arsip { f, berkas, manifest: Value::Null })
    }

    /// Salin isi satu berkas ke `keluar`; CRC diperiksa.
    pub fn salin(&self, nama: &str, keluar: &mut dyn Write) -> Result<(), String> {
        let e = self.berkas.iter().find(|e| e.nama == nama).ok_or(format!("{nama} tidak ada di arsip"))?;
        let mut f = self.f.try_clone().map_err(io)?;
        f.seek(SeekFrom::Start(e.letak)).map_err(io)?;
        let mut h = [0; 30];
        f.read_exact(&mut h).map_err(io)?;
        if !h.starts_with(b"PK\x03\x04") {
            return Err(format!("header file rusak: {nama}"));
        }
        f.seek(SeekFrom::Current(u16_(&h, 26)? as i64 + u16_(&h, 28)? as i64)).map_err(io)?;
        let mentah = BufReader::with_capacity(1 << 18, f).take(e.ukuran_arsip);
        let mut r: Box<dyn Read> = match e.cara {
            0 => Box::new(mentah),
            8 => Box::new(DeflateDecoder::new(mentah)),
            c => return Err(format!("metode kompresi tidak didukung ({c}) untuk {nama}")),
        };
        let (mut crc, mut b) = (Crc::new(), vec![0; 1 << 18]);
        loop {
            let n = r.read(&mut b).map_err(|_| format!("isi arsip rusak: {nama}"))?;
            if n == 0 {
                break;
            }
            crc.update(&b[..n]);
            keluar.write_all(&b[..n]).map_err(|e| format!("gagal menulis ({e})"))?;
        }
        if crc.sum() != e.crc {
            return Err(format!("isi arsip rusak: {nama}"));
        }
        Ok(())
    }

    /// Arsip yang sama dengan isi beberapa berkas diganti; berkas lain disalin tanpa dibuka.
    pub fn ganti(&self, baru: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
        let (mut o, mut cd) = (vec![], vec![]);
        for e in &self.berkas {
            if e.ukuran_arsip.max(e.letak) >= u32::MAX as u64 {
                return Err("arsip lebih dari 4 GB".into());
            }
            let mut p = e.pusat.clone();
            let isi = if let Some((_, b)) = baru.iter().find(|x| x.0 == e.nama) {
                let mut z = DeflateEncoder::new(vec![], Compression::default());
                z.write_all(b).and_then(|_| z.finish()).map(|z| {
                    let mut c = Crc::new();
                    c.update(b);
                    p[10..12].copy_from_slice(&8u16.to_le_bytes());
                    for (i, x) in [c.sum(), z.len() as u32, b.len() as u32].into_iter().enumerate() {
                        p[16 + 4 * i..20 + 4 * i].copy_from_slice(&x.to_le_bytes());
                    }
                    z
                })
            } else {
                let mut f = self.f.try_clone().map_err(io)?;
                f.seek(SeekFrom::Start(e.letak)).map_err(io)?;
                let mut h = [0; 30];
                f.read_exact(&mut h).map_err(io)?;
                f.seek(SeekFrom::Current(u16_(&h, 26)? as i64 + u16_(&h, 28)? as i64)).map_err(io)?;
                let mut z = vec![];
                f.take(e.ukuran_arsip).read_to_end(&mut z).map(|_| z)
            }
            .map_err(io)?;
            p[8] &= !8; // ukuran ditulis di kepala, bukan sesudah datanya
            p[42..46].copy_from_slice(&(o.len() as u32).to_le_bytes());
            // versi, bendera, cara, jam, tanggal, crc, dua ukuran, panjang nama; tanpa data tambahan
            o.extend(b"PK\x03\x04");
            o.extend(&p[6..30]);
            o.extend([0; 2]);
            o.extend(&p[46..46 + u16_(&p, 28)? as usize]);
            o.extend(isi);
            cd.extend(p);
        }
        let awal = o.len() as u32;
        o.extend(&cd);
        penutup(&mut o, self.berkas.len() as u16, cd.len() as u32, awal);
        Ok(o)
    }

    pub fn teks(&self, nama: &str) -> Result<String, String> {
        let mut b = Terbatas(vec![]);
        self.salin(nama, &mut b)?;
        String::from_utf8(b.0).map_err(|_| format!("{nama} bukan teks UTF-8"))
    }

    pub fn proyek(&self) -> Result<Proyek, String> {
        if !self.berkas.iter().any(|b| b.nama == "proyek.dh3d") {
            return Err("isi proyek (proyek.dh3d) tidak ada di arsip".into());
        }
        Proyek::dari_dh3d(&self.teks("proyek.dh3d")?)
    }

    /// File sumber block model di dalam arsip: (nama tanpa folder, ukuran).
    pub fn sumber(&self) -> Vec<(String, u64)> {
        self.berkas.iter().filter(|b| b.ukuran > 0).filter_map(|b| Some((b.nama.strip_prefix("sumber/")?.to_string(), b.ukuran))).collect()
    }
}

struct Hitung<W: Write> {
    w: W,
    n: u64,
}
impl<W: Write> Write for Hitung<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let k = self.w.write(b)?;
        self.n += k as u64;
        Ok(k)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.w.flush()
    }
}

/// Tulis `.prj`. `sumber` = (nama tercatat, lokasi). Pemanggil menulis ke berkas sementara lalu mengganti nama.
pub fn tulis<W: Write + Seek>(keluar: W, p: &Proyek, oleh: &str, sumber: Option<(&str, &Path)>, jam: i64) -> Result<u64, String> {
    let g = |e: std::io::Error| format!("gagal menulis ({e})");
    let mut nama = vec!["proyek.dh3d".to_string()];
    let mut src = Value::Null;
    if let Some((n, l)) = sumber {
        src = json!({"name": n, "size": l.metadata().map_err(io)?.len()});
        nama.push(format!("sumber/{n}"));
    }
    let man = json!({"format": "gcex-prj", "version": 1, "app": APP, "name": p.nama, "createdAt": waktu::iso(jam), "createdBy": oleh, "files": nama, "src": src,
        "note": format!("Buka di {APP}: jendela awal › Buka file proyek (.prj), atau menu Proyek › Buka file .prj.")});
    let (man, isi) = (serde_json::to_string_pretty(&man).unwrap(), p.ke_dh3d());
    let mut w = Hitung { w: keluar, n: 0 };
    let mut cd = vec![];
    let mut jml = 0u16;
    let (dt, tt) = dos(jam);
    let mut masuk = |nama: &str, mut r: Box<dyn Read>, kempa: bool| -> Result<(), String> {
        let letak = w.n;
        let mut h = vec![];
        h.extend(b"PK\x03\x04");
        for x in [20u16, 0x0800, if kempa { 8 } else { 0 }, tt, dt] {
            h.extend(x.to_le_bytes());
        }
        h.extend([0; 12]); // crc + ukuran, diisi sesudah datanya lewat
        h.extend((nama.len() as u16).to_le_bytes());
        h.extend([0; 2]);
        w.write_all(&h).map_err(g)?;
        w.write_all(nama.as_bytes()).map_err(g)?;
        let awal = w.n;
        let (mut crc, mut n, mut b) = (Crc::new(), 0u64, vec![0; 1 << 18]);
        {
            let mut e: Box<dyn Write> = if kempa { Box::new(DeflateEncoder::new(&mut w, Compression::default())) } else { Box::new(&mut w) };
            loop {
                let k = r.read(&mut b).map_err(io)?;
                if k == 0 {
                    break;
                }
                crc.update(&b[..k]);
                n += k as u64;
                e.write_all(&b[..k]).map_err(g)?;
            }
            e.flush().map_err(g)?;
        }
        let arsip = w.n - awal;
        if w.n > MAKS || n > MAKS {
            return Err(format!("Arsip melebihi 4 GB (file {nama}). Jangan sertakan file sumber, atau bagikan lewat folder proyek."));
        }
        let mut ukur = vec![];
        for x in [crc.sum(), arsip as u32, n as u32] {
            ukur.extend(x.to_le_bytes());
        }
        w.w.seek(SeekFrom::Start(letak + 14)).map_err(g)?;
        w.w.write_all(&ukur).map_err(g)?;
        w.w.seek(SeekFrom::End(0)).map_err(g)?;
        cd.extend(b"PK\x01\x02");
        cd.extend(20u16.to_le_bytes());
        cd.extend(&h[4..14]);
        cd.extend(&ukur);
        cd.extend((nama.len() as u16).to_le_bytes());
        cd.extend([0; 12]);
        cd.extend((letak as u32).to_le_bytes());
        cd.extend(nama.as_bytes());
        jml += 1;
        Ok(())
    };
    masuk("gcex_prj.json", Box::new(std::io::Cursor::new(man)), false)?;
    masuk("proyek.dh3d", Box::new(std::io::Cursor::new(isi)), true)?;
    if let Some((n, l)) = sumber {
        masuk(&format!("sumber/{n}"), Box::new(File::open(l).map_err(io)?), false)?;
    }
    let awal = w.n as u32;
    w.write_all(&cd).map_err(g)?;
    let mut z = vec![];
    penutup(&mut z, jml, cd.len() as u32, awal);
    w.write_all(&z).map_err(g)?;
    w.flush().map_err(g)?;
    Ok(w.n)
}

fn penutup(z: &mut Vec<u8>, jml: u16, cd: u32, awal: u32) {
    z.extend(b"PK\x05\x06\0\0\0\0");
    z.extend(jml.to_le_bytes());
    z.extend(jml.to_le_bytes());
    z.extend(cd.to_le_bytes());
    z.extend(awal.to_le_bytes());
    z.extend([0; 2]);
}
/// Tanggal dan jam gaya DOS dari cap waktu setempat.
fn dos(ms: i64) -> (u16, u16) {
    let c = waktu::cap(ms);
    let n = |a: usize, b: usize| c[a..b].parse::<u16>().unwrap();
    (((n(0, 4).max(1980) - 1980) << 9) | (n(4, 6) << 5) | n(6, 8), (n(9, 11) << 11) | (n(11, 13) << 5) | (n(13, 15) >> 1))
}
