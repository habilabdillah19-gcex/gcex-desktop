"""Bangun Pit Shell Optimization: prototipe-pso/Pit_Shell_Optimization.html -> app-pso/index.html (satu berkas HTML offline).

  python web-src-pso/bangun_pso.py          # tulis app-pso/index.html
  python web-src-pso/bangun_pso.py --cek    # gagal bila app-pso/index.html tidak sama dengan hasil bangun (dipakai CI)

Sumber tunggal = prototipe-pso/Pit_Shell_Optimization.html. Satu-satunya perubahan: cap versi
window.GCEX_VER = builder-pso.json extraMetadata.version, disisipkan tepat sesudah <head>.
Blok pembaca .mdl (<!--MDL-AWAL-->…<!--MDL-AKHIR-->) harus sama dengan hasil web-src-pso/sisip_mdl.py (dirakit dari sumber GC-Ex).
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SUMBER = ROOT / "prototipe-pso" / "Pit_Shell_Optimization.html"
HASIL = ROOT / "app-pso" / "index.html"


def bangun() -> str:
    ver = json.loads((ROOT / "builder-pso.json").read_text(encoding="utf-8"))["extraMetadata"]["version"]
    s = SUMBER.read_text(encoding="utf-8")
    if "window.GCEX_VER=" in s:
        raise SystemExit("sumber tidak boleh memuat cap GCEX_VER")
    if s.count("<head>") != 1:
        raise SystemExit("tag <head> tidak ditemukan tepat satu kali di sumber")
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import sisip_mdl
    if sisip_mdl.terapkan(s) != s:
        raise SystemExit("blok pembaca .mdl di sumber tidak sama dengan hasil rakitan GC-Ex. Jalankan: python web-src-pso/sisip_mdl.py")
    return s.replace("<head>", "<head>\n<script>window.GCEX_VER='%s';</script>" % ver, 1)


def main() -> int:
    isi = bangun()
    if "--cek" in sys.argv:
        lama = HASIL.read_text(encoding="utf-8") if HASIL.exists() else ""
        if lama != isi:
            print("GAGAL: app-pso/index.html tidak sama dengan hasil bangun. Jalankan: python web-src-pso/bangun_pso.py")
            return 1
        print("app-pso/index.html sesuai sumber")
        return 0
    HASIL.parent.mkdir(parents=True, exist_ok=True)
    HASIL.write_text(isi, encoding="utf-8", newline="")
    print("app-pso/index.html ditulis (%d byte)" % len(isi.encode("utf-8")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
