#!/bin/bash
# Jalankan aplikasi native di Linux tanpa layar (Xvfb + Vulkan lavapipe), lalu ambil tangkapan layar.
# Kait uji lewat variabel lingkungan (lihat ps-app/src/main.rs & pit_ui.rs):
#   PITSTUDIO_PIT=berkas.pit.json   buka project saat mulai
#   PITSTUDIO_BUAT=1                langsung "Buat pit"
#   PITSTUDIO_EKSPOR=folder         tulis .str / .dxf / .dxf permukaan / .csv setelah pit jadi
#   PITSTUDIO_EDIT_IMPOR=berkas  muat pit impor ke Edit pit (- = jendela pilihan);  PITSTUDIO_SAYAT=<RL>  digit dengan tampilan disayat
#   PITSTUDIO_SAYATAN=1 / 2         buka jendela Sayatan & Ukur saat mulai (2 = + Lihat di 3D); PITSTUDIO_SAYATAN_PNG=berkas.png simpan PNG penampang
#   PITSTUDIO_ZONA="e,n;e,n;…"      zona / sump Edit pit;  PITSTUDIO_SHELL_EKSPOR=folder, PITSTUDIO_SHELL_RF=1
#   PITSTUDIO_SHELL=1 / 2 / 3       buka jendela Optimasi pit shell (2 = hitung setelah pit jadi, 3 = + Jadikan desain shell terbaik, 4 = + Push Back / Perdalam pit)
#   PITSTUDIO_CATCHMENT=1 / 2 / 3   buka jendela Catchment area (2 = langsung hitung, 3 = + poligon & edit)
#   PITSTUDIO_PERDALAM=<RL>         setelah pit jadi, Edit pit → Perdalam sampai RL itu
#   PITSTUDIO_PUSHBACK=<m>          setelah pit jadi, Edit pit → Push Back sejauh m (negatif = Shrinkage)
#   PITSTUDIO_FRONT="rl|target|e,n;…[|s:e,n][|terima]"  setelah pit jadi, hitung satu bulan front galian
#   PITSTUDIO_PANDU="[bench;]zt=RL;tv=m3;terima;balik=0;sb=e,n;…"  setelah pit jadi, desain terpandu (bench = bench demi bench) lalu perintahnya; "siap" = jendela persiapan saja
#   PITSTUDIO_IMPOR="topo:a.str;desain:b.str;bm:c.mdl"   antrean impor;  PITSTUDIO_SIMPAN=hasil.pit.json
#   PITSTUDIO_DEMO=X[:n]            demo terpandu bab X, lompat ke langkah n lalu jeda;  PITSTUDIO_DEMO_LOG=1  cetak hasil / galat tiap langkah
# Pakai:  xvfb-run -a -s "-screen 0 1600x900x24" alat/jalankan_headless.sh <ps-app> <layar.png> [detik]
# Catatan: jangan set WGPU_BACKEND=gl (gagal membuat surface di Xvfb); biarkan wgpu memilih Vulkan (lavapipe).
APP=$1; PNG=$2; T=${3:-25}
"$APP" > "${PNG%.png}.log" 2>&1 &
P=$!
sleep "$T"
import -window root "$PNG"
kill $P 2>/dev/null
