"""Bangun Pit Studio: web-src-ps/*.js + app.css + body.html + pustaka -> app-ps/index.html (satu berkas HTML offline).

  python web-src-ps/bangun_ps.py            # tulis app-ps/index.html
  python web-src-ps/bangun_ps.py --cek      # gagal bila app-ps/index.html tidak sama dengan hasil bangun (dipakai CI)

- Versi = builder-ps.json extraMetadata.version, dicap sebagai window.GCEX_VER.
- Pembaca block model Surpac .mdl (a35) TIDAK disimpan di sini: dirakit dari sumber GC-Ex Block Model
  (web-src/mdlattr.js + web-src/gcex_base.html) setiap kali membangun, supaya hasil bacanya selalu sama.
- TIN presisi (a42) juga diambil langsung dari web-src/tinz.js (hitungan blok terhadap permukaan = GC-Ex Block Model).
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
P = ROOT / "web-src-ps"
URUT = ["a0_galat.js", "a1_core.js", "a2_ui.js", "a3_digit.js", "a4_param.js", "a5_gen.js", "a6_edit.js", "a7_out.js", "a8_stage.js", "a9_ramp.js", "a10_ui2.js", "a11_auto.js", "a12_plan.js", "a13_guide.js", "a14_manual.js", "a15_xroad.js", "a16_smooth.js", "a17_openedit.js", "a18_rampout.js", "a19_rampjoin.js", "a20_tools.js", "a21_fix.js", "a22_toptrim.js", "a23_terrace.js", "a24_data.js", "a24_demo.js", "a26_link.js", "a27_strict.js", "a28_demo2.js", "a30_sayatan.js", "a31_sched.js", "a32_demo3.js", "a34_review.js", "@mdl", "a36_gt.js", "a38_gtrep.js", "a39_elev.js", "a40_blok.js", "a41_ux.js", "@tinz", "a43_presisi.js", "a44_dock.js", "a45_shell.js", "a46_autogt.js", "a47_dmhuman.js", "a47b_dmvideo.js", "a48_say2.js", "a49_ukur.js", "a51_xclose.js", "a52_fix23.js", "a53_unit.js", "a54_plan.js", "a55_plangab.js", "a56_putus.js", "a57_mulus.js", "a58_kendali.js", "a59_topowarna.js", "a60_bm3d.js", "a61_menu.js", "a62_geobench.js", "a63_demo4.js", "a64_ux24.js", "a65_editkb.js", "a66_stgsnap.js", "a67_kalender.js", "a68_autosched.js", "a112_akses_jalan.js", "a69_reset.js", "a70_fleet.js", "a71_owlook.js", "a72_grid.js", "a73_palet.js", "a75_legenda.js", "a76_ukuran.js", "a77_rapi.js", "a78_lapis.js", "a79_rapi2.js", "a80_adaptif.js", "a81_sayx.js", "a82_demo25.js", "a83_rapi_aksen.js", "a84_unsur.js", "a85_jalan_berikut.js", "a86_buangpit.js", "a87_gtpoli.js", "a88_sayatrl.js", "a89_demo26.js", "a90_klikkanan.js", "a91_pintasan.js", "a92_tutupkontur.js", "a93_rainbow.js", "a94_winfit.js", "a95_warna.js", "a96_orto.js", "a97_catchment.js", "a98_ctpoly.js", "a111_ctundo.js", "a99a_demo_jadwal.js", "a99_galat.js", "a99_cadangan.js", "a99b_shellcore.js", "a99c_pitshell.js", "a99d_demo_shell.js", "a99e_industri.js", "a99f_akses.js", "a99h_dmkartu.js", "a100_shell2.js", "a101_kejar_ore.js", "a102_popup_permukaan.js", "a103_pusat.js", "a104_lereng_kerucut.js", "a105_rapi_halus.js", "a106_audit.js", "a29_i18n.js", "a33_i18n_sched.js", "a50_i18n3.js", "a74_i18n4.js", "a99g_i18n5.js", "a100b_i18n6.js", "a101b_i18n7.js", "a102b_i18n8.js", "a103b_i18n9.js", "a104b_i18n10.js", "a105b_i18n11.js", "a106b_i18n12.js", "a110b_i18n13.js", "a113_i18n14.js", "a114_demo_en.js", "a115_azimut.js", "a116_i18n15.js", "a107_solid_alat.js", "a108_bm_topo.js", "a109_str_rinci.js", "a37_desktop.js"]
PUSTAKA = [P / "lib" / "three.min.js", P / "lib" / "OrbitControls.js", ROOT / "web-src" / "delaunator.min.js", P / "lib" / "clipper.js", ROOT / "web-src" / "geotiff.js"]
IKON = ("data:image/svg+xml,%3Csvg xmlns=%27http://www.w3.org/2000/svg%27 viewBox=%270 0 38 30%27%3E%3Crect x=%270.75%27 y=%270.75%27 "
        "width=%2736.5%27 height=%2728.5%27 rx=%274%27 fill=%27%23fff%27 stroke=%27%23c9d3e1%27 stroke-width=%271.5%27/%3E%3Cpath d=%27M3 8 H35 "
        "L31.5 13 H27.5 L25 18.5 H22 L20.5 24 H17.5 L16 18.5 H13 L10.5 13 H6.5 Z%27 fill=%27%231d5fd1%27/%3E%3C/svg%3E")


def baca(p: Path) -> str:
    return p.read_text(encoding="utf-8")


def mdl() -> str:
    src = baca(ROOT / "web-src" / "gcex_base.html")
    a, b = src.index("SA.isMDL=function"), src.index("/* ================= permukaan grid dari string")
    kode = src[a:b].replace("/* @@MDLATTR@@ */", "")
    c = src.index("SA.surfAt=function")
    kode += src[c:src.index("\n", c)] + "\n"
    # khusus Pit Studio: (1) opsi `kotak` = saringan menurut LUAS blok, bukan pusatnya; tanpa `kotak` (Pit Shell) saringannya tetap
    # seperti Pit Studio 0.1.54, bukan aturan kolom sub-blok GC-Ex Block Model 0.24.132 (mdlSentuh);
    # (2) m.mdl.lvSub = level sub-blok minimum model (header, atau blok terkecil di seluruh berkas)
    a = kode.index("      else if(PG||TG){"); b = kode.index("nTopoOut++;}\n", a) + len("nTopoOut++;}\n")
    kode = kode[:a] + ("      else if(opt.kotak&&!(cx+hx>opt.kotak[0]&&cx-hx<opt.kotak[1]&&cy+hy>opt.kotak[2]&&cy-hy<opt.kotak[3])){keep=false;nPit++;}\n"
                       "      else if(PG){var zp=SA.surfAt(PG,cx,cy);if(!(zp<cz+hz)){keep=false;nPit++;}}\n"
                       "      if(keep&&TG&&opt.kotak){if(!SA.adaTopo(TG,cz-hz,cx-hx,cx+hx,cy-hy,cy+hy)){keep=false;nTopo++;}}\n"
                       "      else if(keep&&TG){var zt=SA.surfAt(TG,cx,cy);if(zt===zt){if(!(cz-hz<zt)){keep=false;nTopo++;}}else nTopoOut++;}\n") + kode[b:]
    for a, b in (("p=q;nRead++;", "p=q;nRead++;if(Lv>lvS)lvS=Lv;"),
                 ("var nRead=0,", "var lvS=SA.lvHead(H),nRead=0,"),
                 ("m.mdl={expr:", "m.mdl={lvSub:lvS,expr:")):
        if kode.count(a) != 1:
            raise SystemExit(f"bangun_ps: pembaca .mdl GC-Ex berubah, penyesuaian Pit Studio tidak cocok lagi: {a!r}")
        kode = kode.replace(a, b)
    kode += ("/* ada simpul raster di sekitar tapak blok (+ 1 sel) yang lebih tinggi dari z? Simpul kosong / di luar raster = ya */\n"
             "SA.adaTopo=function(g,z,xa,xb,ya,yb){var i0=Math.floor((xa-g.x0)/g.c)-1,i1=Math.floor((xb-g.x0)/g.c)+2,j0=Math.floor((ya-g.y0)/g.c)-1,j1=Math.floor((yb-g.y0)/g.c)+2;"
             "if(i0<0||j0<0||i1>=g.nx||j1>=g.ny)return true;for(var j=j0;j<=j1;j++)for(var i=i0;i<=i1;i++)if(!(g.z[j*g.nx+i]<=z))return true;return false;};\n"
             "/* tiga bilangan bulat sesudah nama model: 1, level blok pengguna, level sub-blok minimum (model nyata: 1, 11, 12); 0 = tidak diketahui */\n"
             "SA.lvHead=function(H){try{var u=H.hraw,p=H.nmB+2,d=new DataView(u.buffer,u.byteOffset,u.length),a=d.getInt32(p+4),b=d.getInt32(p+8);return a>=1&&a<=b&&b<=24?b:0;}catch(e){return 0;}};\n")
    return ("/* a35: pembaca block model Surpac .mdl (Version 4.0) — dirakit dari GC-Ex Block Model oleh bangun_ps.py\n"
            "   (web-src/mdlattr.js + web-src/gcex_base.html: SA.mdlHead / mdlParseHead / mdlDeps / readMDL / mdlExpr / surfAt) + dua penyesuaian Pit Studio. */\n"
            "const MDLSA=(function(){const SA={};\n" + baca(ROOT / "web-src" / "mdlattr.js") + "\n" + kode + "\nreturn SA;})();\n")


def tinz() -> str:
    kode, a = baca(ROOT / "web-src" / "tinz.js"), "lim = opt.faktor * med;"
    if kode.count(a) != 1:
        raise SystemExit("bangun_ps: tinz.js GC-Ex berubah, opsi `lantai` Pit Studio tidak cocok lagi")
    return ("/* a42: TIN presisi GC-Ex Block Model (Delaunay + interpolasi linear dalam segitiga) — disalin dari web-src/tinz.js + opsi\n"
            "   `lantai` (batas panjang sisi paling kecil, m) khusus Pit Studio 0.1.54 */\n"
            + kode.replace(a, "lim = Math.max(opt.faktor * med, opt.lantai || 0);"))


def bangun() -> str:
    ver = json.loads(baca(ROOT / "builder-ps.json"))["extraMetadata"]["version"]
    isi = [(("a35_mdl (web-src/gcex_base.html + mdlattr.js)" if f == "@mdl" else "a42_tinz (web-src/tinz.js)" if f == "@tinz" else f),
            mdl() if f == "@mdl" else tinz() if f == "@tinz" else baca(P / f)) for f in URUT]
    aman = lambda s: s.replace("</script", "<\\/script")
    kepala = ('<!DOCTYPE html>\n<html lang="id"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
              '<title>Pit Studio</title><link rel="icon" href="' + IKON + '">\n<style>' + baca(P / "app.css") + baca(P / "lib" / "plex.css") + "</style></head><body>\n"
              + baca(P / "body.html") + "\n<script>window.GCEX_VER='" + ver + "';</script>\n")
    # peta baris HTML -> berkas sumber (log galat a0_galat.js); ditaruh di AKHIR supaya tidak menggeser nomor baris
    peta, h = [], kepala
    for l in PUSTAKA:
        peta.append([h.count("\n") + 1, l.name]); h += "<script>" + aman(baca(l)) + "</script>\n"
    h += "<script>\n(function(){\n"
    baris = h.count("\n") + 1
    for nm, kode in isi:
        peta.append([baris, nm]); baris += kode.count("\n") + 1
    return (h + aman("\n".join(k for _, k in isi)) + "\n})();\n</script>\n<script>window.PS_SRCMAP=" + json.dumps(peta, separators=(",", ":"))
            + ";</script></body></html>")


if __name__ == "__main__":
    h, out = bangun(), ROOT / "app-ps" / "index.html"
    if "--cek" in sys.argv:
        if not out.is_file() or baca(out) != h:
            raise SystemExit("app-ps/index.html tidak sama dengan sumber web-src-ps/ — jalankan: python web-src-ps/bangun_ps.py")
        print("Pit Studio: app-ps/index.html sesuai sumber")
    else:
        out.parent.mkdir(exist_ok=True)
        out.write_text(h, encoding="utf-8", newline="\n")
        print("Pit Studio", len(h), "byte ->", out.relative_to(ROOT))
