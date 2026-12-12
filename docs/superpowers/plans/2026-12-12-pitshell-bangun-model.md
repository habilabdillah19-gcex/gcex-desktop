# Paket `pitshell` — Pembangun Block Model dari Data Proyek — Rencana Implementasi

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `python -m pitshell bangun` membangun `model.npz` langsung dari data proyek (bor GC & EXP, wireframe GC & EXP, topo, pit final, koridor vein), memindahkan logika prototipe HTML (bm.py / evein.py / evdom.py Z4) ke modul Python teruji.

**Architecture:** `bor` (CSV → lubang ter-desurvey → interval, komposit, intercept) → `solid` (STR+DTM → segitiga, uji titik-dalam-solid lewat paritas sinar X) → `estimasi` (grid otomatis, raster permukaan, subcell di dalam solid + IDW per solid) → `vein` (domain vein konseptual) → `bangun` (merangkai, menulis `model.npz` + `laporan_model.json`) → subperintah CLI `bangun`.

**Tech Stack:** numpy, scipy (`cKDTree`), modul paket yang sudah ada (`io_surpac`, `blockmodel`).

**Spec:** `docs/superpowers/specs/2026-12-11-pitshell-design.md` (bagian "Data masukan proyek" dan "Tambahan prototipe"). Acuan perilaku: `prototipe-pso/Pit_Shell_Optimization.html` — `desurvey`/`muatBor`/`komposit`/`intercept` (±721–775), `rasterPermukaan` (±776), `modelProyek` (±794), `indeksYZ`/`silang`/`bangunBM` (±1007–1071), `domainVein` (±1072).

## Global Constraints

- Semua dari rencana pertama (`2026-12-12-pitshell.md`) tetap berlaku: offline, numpy/scipy/matplotlib saja, parameter adjustable, data uji fiktif dibuat di dalam tes, tanpa CI, tanpa naik versi.
- Format `model.npz` **tidak berubah** (domain 1 = `frac/grade`, domain 2 = `frac2/grade2`) agar regresi Z4 tetap berlaku.
- Default parameter = default prototipe: blok 10 m, buffer grid 100 m, kolom kadar `Au`, konvensi dip `negBawah` (dip negatif = ke bawah), subcell 2 per sumbu, IDW pangkat 2, k 16, radius 25 m, min sampel 2, top cut persentil 99,5, bobot `1/max(d,1)^p`, sampel per wireframe `semua`; komposit mati (panjang 2 m, sisa minimum 50 %); vein mati (koridor 12 m, cut-off 0,5, hanya di luar wireframe, MMW 2,5 m, top cut 20, tebal 0,2–6 m, interval trace 20 m, radius 30 m, k 12, min 2, pangkat 2, jarak minimum 2 m).
- Batas grid: N > 2·10⁷ blok → `ValueError` dengan saran memperbesar blok / mengurangi buffer.

## Review Focus

1. Assay yang HOLEID-nya tidak ada di collar → dilewati dan dihitung di laporan, bukan galat. (Task 1)
2. Lubang tanpa survey → arah dari kolom azimuth/dip collar bila ada, selain itu tegak ke bawah. (Task 1)
3. Kolom kadar tidak ada → `ValueError` yang menyebut judul kolom yang tersedia. (Task 1)
4. Titik tepat di bidang muka wireframe → hasil stabil (perturbasi kecil gy/gz seperti prototipe), tidak terhitung dua kali. (Task 2)
5. Wireframe tanpa sampel di dalamnya → domain bernilai 0 untuk solid itu, laporan menyebut 0 sampel, tanpa galat. (Task 3)

---

### Task 1: `bor` — tabel, desurvey, komposit, intercept

**Files:** Create `tools/pitshell/pitshell/bor.py`; Test `tools/pitshell/tests/test_bor.py`; Modify `tests/sintetis.py` (tambah `tulis_bor(folder, set_, lubang, kadar_fn)` yang menulis collar/survey/assay CSV fiktif).

