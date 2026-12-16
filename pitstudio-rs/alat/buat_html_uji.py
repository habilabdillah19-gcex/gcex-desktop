"""Buat salinan Pit Studio HTML dengan kait uji `window.__T(s)` = eval di dalam lingkup skrip aplikasi, sehingga skrip
Playwright (`data/**/ekspor_*.js`) bisa memanggil / membungkus fungsi global (runNew, volOf, dayOf, ...).

Pakai (dari akar repo):  python pitstudio-rs/alat/buat_html_uji.py app-ps/index.html /tmp/ps_T.html
Kunci jawaban di data/ direkam dari HTML 0.1.39 (lihat SERAH_TERIMA_NATIVE.md)."""
import sys

src, out = sys.argv[1], sys.argv[2]
t = open(src, encoding="utf-8").read()
tanda = "</script>\n<script>window.PS_SRCMAP"
i = t.index(tanda)  # akhir skrip aplikasi (IIFE) = sebelum peta sumber
j = t.rindex("})()", 0, i)
t = t[:j] + "window.__T=s=>eval(s);\n" + t[j:]
open(out, "w", encoding="utf-8").write(t)
print("kait __T ditulis:", out)
