//! Pilihan bahasa antarmuka (port penerjemah waktu-jalan Ore Works HTML 0.30 – 0.40: `KAMUS`, `POLA`, `tr`, `trPola`,
//! `baku`). Bahasa Indonesia = teks asli. Teks dicocokkan ke kamus dengan angka diganti `#` (angka asli disisipkan
//! kembali berurutan). Kamus diambil dari HTML (`alat/kamus_dari_html.js` → `aset/kamus.json.gz`).

use regex::Regex;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, RwLock};

/// (kunci, nama, singkatan) — HTML `LANG`
pub const BAHASA: [(&str, &str, &str); 5] = [
    ("id", "Bahasa Indonesia", "ID"),
    ("en", "English (US)", "EN"),
    ("gb", "English (UK)", "UK"),
    ("es", "Español", "ES"),
    ("su", "Basa Sunda", "SU"),
];

struct Kamus {
    kata: HashMap<String, [String; 4]>,
    pola: Vec<(Regex, [String; 4])>,
    angka: Regex,
    /// kunci ber-`#` → potongan teks tetapnya, urut dari teks tetap terpanjang (untuk isian berupa nama, bukan angka)
    templat: Vec<(String, Vec<String>, usize)>,
}

fn huruf(s: &str) -> usize {
    s.chars().filter(|c| c.is_alphabetic()).count()
}

fn kamus() -> &'static Kamus {
    static K: OnceLock<Kamus> = OnceLock::new();
    K.get_or_init(|| {
        use std::io::Read;
        let mut s = String::new();
        let _ = flate2::read::GzDecoder::new(&include_bytes!("../aset/kamus.json.gz")[..]).read_to_string(&mut s);
        let j: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
        let empat = |v: &serde_json::Value| -> Option<[String; 4]> {
            let a = v.as_array()?;
            Some([0, 1, 2, 3].map(|i| a.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string()))
        };
        let mut kata: HashMap<String, [String; 4]> = j["kamus"].as_object().map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), empat(v)?))).collect()).unwrap_or_default();
        // pelengkap EN untuk teks yang hanya ada di versi Rust (es / su = teks asli)
        for (id, en) in TAMBAHAN_EN {
            let k = id.split_whitespace().collect::<Vec<_>>().join(" ");
            kata.entry(k.clone()).or_insert_with(|| [en.to_string(), en.to_string(), k.clone(), k]);
        }
        for l in include_str!("../aset/tambahan_en.tsv").lines() {
            if let Some((k, en)) = l.split_once('\t') {
                kata.entry(k.to_string()).or_insert_with(|| [en.to_string(), en.to_string(), k.to_string(), k.to_string()]);
            }
        }
        let mut templat: Vec<(String, Vec<String>, usize)> = kata.keys().filter(|k| k.contains('#')).map(|k| (k.clone(), potong(k), huruf(k))).filter(|x| x.2 >= 4).collect();
        templat.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
        let pola = j["pola"].as_array().map(|a| a.iter().filter_map(|p| Some((Regex::new(p[0].as_str()?).ok()?, empat(&p[2])?))).collect()).unwrap_or_default();
        Kamus { kata, pola, angka: Regex::new(r"\d+(?:[.,]\d+)*").unwrap(), templat }
    })
}

/// potongan teks tetap di antara rangkaian `#`
fn potong(k: &str) -> Vec<String> {
    let mut o = vec![String::new()];
    let mut di = false;
    for c in k.chars() {
        if c == '#' {
            if !di {
                o.push(String::new());
            }
            di = true;
        } else {
            di = false;
            o.last_mut().unwrap().push(c);
        }
    }
    o
}

/// isian `#` bila `t` cocok dengan potongan `p`
fn cocok<'a>(t: &'a str, p: &[String]) -> Option<Vec<&'a str>> {
    let (akhir, awal) = (p.last()?, p.first()?);
    let mut sisa = t.strip_prefix(awal.as_str())?.strip_suffix(akhir.as_str())?;
    let mut o = Vec::with_capacity(p.len());
    for x in &p[1..p.len() - 1] {
        let i = sisa.find(x.as_str())?;
        o.push(&sisa[..i]);
        sisa = &sisa[i + x.len()..];
    }
    o.push(sisa);
    Some(o)
}

