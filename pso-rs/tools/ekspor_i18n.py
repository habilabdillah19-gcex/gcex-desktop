"""Kunci jawaban terjemah(): seluruh kunci KAMUS + contoh untuk tiap POLA (dari HTML, BAHASA='en')."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
CONTOH=["12.34.56 Berkas dimuat: a.csv.","Berkas dimuat: a b.csv.","Model: 24×18×12 blok (5.184).","1.234 blok, 5×5×5 m","Mulai: mode bersarang, harga 2500 USD/oz.",
"Selesai 0,1 s; 3.188 simpul, 17 pola busur, cut-off 0,317, 12 kali min-cut.","Selesai 0,1 s; 3.188 simpul, 17 pola busur, cut-off 0,317.","Selesai dalam 0,1 detik: 7 shell.","Selesai dalam 0,1 detik: tidak ada shell yang memenuhi syarat.",
"CSV: grid 8×8×6, blok 10×10×10 m, 100 blok berisi.","Grid: 60×50×28 blok 10×10×10 m, origin 1 / 2 / 3.","Wilayah dari digitasi: poligon 5 titik, luas 1.234 m².","Wilayah dari a.str: poligon 5 titik, luas 1.234 m².",
"Wilayah poligon digitasi: 5 titik, 1.234 m².","Wilayah: X 1 – 2, Y 3 – 4.","Poligon butuh minimal 3 titik (baru 2). Tambah titik atau Esc untuk batal.","Poligon wilayah diekspor ke PSO_wilayah.str (5 titik).",
"Proyek disimpan ke a.owproj (12 KB).","Proyek disimpan: a.owproj.","Proyek a.owproj dibuka.","Proyek dibuka dari a.owproj (tanpa model; jalankan optimasi untuk membangun model).","Proyek tidak bisa dibuka: bukan berkas SQLite yang sah",
"Proyek tidak bisa disimpan: Galat","Parameter dimuat dari p.json. Berkas CSV perlu dipilih ulang bila dipakai.","Berkas parameter tidak bisa dibaca: x","Ekspor PSO_x.str/.dtm: 10 titik, 4 segitiga.","Ekspor PSO_x: 10 titik, 4 segitiga.",
"Ekspor PSO_outline_x: 2 poligon crest (string 1), 1 poligon lantai RL 60,5 (string 2).","Lantai RL 60,5","Dasar shell terpilih (RL): 12","Dasar pit (RL): 12","Topografi (RL): 12","Kadar tertinggi per kolom: Au","60,5 (tak layak)",
"Warna blok: kadar ≥ cut-off 0,5; abu-abu: di bawah cut-off.","Shell RF 0.7","Membangun block model…","Menjalankan optimasi…","Isian \"Nama proyek\" di luar batas yang diizinkan.",
"Berkas ini tidak dipakai pada pilihan sekarang. Periksa parameter Block model (mis. sumber data atau mode).","Galat: Pilih berkas CSV block model.","Galat mesin: x","Galat demo: x","Mesin optimasi berhenti karena galat: x","Demo berhenti: x",
"Demo terpandu dimulai (proyek demo a.owproj).","Berkas demo diingat: a.owproj","Jenis optimasi: bersarang.","Sumber data: sintetis.","Tidak ada kandidat lantai dengan SR di bawah 10. SR terendah yang ditemukan 12,5; naikkan SR maksimum atau ubah wilayah dan lebar lantai.",
"versi 0.1.0 (keluarga GC-Ex).","— prototipe.","Proyek baru — Pit Shell Optimization (prototipe)","Uji — Pit Shell Optimization 0.1.0","Grid 400×400×300 (48.000.000 blok) terlalu besar untuk prototipe. Perbesar ukuran blok, kurangi buffer, atau atur grid manual.",
"Optimasi tidak menghasilkan shell: Tidak ada calon lantai","  Berkas dimuat: spasi.  ","tidak ada padanan sama sekali","Nama proyek"]
JS="async (contoh)=>{aturBahasa('en'); const ks=Object.keys(KAMUS); const out=[]; for(const k of [...ks,...contoh]) out.push([k,terjemah(k)]); return out;}"
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(600)
        r=pg.evaluate(JS,CONTOH); assert not gal,gal
    print(len(r), sum(1 for a,b in r if a==b))
    (AKAR/'pso-rs'/'data'/'mesin'/'i18n_k.json.gz').write_bytes(gzip.compress(json.dumps(r,separators=(',',':'),ensure_ascii=False).encode(),9))
