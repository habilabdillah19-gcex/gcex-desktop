# -*- coding: utf-8 -*-
"""Reporting BM: timbang volume & tonase dengan atribut proporsi (mis. sb_frac dari sub-blocking).

Blok dihitung utuh berdasarkan titik pusatnya, jadi blok perbatasan selalu 100% ore atau 100% waste.
Dengan atribut proporsi (0..1) volume & tonase blok dikalikan proporsinya, sehingga blok perbatasan ikut
seadanya. Atribut kadar TIDAK dikalikan: kadarnya memang kadar bagian yang di dalam solid; pembobotan
kadar rata-rata memakai tonase, yang sudah berproporsi.
"""


def patch(s: str) -> str:
    # 1) bawaan: tanpa pembobotan
    a = "cuts:'0, 0.3, 0.5, 1, 2',grp:'bench',bh:5,show:false,sx:[],polyOut:false};}"
    assert s.count(a) == 1, 'rpDef tidak ditemukan tepat satu kali'
    s = s.replace(a, "cuts:'0, 0.3, 0.5, 1, 2',grp:'bench',bh:5,show:false,sx:[],polyOut:false,frac:'',sfrac:false,sfN:4};}")

    # 2)-5) proporsi per blok (FRQ / FRC), tonase & volume berproporsi: sejak 0.24.132 langsung di rpRun gcex_dh_base.html
    #       (loop ditulis ulang untuk blok induk octree yang dipecah ke sub-blok minimum).

    # 6) pilihan di panel, di bawah poligon area
    a = ("  h+='<label>Poligon area (string Surpac / fitur tertutup Map)</label>"
         "<div class=\"g3 f\"><div style=\"grid-column:span 2\">'+sel('',[['','Tanpa poligon']].concat(PLs),o.poly,\"RP.o.poly=this.value\")+'</div><div>'")
    assert s.count(a) == 1, 'panel poligon tidak ditemukan tepat satu kali'
    FR = (
        "  (function(){var nums=Object.keys(m.num).filter(function(k){return /frac|prop/i.test(k);});"
        "if(!nums.length&&!o.frac)return;"
        "h+='<label title=\"Volume &amp; tonase tiap blok dikalikan proporsi ini (0&ndash;1), sehingga blok di perbatasan solid ikut seadanya alih-alih dibulatkan ke ore atau waste. "
        "Atribut sb_frac dihitung di menu Block Model: Pecah blok di batas solid / Hitung proporsi volume ore per blok.\">"
        "Timbang volume &amp; tonase dengan proporsi</label><div class=f>'"
        "+sel('',[['','(tanpa pembobotan — blok dihitung utuh)']].concat(nums.map(function(k){return[k,k];})),o.frac,\"RP.o.frac=this.value\")+'</div>';"
        "if(o.frac)h+='<div class=hint style=\"margin:-4px 0 6px\">Blok dengan proporsi 0 tidak dilaporkan; blok perbatasan dilaporkan sebagian. "
        "Kadar tidak dikalikan proporsi — kadar rata-rata ditimbang tonase, yang sudah berproporsi.</div>';})();\n"
    )
    s = s.replace(a, FR + a)

    # 7) sebutkan di ringkasan hasil bahwa laporan berproporsi
    a = "RP.res={rows:rows,cuts:cuts,atts:atts,unit:Object.assign({},o.unit),nb:nb,nOut:nOut,lab:D.lab,"
    assert s.count(a) == 1, 'RP.res tidak ditemukan tepat satu kali'
    s = s.replace(a, a + "frac:o.frac||'',nOutFr:nOutFr,sfrac:!!SF,sfN:+o.sfN||4,nSf:nSf,")
    return s