/// teks dengan isian berupa nama (kampanye, berkas, domain …): isian diterjemahkan sendiri bila dikenal kamus (HTML `trTemplat`)
fn tr_templat(t: &str, l: usize) -> Option<String> {
    let k = kamus();
    for (kunci, p, n) in &k.templat {
        let e = &k.kata[kunci][l - 1];
        if e == kunci {
            continue;
        }
        let Some(isi) = cocok(t, p) else { continue };
        let q = potong(e);
        if q.len() != p.len() {
            continue;
        }
        let tr: Vec<(String, bool)> = isi
            .iter()
            .map(|x| match tr_di(x, l) {
                Some(y) => (y, true),
                None => (x.to_string(), huruf(x) == 0 || !x.trim().contains(' ')),
            })
            .collect();
        // teks tetap yang pendek hanya dipakai bila semua isiannya jelas (nama satu kata / dikenal)
        if *n < 10 && tr.iter().any(|x| !x.1) {
            continue;
        }
        let mut o = q[0].clone();
        for (x, y) in tr.iter().zip(&q[1..]) {
            o.push_str(&x.0);
            o.push_str(y);
        }
        return Some(o);
    }
    None
}

/// pelengkap kamus (Indonesia → Inggris) untuk teks antarmuka versi Rust yang tidak ada di kamus HTML; angka = `#`
const TAMBAHAN_EN: &[(&str, &str)] = &[
    ("Biru baja", "Steel blue"),
    ("Abu arang dengan aksen biru baja, sama dengan Pit Studio dan Block Model native (bawaan)", "Charcoal grey with a steel-blue accent, same as Pit Studio and Block Model native (default)"),
    ("Project baru Ctrl+N", "New project Ctrl+N"),
    ("Buka project… Ctrl+O", "Open project… Ctrl+O"),
    ("Simpan project Ctrl+S", "Save project Ctrl+S"),
    ("Simpan sebagai… Ctrl+Shift+S", "Save as… Ctrl+Shift+S"),
    ("Simpan sebagai .gcv.json (format lama)…", "Save as .gcv.json (legacy format)…"),
    ("Simpan gambar #D (PNG)…", "Save #D image (PNG)…"),
    ("Keluar", "Exit"),
    ("Analisis & folder Project Tree", "Analysis & Project Tree folders"),
    ("Gabung topografi (periode)…", "Merge topography (period)…"),
    ("Georeferensi gambar (geofisika)…", "Georeference image (geophysics)…"),
    ("Impor desain pit (STR / DXF)…", "Import pit design (STR / DXF)…"),
    ("Impor ortofoto (GeoTIFF / .jpg / .png + world file)…", "Import orthophoto (GeoTIFF / .jpg / .png + world file)…"),
    ("Impor topografi (STR / DXF)…", "Import topography (STR / DXF)…"),
    ("Impor collar / survey / assay…", "Import collar / survey / assay…"),
    ("Kampanye pemboran…", "Drilling campaigns…"),
    ("Komposit sampel…", "Sample compositing…"),
    ("Filter lubang…", "Filter holes…"),
    ("Gaya lubang bor", "Drillhole style"),
    ("Pindahkan ke kampanye…", "Move to campaign…"),
    ("▦ Validasi & edit tabel", "▦ Validate & edit tables"),
    ("Pemodelan", "Modelling"),
    ("Studio pemodelan", "Modelling studio"),
    ("Pengukuran lapangan", "Field measurements"),
    ("Impor data bor (CSV)", "Import drillhole data (CSV)"),
    ("Pilih…", "Choose…"),
    ("Collar wajib untuk lubang baru; survey, assay & geologi opsional. Pemisah , ; atau tab dikenali otomatis.", "Collar is required for new holes; survey, assay & geology are optional. Separators , ; or tab are detected automatically."),
    ("Channel / trench (lubang hampir datar atau Hole_Purpose = CH) masuk ke Pemetaan sebagai Channel sampling.", "Channels / trenches (near-flat holes or Hole_Purpose = CH) go to Mapping as channel sampling."),
    ("Siap", "Ready"),
    ("Gagal", "Failed"),
    ("Memproses…", "Processing…"),
    ("memuat…", "loading…"),
    ("Membaca # berkas…", "Reading # file(s)…"),
    ("Membangun # objek…", "Building # object(s)…"),
    ("Memuat (#)", "Loading (#)"),
    ("Pandang #° · plunge -#°", "View #° · plunge -#°"),
    ("Pandang #° · plunge #°", "View #° · plunge #°"),
    ("Belum ada project.", "No project yet."),
    ("Buka berkas .owproj (Ctrl+O) atau seret ke jendela ini", "Open an .owproj file (Ctrl+O) or drop it on this window"),
    ("Buka project untuk melihat properti.", "Open a project to see its properties."),
    ("Buka project untuk membuat penampang", "Open a project to cut a section"),
    ("Buka project untuk memakai Studio Pemodelan", "Open a project to use the Modelling Studio"),
    ("Buka project untuk memakai Studio Pemetaan", "Open a project to use the Mapping Studio"),
    ("Buka project untuk melihat tabel atribut", "Open a project to see the attribute table"),
    ("kosong — menu Pemodelan", "empty — Modelling menu"),
    ("Segitiga tersimpan", "Stored triangles"),
    ("Polyline / titik", "Polylines / points"),
    ("Batas sisi (maxE)", "Edge limit (maxE)"),
    ("Geometri", "Geometry"),
    ("ya", "yes"),
    ("tidak", "no"),
    ("satu warna", "single colour"),
    ("# kampanye", "# campaigns"),
    ("Collar: kampanye", "Collar: campaign"),
    ("Bidang struktur (#)", "Structural planes (#)"),
    ("Lubang ber-assay Au", "Holes with Au assay"),
    ("kontur topografi tiap (m)", "topography contour every (m)"),
    ("radius collar (m)", "collar radius (m)"),
    ("radius lintasan (m)", "trace radius (m)"),
    ("tebal garis", "line width"),
    ("m · batas warna dari data", "m · colour limits from data"),
    ("ubah", "edit"),
    ("Dibuat", "Created"),
    ("Kampanye: GC # · Eksplorasi #", "Campaigns: GC # · Exploration #"),
    ("Analisis (domain, long section, profil)…", "Analysis (domain, long section, profile)…"),
    ("Lapisan #D", "#D layer"),
    ("Lapisan #D:", "#D layers:"),
    ("■ Dasar oksida", "■ Oxide base"),
    ("■ Puncak sulfida", "■ Sulphide top"),
    ("Pertemuan ≥ # vein", "Intersections ≥ # veins"),
    ("⚑ Potensi terbuka (# zona)", "⚑ Open potential (# zones)"),
    ("Hitung", "Compute"),
    ("Tebal sebenarnya med (m)", "True thickness med (m)"),
    ("RL maks", "RL max"),
    ("Panjang strike (m)", "Strike length (m)"),
    ("Total panjang", "Total length"),
    ("Au maks", "Au max"),
    ("GT maks", "GT max"),
    ("Segitiga", "Triangles"),
    ("Titik lembar", "Sheet points"),
    ("Belum ada envelope. Klik \"Hitung envelope sekarang\".", "No envelope yet. Click \"Compute envelope now\"."),
    ("Belum ada intercept. Lihat tab Domain: wireframe impor perlu nama Domain (panel Wireframe), atau aktifkan domain dari kolom geologi.", "No intercepts yet. See the Domain tab: imported wireframes need a Domain name (Wireframe panel), or enable domains from the geology column."),
    ("Belum ada intercept: pilih sumber domain di atas (wireframe impor perlu kolom Domain, atau aktifkan kolom geologi).", "No intercepts yet: choose a domain source above (imported wireframes need a Domain, or enable the geology column)."),
    ("Envelope GT ≥ # g/t·m · # domain (adaptif) ·", "Envelope GT ≥ # g/t·m · # domains (adaptive) ·"),
    ("Semua domain (di dalam intercept)", "All domains (inside intercepts)"),
    ("Pita", "Band"),
    ("Pita kedalaman", "Depth band"),
    ("Rasio", "Ratio"),
    ("% kode geologi", "% geology code"),
    ("(semua)", "(all)"),
    ("· min sampel per pita", "· min samples per band"),
    ("(ke kanan strike) · sampai RL", "(right of strike) · down to RL"),
    ("· min lubang", "· min holes"),
    ("· jangkauan", "· range"),
    ("· selisih ≥", "· difference ≥"),
    ("jangkauan searah strike", "range along strike"),
    ("arah anisotropi / trend (°)", "anisotropy direction / trend (°)"),
    ("resolusi sel (m)", "cell resolution (m)"),
    ("Signifikansi usulan pergeseran: p ≤", "Offset proposal significance: p ≤"),
    ("Usulan otomatis: (#) ujung ore — GT bin ≥ cut-off lalu turun tajam padahal ada data bor; (#) pergeseran bidang tengah domain ≥ ambang antar bin; (#) bidang dari kelompok log sesar (kode di menu Struktur); (#) domain sejajar #–# m. Terima → masuk menu Struktur (bisa diedit); Tolak → tidak diusulkan lagi. Dihitung ulang saat data berubah; struktur diterima yang buktinya hilang diberi ⚠. Bin = isian bin tab Belum teruji; strike = strike Analisis.", "Automatic proposals: (#) ore edge — bin GT ≥ cut-off then drops sharply where holes exist; (#) domain mid-plane offset ≥ threshold between bins; (#) planes from fault-log groups (codes in the Structure menu); (#) parallel domains #–# m apart. Accept → goes to the Structure menu (editable); Reject → not proposed again. Recomputed when data change; accepted structures whose evidence disappears get ⚠. Bin = bin of the Untested tab; strike = Analysis strike."),
    ("Bin & statistik dasar GC dari tab Belum teruji; strike = strike Analisis. → Plan bor: lubang usulan di plan \"Usulan potensi terbuka\" (Az/Dip dari pengaturan Plan bor), menembus zona + # m.", "Bins & GC base statistics come from the Untested tab; strike = Analysis strike. → Drill plan: proposed holes go to the plan \"Open potential proposals\" (Az/Dip from Drill plan settings), drilled through the zone + # m."),
    ("Usulan (#)", "Proposals (#)"),
    ("Usulan", "Proposal"),
    ("usulan", "proposal"),
    ("Pergeseran usulan", "Proposed offset"),
    ("Bukti", "Evidence"),
    ("Skor", "Score"),
    ("Zona", "Zone"),
    ("n dekat", "n near"),
    ("GT med dekat", "GT med near"),
    ("GT med jauh", "GT med far"),
    ("✓ Terima", "✓ Accept"),
    ("✗ Tolak", "✗ Reject"),
    ("■ tepi", "■ edge"),
    ("dominan min (%)", "dominant min (%)"),
    ("kolom geologi", "geology column"),
    ("sumber", "source"),
    ("langkah ▲▼", "step ▲▼"),
    ("tebal irisan ±", "slice thickness ±"),
    ("S, atas", "S, up"),
    ("# segitiga", "# triangles"),
    ("kontur # m (# poligon)", "contour # m (# polygons)"),
    ("# m (tepi)", "# m (edge)"),
    ("# titik", "# points"),
    ("menurut elevasi", "by elevation"),
    ("- - tebal sebenarnya median", "- - median true thickness"),
    ("# dari # lubang tampil", "# of # holes shown"),
    ("Berakhir di irisan", "Ends in slice"),
    ("Eksplorasi menembus RL", "Exploration reaches RL"),
    ("GC menembus RL", "GC reaches RL"),
    ("Envelope GT ≥ # g/t·m", "Envelope GT ≥ # g/t·m"),
    ("# domain (adaptif)", "# domains (adaptive)"),
    ("Jarak sepanjang strike (m)", "Distance along strike (m)"),
    ("Jarak sepanjang strike (m) → N", "Distance along strike (m) → N"),
    ("Long section: intercept (warna GT) + jejak struktur (garis putus-putus = usulan)", "Long section: intercepts (GT colour) + structure traces (dashed = proposed)"),
    ("Pertemuan ≥#", "Intersections ≥#"),
    ("Profil kedalaman dari topografi per pita # m", "Depth-below-topography profile per # m band"),
    ("Profil vertikal per pita # m", "Vertical profile per # m band"),
    ("semua domain", "all domains"),
    ("# interval (angka kecil = jumlah sampel)", "# intervals (small numbers = sample count)"),
    ("Puncak & dasar intercept per bin", "Intercept top & base per bin"),
    ("Tambah panel dulu.", "Add a panel first."),
    ("Titik oranye = dasar (EOH) lubang GC", "Orange dots = GC hole base (EOH)"),
    ("garis = median dasar GC per bin # m (≥ # lubang)", "line = median GC base per # m bin (≥ # holes)"),
    ("kuning = zona belum teruji sampai RL # (garis merah)", "yellow = untested zone down to RL # (red line)"),
    ("Vein tunggal", "Single vein"),
    ("Warna = GT g/t·m (log # → #)", "Colour = GT g/t·m (log # → #)"),
    ("ukuran ∝ tebal sebenarnya", "size ∝ true thickness"),
    ("garis tebal = lubang eksplorasi", "bold outline = exploration hole"),
    ("Zona: #", "Zones: #"),
    ("pertemuan ≥ # vein: # (#%)", "intersections ≥ # veins: # (#%)"),
    ("rasio GT #×", "GT ratio #×"),
    ("rasio Au #×", "Au ratio #×"),
    ("jarak gabung # m", "merge distance # m"),
    ("sedang dibangun…", "building…"),
    ("tebal (m)", "thickness (m)"),
    ("■→ Tepi terbuka (long section)", "■→ Open edge (long section)"),
    ("▼ Lubang berakhir di mineralisasi", "▼ Hole ends in mineralisation"),
    ("◆ PDH kena di bawah dasar GC", "◆ PDH hit below GC base"),
    ("○ P# = zona berperingkat", "○ P# = ranked zone"),
    ("Tebal sepanjang lubang (m)", "Thickness along hole (m)"),
    ("Au tertimbang (g/t)", "Au weighted (g/t)"),
    ("# lubang", "# drillholes"),
    ("Pertemuan vein: # zona dari # lubang ber-intercept (# lubang dari kolom geologi) (belum ada wireframe aktif) · belum teruji: # bin dari # lubang GC.", "Vein intersections: # zones from # holes with intercepts (# holes from the geology column) (no active wireframe) · untested: # bins from # GC holes."),
];

