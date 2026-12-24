//! Batal / Ulangi (Ctrl+Z / Ctrl+Y) untuk penghapusan objek lapangan — port `UNDO` HTML (status bar "Batal (Ctrl+Z)"):
//! titik struktur, bidang struktur, fitur pemetaan dan berkas pick-up. Satu langkah = objek yang hilang beserta
//! indeks asalnya; Batal menyisipkan kembali (indeks naik), Ulangi menghapus lagi. Maks. 30 langkah.

/// objek yang dihapus
#[derive(Clone, Debug, PartialEq)]
pub enum Isi {
    Stp(crate::struktur::Stp),
    Str(crate::lapangan::Struktur),
    /// fitur pemetaan (`pemetaan.F[i]`, JSON apa adanya)
    Fitur(serde_json::Value),
    /// berkas pick-up (`pemetaan.pf[i]`)
    Pf(serde_json::Value),
}

impl Isi {
    pub fn jenis(&self) -> &'static str {
        match self {
            Isi::Stp(_) => "Titik struktur",
            Isi::Str(_) => "Bidang struktur",
            Isi::Fitur(_) => "Fitur pemetaan",
            Isi::Pf(_) => "File pick-up",
        }
    }
    pub fn nama(&self) -> String {
        match self {
            Isi::Stp(s) => s.nm.clone(),
            Isi::Str(s) => s.nm.clone(),
            Isi::Fitur(j) | Isi::Pf(j) => j.get("nm").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Langkah {
    /// (indeks asal, objek), urut indeks naik
    pub item: Vec<(usize, Isi)>,
}

impl Langkah {
    pub fn baru(mut item: Vec<(usize, Isi)>) -> Self {
        item.sort_by_key(|x| x.0);
        Langkah { item }
    }
    /// teks status: "Titik struktur S1 dihapus" / "3 objek dihapus"
    pub fn ket(&self, kata: &str) -> String {
        match self.item.as_slice() {
            [(_, x)] => format!("{} {} {kata}", x.jenis(), x.nama()).replace("  ", " "),
            l => format!("{} objek {kata}", l.len()),
        }
    }
}

pub const MAKS: usize = 30;

#[derive(Default, Debug)]
pub struct Tumpukan {
    pub batal: Vec<Langkah>,
    pub ulang: Vec<Langkah>,
}

impl Tumpukan {
    /// penghapusan baru: masuk tumpukan batal, tumpukan ulang dikosongkan
    pub fn catat(&mut self, l: Langkah) {
        if l.item.is_empty() {
            return;
        }
        self.batal.push(l);
        if self.batal.len() > MAKS {
            self.batal.remove(0);
        }
        self.ulang.clear();
    }
    pub fn kosongkan(&mut self) {
        self.batal.clear();
        self.ulang.clear();
    }
}

/// sisipkan kembali objek pada indeks asalnya (indeks naik → urutan semula pulih)
pub fn kembalikan<T: Clone>(v: &mut Vec<T>, item: &[(usize, T)]) {
    let mut l: Vec<&(usize, T)> = item.iter().collect();
    l.sort_by_key(|x| x.0);
    for (i, x) in l {
        let i = (*i).min(v.len());
        v.insert(i, x.clone());
    }
}

/// hapus lagi (Ulangi): cari objek yang sama — di indeks asal bila masih cocok, selain itu dicari
pub fn hapus_lagi<T: PartialEq>(v: &mut Vec<T>, item: &[(usize, T)]) -> usize {
    let mut l: Vec<&(usize, T)> = item.iter().collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut n = 0;
    for (i, x) in l {
        let k = if v.get(*i) == Some(x) { Some(*i) } else { v.iter().position(|y| y == x) };
        if let Some(k) = k {
            v.remove(k);
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod uji {
    use super::*;
    use serde_json::json;

    #[test]
    fn kembalikan_dan_hapus_lagi_menjaga_urutan() {
        let asal = vec!["a", "b", "c", "d", "e"];
        let mut v = asal.clone();
        // hapus b dan d (indeks 1 dan 3)
        let item = vec![(3usize, "d"), (1usize, "b")];
        hapus_lagi(&mut v, &item);
        assert_eq!(v, vec!["a", "c", "e"]);
        kembalikan(&mut v, &item);
        assert_eq!(v, asal);
        // objek bergeser (ada sisipan di depan): tetap ketemu lewat pencarian
        v.insert(0, "z");
        assert_eq!(hapus_lagi(&mut v, &item), 2);
        assert_eq!(v, vec!["z", "a", "c", "e"]);
        // indeks melebihi panjang: ditaruh di ujung
        let mut w = vec![1, 2];
        kembalikan(&mut w, &[(9, 3)]);
        assert_eq!(w, vec![1, 2, 3]);
    }

    #[test]
    fn tumpukan_maks_dan_ket() {
        let mut t = Tumpukan::default();
        for i in 0..35 {
            t.catat(Langkah::baru(vec![(i, Isi::Fitur(json!({"nm": format!("F{i}")})))]));
        }
        assert_eq!(t.batal.len(), MAKS);
        assert_eq!(t.batal[0].item[0].0, 5);
        t.ulang.push(t.batal.pop().unwrap());
        t.catat(Langkah::baru(vec![]));
        assert_eq!(t.ulang.len(), 1, "langkah kosong tidak mengosongkan ulang");
        t.catat(Langkah::baru(vec![(0, Isi::Pf(json!({"nm": "pf1"})))]));
        assert!(t.ulang.is_empty());
        assert_eq!(t.batal.last().unwrap().ket("dihapus"), "File pick-up pf1 dihapus");
        let l = Langkah::baru(vec![(4, Isi::Pf(json!({}))), (2, Isi::Fitur(json!({})))]);
        assert_eq!(l.item[0].0, 2);
        assert_eq!(l.ket("dikembalikan"), "2 objek dikembalikan");
    }
}
