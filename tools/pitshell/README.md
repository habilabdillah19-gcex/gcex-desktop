# pitshell — Pit Shell Optimization (paket Python)

> **Hasil optimasi, bukan desain pit** (tanpa bench, berm, jalan, sudut geoteknik). Shell adalah batas ekonomi dari block model.

Paket offline (numpy, scipy, matplotlib) yang memindahkan logika kajian pushback Z4 (opt3.py, exp.py, shstats.py)
menjadi modul teruji. Desain: `docs/superpowers/specs/2026-12-11-pitshell-design.md`.

## Pasang & uji
```
pip install -r requirements.txt
python -m pytest -q                                   # uji sintetis (detik)
PITSHELL_Z4_DATA=/path/z4pit python -m pytest -m z4   # regresi Z4 (data di luar repo; menit)
# folder Z4: data_antara/, regresi/ (dari ZIP skrip asli) + wilayah_z4.json (kode sektor & kotak wilayah per skenario)
```

## Format masukan `model.npz`
Grid reguler, indeks `[i, j, k]` = X, Y, Z naik. Kunci: `xc, yc, zc` (pusat blok), `B` (ukuran blok, kubus),
`frac, grade` (domain utama: fraksi ore 0–1, kadar g/t), opsional `frac2, grade2` (domain kedua, mis. vein konseptual;
nilai blok = domain bernilai terbesar), `topo, pit` (permukaan per kolom; NaN = di luar data; `pit` = pit eksisting / acuan).
Blok di atas topo = udara; blok di antara topo dan pit = sudah tergali (dipaksa, nilai 0).

## Bangun `model.npz` dari data proyek
```
python -m pitshell bangun --keluar model/ --blok 10 --buffer 100 \
  --collar-gc collar_gc.csv --survey-gc survey_gc.csv --assay-gc assay_gc.csv \
  --collar-exp collar_exp.csv --survey-exp survey_exp.csv --assay-exp assay_exp.csv \
  --wf-gc gc1.str gc1.dtm gc2.str gc2.dtm --wf-exp exp.str exp.dtm \
  --topo topo.str topo.dtm --pit pit.str pit.dtm [--koridor koridor.str]
```
Bor: CSV/TSV, judul kolom dikenali otomatis (HOLEID/BHID, EAST/X, NORTH/Y, RL/Z, FROM/TO, DEPTH/AT, AZIMUTH, DIP);
`--kolom-kadar Au`, `--konvensi-dip negBawah|posBawah`, `--komposit 2 --sisa-komposit 50` (kosong = tanpa komposit).
Assay tanpa collar dilewati dan dihitung di laporan; lubang tanpa survey memakai azimuth/dip collar, selain itu tegak.
Domain 1 = wireframe GC + EXP (subcell `--nsub 2` di dalam solid, IDW per solid berbatas keras `--pangkat 2 --k 16
--radius 25 --min-sampel 2`, top cut persentil `--cap-persen 99.5`; `--sampel-gc/--sampel-exp semua|gc|exp`), digabung
`--gabung prioritas` (GC utuh, sisa blok 1 − frac GC diisi EXP, kadar tertimbang fraksi) atau `logam` (frac·kadar terbesar). Domain 2 = vein konseptual dari
intercept bor di koridor polyline `--koridor` (opsi `--vein-koridor 12 --vein-cutoff 0.5 --vein-mmw 2.5 --vein-top 20
--vein-tebal-min 0.2 --vein-tebal-maks 6 --vein-bin 20 --vein-radius 30 --vein-k 12 --vein-min-sampel 2 --vein-pangkat 2
--vein-jarak-min 2`, `--vein-dalam-wf` untuk ikut memakai intercept di dalam wireframe). Topo wajib; pit opsional (tanpa = topo),
dijepit ≤ topo. Grid otomatis: kotak wireframe (atau sampel) ± buffer, puncak = max(z wireframe, topo di kotak); > 2·10⁷ blok ditolak.
Keluaran: `model.npz` dan `laporan_model.json` (grid, jumlah bor/sampel, per solid: volume, sampel, rata-rata, top cut,
porsi tidak terestimasi; ringkasan vein).

## Pakai
```
python -m pitshell ultimate  --model model.npz --keluar hasil/ult
python -m pitshell bersarang --model model.npz --rf 0.5,0.7,0.9,1.0 --keluar hasil/rf
python -m pitshell pushback  --model model.npz --wilayah wilayah.str --keluar hasil/pb --sr-maks 10 --lebar-lantai 25
python -m pitshell gabung    --model model.npz --shell hasil/pb/shell.npy hasil/pb2/shell.npy --keluar hasil/gab
```
Opsi bersama: `--harga 3000 --recovery 0.8 --cutoff 0.5 --proses 25 --tambang 3 --sg 2.7 --skala 10`,
`--pola silang|lereng --sudut 45 --level 6`, `--tanpa-larang-tepi`, `--satuan-sr bcmt|tt` (bawaan bcm/t), `--nama`, `--tanggal dd-Mmm-yy`.
Wilayah pushback: poligon `.str` (string terluas dipakai) atau masker `.npy` bool NX×NY.

Keluaran per skenario: `shell*.npy`, `statistik.json` (parameter, statistik, kandidat lantai, verifikasi),
`*_shell.str/.dtm`, `*_outline.str` (crest = string 1, lantai = string 2), `pratinjau.png`, `BACA_SAYA.txt`.
Verifikasi bawaan: indeks segitiga valid, selisih volume < 1 %, lantai lolos opening cakram, SR < batas; gagal → kode keluar 1.
Tanpa lantai yang memenuhi SR: kode keluar 0, `statistik.json` berisi kandidat dan pesan, tanpa berkas shell.
Masukan salah (berkas tidak ada, `--rf` kosong, bentuk shell `gabung` ≠ model, nilai blok terlalu besar untuk
min-cut int32 → perbesar `--skala`): pesan `Galat: …` di stderr, kode keluar 2.

## Modul
`io_surpac` (STR/DTM), `blockmodel` (model, masker, wilayah), `value` (nilai blok, statistik), `precedence` (pola & busur),
`mincut` (max-closure dinic, shell bersarang), `floor_search` (lantai pushback, aturan opt3), `surface_export` (permukaan, outline),
`bor` (tabel, desurvey minimum curvature, komposit, intercept), `solid` (wireframe, titik-dalam), `estimasi` (grid, raster
permukaan, subcell + IDW), `vein` (domain vein konseptual), `bangun` (model dari data proyek), `cli`.
