"""Pembaca block model Surpac .mdl untuk Pit Shell Optimization.

Kode pembaca TIDAK ditulis ulang: dirakit APA ADANYA dari sumber GC-Ex Block Model (web-src/mdlattr.js +
web-src/gcex_base.html) oleh fungsi mdl() milik Pit Studio (web-src-ps/bangun_ps.py), sehingga hasil bacanya sama dengan
GC-Ex Block Model, GC-Ex Drillhole, dan Pit Studio. Hasilnya disisipkan di prototipe-pso/Pit_Shell_Optimization.html
di antara penanda <!--MDL-AWAL--> dan <!--MDL-AKHIR-->.

  python web-src-pso/sisip_mdl.py          # perbarui blok di prototipe
  python web-src-pso/sisip_mdl.py --cek    # gagal bila blok di prototipe tidak sama dengan hasil rakitan (dipakai bangun_pso.py)
"""
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SUMBER = ROOT / "prototipe-pso" / "Pit_Shell_Optimization.html"
AWAL, AKHIR = "<!--MDL-AWAL-->", "<!--MDL-AKHIR-->"


def _rakit() -> str:
    spek = importlib.util.spec_from_file_location("bangun_ps", ROOT / "web-src-ps" / "bangun_ps.py")
    m = importlib.util.module_from_spec(spek)
    spek.loader.exec_module(m)
    return m.mdl().replace("</script", "<\\/script")


def blok() -> str:
    return AWAL + "\n<script>\n" + _rakit() + "</script>\n" + AKHIR


def terapkan(s: str) -> str:
    a, b = s.index(AWAL), s.index(AKHIR) + len(AKHIR)
    return s[:a] + blok() + s[b:]


def main() -> int:
    s = SUMBER.read_text(encoding="utf-8")
    baru = terapkan(s)
    if "--cek" in sys.argv:
        if baru != s:
            print("GAGAL: blok pembaca .mdl di prototipe tidak sama dengan hasil rakitan. Jalankan: python web-src-pso/sisip_mdl.py")
            return 1
        print("blok pembaca .mdl sesuai sumber GC-Ex")
        return 0
    SUMBER.write_text(baru, encoding="utf-8", newline="")
    print("blok pembaca .mdl diperbarui (%d byte)" % len(baru.encode("utf-8")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
