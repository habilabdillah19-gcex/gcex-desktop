"""Kemas satu rilis GC-Ex lengkap untuk GitHub Release (dipanggil CI setelah ketiga installer dibangun).

Isi folder keluaran (semua diunggah ke Release v<versi>):
  GC-Ex-Setup-<v>.exe, GC-Ex-Drillhole-Setup-<v>.exe, DB-Ex-Setup-<v>.exe, Ore-Works-Setup-<v>.exe, Pit-Studio-Setup-<v>.exe
                                     installer (dipasang terpisah, masing-masing pada versinya sendiri)
  DB-Ex-Qt-Setup-<v>.exe             installer DB-Ex versi Qt (semua ruang kerja: Core box, Singkapan & Model 3D,
                                     Borang, QAQC), bila CI berhasil membangunnya (dist-qt/)
  GC-Ex-<v>_1_Dokumen.zip            README, panduan teknis, tutorial PDF (GC-Ex, DB-Ex, aktivasi lisensi)
  GC-Ex-<v>_2_Data-Latihan.zip       data dummy / simulasi (GC-Ex Drillhole & Block Model, DB-Ex) + generatornya
  GC-Ex-<v>_3_Lisensi-dan-Tentang.zip  TENTANG.txt, Tentang_GCEx_BlockModel.pdf, Tentang_GCEx_Drillhole.pdf, syarat penggunaan, lisensi pihak ketiga, penafian merek,
                                     alat pembuat lisensi untuk admin (TANPA kunci privat)
  GC-Ex-<v>_CATATAN_RILIS.md         isi rilis, daftar perubahan (commit) sejak rilis sebelumnya, SHA-256 tiap file
  GC-Ex-Block-Model-Native-Portabel-<v>.zip GC-Ex Block Model native (Rust) tanpa instalasi, bila CI berhasil membangunnya
  Ore-Works-Native-Portabel-<v>.zip  Ore Works native (Rust) tanpa instalasi, bila CI berhasil membangunnya
  Pit-Studio-Native-Portabel-<v>.zip PROTOTIPE Pit Studio native (Rust) tanpa instalasi, bila CI berhasil membangunnya
                                     (dist-psrs/, versi = pitstudio-rs/ps-app/Cargo.toml)
  SHA256SUMS.txt                     sidik jari semua file rilis
Kode sumber (zip / tar.gz) ditambahkan GitHub otomatis dari tag v<versi> (commit yang sama).

Pemakaian: python tools/rilis/kemas_rilis.py <versi> <folder_dist> <folder_keluaran> [folder_data_dummy_core]
           python tools/rilis/kemas_rilis.py --cek   (periksa kenaikan versi terhadap rilis sebelumnya, jalankan sebelum push)
"""
import datetime
import hashlib
import json
import os
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APPS = [("GC-Ex-Setup", "GC-Ex Block Model"), ("GC-Ex-Drillhole-Setup", "GC-Ex Drillhole"), ("DB-Ex-Setup", "DB-Ex"),
        ("Ore-Works-Setup", "Ore Works"), ("Pit-Studio-Setup", "Pit Studio"),
        ("Pit-Shell-Optimization-Setup", "Pit Shell Optimization")]
KUNCI_PRIVAT = ("KUNCI_PRIVAT", "private", ".pem", ".key")


