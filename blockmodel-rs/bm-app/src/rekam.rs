//! Rekam jendela ke video AVI (Motion JPEG, 5 gambar per detik). Bingkai yang terlewat ditulis kosong: pemutar
//! mengulang gambar sebelumnya, jadi lama video sama dengan lama rekaman.
use eframe::egui::ColorImage;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::{Duration, Instant};

pub const FPS: u32 = 5;

struct Avi {
    w: BufWriter<File>,
    ukuran: [u32; 2],
    /// (letak dari "movi", panjang) tiap bingkai
    daftar: Vec<(u32, u32)>,
    maks: u32,
}
const MOVI: u64 = 220;
impl Avi {
    fn buat(f: &Path, ukuran: [u32; 2]) -> std::io::Result<Avi> {
        let mut a = Avi { w: BufWriter::new(File::create(f)?), ukuran, daftar: vec![], maks: 0 };
        a.kepala(0)?;
        Ok(a)
    }
    /// Panjang tetap 224 byte: RIFF, hdrl (avih, strh, strf), kepala movi.
    fn kepala(&mut self, movi: u32) -> std::io::Result<()> {
        let (n, [l, t]) = (self.daftar.len() as u32, self.ukuran);
        let total = MOVI as u32 + 4 + movi + 16 * n;
        let mut b: Vec<u8> = vec![];
        let teks = |b: &mut Vec<u8>, s: &[u8; 4]| b.extend(s);
        let u = |b: &mut Vec<u8>, v: &[u32]| v.iter().for_each(|v| b.extend(v.to_le_bytes()));
        teks(&mut b, b"RIFF");
        u(&mut b, &[total]);
        teks(&mut b, b"AVI ");
        teks(&mut b, b"LIST");
        u(&mut b, &[192]);
        teks(&mut b, b"hdrl");
        teks(&mut b, b"avih");
        u(&mut b, &[56, 1_000_000 / FPS, self.maks * FPS, 0, 0x10, n, 0, 1, self.maks, l, t, 0, 0, 0, 0]);
        teks(&mut b, b"LIST");
        u(&mut b, &[116]);
        teks(&mut b, b"strl");
        teks(&mut b, b"strh");
        u(&mut b, &[56]);
        teks(&mut b, b"vids");
        teks(&mut b, b"MJPG");
        u(&mut b, &[0, 0, 0, 1, FPS, 0, n, self.maks, u32::MAX, 0, 0]);
        b.extend((l as u16).to_le_bytes());
        b.extend((t as u16).to_le_bytes());
        teks(&mut b, b"strf");
        u(&mut b, &[40, 40, l, t, 1 | 24 << 16]);
        teks(&mut b, b"MJPG");
        u(&mut b, &[l * t * 3, 0, 0, 0, 0]);
        teks(&mut b, b"LIST");
        u(&mut b, &[movi + 4]);
        teks(&mut b, b"movi");
        debug_assert_eq!(b.len() as u64, MOVI + 4);
        self.w.write_all(&b)
    }
    fn bingkai(&mut self, jpeg: &[u8]) -> std::io::Result<()> {
        let letak = self.daftar.last().map_or(4, |d| d.0 + 8 + d.1 + (d.1 & 1));
        self.w.write_all(b"00dc")?;
        self.w.write_all(&(jpeg.len() as u32).to_le_bytes())?;
        self.w.write_all(jpeg)?;
        if jpeg.len() & 1 == 1 {
            self.w.write_all(&[0])?;
        }
        self.daftar.push((letak, jpeg.len() as u32));
        self.maks = self.maks.max(jpeg.len() as u32);
        Ok(())
    }
    fn tutup(mut self) -> std::io::Result<()> {
        let movi = self.daftar.last().map_or(0, |d| d.0 + 8 + d.1 + (d.1 & 1) - 4);
        self.w.write_all(b"idx1")?;
        self.w.write_all(&(16 * self.daftar.len() as u32).to_le_bytes())?;
        for (a, n) in std::mem::take(&mut self.daftar).iter().map(|d| { self.daftar.push(*d); *d }) {
            self.w.write_all(b"00dc")?;
            for v in [if n > 0 { 0x10u32 } else { 0 }, a, n] {
                self.w.write_all(&v.to_le_bytes())?;
            }
        }
        self.w.seek(SeekFrom::Start(0))?;
        self.kepala(movi)?;
        self.w.flush()
    }
}

fn jpeg(g: &ColorImage, [l, t]: [u32; 2]) -> Result<Vec<u8>, String> {
    let asal = g.resolution()[0];
    let b: Vec<u8> = (0..t as usize).flat_map(|y| g.pixels()[y * asal..y * asal + l as usize].iter().flat_map(|c| [c.r(), c.g(), c.b()])).collect();
    let mut o = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, 85).encode(&b, l, t, image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok(o)
}

