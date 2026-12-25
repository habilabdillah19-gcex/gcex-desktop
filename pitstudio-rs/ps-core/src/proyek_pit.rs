//! Berkas project Pit Studio HTML (`.pit.json`, tombol File → Simpan / Buka project; a7_out.js + a31 + a99_cadangan.js).
//!
//! Project disimpan sebagai `serde_json::Value` utuh (urutan kunci dipertahankan, angka float bolak-balik persis), sehingga
//! project yang dibuka lalu disimpan oleh aplikasi native tetap memuat SEMUA bagian yang belum dikenal versi native
//! (bentuk awal, staging, catchment, ortofoto, pit shell, …) dan terbuka sama di Pit Studio HTML.
//! `cek` = `pjCek`, `parse` = `pjParse` (pesan sama persis, kecuali uraian galat sintaks JSON dari mesin JSON-nya).
use serde_json::Value;

/// `String(v)` JavaScript untuk nilai JSON.
fn js_str(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), js_angka),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { js_str(x) }).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `String(x)` JavaScript untuk angka (bilangan bulat tanpa `.0`; notasi eksponen JS untuk |x| ≥ 1e21 / < 1e-6)
fn js_angka(x: f64) -> String {
    let a = x.abs();
    if x == 0.0 {
        "0".into()
    } else if a >= 1e21 || a < 1e-6 {
        let t = format!("{x:e}");
        let (m, e) = t.split_once('e').unwrap();
        if e.starts_with('-') { format!("{m}e{e}") } else { format!("{m}e+{e}") }
    } else {
        format!("{x}")
    }
}

/// nilai "truthy" JavaScript
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `typeof v === 'object'` dan bukan null (array juga objek)
fn objek(v: &Value) -> bool {
    v.is_object() || v.is_array()
}

/// `String(s).slice(0, n)` (n dalam satuan UTF-16 seperti JavaScript)
fn potong(s: &str, n: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&u)
}

