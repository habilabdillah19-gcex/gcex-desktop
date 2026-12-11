# Desain: paket `pitshell` (optimasi pit shell / pushback)

Tanggal: 11 Des 2026 · Status: menunggu persetujuan pemilik

## Maksud
Skrip kajian pushback Z4 (opt3.py, shstats.py, exp.py) ditulis untuk satu sesi analisis: path absolut,
parameter di dalam kode, tanpa tes. Pemilik ingin logika itu menjadi paket Python yang bisa dipakai ulang
untuk pit lain, mengikuti skill `pit-shell-optimasi`, dibangun dengan TDD, dan dibuktikan dengan
mereproduksi hasil Z4.

## Sasaran
- Paket `pitshell` di `tools/pitshell/` + CLI `python -m pitshell`, 100% offline, siap PyInstaller
  (numpy, scipy, matplotlib saja; tanpa impor dinamis, tanpa admin).
- Modul: `io_surpac`, `blockmodel`, `value`, `precedence`, `mincut`, `floor_search`, `surface_export`, `cli`.
- Parameter (harga, recovery, cut-off, biaya proses/tambang, SG, cakram lantai, batas SR + satuannya,
  skala nilai, jumlah iterasi) menjadi argumen dengan default Z4 dari skill.
- Keluaran per skenario: shell `.npy`, statistik (JSON + cetak), STR/DTM permukaan, STR outline
  crest/lantai, PNG pratinjau, BACA_SAYA; plus DTM gabungan (min semua permukaan terpilih).
- Verifikasi bawaan: indeks segitiga < jumlah titik, selisih volume < 1 %, lantai lolos opening cakram,
  SR < batas.

## Bukan sasaran
- Membangun block model dari wireframe / assay (bm.py, bm2.py, evein.py, evdom.py). Paket mulai dari
  block model reguler yang sudah berisi fraksi ore dan kadar.
- Pembaca STR/DTM biner Surpac (hanya ASCII).
- Integrasi ke aplikasi (backend FastAPI, Pit Studio), installer, Release, langkah CI. Bisa menyusul;
  backend nanti cukup mengimpor paket ini.
- Mempercepat algoritma. Kecocokan dengan hasil Z4 didahulukan.

## Anti-sasaran (gagal walau "jalan")
- Hasil Z4 berbeda dari skrip asli tanpa penjelasan.
- Data Z4 (data proyek nyata) masuk repo atau Release (CLAUDE.md: data contoh harus fiktif).
- Menilai / menyebut sisa cadangan di dalam pit aktif: blok di dalam pit eksisting hanya dipaksa
  tergali bernilai 0.
- Shell disajikan sebagai desain pit. Setiap BACA_SAYA dan header STR menyatakan "hasil optimasi,
  bukan desain (tanpa bench/berm/jalan/sudut geoteknik)".

## Pendekatan yang dipertimbangkan
| | Pendekatan | Untung | Rugi |
|---|---|---|---|
| **A (dipilih pemilik)** | Paket mandiri `tools/pitshell/` + CLI | Teruji dan dicocokkan dengan Z4 dulu; installer tidak berubah, versi tidak naik | Belum ada tombol di aplikasi |
| B | Langsung di `backend/gcex_backend/` + endpoint | Siap dipanggil aplikasi | Installer berubah dan versi naik sebelum ada pemakai |
| C | Port ke JS di Pit Studio | Tanpa Python | Max-flow ~1 juta node lambat di JS; tidak bisa dicocokkan langsung dengan scipy |

## Data masukan (format paket)
Satu berkas `model.npz` (grid reguler, indeks `[i,j,k]` = X, Y, Z naik):
- `xc, yc, zc`: pusat blok; `B`: ukuran blok (kubus).
- `frac`, `grade`: domain utama (fraksi ore terestimasi 0–1, kadar g/t).
- opsional `frac2`, `grade2`: domain kedua (mis. vein konseptual); nilai blok = nilai domain terbesar.
- `topo`, `pit`: permukaan per kolom (NaN = di luar data). `pit` = pit eksisting / final pit acuan.

Wilayah pushback: masker 2D kolom (`.npy` bool `NX×NY`) **atau** poligon STR ASCII
(kolom yang pusatnya di dalam poligon). Tanpa wilayah = seluruh grid.

## Algoritma (setia pada opt3.py)
1. **Nilai**: `rev = recovery·harga/31,1035`; per domain `v = frac·(g·rev − proses)` bila `g ≥ cut-off`
   (dan `frac > 0`), selain itu 0; `val = ton·(max(v1, v2) − tambang)`; `ton = B³·SG`.
2. **Masker**: `air` = pusat blok di atas topo atau topo NaN; `inPit` = bukan air dan di atas `pit`
   → `val = 0`, dipaksa tergali; `terbuka` = pusat di atas `pit`.
