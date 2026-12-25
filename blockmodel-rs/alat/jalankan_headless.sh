#!/bin/bash
# Jalankan aplikasi di Linux tanpa layar (Xvfb + Vulkan lavapipe), lalu ambil tangkapan layar.
# Pakai: xvfb-run -a -s "-screen 0 1600x900x24" alat/jalankan_headless.sh <GCEx-BlockModel> <layar.png> [detik]
# Perlu: apt-get install mesa-vulkan-drivers libxkbcommon-x11-0 imagemagick. Jangan set WGPU_BACKEND=gl (gagal di Xvfb).
"$1" > "${2%.png}.log" 2>&1 &
P=$!
sleep "${3:-6}"
if ! kill -0 $P 2>/dev/null; then echo "aplikasi sudah berhenti:"; cat "${2%.png}.log"; exit 1; fi
import -window root "$2"
kill $P
