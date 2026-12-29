#!/usr/bin/env bash
# Rekam ulang empat video pamer (naskah pamer1–4, ps-app/src/naskah_pamer.rs) tanpa layar. Pakem isi video: PAKEM_VIDEO_DEMO.md
# Pakai: alat/rekam_pamer.sh <folder hasil> [1|2|3|4|semua] [en|id|es|su] [fps=30]
#   Draf cepat: fps 10. PS_APP=<jalur ps-app release>, PITSTUDIO_UKURAN=1920x1080.
# Perlu xvfb-run, ffmpeg, python3 + numpy. Keluar dengan kode 1 bila ada langkah naskah yang gagal; videonya tidak dipakai.
set -uo pipefail
[ $# -ge 1 ] || { sed -n 2,5p "$0"; exit 2; }
akar=$(cd "$(dirname "$0")/.." && pwd)
app=${PS_APP:-${CARGO_TARGET_DIR:-$akar/target}/release/ps-app}
[ -x "$app" ] || { echo "ps-app tidak ditemukan: $app (cargo build --release --locked -p ps-app)" >&2; exit 1; }
hasil=$(realpath -m "$1"); mkdir -p "$hasil"
no=${2:-semua}; [ "$no" = semua ] && no="1 2 3 4"
bhs=${3:-en}; fps=${4:-30}; uk=${PITSTUDIO_UKURAN:-1920x1080}
nama=(- Pit_Final_dan_Pit_Edit Pit_Schedule Penampang_dan_Rainbow_Contour Desain_Otomatis_Pit_Lama_dan_Ramp)
satu() {
    local d laju=2 o=$hasil/$1_${nama[$1]}_$bhs
    [ "$1" = 4 ] && laju=3  # video 4 paling panjang
    d=$(mktemp -d); mkdir "$d/cad"; cp "$app" "$d/ps-app"; echo "$bhs" > "$d/PitStudio_bahasa.txt"
    (cd "$d" && PITSTUDIO_NASKAH=pamer$1 PITSTUDIO_REKAM="$d/a.mp4" PITSTUDIO_REKAM_FPS=$fps PITSTUDIO_REKAM_LAJU=$laju PITSTUDIO_UKURAN=$uk \
        PITSTUDIO_ZOOM=${PITSTUDIO_ZOOM:-1.1} PITSTUDIO_NASKAH_DBG=1 PITSTUDIO_CADANGAN_DIR="$d/cad" \
        xvfb-run -a -s "-screen 0 ${uk}x24" ./ps-app > "$o.log" 2>&1)
    local r=1
    if grep -q "naskah selesai: .* 0 gagal" "$o.log"; then
        r=0
        # pudar silang di pergantian mendadak hanya untuk 1920x1080 30 fps
        if [ "$fps" = 30 ] && [ "$uk" = 1920x1080 ]; then python3 "$akar/alat/haluskan_video.py" "$d/a.mp4" "$o.mp4" >> "$o.log" 2>&1 || r=1; else mv "$d/a.mp4" "$o.mp4"; fi
    fi
    [ $r = 0 ] && echo "LULUS $o.mp4" || { echo "GAGAL video $1:"; grep "GAGAL\|selesai\|panicked" "$o.log"; mv "$d/a.mp4" "$o.GAGAL.mp4" 2>/dev/null; }
    rm -rf "$d"; return $r
}
pid=(); for i in $no; do satu "$i" & pid+=($!); done
k=0; for p in "${pid[@]}"; do wait "$p" || k=1; done; exit $k
