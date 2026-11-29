# Skrip uji Pit Studio (alat pengembang, bukan bagian installer)

Dipakai sesi Claude untuk menguji `app-ps/index.html` dengan Playwright (Chromium, swiftshader). Skrip ditulis untuk folder kerja `/tmp/tut`
dan berkas `/mnt/user-data/outputs/Pit_Studio.html`; salin ke sana (atau sesuaikan jalurnya) sebelum dipakai.

| Skrip | Guna |
|---|---|
| `rb.sh` | bangun ulang (`web-src-ps/bangun_ps.py`) + cek sintaks |
| `demo_diag.py` | regresi demo: `FROM`, `TO` (eksklusif), `SPD`, `JS`; mencetak tolok ukur kerapian tiap shot dan `CH n` tiap bab (1 = B … 15 = P). Regresi penuh = `FROM=0 TO=8` dan `FROM=8 TO=16` (± 13 menit) |
| `demo_at.py` | berhenti di satu shot: `AT=<nama shot>`, `EVJ=<JS>` → `at.json`, `at.png` |
| `trect.py`, `rt.sh` | pit uji persegi 260 × 100 m (`RPAT=spiral|zig`, `INITJS`, `PSS`, `MODE=top`) + gambar |
| `iw.py` | halaman + topo latihan + pit persegi, lalu jalankan `EVJ` |
| `plotj.py`, `tab.py` | gambar denah string dari JSON; tabel string |
| `demo_run3.py`, `mk_tut3.py` | ambil gambar tiap shot demo (`OUT`) lalu susun PDF tutorial |
| `rec2.py`, `runrec28.sh`, `conv_video.sh` | rekam video demo per bab lalu gabung (ffmpeg) |

`trect.py` dan `iw.py` memerlukan `topo_latihan.str` = topografi latihan fiktif demo (Demo → Topografi, lalu ekspor string topografi).
Semua data uji fiktif; jangan menaruh data proyek nyata di folder ini.

## Catatan uji (29 Nov 2026)
- `demo_diag.py` / `demo_at.py`: env `INIT` (demo_diag) / `INITJS` (demo_at) dijalankan SEBELUM halaman dimuat (`add_init_script`) untuk flag yang dibaca saat skrip dimuat, mis. `window.__DORE`; `JS` baru jalan sesudah halaman dimuat. `PJS` menulis ke `/tmp/hx/pjs.json` (siapkan folder `/tmp/hx`); `DUMP` ke `/tmp/hx/spts.json`.
- Kasus uji TERPISAH poligon bijih (bukan demo bawaan): `INIT="window.__DORE=1"` (opsional `window.__DO1=[[u,v],…]` untuk bentuk lain). Keadaan: bab B belum 0/0/0/0 (lihat `CATATAN_PIT_STUDIO_TEMUAN_POLIGON_BIJIH_29NOV_SIANG.md` di proyek).
- `topo_latihan.str` untuk `trect.py`: dekode `DEMO_GZ.topo` (base64 gzip) dari `web-src-ps/a24_data.js`.
- Mesin 2 core: maksimal 2 Chromium paralel.