3. **Precedence**: node = blok bukan air; busur dari blok bukan air dan bukan inPit ke
   `(i,j,k+1), (i±1,j,k+1), (i,j±1,k+1)` yang juga node.
4. **Min-cut**: nilai dibulatkan `round(val/skala)` (skala 10) ke int; source→positif, negatif→sink,
   precedence INF (2³⁰), paksa = source→INF, larang = →sink INF; `maximum_flow(..., 'dinic')`;
   tergali = jangkauan BFS dari source di graf residual, dikurangi inPit dan air.
5. **Pencarian lantai** per level k (urutan dan aturan persis opt3.py, termasuk `oreL < 2 → lewati`,
   komponen lantai dengan < 2 sel ore dilewati, kerucut silang ke atas, larang di bawah RL lantai dan sel
   lain di level lantai, iterasi pembuangan komponen yang gagal opening maks 10 kali; label 3D
   konektivitas-6).
6. **Pilih**: shell dengan nilai (USD) terbesar di antara yang `ore > 0` dan `SR < batas`, walaupun
   nilainya negatif (Vein Timur Z4: −0,02 jt USD). Laporan menandai shell bernilai negatif.
7. **Statistik**: ton total, ore (domain yang dipakai per blok), kadar, koz, SR, nilai, porsi domain 2.
   SR = (total − ore)/ore dalam **t/t** (default skill) atau **bcm/t** = (total − ore)/SG/ore
   (dipakai kajian Z4).

## Ekspor permukaan (setia pada exp.py)
`z = min(pit, zc[k_terdalam] − B/2)`; titik di pusat kolom, buang NaN; Delaunay XY; buang segitiga
dengan sisi > 1,44·B; STR/DTM ASCII CRLF sesuai format skill; outline = kontur 0,5 masker kolom tergali
(crest, Z diinterpolasi) dan masker kolom di RL lantai; poligon ditutup. Tanggal header = tanggal
proses (`dd-Mmm-yy`), bisa diberi.

## Pengujian
- **TDD per modul, data sintetis kecil** (`tools/pitshell/tests/`, pytest, detik): satu blok ore →
  kerucut terbalik; blok negatif tidak tergali; paksa/larang dihormati; lantai lebih sempit dari cakram
  ditolak; inPit bernilai 0 dan tergali; nilai dua domain ambil maksimum; SR t/t vs bcm/t; STR/DTM baca
  ulang (indeks valid, CRLF, header); volume permukaan = jumlah blok × B³ (< 1 %); poligon STR → masker.
- **Regresi Z4** (`tests/test_regresi_z4.py`, ditandai `z4`): membaca data dari folder di luar repo
  (`PITSHELL_Z4_DATA` → berisi `data_antara/` dan `regresi/` dari ZIP skrip asli), **dilewati bila tidak
  ada**. Adaptor uji mengubah data antara Z4 ke format paket (`frac = (of − unest).clip(0)`, wilayah dari
  kode sektor `sec.npy` + kotak Vein Timur persis seperti opt3.py). Kriteria lulus, USD 3.000/oz,
  SR < 10 bcm/t:
  - shell **identik per blok** dengan `regresi/sh3_3000_{SSE,BD,TG,ST}_ev1.npy`;
  - lantai RL 205 / 225 / 195 / 285; tonase 1.357 / 632 / 1.924 / 119 kt.
  - Waktu: ST ±1,5 menit (skrip asli diukur 98 s); skenario lain lebih lama, jadi uji ini dijalankan
    manual / di kontainer, bukan di CI.

## Struktur berkas
```
tools/pitshell/
  README.md            cara pakai, format masukan, catatan "bukan desain pit"
  requirements.txt     numpy, scipy, matplotlib (+ pytest untuk uji)
  pitshell/__init__.py, __main__.py, io_surpac.py, blockmodel.py, value.py, precedence.py,
           mincut.py, floor_search.py, surface_export.py, cli.py
  tests/   test_<modul>.py (sintetis), z4_adapter.py, test_regresi_z4.py
```

## Keputusan saya (bisa dikoreksi pemilik)
- Default satuan SR = t/t sesuai skill; uji Z4 memakai bcm/t secara eksplisit.
- Wilayah dari poligon STR ASCII ikut dibuat (skill menyebut poligon); dari kode sektor tidak (khusus Z4,
  hanya di adaptor uji).
- Uji sintetis belum dipasang di CI (menyentuh workflow; lihat CLAUDE.md soal tag Release). Bisa menyusul
  atas permintaan.
- Commit di cabang kerja `claude/gracious-mayer-jibvyr`; push hanya atas permintaan pemilik.

## Diserahkan ke pembuat
Nama fungsi internal, susunan argumen CLI, isi JSON statistik, gaya PNG pratinjau.
