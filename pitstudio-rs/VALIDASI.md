# Validasi rekayasa Pit Studio

Uji paritas (`cargo test`) hanya membuktikan bahwa native = HTML. Halaman ini menjawab pertanyaan lain: **apakah pit yang diekspor memang sesuai
parameter yang diketik, dan apakah volumenya benar?** Alat ukurnya `alat/validasi_pit.py`: Python terpisah yang hanya membaca berkas ekspor
(.str, .dxf permukaan, topografi .dxf) dan tidak memakai kode aplikasi.

## Toleransi (ditetapkan 29 Des 2026, sebelum pengukuran pertama)

| Besaran | Cara ukur | Batas |
|---|---|---|
| Volume terhadap rumus analitik | pit kotak / segi enam di topografi datar, jumlah limas terpancung | ±0,5 % |
| Volume terhadap ukur ulang | integral topografi − pit atas segitiga .dxf permukaan (aplikasi memakai sel grid) | ±0,5 % |
| Tinggi bench | selisih RL string crest–toe berurutan | ±0,05 m |
| Sudut muka bench | crest → toe terdekat satu bench di bawahnya, tanpa sampel di sekitar jalan | median ±0,5°; 95 % sampel dalam ±2° |
| Lebar berm | toe → crest terdekat di RL yang sama, tanpa sampel di sekitar jalan | median ±0,1 m; 95 % sampel ≥ rencana − 0,2 m |
| Kemiringan jalan | tepi jalan per 10 m mendatar | 95 % panjang ≤ rencana + 0,5 poin persen |
| Lebar jalan | jarak antar tepi pada RL yang sama | median ±0,2 m; 5 % tersempit ≥ rencana − 0,5 m |
| Terhadap software komersial (volume) | permukaan yang sama, dihitung di software itu | ±1 % |
| Terhadap software komersial (sudut, berm, kemiringan) | diukur pengguna di software itu | ±0,5°; ±0,2 m; ±0,5 poin persen |

Aturan main: batas tidak dilonggarkan sesudah melihat hasil. Yang tidak lulus dicatat sebagai temuan, lalu diperbaiki atau dijelaskan.