fn angka(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

/// Daftar masalah project (kosong = sah). Port `pjCek`.
pub fn cek(pj: &Value) -> Vec<String> {
    let Some(o) = pj.as_object() else { return vec!["isi berkas bukan project".into()] };
    let nul = Value::Null;
    let g = |k: &str| o.get(k).unwrap_or(&nul);
    if g("app").as_str() != Some("pit-studio") {
        let app = g("app");
        return vec![format!(
            "bukan file project Pit Studio{}",
            if truthy(app) { format!(" (berkas aplikasi \"{}\")", potong(&js_str(app), 30)) } else { String::new() }
        )];
    }
    let mut e = Vec::new();
    let o_ok = g("O").as_array().is_some_and(|a| a.len() >= 3 && a[..3].iter().all(|v| angka(v).is_some()));
    if !o_ok {
        e.push("titik acuan koordinat (O) hilang / tidak sah".into());
    }
    let cek_l = |l: &Value, nm: &str, e: &mut Vec<String>| {
        let Some(l) = l.as_array() else {
            e.push(format!("{nm}: daftar string tidak sah"));
            return;
        };
        let mut bad = 0usize;
        for s in l {
            let Some(s) = s.as_array() else {
                bad += 1;
                continue;
            };
            for p in s {
                let ok = p.as_array().is_some_and(|p| {
                    p.len() >= 3
                        && match (angka(&p[0]), angka(&p[1]), angka(&p[2])) {
                            (Some(x), Some(y), Some(z)) => x.abs() <= 1e8 && y.abs() <= 1e8 && z.abs() <= 1e6,
                            _ => false,
                        }
                });
                if !ok {
                    bad += 1;
                }
            }
        }
        if bad > 0 {
            e.push(format!("{nm}: {bad} titik tidak sah"));
        }
    };
    let ada = |k: &str| !g(k).is_null();
    if ada("topo") {
        match g("topo").as_array() {
            None => e.push("topografi: bukan daftar".into()),
            Some(t) => {
                for (i, t) in t.iter().enumerate() {
                    if !truthy(t) || !objek(t) {
                        e.push(format!("topografi #{} rusak", i + 1));
                    } else {
                        let nm = t.get("nm").filter(|v| truthy(v)).map_or_else(|| format!("#{}", i + 1), js_str);
                        cek_l(t.get("L").unwrap_or(&nul), &format!("topografi \"{}\"", potong(&nm, 40)), &mut e);
                    }
                }
            }
        }
    }
    for (k, nm, rusak) in [("fin", "pit final", "pit final rusak"), ("edit", "pit yang diedit", "pit yang diedit rusak")] {
        if ada(k) {
            let v = g(k);
            if truthy(v) && objek(v) { cek_l(v.get("L").unwrap_or(&nul), nm, &mut e) } else { e.push(rusak.into()) }
        }
    }
    if ada("prm") && !g("prm").is_object() {
        e.push("parameter desain rusak".into());
    }
    if ada("catch") {
        let c = g("catch");
        if !(truthy(c) && ["V", "A", "C"].iter().all(|k| c.get(*k).is_some_and(Value::is_array))) {
            e.push("catchment rusak".into());
        }
    }
    if ada("orto") && !g("orto").is_array() {
        e.push("ortofoto rusak".into());
    }
    e
}

/// Baca teks project. Port `pjParse`: galat = pesan yang ditampilkan (tanpa awalan "Gagal membuka …").
pub fn parse(teks: &str) -> Result<Value, String> {
    let pj: Value = serde_json::from_str(teks).map_err(|e| format!("berkas rusak atau terpotong — isinya bukan JSON yang utuh ({e})."))?;
    let e = cek(&pj);
    if !e.is_empty() {
        let n = e.len();
        return Err(format!(
            "{}{}{}.",
            if e[0].starts_with("bukan ") { "" } else { "project rusak: " },
            e[..n.min(5)].join("; "),
            if n > 5 { format!("; … ({n} masalah)") } else { String::new() }
        ));
    }
    Ok(pj)
}

/// Teks berkas project (`JSON.stringify(pj)`).
pub fn teks(pj: &Value) -> String {
    serde_json::to_string(pj).expect("Value selalu bisa ditulis")
}

/// Satu set string (topografi / pit final / pit diedit) dalam koordinat dunia.
#[derive(Clone, Debug, Default)]
pub struct SetString {
    pub nama: String,
    pub tampil: bool,
    pub l: Vec<Vec<[f64; 3]>>,
}

/// Bagian project yang sudah dipakai versi native.
#[derive(Clone, Debug, Default)]
pub struct Isi {
    pub nama: String,
    pub o: [f64; 3],
    pub topo: Vec<SetString>,
    pub fin: Option<SetString>,
    pub edit: Option<SetString>,
    /// parameter desain (`prm`: id kolom isian → nilai teks)
    pub prm: Vec<(String, String)>,
    /// mode terakhir (`new` / `stage` / `edit`)
    pub mode: String,
    pub ada_jadwal: bool,
}

fn set(v: &Value, nama_bawaan: &str) -> SetString {
    let l = v
        .get("L")
        .and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter_map(Value::as_array)
                .map(|s| {
                    s.iter()
                        .filter_map(|p| {
                            let p = p.as_array()?;
                            Some([angka(p.first()?)?, angka(p.get(1)?)?, angka(p.get(2)?)?])
                        })
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default();
    let nama = v.get("nm").filter(|x| truthy(x)).map_or_else(|| nama_bawaan.to_string(), js_str);
    SetString { nama, tampil: v.get("on") != Some(&Value::Bool(false)), l }
}

/// Ambil bagian yang dipakai versi native dari project yang sudah lolos `parse`.
pub fn isi(pj: &Value) -> Isi {
    let o = pj["O"].as_array().map_or([0.0; 3], |a| [0, 1, 2].map(|i| a.get(i).and_then(angka).unwrap_or(0.0)));
    let topo = pj["topo"].as_array().map(|t| t.iter().enumerate().map(|(i, t)| set(t, &format!("#{}", i + 1))).collect()).unwrap_or_default();
    let ambil = |k: &str, nm: &str| Some(&pj[k]).filter(|v| v.is_object()).map(|v| set(v, nm));
    let prm =
        pj["prm"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), if v.is_string() { js_str(v) } else { v.to_string() })).collect()).unwrap_or_default();
    Isi {
        nama: pj.get("name").filter(|v| truthy(v)).map_or_else(|| "Pit".into(), js_str),
        o,
        topo,
        fin: ambil("fin", "pit final"),
        edit: ambil("edit", "pit diedit"),
        prm,
        mode: pj["mode"].as_str().unwrap_or("new").to_string(),
        ada_jadwal: pj.get("sched").is_some_and(|v| !v.is_null()),
    }
}

