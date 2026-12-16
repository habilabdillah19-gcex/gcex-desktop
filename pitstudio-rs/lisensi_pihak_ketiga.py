"""Daftar crate pihak ketiga yang ikut terkompilasi ke PitStudio.exe beserta lisensinya (dari `cargo metadata`).

Pakai (di folder pitstudio-rs): python lisensi_pihak_ketiga.py <keluaran.txt>
Teks lisensi lengkap tiap crate ada di repositori / halaman crates.io-nya (tautan di daftar).
"""
import json, subprocess, sys
from collections import Counter

m = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked",
                                        "--filter-platform", "x86_64-pc-windows-msvc"]))
res = {n["id"]: n for n in m["resolve"]["nodes"]}
pk = {p["id"]: p for p in m["packages"]}
# hanya crate yang benar-benar terjangkau dari ps-app (tanpa dev-dependencies)
mulai = next(p["id"] for p in m["packages"] if p["name"] == "ps-app")
lihat, tumpuk = set(), [mulai]
while tumpuk:
    i = tumpuk.pop()
    if i in lihat:
        continue
    lihat.add(i)
    for d in res[i]["deps"]:
        if any(k["kind"] in (None, "build") for k in d["dep_kinds"]):
            tumpuk.append(d["pkg"])
L = sorted((pk[i] for i in lihat if pk[i]["source"]), key=lambda p: (p["name"], p["version"]))
c = Counter(p["license"] or "?" for p in L)
out = ["Pit Studio (native) - komponen pihak ketiga", "=" * 44, "",
       f"{len(L)} crate Rust open source ikut terkompilasi ke PitStudio.exe. Ringkasan lisensi:", ""]
out += [f"  {n:4d}  {lic}" for lic, n in c.most_common()]
out += ["", "Daftar (nama versi - lisensi - sumber):", ""]
out += [f"{p['name']} {p['version']} - {p['license'] or '?'} - {p.get('repository') or 'https://crates.io/crates/' + p['name']}" for p in L]
open(sys.argv[1], "w", encoding="utf-8", newline="\r\n").write("\n".join(out) + "\n")
print(f"{len(L)} crate; " + ", ".join(f"{lic}: {n}" for lic, n in c.most_common(6)))
