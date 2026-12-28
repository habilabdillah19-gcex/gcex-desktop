#!/usr/bin/env bash
# Rekam ulang video pamer PSO (naskah pso-app/src/naskah_pushback.rs) tanpa layar. Pakem isi video: PAKEM_VIDEO_DEMO.md
# Pakai: alat/rekam_pamer.sh <folder hasil> [en|id] [fps=30]
#   Draf cepat: fps 10. PSO_APP=<jalur pso release>, PSO_UKURAN=1920x1080, PSO_ZOOM=1.25, PSO_REKAM_CUPLIK=<folder PNG tiap kartu>,
#   PSO_SKENARIO=<folder di luar repo: skenario.json + berkas>; kosong = data latihan fiktif.
# Perlu xvfb-run, ffmpeg, python3 + numpy. Keluar dengan kode 1 bila ada langkah naskah yang gagal; videonya tidak dipakai.
set -uo pipefail
[ $# -ge 1 ] || { sed -n 2,6p "$0"; exit 2; }
akar=$(cd "$(dirname "$0")/.." && pwd)
app=${PSO_APP:-${CARGO_TARGET_DIR:-$akar/target}/release/pso}
[ -x "$app" ] || { echo "pso tidak ditemukan: $app (cargo build --release --locked -p pso-app)" >&2; exit 1; }
hasil=$(realpath -m "$1"); mkdir -p "$hasil"
bhs=${2:-en}; fps=${3:-30}; uk=${PSO_UKURAN:-1920x1080}; zoom=${PSO_ZOOM:-1.25}
o=$hasil/PSO_Pushback_Pit_$bhs; d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
(cd "$d" && PSO_NASKAH=pushback PSO_REKAM="$d/a.mp4" PSO_REKAM_FPS=$fps PSO_REKAM_LAJU=2 PSO_UKURAN=$uk PSO_ZOOM=$zoom PSO_BAHASA=$bhs PSO_NASKAH_DBG=1 \
    xvfb-run -a -s "-screen 0 ${uk}x24" "$app" > "$o.log" 2>&1)
if ! grep -q "naskah selesai: .* 0 gagal" "$o.log"; then
    echo "GAGAL:"; grep "GAGAL\|selesai\|panicked" "$o.log"; mv "$d/a.mp4" "$o.GAGAL.mp4" 2>/dev/null; exit 1
fi
# pudar silang di pergantian mendadak hanya untuk 1920x1080 30 fps
if [ "$fps" = 30 ] && [ "$uk" = 1920x1080 ]; then python3 "$akar/../pitstudio-rs/alat/haluskan_video.py" "$d/a.mp4" "$o.mp4" >> "$o.log" 2>&1 || exit 1; else mv "$d/a.mp4" "$o.mp4"; fi
echo "LULUS $o.mp4"
