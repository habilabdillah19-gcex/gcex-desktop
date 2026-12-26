#!/bin/bash
# Jalankan Ore Works (Rust) di Xvfb untuk uji GUI headless di kontainer Linux.
#   alat/jalan_gui.sh [project.owproj]      → log: $OUT/gui.log, pid: $OUT/gui.pid
# Variabel OW_* (OW_DEMO, OW_DEMO_SPD, OW_DBG_NASKAH, OW_DBG_SHOT, OW_UKURAN, OW_PREF, OW_DBG_TR, OW_UJI_*) diteruskan apa adanya.
# Hentikan dengan: kill $(cat $OUT/gui.pid)   (jangan pkill -n: bisa mematikan rekaman lain)
H=$(cd "$(dirname "$0")/.." && pwd)
OUT=${OUT:-/tmp/ow-uji}; D=${DISP:-:77}; mkdir -p "$OUT"
pkill -f "Xvfb $D" 2>/dev/null; sleep 0.5
Xvfb $D -screen 0 1920x1080x24 >/dev/null 2>&1 &
sleep 1.5
export DISPLAY=$D WINIT_UNIX_BACKEND=x11 WAYLAND_DISPLAY=
"${OW_BIN:-$H/target/release/oreworks}" "$@" > "$OUT/gui.log" 2>&1 &
echo $! > "$OUT/gui.pid"
