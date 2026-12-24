# Block Model native, tahap 2: impor, 3D, 2D, sayatan, legenda, ukur

**Tujuan:** exe pertama yang bisa dicoba pemilik di Windows: buka / import block model, lihat 3D dan penampang 2D, sayat, ukur, statistik.
**Desain:** `docs/superpowers/specs/2026-12-24-blockmodel-native-design.md`. Dikerjakan langsung di sesi, satu pemeriksa independen di akhir.

| Bagian | Berkas | Bukti |
|---|---|---|
| Pembaca .mdl dan CSV | `bm-core/src/{mdl,bmcsv,sumber,permukaan,tin}.rs` | `blok_paritas.rs`: sama dengan HTML 0.24.125 |
| Model, pilihan, kelas, statistik, penyederhanaan 3D | `model,pilih,elemen.rs` | idem |
| Sayatan dan garis bebas | `sayatan,area.rs` | idem |
| Ukur dan skala | `ukur.rs` | uji satuan |
| Renderer dan kamera | `bm-app/src/{render3d,kamera}.rs` | uji satuan, shader divalidasi, tangkapan layar |
| Alur muat / import / simpan | `tampil,impor.rs` | `uji_ui.rs` |
| Layar 3D / 2D, Properti | `pandang,ui_blok.rs` | `uji_ui.rs`, tangkapan layar |

**Keputusan yang diambil**
- Blok dibaca langsung dari file, tanpa cache di disk seperti backend Python: 2 juta blok CSV terbaca ±2 detik.
- Batas kotak 3D 400.000 / 150.000 / 60.000 (di HTML lebih kecil); laporan selalu memakai semua blok.
- Ukur 3D mengambil titik di permukaan blok dan menempel ke sudut blok (14 px); di HTML hanya menempel ke titik data.
- Layer topografi / pit, profilnya di penampang, dan panel Layer: tahap 3. Topo × Pit: tahap 7.