/// Templat project baru = isi Simpan HTML 0.1.39 setelah File → Project baru (`data/proyek/kosong.pit.json`).
const KOSONG: &str = include_str!("../../data/proyek/kosong.pit.json");

/// `+v.toFixed(3)`
fn r3(v: f64) -> f64 {
    format!("{v:.3}").parse().unwrap_or(v)
}

/// Satu lapisan string untuk disimpan. `asal` = indeks `topo` di project yang dibuka (objek aslinya dipakai ulang utuh).
pub struct Simpan<'a> {
    pub nama: &'a str,
    pub tampil: bool,
    pub l: &'a [Vec<[f64; 3]>],
    pub asal: Option<usize>,
}

/// angka seperti `JSON.stringify` JavaScript: bilangan bulat ditulis tanpa `.0`
fn js_json(v: f64) -> Value {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 9.007_199_254_740_992e15 { Value::from(v as i64) } else { Value::from(v) }
}

fn l_json(l: &[Vec<[f64; 3]>]) -> Value {
    Value::Array(l.iter().map(|s| Value::Array(s.iter().map(|p| Value::Array(p.iter().map(|&v| js_json(r3(v))).collect())).collect())).collect())
}

/// Susun project untuk disimpan. `dok` = project yang sedang terbuka (semua bagiannya dipertahankan); tanpa `dok`
/// dipakai templat project baru HTML dengan titik acuan `O` = titik pertama dibulatkan (`setO`).
/// `fin` hanya diisi bila project belum punya pit final.
pub fn susun(dok: Option<&Value>, nama: &str, topo: &[Simpan], fin: Option<&Simpan>) -> Value {
    let mut pj: Value = match dok {
        Some(d) => d.clone(),
        None => {
            let mut k: Value = serde_json::from_str(KOSONG).expect("templat project");
            let p0 = topo.iter().chain(fin).flat_map(|s| s.l.iter().flatten()).next();
            if let Some(p) = p0 {
                // Math.round JS: setengah dibulatkan ke atas
                k["O"] = Value::Array([0, 1, 2].map(|i| js_json((p[i] + 0.5).floor())).to_vec());
            }
            k
        }
    };
    let lama = pj["topo"].as_array().cloned().unwrap_or_default();
    pj["name"] = Value::String(nama.to_string());
    pj["topo"] = Value::Array(
        topo.iter()
            .map(|s| match s.asal.and_then(|i| lama.get(i)) {
                Some(o) => {
                    let mut o = o.clone();
                    if o.get("on").and_then(Value::as_bool) != Some(s.tampil) && o.is_object() {
                        o["on"] = Value::Bool(s.tampil);
                    }
                    o
                }
                None => serde_json::json!({"nm": s.nama, "on": s.tampil, "L": l_json(s.l)}),
            })
            .collect(),
    );
    if let Some(f) = fin
        && pj["fin"].is_null()
    {
        pj["fin"] = serde_json::json!({"nm": f.nama, "L": l_json(f.l)});
    }
    pj
}

// ---------------------------------------------------------------- jenis desain Pit final / Staging

/// Jenis desain yang aktif di project terbuka: `true` = Staging. Selama Staging aktif, `base` dan isian RL (`srl`, `pZmax`)
/// berisi milik Staging dan milik Pit final disimpan di `_final` (HTML: `MST`), sehingga semua alat desain bekerja pada
/// bentuk awal yang aktif seperti `BASE` di HTML. Kunci `_…` tidak pernah masuk berkas (lihat [`untuk_simpan`]).
pub fn staging_aktif(pj: &Value) -> bool {
    pj["_final"].is_object()
}