def git(*a):
    try:
        return subprocess.run(["git", *a], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace", check=True).stdout.strip()
    except Exception:
        return ""


def sha256(p: Path) -> str:
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def zip_dir(out: Path, items: list[tuple[Path, str]]) -> list[str]:
    """items: (sumber file/folder, path di dalam zip). Hasil: daftar isi."""
    names = []
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
        for src, arc in items:
            if not src.exists():
                continue
            files = [src] if src.is_file() else sorted(p for p in src.rglob("*") if p.is_file())
            for f in files:
                low = f.name.lower()
                if any(k.lower() in low for k in KUNCI_PRIVAT) or "__pycache__" in f.parts:
                    continue
                a = arc if src.is_file() else f"{arc}/{f.relative_to(src).as_posix()}"
                z.write(f, a)
                names.append(a)
    return names


# ---- pengaman versi: nomor versi sebuah aplikasi hanya boleh naik bila ada berkas MILIK aplikasi itu yang berubah
# sejak rilis sebelumnya. Kejadian yang dicegah: Block Model ikut dinaikkan 0.24.16 -> 0.24.22 padahal isinya identik
# dengan 0.24.15 (perubahan hanya di Drill Hole), sehingga pengguna mengira ada pembaruan Block Model.
# Berkas bersama keluarga (README, PANDUAN_INSTALL, Tutorial Update / Petunjuk Teknis, alat rilis, CI) tidak dihitung
# milik aplikasi mana pun. Bila sebuah push HANYA mengubah berkas bersama, satu aplikasi boleh naik versi supaya
# perubahan itu tetap terbit di Release (aturan CLAUDE.md: setiap pembaruan harus masuk Release).
VERSI_APP = {
    "GC-Ex Block Model": ("package.json", ("version",)),
    "GC-Ex Drillhole": ("builder-dh.json", ("extraMetadata", "version")),
    "DB-Ex": ("builder-core.json", ("extraMetadata", "version")),
    "Ore Works": ("builder-ow.json", ("extraMetadata", "version")),
    "Pit Studio": ("builder-ps.json", ("extraMetadata", "version")),
    "Pit Shell Optimization": ("builder-pso.json", ("extraMetadata", "version")),
}
MILIK = {
    "GC-Ex Block Model": ["app/", "web-src/", "electron/", "backend/", "build/", "legal/", "legal-gcex/", "package-lock.json",
                          "docs/tutorial-gcex/GCEx_Tutorial_Block_Model.pdf", "docs/tutorial-gcex/src/build_tutorial_bm.py",
                          "docs/tutorial-gcex/src/bm_bab.py", "docs/tutorial-gcex/src/tutorial_bm_shots.py",
                          "docs/tutorial-gcex/src/build_bm/", "docs/tutorial-gcex/data/SIM_BM_GC_kadar.csv", "docs/tutorial-gcex/tambah_unsur_bm.py"],
    "GC-Ex Drillhole": ["app-dh/", "web-src-dh/", "web-src/", "electron/", "backend/", "build/", "legal/", "legal-gcex/", "package-lock.json",
                        "docs/tutorial-gcex/"],
    "DB-Ex": ["app-core/", "app_core_qt/", "electron/", "backend/", "build/", "legal/", "docs/tutorial-core/", "docs/referensi/",
              "docs/PANDUAN_CORE", "docs/DB-Ex_", "builder-core.json"],
    # Ore Works: satu berkas HTML (three.js), tanpa backend Python
    "Ore Works": ["app-ow/", "web-src-ow/", "electron/", "legal/", "legal-ow/", "build/ow-icon", "docs/tutorial-ow/"],
    # Pit Studio: satu berkas HTML (three.js) + backend Python GC-Ex untuk block model .mdl besar; pembaca .mdl dirakit dari web-src/
    # Pit Shell Optimization: satu berkas HTML (sql.js) dari prototipe-pso/, tanpa backend Python; paket Python tools/pitshell/ = mesin acuan
    "Pit Shell Optimization": ["app-pso/", "web-src-pso/", "prototipe-pso/", "tools/pitshell/", "tools/uji/uji_regresi_pso.py", "electron/", "legal/",
                               "legal-pso/", "build/pso-icon", "docs/superpowers/specs/2026-12-11-pitshell-design.md"],
    "Pit Studio": ["app-ps/", "web-src-ps/", "web-src/gcex_base.html", "web-src/mdlattr.js", "web-src/delaunator.min.js", "web-src/tinz.js", "electron/", "backend/", "legal/", "legal-ps/", "build/ps-icon", "docs/tutorial-ps/", "builder-ps.json"],
}
# berkas Block Model di docs/tutorial-gcex/ tidak dihitung milik Drillhole
BUKAN_DH = ("docs/tutorial-gcex/GCEx_Tutorial_Block_Model.pdf", "docs/tutorial-gcex/src/build_tutorial_bm.py", "docs/tutorial-gcex/src/bm_bab.py",
            "docs/tutorial-gcex/src/tutorial_bm_shots.py", "docs/tutorial-gcex/src/build_bm/", "docs/tutorial-gcex/data/SIM_BM_GC_kadar.csv",
            "docs/tutorial-gcex/tambah_unsur_bm.py")


def _ver_di(ref, app):
    f, keys = VERSI_APP[app]
    try:
        o = json.loads(git("show", f"{ref}:{f}") or "{}")
        for k in keys:
            o = o.get(k, {}) if isinstance(o, dict) else {}
        return o if isinstance(o, str) and o else None
    except Exception:
        return None


def _vt(v):
    try:
        return tuple(int(x) for x in v.split("."))
    except Exception:
        return ()


def _milik(app, path):
    if app == "GC-Ex Drillhole" and path.startswith(BUKAN_DH):
        return False
    if app == "DB-Ex" and path == "builder-core.json":
        return False          # baris versinya sendiri tidak dihitung; isi DB-Ex ada di folder di atas
    return any(path == p or path.startswith(p) for p in MILIK[app])


def cek_versi(prev, sha):
    """Kembalikan daftar pelanggaran (kosong = aman). prev = tag rilis sebelumnya."""
    if not prev:
        return []
    ubah = [p for p in git("diff", "--name-only", f"{prev}..{sha}").splitlines() if p]
    naik = []
    for app in VERSI_APP:
        a, b = _ver_di(prev, app), _ver_di(sha, app)
        if a and b and _vt(b) > _vt(a):
            naik.append((app, a, b))
    punya = {app: [p for p in ubah if _milik(app, p)] for app in VERSI_APP}
    if not any(punya.values()):
        # hanya berkas bersama yang berubah: satu aplikasi boleh naik agar perubahan itu terbit
        return [] if len(naik) <= 1 else [f"{app} {a} -> {b}: hanya berkas bersama keluarga GC-Ex yang berubah; naikkan SATU aplikasi saja"
                                           for app, a, b in naik[1:]]
    return [f"{app} {a} -> {b}: tidak ada berkas {app} yang berubah sejak {prev} (kembalikan versinya ke {a})"
            for app, a, b in naik if not punya[app]]


def _tag_sebelum(sha, tag=None):
    tags = [t for t in git("tag", "--list", "v*", "--sort=-v:refname").splitlines() if t and t != tag]
    return next((t for t in tags if subprocess.run(["git", "merge-base", "--is-ancestor", t, sha], cwd=ROOT).returncode == 0), "")


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "--cek":
        sha = git("rev-parse", "HEAD"); prev = _tag_sebelum(sha)
        bad = cek_versi(prev, sha)
        print(f"cek versi terhadap {prev or '(belum ada tag)'}: " + ("aman" if not bad else "DITOLAK"))
        for b in bad:
            print("  - " + b)
        raise SystemExit(1 if bad else 0)
    ver, dist, outd = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    _sha = os.environ.get("GITHUB_SHA") or git("rev-parse", "HEAD")
    _bad = cek_versi(_tag_sebelum(_sha, f"v{ver}"), _sha)
    if _bad:
        raise SystemExit("Pengaman versi menolak rilis ini:\n  - " + "\n  - ".join(_bad) +
                         "\nNomor versi aplikasi hanya boleh naik bila berkas aplikasi itu berubah (lihat CLAUDE.md).")
    core_dummy = Path(sys.argv[4]) if len(sys.argv) > 4 else None
    tag = f"v{ver}"
    if outd.exists():
        shutil.rmtree(outd)
    outd.mkdir(parents=True)
    sha = os.environ.get("GITHUB_SHA") or git("rev-parse", "HEAD")
    run = os.environ.get("GITHUB_RUN_NUMBER", "lokal")
    now = datetime.datetime.now(datetime.timezone(datetime.timedelta(hours=7))).strftime("%Y-%m-%d %H:%M WIB")

    # ---- installer
    # Setiap rilis memuat installer KETIGA aplikasi pada versinya masing-masing. CI memang membangun
    # ketiganya di tiap run, jadi tidak ada gunanya membuang yang nomor versinya kebetulan bukan yang
    # tertinggi: dulu perbaikan GC-Ex tidak pernah sampai ke pengguna selama DB-Ex terus naik versi.
    # Tag rilis tetap memakai versi tertinggi; versi tiap aplikasi disebut di catatan rilis.
    inst = []
    for stem, nm in APPS:
        f = dist / f"{stem}-{ver}.exe"
        if not f.exists():                       # versinya tidak naik -> pakai yang ada di folder dist
            kand = sorted(dist.glob(f"{stem}-*.exe"), key=lambda q: q.stat().st_mtime)
            f = kand[-1] if kand else None
        if f is not None and f.exists():
            shutil.copy2(f, outd / f.name)
            v_app = f.stem[len(stem) + 1:] or "?"
            inst.append((f.name, nm, v_app))
    if not inst:
        raise SystemExit(f"tidak ada installer satu pun di {dist}")
    # DB-Ex versi Qt: dulu hanya di pre-release "core-ex-qt-uji", yang tidak terlihat di halaman Release
    # (permintaan pemilik 6 Nov 2026: harus ada di Release). Singkapan, Model 3D, Borang & QAQC hanya ada di versi ini.
    qt = sorted((ROOT / "dist-qt").glob("DB-Ex-Qt-Setup-*.exe"), key=lambda q: q.stat().st_mtime)
    qt_inst = None
    if qt:
        shutil.copy2(qt[-1], outd / qt[-1].name)
        qt_inst = (qt[-1].name, "DB-Ex versi Qt", qt[-1].stem[len("DB-Ex-Qt-Setup") + 1:] or "?")
    has_core = any(n.startswith("DB-Ex") for n, _, _ in inst)
    has_gcex = any(n.startswith("GC-Ex") for n, _, _ in inst)
    has_ow = any(n.startswith("Ore-Works") for n, _, _ in inst)
    has_ps = any(n.startswith("Pit-Studio") for n, _, _ in inst)
    has_pso = any(n.startswith("Pit-Shell-Optimization") for n, _, _ in inst)

    D = ROOT / "docs"
    # ---- 1 dokumen
    dok = outd / f"GC-Ex-{ver}_1_Dokumen.zip"
    zip_dir(dok, [
        (ROOT / "README.md", "README.md"),
        (D / "PANDUAN_INSTALL.md", "Panduan_Teknis/PANDUAN_INSTALL.md"),
        (D / "GC-Ex_Tutorial_Aktivasi_Lisensi.pdf", "Tutorial/GC-Ex_Tutorial_Aktivasi_Lisensi.pdf"),
        (D / "tutorial-aktivasi" / "BACA_SAYA.md", "Tutorial/Aktivasi_tutorial_BACA_SAYA.md"),
    ] + ([(D / "tutorial-gcex" / "GCEx_Tutorial_Modelling_Estimasi.pdf", "Tutorial/GC-Ex_Tutorial_Modelling_Estimasi.pdf"), (D / "tutorial-gcex" / "GCEx_Tutorial_Block_Model.pdf", "Tutorial/GC-Ex_Tutorial_Block_Model.pdf"), (D / "GCEx_Tutorial_Update.pdf", "Tutorial/GC-Ex_Tutorial_Update.pdf"), (D / "tutorial-gcex" / "GCEx_Tutorial_Ore_Geometry_Studio.pdf", "Tutorial/GC-Ex_Tutorial_Ore_Geometry_Studio.pdf"), (D / "GCEx_Petunjuk_Teknis.pdf", "Panduan_Teknis/GC-Ex_Petunjuk_Teknis.pdf")] if has_gcex else [])
      + ([(D / "PANDUAN_CORE.md", "Panduan_Teknis/PANDUAN_CORE.md"), (D / "PANDUAN_CORE.html", "Panduan_Teknis/PANDUAN_CORE.html"),
          (D / "DB-Ex_Tutorial_Penggunaan.pdf", "Tutorial/DB-Ex_Tutorial_Penggunaan.pdf"),
          (D / "DB-Ex_Panduan_Teknis.pdf", "Panduan_Teknis/DB-Ex_Panduan_Teknis.pdf"),
          (D / "tutorial-core" / "README.md", "Tutorial/DB-Ex_tutorial_README.md")] if has_core else [])
      + ([(D / "tutorial-ow" / "Ore_Works_Tutorial_Penggunaan.pdf", "Tutorial/Ore_Works_Tutorial_Penggunaan.pdf"),
          (D / "tutorial-ow" / "Ore_Works_Petunjuk_Teknis.pdf", "Panduan_Teknis/Ore_Works_Petunjuk_Teknis.pdf"),
          (D / "tutorial-ow" / "Ore_Works_Tutorial_Vein_Bercabang.pdf", "Tutorial/Ore_Works_Tutorial_Vein_Bercabang.pdf"),
          (D / "tutorial-ow" / "Ore_Works_Tutorial_Studio_Pemetaan.pdf", "Tutorial/Ore_Works_Tutorial_Studio_Pemetaan.pdf"),
          (D / "tutorial-ow" / "Tentang_Ore_Works.pdf", "Tentang/Tentang_Ore_Works.pdf"),
          (D / "tutorial-ow" / "Tentang_Ore_Works.docx", "Tentang/Tentang_Ore_Works.docx")] if has_ow else [])
      + ([(D / "tutorial-ps" / "Pit_Studio_Tutorial_Penggunaan.pdf", "Tutorial/Pit_Studio_Tutorial_Penggunaan.pdf"),
          (D / "tutorial-ps" / "Tentang_Pit_Studio_for_Desktop.pdf", "Tentang/Tentang_Pit_Studio_for_Desktop.pdf"),
          (D / "tutorial-ps" / "Tentang_Pit_Studio.pdf", "Tentang/Tentang_Pit_Studio.pdf"),
          (D / "tutorial-ps" / "About_Pit_Studio.pdf", "Tentang/About_Pit_Studio.pdf")] if has_ps else [])
      + ([(D / "superpowers" / "specs" / "2026-12-11-pitshell-design.md", "Panduan_Teknis/Pit_Shell_Optimization_Desain.md"),
          (D / "tutorial-pso" / "Tentang_Pit_Shell_Optimization.pdf", "Tentang/Tentang_Pit_Shell_Optimization.pdf"),
          (D / "tutorial-pso" / "About_Pit_Shell_Optimization.pdf", "Tentang/About_Pit_Shell_Optimization.pdf")] if has_pso else [])
      + ([(ROOT / "pso-rs" / "PANDUAN_PENGGUNAAN.md", "Tutorial/Pit_Shell_Optimization_Native_Panduan.md")] if (ROOT / "pso-rs" / "PANDUAN_PENGGUNAAN.md").exists() else [])
      + ([(D / "geo-pocket" / "Geo_Pocket.html", "Geo_Pocket/Geo_Pocket.html"),
          (D / "geo-pocket" / "Tentang_Geo_Pocket.pdf", "Tentang/Tentang_Geo_Pocket.pdf")] if (D / "geo-pocket" / "Geo_Pocket.html").exists() else []))
    # ---- 2 data latihan
    dat = outd / f"GC-Ex-{ver}_2_Data-Latihan.zip"
    items = []
    if has_gcex:
        items += [(D / "tutorial-gcex" / "data", "GC-Ex_Drillhole_BlockModel_SIM"), (D / "tutorial-gcex" / "make_sim_data.py", "Generator/make_sim_data.py"), (D / "tutorial-gcex" / "make_sim_laterit.py", "Generator/make_sim_laterit.py"), (D / "tutorial-gcex" / "tambah_unsur_bm.py", "Generator/tambah_unsur_bm.py"), (D / "tutorial-gcex" / "tambah_est_bm.py", "Generator/tambah_est_bm.py"), (D / "tutorial-gcex" / "tambah_pit_topo.py", "Generator/tambah_pit_topo.py")]
    if has_core:
        items += [(D / "tutorial-core" / "buat_data_dummy.py", "Generator/buat_data_dummy_core.py"), (D / "referensi", "DB-Ex_Referensi")]
        if core_dummy and core_dummy.exists():
            items.append((core_dummy, "DB-Ex_Data_Dummy"))
    if has_ow:
        items += [(D / "tutorial-ow" / "data", "Ore_Works_Latihan"), (D / "tutorial-ow" / "src" / "buat_data_latihan_ow.py", "Generator/buat_data_latihan_ow.py"), (D / "tutorial-ow" / "src" / "buat_data_channel_dxf_ow.py", "Generator/buat_data_channel_dxf_ow.py"), (ROOT / "tools" / "uji" / "buat_data_vein_cabang_ow.py", "Generator/buat_data_vein_cabang_ow.py"), (ROOT / "tools" / "uji" / "buat_data_vein_tiga_arah_ow.py", "Generator/buat_data_vein_tiga_arah_ow.py"), (ROOT / "tools" / "uji" / "sim_vein_sistem_ow.py", "Generator/sim_vein_sistem_ow.py"), (D / "tutorial-ow" / "src" / "buat_data_geofisika_ow.py", "Generator/buat_data_geofisika_ow.py")]
    if has_ps:
        items += [(D / "tutorial-ps" / "data", "Pit_Studio_Latihan"), (D / "tutorial-ps" / "src" / "buat_data_latihan_ps.py", "Generator/buat_data_latihan_ps.py")]
    zip_dir(dat, items)
    # ---- 3 lisensi & tentang
    tentang = outd / "TENTANG.txt"
    pk = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))
    tentang.write_text(
        f"GC-Ex (Grade Control Excellence) {ver}\r\n"
        f"Aplikasi: GC-Ex Block Model, GC-Ex Drillhole, DB-Ex, Ore Works, Pit Studio, Pit Shell Optimization (dipasang terpisah)\r\n"
        f"Commit sumber: {sha}\r\nBuild GitHub Actions run: {run}\r\nTanggal build: {now}\r\n"
        f"Electron {pk.get('devDependencies', {}).get('electron', '?')}\r\n"
        f"Offline: aplikasi tidak memeriksa / memasang pembaruan lewat internet. Versi baru diminta ke admin.\r\n"
        f"Lisensi: kunci lisensi terikat komputer (lihat Tutorial Aktivasi Lisensi).\r\n", encoding="utf-8")
    lis = outd / f"GC-Ex-{ver}_3_Lisensi-dan-Tentang.zip"
    zip_dir(lis, [
        (tentang, "TENTANG.txt"),
        (ROOT / "docs" / "Tentang_GCEx_BlockModel.pdf", "Tentang_GCEx_BlockModel.pdf"),
        (ROOT / "docs" / "Tentang_GCEx_Drillhole.pdf", "Tentang_GCEx_Drillhole.pdf"),
        (ROOT / "legal", "Legal"),
        (ROOT / "legal-gcex", "Legal_GC-Ex_BlockModel_Drillhole"),
        (ROOT / "tools" / "lisensi", "Alat_Admin_Lisensi"),
    ] + ([(D / "tutorial-ps" / "Tentang_Pit_Studio_for_Desktop.pdf", "Tentang_Pit_Studio_for_Desktop.pdf"),
          (D / "tutorial-ps" / "Tentang_Pit_Studio.pdf", "Tentang_Pit_Studio.pdf"),
          (D / "tutorial-ps" / "About_Pit_Studio.pdf", "About_Pit_Studio.pdf")] if has_ps else [])
      + ([(ROOT / "legal-pso", "Legal_Pit_Shell_Optimization"),
          (D / "tutorial-pso" / "Tentang_Pit_Shell_Optimization.pdf", "Tentang_Pit_Shell_Optimization.pdf"),
          (D / "tutorial-pso" / "About_Pit_Shell_Optimization.pdf", "About_Pit_Shell_Optimization.pdf")] if has_pso else [])
      + ([(D / "tutorial-ow" / "Tentang_Ore_Works.pdf", "Tentang_Ore_Works.pdf"),
          (D / "tutorial-ow" / "Tentang_Ore_Works.docx", "Tentang_Ore_Works.docx")] if has_ow else []))
    tentang.unlink()

    # ---- 4 penampil 3D Qt (percobaan tahap 2; hanya bila CI berhasil membangunnya)
    # Dikemas TERPISAH, bukan disatukan ke installer, karena PySide6 menambah ratusan MB dan
    # penampil ini belum terbukti berguna di pekerjaan sehari-hari. Siapa pun yang mau mencoba
    # mengunduh zip ini, buka foldernya, jalankan exe-nya; tidak ada yang dipasang ke sistem.
    qtbm_dir = ROOT / "dist-qtbm" / "GC-Ex-BlockModel-3D"
    qtbm_zip = None
    if qtbm_dir.is_dir() and any(qtbm_dir.iterdir()):
        qtbm_zip = outd / f"GC-Ex-{ver}_4_Penampil-3D-Qt.zip"
        zip_dir(qtbm_zip, [(qtbm_dir, "GC-Ex-BlockModel-3D")])

    # ---- 5a Pit Studio native portabel (PROTOTIPE Rust; hanya bila CI berhasil membangun & mengujinya)
    # Satu PitStudio.exe tanpa instalasi (pemilik 15 Des 2026: laptop kantor tidak boleh memasang program).
    # Disiapkan langkah CI "Pit Studio native" di dist-psrs/<nama zip tanpa .zip>/.
    psrs_zip = None
    psrs = sorted((ROOT / "dist-psrs").glob("Pit-Studio-Native-Portabel-*"))
    if psrs and psrs[-1].is_dir() and (psrs[-1] / "PitStudio.exe").exists():
        psrs_zip = outd / f"{psrs[-1].name}.zip"
        zip_dir(psrs_zip, [(psrs[-1], psrs[-1].name)])

    # ---- 5b Block Model native portabel (Rust; langkah CI "Block Model native" menyiapkan dist-bmrs/<nama zip>/)
    bmrs_zip = None
    bmrs = sorted((ROOT / "dist-bmrs").glob("GC-Ex-Block-Model-Native-Portabel-*"))
    if bmrs and all((bmrs[-1] / f).exists() for f in ("GCEx-BlockModel.exe", "Legal/LISENSI_PIHAK_KETIGA.txt")):
        bmrs_zip = outd / f"{bmrs[-1].name}.zip"
        zip_dir(bmrs_zip, [(bmrs[-1], bmrs[-1].name)])

    # ---- 5c Ore Works native portabel (Rust; langkah CI "Ore Works native" menyiapkan dist-owrs/<nama zip>/)
    owrs_zip = None
    owrs = sorted((ROOT / "dist-owrs").glob("Ore-Works-Native-Portabel-*"))
    if owrs and all((owrs[-1] / f).exists() for f in ("oreworks.exe", "Legal/LISENSI_PIHAK_KETIGA.txt")):
        owrs_zip = outd / f"{owrs[-1].name}.zip"
        zip_dir(owrs_zip, [(owrs[-1], owrs[-1].name)])

    # ---- 5 Pit Shell Optimization NATIVE (PROTOTIPE Rust): zip portabel + installer NSIS per-pengguna, hanya bila CI berhasil
    # membangun & mengujinya (langkah CI "Pit Shell Optimization native" menyiapkan dist-psonat/). Versi = pso-rs/pso-app/Cargo.toml.
    pson_zip = pson_inst = None
    pson = sorted((ROOT / "dist-psonat").glob("Pit-Shell-Optimization-Native-Portabel-*"))
    if pson and pson[-1].is_dir() and (pson[-1] / "pso.exe").exists():
        pson_zip = outd / f"{pson[-1].name}.zip"
        zip_dir(pson_zip, [(pson[-1], pson[-1].name)])
        vn = pson[-1].name.rsplit("-", 1)[-1]
        si = ROOT / "dist-psonat" / f"Pit-Shell-Optimization-Native-Setup-{vn}.exe"
        if si.exists():
            shutil.copy2(si, outd / si.name)
            pson_inst = outd / si.name

    # ---- catatan rilis
    tags = [t for t in git("tag", "--list", "v*", "--sort=-v:refname").splitlines() if t and t != tag]
    prev = next((t for t in tags if subprocess.run(["git", "merge-base", "--is-ancestor", t, sha], cwd=ROOT).returncode == 0), "")
    rng = f"{prev}..{sha}" if prev else sha
    WIB = datetime.timezone(datetime.timedelta(hours=7))
    rows = []
    for ln in git("-c", "i18n.logOutputEncoding=UTF-8", "log", rng, "--no-merges", "--pretty=format:%h\x1f%cI\x1f%s").splitlines():
        h, d, m = (ln.split("\x1f") + ["", ""])[:3]
        try:
            d = datetime.datetime.fromisoformat(d).astimezone(WIB).strftime("%Y-%m-%d %H:%M WIB")
        except ValueError:
            pass
        rows.append(f"- `{h}` {d} {m}")
    log = "\n".join(rows)
    if not prev:
        log = "\n".join(log.splitlines()[:40])
    files = sorted(p for p in outd.iterdir() if p.is_file())
    sums = [(sha256(p), p.name, p.stat().st_size) for p in files]
    L = [f"# GC-Ex {ver}", "",
         f"Commit `{sha[:7]}` · build GitHub Actions run {run} · {now}", "",
         "## Isi rilis", "",
         "| File | Isi | Ukuran |", "|---|---|---|"]
    desc = {n: f"Installer {a} {v}" for n, a, v in inst}
    if qt_inst:
        desc[qt_inst[0]] = (f"Installer DB-Ex versi Qt {qt_inst[2]} - lengkap: Core box, Singkapan & Model 3D (foto drone), "
                            "Borang lapangan, QAQC Database. Menggantikan DB-Ex versi HTML bila dipasang")
        desc["DB-Ex-Setup-" + next((v for n, _a, v in inst if n.startswith("DB-Ex-Setup")), "") + ".exe"] = (
            "Installer DB-Ex versi HTML (Core box saja) " + next((v for n, _a, v in inst if n.startswith("DB-Ex-Setup")), ""))
    desc[dok.name] = "README, panduan teknis, tutorial PDF (GC-Ex Modelling & Estimasi, Ore Geometry Studio, DB-Ex, aktivasi lisensi)"
    desc[dat.name] = "Data latihan dummy/simulasi (" + ", ".join(nm for _, nm, _ in inst) + ") + generator"
    desc[lis.name] = "Tentang, syarat penggunaan, lisensi open source, penafian merek, alat pembuat lisensi admin (tanpa kunci privat)"
    if qtbm_zip is not None:
        desc[qtbm_zip.name] = ("Penampil block model 3D Qt (PERCOBAAN, tahap 2) - berdiri sendiri, "
                               "tidak dipasang ke sistem dan tidak mengubah aplikasi GC-Ex. "
                               "Buka foldernya lalu jalankan GC-Ex-BlockModel-3D.exe")
    if psrs_zip is not None:
        desc[psrs_zip.name] = ("Pit Studio NATIVE portabel (PROTOTIPE " + psrs_zip.stem.rsplit("-", 1)[-1] + ") - TANPA instalasi: "
                               "ekstrak lalu jalankan PitStudio.exe. Hasil hitungan diuji identik dengan Pit Studio HTML")
    if bmrs_zip is not None:
        desc[bmrs_zip.name] = ("GC-Ex Block Model NATIVE portabel (" + bmrs_zip.stem.rsplit("-", 1)[-1] + ") - TANPA instalasi: "
                               "ekstrak lalu jalankan GCEx-BlockModel.exe. Hasil hitungan diuji terhadap versi HTML")
    if owrs_zip is not None:
        desc[owrs_zip.name] = ("Ore Works NATIVE portabel (" + owrs_zip.stem.rsplit("-", 1)[-1] + ") - TANPA instalasi: "
                               "ekstrak lalu jalankan oreworks.exe. Membuka & menyimpan .owproj yang sama dengan Ore Works HTML/Electron")
    if pson_zip is not None:
        desc[pson_zip.name] = ("Pit Shell Optimization NATIVE portabel (PROTOTIPE " + pson_zip.stem.rsplit("-", 1)[-1] + ") - TANPA instalasi: "
                               "ekstrak lalu jalankan pso.exe. Mesin, NPV dan berkas .owproj diuji identik dengan versi HTML/Electron")
    if pson_inst is not None:
        desc[pson_inst.name] = ("Pit Shell Optimization NATIVE (PROTOTIPE) - installer NSIS per-pengguna, TANPA hak administrator "
                                "(dipasang ke %LOCALAPPDATA%). Aplikasi resmi tetap Pit-Shell-Optimization-Setup")
    for h, n, s in sums:
        L.append(f"| `{n}` | {desc.get(n, '')} | {s / 1048576:.1f} MB |")
    L += ["| Source code (zip / tar.gz) | Kode sumber commit ini (otomatis dari GitHub) | |", "",
          "Versi tiap aplikasi di rilis ini: " + ", ".join(f"{nm} {v}" for _, nm, v in inst + ([qt_inst] if qt_inst else [])) + ". "
          + ("Aplikasi yang tidak ada installernya di sini tetap memakai rilis sebelumnya. " if len(inst) < len(APPS) else "")
          + "Aplikasi dipasang satu per satu (installer terpisah). Aplikasi offline, tanpa pembaruan otomatis: "
          "pelanggan meminta versi baru ke admin.", "",
          f"## Perubahan sejak {prev or 'awal'}", "", log or "- (tidak ada commit baru)", "",
          "## SHA-256", "", "```"] + [f"{h}  {n}" for h, n, _ in sums] + ["```", ""]
    notes = outd / f"GC-Ex-{ver}_CATATAN_RILIS.md"
    notes.write_text("\n".join(L), encoding="utf-8")
    (outd / "SHA256SUMS.txt").write_text("".join(f"{h}  {n}\n" for h, n, _ in sums) +
                                         f"{sha256(notes)}  {notes.name}\n", encoding="utf-8")
    for p in sorted(outd.iterdir()):
        print(f"{p.stat().st_size:>12}  {p.name}")


if __name__ == "__main__":
    main()