**Interfaces:**
- Produces:
  - `baca_tabel(path) -> tuple[list[str], list[list[str]]]` (pemisah `,` / `;` / tab otomatis; kutip dibuang).
  - `arah_vektor(az, dip, konvensi='negBawah') -> np.ndarray(3)`.
  - `desurvey(stasiun: list[tuple[md, vec]], x, y, z) -> Callable[[np.ndarray md], np.ndarray (n,3)]` — minimum curvature, ekstrapolasi lurus setelah stasiun terakhir.
  - `@dataclass Bor: lubang: dict[str, Callable], collar: dict[str, tuple], interval: dict[str, list[tuple[a, b, g]]], tanpa_collar: int`.
  - `muat_bor(collar, assay, survey=None, kolom_kadar='Au', konvensi='negBawah') -> Bor` — regex kolom sama dengan `RE` prototipe; kadar negatif → 0; interval tak sah dilewati.
  - `komposit(iv, panjang, min_frak) -> list[tuple[a, b, g, L]]` dan `intercept(iv, cutoff) -> list[tuple[a, b, g, L]]` (aturan prototipe).
  - `sampel(bor, komposit_m=None, min_frak=0.5) -> np.ndarray (n,4)` x, y, z, kadar di titik tengah.
  - `intercept_bor(bor, cutoff) -> np.ndarray (n,7)` x, y, z, kadar, panjang, ux, uy (arah horizontal ternormalisasi lubang).

- [ ] **Step 1: Uji gagal** — `test_desurvey_tegak`, `test_desurvey_miring_60` (az 90 dip −60, md 100 → Δx = 50, Δz = −86,60), `test_desurvey_lengkung_panjang_busur` (panjang lintasan = md), `test_komposit` dan `test_intercept` (kasus yang sama dengan `uji_vein_komposit.py`), `test_muat_bor_sintetis` (jumlah lubang & interval; assay tanpa collar dihitung — RF1), `test_tanpa_survey_pakai_collar_atau_tegak` (RF2), `test_kolom_kadar_tidak_ada` (RF3, `match='judul kolom'`).
- [ ] **Step 2:** GAGAL (modul tidak ada). **Step 3:** Implementasi. **Step 4:** LULUS. **Step 5:** Commit `pitshell: bor (desurvey, komposit, intercept)`.

### Task 2: `solid` — wireframe dan uji titik-dalam

**Files:** Create `pitshell/solid.py`; Test `tests/test_solid.py`; Modify `tests/sintetis.py` (tambah `lempeng(c, es, ed, en)` → (P, T) seperti `uji_data_proyek.py`).

**Interfaces:**
- Consumes: `io_surpac.baca_str`, `baca_dtm`.
- Produces:
  - `@dataclass Solid: nama: str, V: (n,3), T: (m,3) int`; `baca_solid(str_path, dtm_path) -> Solid` (titik semua segmen STR berurutan = indeks DTM).
  - `class IndeksYZ(V, T)` dengan `silang(y, z) -> np.ndarray` (X perpotongan garis sejajar sumbu X, terurut; perturbasi `gy = 1.37e-7·(cy+cz)`, `gz = 2.71e-7·(cy+cz)`).
  - `dalam_solid(sol, P: (n,3)) -> np.ndarray bool` (paritas jumlah perpotongan di kiri titik).

- [ ] **Step 1: Uji gagal** — `test_kubus_dalam_luar`, `test_lempeng_miring_vs_analitik` (2.000 titik acak, hasil = uji analitik), `test_titik_di_muka_stabil` (RF4: titik tepat di bidang muka x = konstanta tidak memberi paritas ganda; hasil sama untuk dua panggilan dan konsisten dengan titik bergeser 1e-9), `test_baca_solid_bolak_balik` (tulis_str_dtm → baca_solid).
- [ ] **Step 2–5:** GAGAL → implementasi → LULUS → commit `pitshell: solid`.

### Task 3: `estimasi` — grid, permukaan, subcell + IDW

**Files:** Create `pitshell/estimasi.py`; Test `tests/test_estimasi.py`.

**Interfaces:**
- Consumes: `Solid`, `IndeksYZ`, `dalam_solid`.
- Produces:
  - `@dataclass Grid: x0, y0, z0, B, nx, ny, nz`; properti `xc, yc, zc`.
  - `grid_otomatis(solids, sampel, topo_solids, B, buffer) -> Grid` — aturan `modelProyek`: kotak wireframe (atau sampel bila tanpa wireframe) ± buffer di XY, z0 = floor((zmin − B)/B)·B, puncak = max(z wireframe, z topo di dalam kotak); `ValueError` bila > 2·10⁷ blok.
  - `raster_permukaan(g, solids) -> np.ndarray (nx,ny)` — z maksimum di pusat kolom (barycentric), NaN di luar.
  - `@dataclass ParamIDW: nsub=2, pangkat=2.0, k=16, radius=25.0, min_sampel=2, cap_persen=99.5`.
  - `estimasi_domain(g, solids, sampel, p) -> tuple[frac, grade, laporan: list[dict]]` — per solid: sampel di dalam (dalam_solid), top cut persentil (indeks `floor(cap/100·(n−1))` pada urutan naik), subcell di dalam solid lewat interval perpotongan, IDW `cKDTree.query(k, distance_upper_bound=radius)` dengan bobot `1/max(d,1)^p`, subcell dengan < min_sampel dilewati; `frac += 1/nsub³`; `grade = Σg/frac`; frac dijepit ≤ 1. Laporan: nama, subcell, volume, sampel, rata-rata, cap, fraksi tidak terestimasi.