static AKTIF: RwLock<usize> = RwLock::new(0);
static CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// indeks bahasa (0 = Indonesia)
pub fn aktif() -> usize {
    AKTIF.read().map(|g| *g).unwrap_or(0)
}

pub fn indeks(k: &str) -> usize {
    BAHASA.iter().position(|b| b.0 == k).unwrap_or(0)
}

/// pasang bahasa (kunci `id` / `en` / `gb` / `es` / `su`; tak dikenal = Indonesia) dan kait terjemahan egui
pub fn pasang(k: &str) {
    if let Ok(mut g) = AKTIF.write() {
        *g = indeks(k);
    }
    if let Ok(mut c) = CACHE.lock() {
        *c = None;
    }
    if let Ok(mut h) = eframe::egui::TERJEMAH.write() {
        *h = Some(tr_cache);
    }
    if let Ok(mut h) = oreworks::kanvas::TERJEMAH.write() {
        *h = Some(tr_kanvas);
    }
}

/// lembar peta: seperti `tr_cache`, ditambah huruf panah utara
fn tr_kanvas(s: &str) -> Option<String> {
    if s == "U" {
        return Some(arah("U").into());
    }
    tr_cache(s)
}

/// huruf arah kompas (U / T / S / B) dalam bahasa aktif
pub fn arah(s: &'static str) -> &'static str {
    match (aktif(), s) {
        (1..=3, "U") => "N",
        (1..=3, "T") => "E",
        (1 | 2, "B") => "W",
        (3, "B") => "O",
        _ => s,
    }
}

fn tr_cache(s: &str) -> Option<String> {
    if aktif() == 0 {
        return None;
    }
    if let Ok(mut c) = CACHE.lock() {
        let m = c.get_or_insert_with(HashMap::new);
        if let Some(v) = m.get(s) {
            return v.clone();
        }
        let v = tr(s);
        if v.is_none() && std::env::var_os("OW_DBG_TR").is_some() {
            eprintln!("TR? {s:?}");
        }
        if m.len() > 20_000 {
            m.clear();
        }
        m.insert(s.to_string(), v.clone());
        return v;
    }
    tr(s)
}

/// teks dalam bahasa aktif, atau aslinya (`owTr`)
pub fn t(s: &str) -> String {
    tr_cache(s).unwrap_or_else(|| s.to_string())
}

fn tepi(s: &str) -> (&str, &str) {
    let a = &s[..s.len() - s.trim_start().len()];
    let b = &s[s.trim_end().len()..];
    (a, b)
}

/// `tr`: None = tidak ada terjemahan
pub fn tr(s: &str) -> Option<String> {
    tr_di(s, aktif())
}

/// terjemahan Inggris tanpa mengubah bahasa aktif (uji)
#[cfg(test)]
pub fn tr_en(s: &str) -> Option<String> {
    tr_di(s, 1)
}

fn tr_di(s: &str, l: usize) -> Option<String> {
    if l == 0 {
        return None;
    }
    let ix = l - 1;
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() || !t.chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let k = kamus();
    let nums: Vec<&str> = k.angka.find_iter(&t).map(|m| m.as_str()).collect();
    let kunci = k.angka.replace_all(&t, "#");
    // terjemahan yang sama dengan teks aslinya = belum ada di bahasa ini: coba pola
    let (mut e, mut tn) = (k.kata.get(kunci.as_ref()).filter(|e| e[ix] != kunci.as_ref()), false);
    if e.is_none() {
        if let Some(x) = k.kata.get(&format!("# · {kunci}")) {
            e = Some(x);
            tn = true;
        }
    }
    let (a, b) = tepi(s);
    let Some(e) = e else {
        let q = match tr_pola(&t, l) {
            Some(q) => q,
            None if k.kata.contains_key(kunci.as_ref()) => t.clone(),
            None => return None,
        };
        return Some(format!("{a}{}{b}", baku(&q, l)));
    };
    let mut src = e[ix].clone();
    if tn {
        src = Regex::new(r"^#\s*·\s*").unwrap().replace(&src, "").into_owned();
    }
    let mut i = 0;
    let mut o = String::with_capacity(src.len());
    for c in src.chars() {
        if c == '#' && i < nums.len() {
            o.push_str(nums[i]);
            i += 1;
        } else {
            o.push(c);
        }
    }
    Some(format!("{a}{}{b}", baku(&o, l)))
}

/// `trPola`: pola dengan nama dinamis, lalu (en / gb) teks gabungan `a · b · c` per bagian
fn tr_pola(t: &str, l: usize) -> Option<String> {
    let en = l == 1 || l == 2;
    // bagian sederhana POLA2 HTML
    if en {
        for p in ["✓ ", "■ ", "? "] {
            if let Some(q) = t.strip_prefix(p).and_then(|x| tr_di(x, l)) {
                return Some(format!("{p}{}", q.trim()));
            }
        }
        // "Struktur (4)": jumlah di belakang nama
        if let Some((x, n)) = t.strip_suffix(')').and_then(|x| x.rsplit_once(" (")) {
            if !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) {
                if let Some(q) = tr_di(x, l) {
                    return Some(format!("{} ({n})", q.trim()));
                }
            }
        }
        if let Some(x) = t.strip_prefix("Kadar ") {
            if !x.contains(' ') {
                return Some(format!("{x} grade"));
            }
        }
        if let Some(x) = t.strip_prefix("Dataset ").and_then(|x| x.strip_suffix(" lubang")) {
            return Some(format!("Dataset {x} drillholes"));
        }
        if let Some(x) = t.strip_suffix(" (cabang)") {
            return Some(format!("{x} (branch)"));
        }
        if let Some(x) = t.strip_prefix("Tampilkan ") {
            let q = tr_di(x, l);
            return Some(format!("Show {}", q.as_deref().map(str::trim).unwrap_or(x)));
        }
    }
    let k = kamus();
    for (r, v) in &k.pola {
        if r.is_match(t) {
            return Some(r.replace(t, v[l - 1].as_str()).into_owned());
        }
    }
    if let Some(o) = tr_templat(t, l) {
        return Some(o);
    }
    if en && t.contains(" · ") {
        let mut ubah = false;
        let o: Vec<String> = t
            .split(" · ")
            .map(|x| match tr_di(x, l) {
                Some(q) => {
                    ubah = true;
                    q.trim().to_string()
                }
                None => x.to_string(),
            })
            .collect();
        if ubah {
            return Some(o.join(" · "));
        }
    }
    None
}