fn isian_mode(pj: &mut Value) -> Value {
    let mut o = serde_json::Map::new();
    o.insert("base".into(), pj["base"].take());
    o.insert("rstart".into(), pj["rstart"].take());
    for (k, p) in [("srl", "srl"), ("zmax", "pZmax")] {
        o.insert(k.into(), Value::String(pj["prm"].get(p).filter(|v| !v.is_null()).map_or(String::new(), js_str)));
    }
    Value::Object(o)
}

fn pasang_mode(pj: &mut Value, m: &Value) {
    pj["base"] = m["base"].clone();
    pj["rstart"] = m["rstart"].clone();
    if !pj["prm"].is_object() {
        pj["prm"] = Value::Object(Default::default());
    }
    for (k, p) in [("srl", "srl"), ("zmax", "pZmax")] {
        pj["prm"][p] = Value::String(m.get(k).filter(|v| !v.is_null()).map_or(String::new(), js_str));
    }
    // jenis bentuk awal (Dasar / Puncak / Batas topo) mengikuti bentuk yang aktif
    if let Some(o) = pj.as_object_mut() {
        o.remove("smode");
    }
}

/// Tukar jenis desain (`modeSave` + `modeLoad` a2). Tidak berbuat apa-apa bila sudah aktif.
pub fn pilih_staging(pj: &mut Value, stg: bool) {
    if !pj.is_object() || staging_aktif(pj) == stg {
        return;
    }
    let kini = isian_mode(pj);
    if stg {
        let s = pj["stg"].take();
        pj["_final"] = kini;
        pasang_mode(pj, &s);
        pj["mode"] = "stage".into();
    } else {
        let f = pj["_final"].take();
        pj["stg"] = if kini["base"].is_object() { kini } else { Value::Null };
        pasang_mode(pj, &f);
        pj["mode"] = "new".into();
        if let Some(o) = pj.as_object_mut() {
            o.remove("_final");
        }
    }
}

/// Bentuk berkas: `base` = Pit final, `stg` = Staging. HTML menulis isian RL jenis desain yang sedang tampil ke `prm`, sehingga
/// Pit final di berkas yang disimpan dari Staging memakai RL atas milik Staging; di sini `prm` selalu milik Pit final.
pub fn untuk_simpan(pj: &Value) -> Value {
    let mut q = pj.clone();
    if staging_aktif(&q) {
        pilih_staging(&mut q, false);
        q["mode"] = "stage".into();
        let mut f = Value::Null;
        if q["base"].is_object() {
            f = serde_json::json!({});
            for k in ["kind", "src", "z", "mode"] {
                f[k] = q["base"][k].clone();
            }
            f["rstart"] = q["rstart"].clone();
            f["srl"] = q["prm"]["srl"].clone();
            f["zmax"] = q["prm"]["pZmax"].clone();
        }
        q["fbase"] = f;
    }
    q
}

/// Sesudah membuka berkas: isian RL Pit final dipulihkan dari `fbase` (ditulis HTML tetapi tidak pernah dibacanya lagi) dan
/// jenis desain terakhir dipilih kembali.
pub fn sesudah_buka(pj: &mut Value) {
    if pj["mode"] != "stage" {
        return;
    }
    if pj["fbase"].is_object() && pj["base"].is_object() && pj["prm"].is_object() {
        for (k, p) in [("srl", "srl"), ("zmax", "pZmax")] {
            if pj["fbase"][k].is_string() {
                pj["prm"][p] = pj["fbase"][k].clone();
            }
        }
    }
    pilih_staging(pj, true);
}

/// Project untuk Edit pit (`MODE = "edit"`): bentuk awal aktif, tanpa jepitan batas pit final.
pub fn untuk_edit(pj: &Value) -> Value {
    let mut q = pj.clone();
    if let Some(o) = q.as_object_mut() {
        o.remove("_final");
        // pit impor bisa diedit di project tanpa bentuk awal: bentuk pengganti hanya supaya topografi & parameter terbaca
        if !o.get("base").is_some_and(|b| b.is_object()) {
            o.insert("base".into(), serde_json::json!({"kind": "poly", "mode": "bot", "z": 0, "src": [[0, 0, 0], [1, 0, 0], [0, 1, 0]]}));
        }
    }
    q
}
