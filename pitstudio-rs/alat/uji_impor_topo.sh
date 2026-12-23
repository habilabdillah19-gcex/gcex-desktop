#!/bin/sh
# Regresi aplikasi: topografi yang baru diimpor (project belum disimpan) harus dipakai "Buat pit" —
# keluaran .csv / .str harus sama persis dengan project yang topografinya sudah tersimpan di dalamnya.
# Pakai: alat/uji_impor_topo.sh [target/release/ps-app]   (Linux + xvfb)
set -e
cd "$(dirname "$0")/.."
A=$(realpath "${1:-target/release/ps-app}"); T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
python3 - "$T" <<'P'
import gzip, json, sys
t = sys.argv[1]
d = json.load(gzip.open('data/proyek/k.pit.json.gz'))
d['rOn'] = False
json.dump(d, open(t + '/ada.pit.json', 'w'))
o = ['topo,01-Jan-26,,', '0, 0.000, 0.000, 0.000']
for l in d['topo'][0]['L']:
    o += [f'1, {p[1]:.3f}, {p[0]:.3f}, {p[2]:.3f},' for p in l] + ['0, 0.000, 0.000, 0.000,']
o.append('0, 0.000, 0.000, 0.000, END')
open(t + '/topo.str', 'w').write('\r\n'.join(o) + '\r\n')
d['topo'] = []
json.dump(d, open(t + '/tanpa.pit.json', 'w'))
P
jalan() { PITSTUDIO_EKSPOR=$T/$1 PITSTUDIO_PIT=$T/$1.pit.json PITSTUDIO_BUAT=1 PITSTUDIO_UKURAN=1000x700 timeout 60 xvfb-run -a -s "-screen 0 1000x700x24" alat/jalankan_headless.sh "$A" "$T/$1.png" 14 >/dev/null 2>&1 || true; }
jalan ada & PITSTUDIO_IMPOR="topo:$T/topo.str" jalan tanpa & wait
for e in csv str; do
  a=$(ls "$T"/ada/*.$e 2>/dev/null | head -1); b=$(ls "$T"/tanpa/*.$e 2>/dev/null | head -1)
  if [ -n "$a" ] && [ -n "$b" ] && cmp -s "$a" "$b"; then echo "LULUS impor topografi → Buat pit ($e sama)"; else echo "GAGAL impor topografi → Buat pit ($e)"; G=1; fi
done
[ -z "$G" ]
