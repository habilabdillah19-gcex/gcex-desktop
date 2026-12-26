#!/bin/bash
# Rekam video demo berkursor ke mp4 (bingkai-tetap, butuh ffmpeg & Xvfb).
#   alat/rekam_video.sh <kunci-naskah> <keluaran.mp4> [LEBARxTINGGI]
# Kunci naskah (src/naskah.rs): vid-eks (wireframe eksplisit), vid-imp (implisit), vid-ana (Studio Analisis).
# Bahasa: PREF=alat/pref_en.json (Inggris) atau alat/pref_id.json (bawaan). Kecepatan putar diatur di naskah (2×).
# Biner disalin dulu agar cargo build berikutnya tidak mengganggu rekaman yang sedang berjalan.
H=$(cd "$(dirname "$0")/.." && pwd)
OUT=${OUT:-/tmp/ow-uji}; U=${3:-1920x1080}; D=${DISP:-:78}; mkdir -p "$OUT"
pkill -f "Xvfb $D" 2>/dev/null; sleep 0.5
Xvfb $D -screen 0 ${U}x24 >/dev/null 2>&1 &
sleep 1.5
export DISPLAY=$D WINIT_UNIX_BACKEND=x11 WAYLAND_DISPLAY=
cp "$H/target/release/oreworks" "$OUT/ow_rekam_$1"
OW_DBG_NASKAH=1 OW_UKURAN=$U OW_DEMO="$1" OW_REKAM="$2" OW_PREF=${PREF:-$H/alat/pref_id.json} OW_UJI_EKSPOR=$OUT/eks_video \
  "$OUT/ow_rekam_$1" > "$OUT/video_$1.log" 2>&1
echo "keluar $?  ·  klik gagal: $(grep -c GAGAL "$OUT/video_$1.log")  ·  log: $OUT/video_$1.log"
pkill -f "Xvfb $D"
