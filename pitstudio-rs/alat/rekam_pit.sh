#!/usr/bin/env bash
# Rekam video pembentukan pit final (naskah `pit`, ps-app/src/naskah_pit.rs) tanpa layar.
# Pakai: PS_APP=<jalur ps-app release> alat/rekam_pit.sh keluaran.mp4 [lebar=1920] [tinggi=1080] [fps=30] [zoom=1.1]
# Perlu xvfb-run dan ffmpeg. Berkas kerja di folder sementara; keluaran.mp4 satu-satunya hasil.
set -euo pipefail
[ $# -ge 1 ] || { sed -n 2,4p "$0"; exit 2; }
akar=$(cd "$(dirname "$0")/.." && pwd)
app=${PS_APP:-${CARGO_TARGET_DIR:-$akar/target}/release/ps-app}
[ -x "$app" ] || { echo "ps-app tidak ditemukan: $app (cargo build --release --locked -p ps-app)" >&2; exit 1; }
keluar=$(realpath -m "$1"); l=${2:-1920}; t=${3:-1080}
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
mkdir "$d/cad"; cp "$app" "$d/ps-app"; echo id > "$d/PitStudio_bahasa.txt"
gunzip -c "$akar/data/proyek/switchback.pit.json.gz" > "$d/pit.pit.json"
cd "$d"
export PITSTUDIO_PIT="$d/pit.pit.json" PITSTUDIO_NASKAH=pit PITSTUDIO_REKAM="$keluar" PITSTUDIO_REKAM_FPS="${4:-30}" PITSTUDIO_REKAM_LAJU=1
export PITSTUDIO_UKURAN="${l}x${t}" PITSTUDIO_ZOOM="${5:-1.1}" PITSTUDIO_NASKAH_DBG=1 PITSTUDIO_CADANGAN_DIR="$d/cad"
xvfb-run -a -s "-screen 0 ${l}x${t}x24" "$d/ps-app"