/// `baku`: istilah baku Inggris (Leapfrog / JORC) pada keluaran en / gb
fn baku(s: &str, l: usize) -> String {
    if l != 1 && l != 2 {
        return s.to_string();
    }
    static R: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let r = R.get_or_init(|| {
        [
            (r"\b([Dd])rill holes\b", "${1}rillholes"),
            (r"\b([Dd])rill hole\b", "${1}rillhole"),
            (r"\bDrill data\b", "Drillhole data"),
            (r"\bdrill data\b", "drillhole data"),
            (r"\b([Dd])rill dataset", "${1}rillhole dataset"),
            (r"\b(GC|[Ee]xploration|[Pp]roposed|[Aa]ll|existing|[Aa]ssayed|[Cc]hannel|campaign) holes\b", "${1} drillholes"),
            (r"(\d[\d.,]*) holes\b", "${1} drillholes"),
            (r"^Holes\b", "Drillholes"),
            (r"\bSlicing\b", "Slice"),
        ]
        .into_iter()
        .map(|(a, b)| (Regex::new(a).unwrap(), b))
        .collect()
    });
    let mut o = s.to_string();
    for (re, g) in r {
        o = re.replace_all(&o, *g).into_owned();
    }
    o
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn pelengkap_en_dengan_angka_dan_gabungan() {
        assert_eq!(tr_di("Siap", 1).as_deref(), Some("Ready"));
        assert_eq!(tr_di("Siap", 3).as_deref(), Some("Siap"), "es tetap teks asli");
        assert_eq!(tr_di("4.416 segitiga", 1).as_deref(), Some("4.416 triangles"));
        assert_eq!(tr_di("4.416 segitiga · RL 198–212 · kontur 0.5 m (29 poligon) · 5 ms", 1).as_deref(), Some("4.416 triangles · RL 198–212 · contour 0.5 m (29 polygons) · 5 ms"));
        assert_eq!(tr_di("Project baru   Ctrl+N", 1).as_deref(), Some("New project Ctrl+N"));
        assert_eq!(tr_di("Dataset \"SI\": 41 lubang", 1).as_deref(), Some("Dataset \"SI\": 41 drillholes"));
        assert_eq!(tr_di("Tebal sepanjang lubang (m) · median", 1).as_deref(), Some("Thickness along hole (m) · median"));
    }

    /// regresi: `Label` menata teks lewat `WidgetText::into_layout_job` yang dulu tidak lewat kait terjemahan
    /// Bahasa aktif bersifat global: uji yang memanggil `pasang` dijalankan bergantian, bukan paralel
    /// (dulu kadang GAGAL karena uji lain mengembalikan "id" di tengah uji ini).
    fn kunci_bahasa() -> std::sync::MutexGuard<'static, ()> {
        static K: std::sync::Mutex<()> = std::sync::Mutex::new(());
        K.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn label_dan_painter_ikut_diterjemahkan() {
        let _k = kunci_bahasa();
        pasang("en");
        let ctx = eframe::egui::Context::default();
        let mut teks = Vec::new();
        let _ = ctx.run_ui(Default::default(), |ui| {
            let (_, g, _) = eframe::egui::Label::new("Unsur aktif").layout_in_ui(ui);
            teks.push(g.text().to_string());
            let (_, g, _) = eframe::egui::Label::new(eframe::egui::RichText::new("Lapisan 3D:").small()).layout_in_ui(ui);
            teks.push(g.text().to_string());
        });
        pasang("id");
        assert_eq!(teks, vec!["Active element".to_string(), "3D layers:".to_string()]);
    }

    #[test]
    fn kamus_termuat_dan_pola_terkompilasi() {
        let k = kamus();
        assert!(k.kata.len() > 2000, "{}", k.kata.len());
        assert_eq!(k.pola.len(), 31);
    }

    #[test]
    fn templat_dengan_nama() {
        assert_eq!(tr_en("Hapus kampanye \"RC Utara\"?").unwrap(), "Delete campaign \"RC Utara\"?");
        assert_eq!(tr_en("Gagal membuka project: berkas asal bukan .owproj").unwrap(), "Could not open project: source file is not an .owproj");
        assert_eq!(tr_en("✓ Kampanye RC Utara dibuat.").unwrap(), "✓ Campaign RC Utara created.");
        assert_eq!(tr_en("GC_03_RL250"), None);
        assert_eq!(tr_en("Pit Utara"), None);
    }

    #[test]
    fn terjemah_seperti_html() {
        assert_eq!(tr_di("Kontras tinggi", 0), None);
        assert_eq!(tr_di("Kontras tinggi", 1).as_deref(), Some("High contrast"));
        assert_eq!(tr_di("Kontras tinggi", 3).as_deref(), Some("Alto contraste"));
        assert_eq!(tr_di("Kontras tinggi", 4).as_deref(), Some("Kontras luhur"));
        // spasi tepi dipertahankan, spasi dalam dirapatkan
        assert_eq!(tr_di("  Garis   penampang ", 1).as_deref(), Some("  Section line "));
        // angka → '#' → disisipkan kembali
        let k = kamus();
        let (kunci, v) = k.kata.iter().find(|(k, v)| k.matches('#').count() == 1 && v[0].contains('#') && !k.starts_with("# ")).unwrap();
        let s = kunci.replace('#', "12,5");
        assert_eq!(tr_di(&s, 1).unwrap(), baku(&v[0].replace('#', "12,5"), 1));
        // tanpa huruf / tak dikenal
        assert_eq!(tr_di("12 / 34", 1), None);
        assert_eq!(tr_di("xyz tidak ada di kamus qq", 1), None);
        // pola dinamis
        assert_eq!(tr_di("Set \"A\" dihapus.", 1).as_deref(), Some("Set \"A\" deleted."));
        // gabungan ' · ' per bagian (en)
        assert_eq!(tr_di("Kontras tinggi · Garis penampang", 1).as_deref(), Some("High contrast · Section line"));
        // istilah baku
        assert_eq!(baku("3 holes · Drill data · Slicing", 1), "3 drillholes · Drillhole data · Slice");
        assert_eq!(baku("Drill holes", 3), "Drill holes");
    }

    #[test]
    fn kait_egui_menerjemahkan_teks_widget() {
        use eframe::egui;
        let ctx = egui::Context::default();
        let teks = |w: egui::WidgetText| -> String {
            let mut o = String::new();
            let _ = ctx.run_ui(Default::default(), |ui| {
                o = w.clone().into_galley(ui, None, 500.0, egui::TextStyle::Body).text().to_string();
            });
            o
        };
        let _k = kunci_bahasa();
        pasang("en");
        assert_eq!(teks("Kontras tinggi".into()), "High contrast");
        assert_eq!(teks(egui::RichText::new("Garis penampang").strong().into()), "Section line");
        pasang("id");
        assert_eq!(teks("Kontras tinggi".into()), "Kontras tinggi");
    }
}