/// Rekaman berjalan. Penyandian dan penulisan berkas di thread sendiri.
pub struct Rekam {
    pub berkas: PathBuf,
    kirim: Option<SyncSender<(Duration, Arc<ColorImage>)>>,
    kerja: Option<std::thread::JoinHandle<Result<(usize, bool), String>>>,
    pub mulai: Instant,
    pub minta: Option<Instant>,
}
impl Rekam {
    pub fn mulai(berkas: PathBuf) -> Rekam {
        // gambar mentah 4K = 33 MB: antreannya dibatasi
        let (tx, rx) = sync_channel::<(Duration, Arc<ColorImage>)>(3);
        let f = berkas.clone();
        let kerja = std::thread::spawn(move || {
            let galat = |e: std::io::Error| bm_core::folder::galat_io(&e);
            let mut a: Option<Avi> = None;
            let mut beda = false;
            for (t, g) in rx {
                let ukuran = g.resolution().map(|v| v as u32 & !1);
                if a.is_none() {
                    a = Some(Avi::buat(&f, ukuran).map_err(galat)?);
                }
                let a = a.as_mut().unwrap();
                // ukuran jendela berubah di tengah rekaman: bingkai itu dilewati
                if ukuran != a.ukuran {
                    beda = true;
                    continue;
                }
                let ke = (t.as_secs_f64() * FPS as f64) as usize;
                if ke < a.daftar.len() {
                    continue;
                }
                while a.daftar.len() < ke && !a.daftar.is_empty() {
                    a.bingkai(&[]).map_err(galat)?;
                }
                let j = jpeg(&g, ukuran)?;
                a.bingkai(&j).map_err(galat)?;
            }
            let a = a.ok_or("Tidak ada gambar yang terekam.")?;
            let n = a.daftar.len();
            a.tutup().map_err(galat)?;
            Ok((n, beda))
        });
        Rekam { berkas, kirim: Some(tx), kerja: Some(kerja), mulai: Instant::now(), minta: None }
    }
    pub fn pengirim(&self) -> SyncSender<(Duration, Arc<ColorImage>)> {
        self.kirim.clone().unwrap()
    }
    /// (berkas, jumlah bingkai, ada bingkai yang dilewati karena ukuran jendela berubah). Tutup berkas; dijalankan di thread latar karena menunggu penyandian selesai.
    pub fn selesai(mut self) -> Result<(PathBuf, usize, bool), String> {
        self.kirim = None;
        let r = self.kerja.take().unwrap().join().map_err(|_| "Rekaman terhenti karena galat.".to_string())?;
        r.map(|(n, beda)| (self.berkas, n, beda))
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use eframe::egui::Color32;

    #[test]
    fn avi_terbaca_dan_lamanya_benar() {
        let f = std::env::temp_dir().join(format!("bm_rekam_{}.avi", std::process::id()));
        let r = Rekam::mulai(f.clone());
        let g = |c: Color32| Arc::new(ColorImage::filled([65, 48], c));
        for (ms, c) in [(0, Color32::RED), (210, Color32::GREEN), (1010, Color32::BLUE)] {
            r.pengirim().send((Duration::from_millis(ms), g(c))).unwrap();
        }
        r.pengirim().send((Duration::from_millis(1400), Arc::new(ColorImage::filled([80, 48], Color32::RED)))).unwrap();
        let (p, n, beda) = r.selesai().unwrap();
        assert!(beda, "ukuran lain dilewati dan dilaporkan");
        let b = std::fs::read(&p).unwrap();
        assert_eq!(n, 6, "1 detik lebih = 6 bingkai, 3 di antaranya kosong");
        let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((&b[..4], u(4) + 8, &b[8..12]), (&b"RIFF"[..], b.len(), &b"AVI "[..]));
        // LIST hdrl, LIST movi, idx1 berurutan tepat sampai akhir berkas
        let mut i = 12;
        let mut nama = vec![];
        while i < b.len() {
            nama.push(if &b[i..i + 4] == b"LIST" { b[i + 8..i + 12].to_vec() } else { b[i..i + 4].to_vec() });
            i += 8 + u(i + 4);
        }
        assert_eq!((i, nama), (b.len(), vec![b"hdrl".to_vec(), b"movi".to_vec(), b"idx1".to_vec()]));
        let idx = b.len() - 16 * n;
        let isi: Vec<usize> = (0..n).map(|k| u(idx + 16 * k + 12)).collect();
        assert_eq!(isi.iter().map(|v| *v > 0).collect::<Vec<_>>(), [true, true, false, false, false, true]);
        for k in [0, 1, 5] {
            let a = MOVI as usize + u(idx + 16 * k + 8);
            assert_eq!((&b[a..a + 4], u(a + 4)), (&b"00dc"[..], isi[k]));
            let j = image::load_from_memory(&b[a + 8..a + 8 + isi[k]]).unwrap().to_rgb8();
            assert_eq!(j.dimensions(), (64, 48));
            let p = j.get_pixel(20, 20).0;
            let w = [0, 1, 5].iter().position(|x| *x == k).unwrap();
            assert!((0..3).all(|c| if c == w { p[c] > if w == 1 { 100 } else { 200 } } else { p[c] < 60 }), "{k} {p:?}");
        }
        if std::env::var_os("SIMPAN_AVI").is_none() {
            let _ = std::fs::remove_file(p);
        }
    }
}