- [ ] **Step 1: Uji gagal** — `test_grid_otomatis`, `test_raster_bidang_miring` (= analitik), `test_volume_lempeng` (Σfrac·B³ dalam 3 % volume wireframe), `test_kadar_di_dalam` (blok dalam berkadar dekat nilai sampel), `test_cap_persentil`, `test_solid_tanpa_sampel` (RF5: frac 0, laporan sampel 0).
- [ ] **Step 2–5:** GAGAL → implementasi → LULUS → commit `pitshell: estimasi block model`.

### Task 4: `vein` — domain vein konseptual

**Files:** Create `pitshell/vein.py`; Test `tests/test_vein.py`.

**Interfaces:**
- Consumes: `Grid`, `dalam_solid`, `intercept_bor`.
- Produces: `@dataclass ParamVein` (default di Global Constraints, plus `luar_wf=True`) dan `domain_vein(g, intercept, garis: (K,2), p, solids) -> tuple[frac, grade, info: dict]` — port `domainVein` prototipe (proyeksi ke polyline, offset kiri positif, trace rata-rata tertimbang L·g per interval + rata-rata bergerak 3, IDW 2D (s, z), fraksi = min(1, max(tebal, MMW)/B), kadar = g·tebal/max(tebal, MMW)).

- [ ] **Step 1: Uji gagal** — skenario `uji_vein_komposit.py` dalam Python: vein tegak x = 10300, tebal 2 m, kadar 5, lubang az 90 dip −60, koridor digeser ke x = 10295 → kolom vein di |x − 10300| ≤ B, fraksi 0,5 (B = 5), kadar 4,0; `test_intercept_di_dalam_wireframe_dibuang`; `test_intercept_kurang_dari_minimum` (domain kosong + info).
- [ ] **Step 2–5:** GAGAL → implementasi → LULUS → commit `pitshell: domain vein konseptual`.

### Task 5: `bangun` + CLI `bangun`

**Files:** Create `pitshell/bangun.py`; Modify `pitshell/cli.py` (subperintah `bangun`), `tools/pitshell/README.md`; Test `tests/test_bangun.py`.

**Interfaces:**
- Consumes: semua di atas, `Model`, `simpan_model`.
- Produces: `bangun_model(cfg: dict) -> tuple[Model, dict laporan]`. Domain 1 = gabungan wireframe GC dan EXP: `gabung='prioritas'` (bawaan; GC utuh, sisa blok 1 − frac GC diisi EXP — diubah setelah tinjauan akhir: aturan lama membuang ore EXP di blok tepi GC) atau `'logam'` (domain dengan frac·grade lebih besar); domain 2 = vein (bila aktif). `topo` dari DTM (wajib); `pit` dari DTM (opsional; tanpa pit = topo); pit dijepit ≤ topo.
- CLI: `python -m pitshell bangun --keluar D --blok 10 --buffer 100 --kolom-kadar Au --konvensi-dip negBawah --collar-gc … --survey-gc … --assay-gc … (sama untuk -exp) --wf-gc a.str a.dtm [b.str b.dtm …] --wf-exp … --topo t.str t.dtm --pit p.str p.dtm --sampel-gc semua|gc|exp --sampel-exp … --gabung prioritas|logam --komposit 2 --sisa-komposit 50 --nsub --pangkat --k --radius --min-sampel --cap-persen --koridor k.str [opsi vein …]` → `D/model.npz`, `D/laporan_model.json`.

- [ ] **Step 1: Uji gagal** — `test_bangun_ujung_ke_ujung` (data fiktif lempeng GC/EXP + bor seperti `uji_data_proyek.py`: model terbentuk, volume GC < 3 %, raster topo = analitik, lalu `pushback` CLI pada model itu kode 0), `test_gabung_prioritas_vs_logam`, `test_bangun_dengan_vein` (frac2 terisi), `test_cli_bangun_berkas`.
- [ ] **Step 2–5:** GAGAL → implementasi → LULUS → commit `pitshell: bangun model dari data proyek + CLI`.
