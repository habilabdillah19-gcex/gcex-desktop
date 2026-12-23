#!/usr/bin/env bash
# Seluruh uji (`cargo test --profile uji` = release tanpa LTO) dengan biner uji dijalankan bersamaan (hasil sama, jauh lebih cepat).
# Uji kecepatan (clipper_paritas) dijalankan sendirian lebih dulu supaya waktunya sah; biner terberat dimulai paling awal.
# Pakai: alat/uji_paralel.sh [jumlah_biner_bersamaan] [regex_nama_biner]   → keluar ≠ 0 bila ada yang gagal.
set -euo pipefail
cd "$(dirname "$0")/.."
P=${1:-$(nproc)}
SARING=${2:-.*}
log=$(mktemp -d); trap 'rm -rf "$log"' EXIT
# galat kompilasi harus terlihat (dulu dibuang ke /dev/null: skrip berhenti diam-diam tanpa satu pun uji dijalankan)
cargo test --profile uji --no-run --message-format=json 2>"$log/kompilasi" > "$log/json" ||
  { echo "GAGAL: kompilasi uji"; grep -E "^error" "$log/kompilasi" || tail -5 "$log/kompilasi"; cargo test --profile uji --no-run 2>&1 | grep -E "^error" -A8 | head -40; exit 1; }
python3 -c "
import json,sys,os
for l in sys.stdin:
    d=json.loads(l)
    if d.get('executable') and d.get('profile',{}).get('test'): print(os.path.dirname(d['manifest_path']), d['executable'])" < "$log/json" > "$log/semua"
grep -E "deps/($SARING)" "$log/semua" > "$log/pilih" || true
(grep -E "deps/(jalan|stg_topo|topo|multi_area)_paritas" "$log/pilih"; grep -vE "deps/(jalan|stg_topo|topo|multi_area|clipper)_paritas" "$log/pilih") > "$log/daftar" || true
(grep "deps/clipper_paritas" "$log/pilih" || true) > "$log/sendiri"
[ -s "$log/pilih" ] || { echo "GAGAL: tidak ada biner uji (kompilasi gagal?)"; exit 1; }
export log
rc=0
jalankan='n=$(basename "$1"); t0=$SECONDS; cd "$0"; if "$1" --test-threads=2 >"$log/$n.log" 2>&1; then s=LULUS; else s=GAGAL; fi
  echo "$s $((SECONDS-t0)) dtk $n · $(grep -h "^test result" "$log/$n.log" | cut -d. -f2 | cut -d";" -f1-3)"; [ $s = LULUS ] || { grep -hE "panicked|^error" -A4 "$log/$n.log" | head -20; exit 1; }'
xargs -r -P 1 -L 1 bash -c "$jalankan" < "$log/sendiri" || rc=1
xargs -r -P "$P" -L 1 bash -c "$jalankan" < "$log/daftar" || rc=1
echo "biner uji: $(wc -l < "$log/pilih") · $([ $rc = 0 ] && echo SEMUA LULUS || echo ADA YANG GAGAL)"
exit $rc
