/* a99e · Tampilan "Industri" (13 Des 2026, pemilik): grafit netral + satu aksen oker, IBM Plex Sans/Mono (OFL, dibundel offline),
   angka tabular rata kanan, dekorasi dikurangi. Hanya aktif saat palet 'industri' (body[data-palet=industri], default); palet lain tetap seperti semula.
   Warna DATA (topo, blok, kadar) tidak diubah di sini. */
(function(){const S='body[data-palet="industri"]';const css=
`${S},${S} button,${S} input,${S} select,${S} textarea,${S} .cmenu{font-family:"IBM Plex Sans","Segoe UI",system-ui,Arial,sans-serif!important}
${S} input[type=number],${S} input[type=text],${S} td,${S} th,${S} .num,${S} .bd,${S} #sbar,${S} .info b{font-variant-numeric:tabular-nums;font-feature-settings:"tnum" 1}
${S} input[type=number],${S} td.n,${S} td.num,${S} #sbar .v{text-align:right;font-family:"IBM Plex Mono","Consolas",monospace!important;font-size:.96em}
${S} th.n{text-align:right}
${S} *{text-shadow:none!important}
${S} .flw,${S} .cmenu,${S} #dmoBar{box-shadow:none!important}
${S} button,${S} .mbb,${S} .tb{border-radius:2px!important}
/* Tahap 2: tree tanpa ikon per baris, lencana jadi teks redup (angka = mono), grup sebagai label seksi, tanpa titik status / chip berwarna / bayangan */
${S} #shtree .shn:not(.g) .ic{display:none}
${S} #shtree .shn:not(.g)[style*="padding-left:16px"]{padding-left:29px!important}
${S} #shtree .shn:not(.g)[style*="padding-left:30px"]{padding-left:43px!important}
${S} #shtree .shn{line-height:20px}
${S} #shtree .shn.g{font-size:10.5px;font-weight:600;letter-spacing:.06em;text-transform:uppercase;color:#565C64;margin-top:4px}
${S} #shtree .shn .bd{font-size:11px;color:#5F656D;background:none!important;border:0!important;padding:0!important}
${S} #shtree .shn .bd.n{font-family:"IBM Plex Mono","Consolas",monospace!important;color:#40464D}
${S} #shtree .shn.act{background:#F1E4C8!important;box-shadow:inset 2px 0 0 #9A620C!important}
${S} #sbar::before{display:none!important}
${S} #mbar .chip,${S} #mbar .chip.no,${S} #mbar .chip.g,${S} #mbar .chip.ok{background:transparent!important;border:0!important;border-left:1px solid #4A525C!important;border-radius:0!important;color:#C3C8CE!important;padding:2px 10px!important;box-shadow:none!important;outline:0}
${S} #mbar .chip.no{color:#E0B25A!important}
${S} .flw,${S} .flw.win,${S} #schw,${S} #bmw,${S} #mbw,${S} #gtrw,${S} #sayw,${S} #shlog{box-shadow:0 1px 2px rgba(0,0,0,.18)!important;border-radius:0!important}
${S} .uxs,${S} .info,${S} .card{box-shadow:none!important;border-radius:0!important}
/* kontras WCAG AA (tahap 3, diukur dengan axe-core): teks redup minimal 4,5 : 1 */
${S} .shcap{color:#575D66!important;font-family:inherit!important}
${S} .uxs.cur .uxi,${S} #uxbm>span{color:#7E4A00!important}
${S} .pgn.r span,${S} .pgn span{color:#575D66}
${S} [style*="6c757d" i],${S} [style*="868e96" i],${S} [style*="8a94a3" i],${S} [style*="98a2b3" i]{color:#575D66!important}`;
 const pasang=()=>{if(document.getElementById('psIndustri'))return;const s=document.createElement('style');s.id='psIndustri';s.textContent=css;document.body.appendChild(s);};
 setTimeout(pasang,0);
 /* sel tabel berisi angka (mis. tabel kandidat shell, Grade × Tonnage) ditandai .n → rata kanan, mono; diperiksa ulang hanya bila isi tabel berubah */
 const angka=/^[-+−]?[\d.,]+(\s*(%|[a-zA-Z³/]{1,6}))?$/;
 setInterval(()=>{if(document.body.dataset.palet!=='industri')return;document.querySelectorAll('table').forEach(t=>{const sig=t.rows.length+':'+t.textContent.length;if(t.dataset.nsig===sig)return;t.dataset.nsig=sig;
  const kol={};for(const r of t.rows)[...r.cells].forEach((c,i)=>{if(c.tagName!=='TD')return;const n=angka.test(c.textContent.trim());c.classList.toggle('n',n);const k=kol[i]||(kol[i]=[0,0]);k[1]++;if(n)k[0]++;});
  for(const r of t.rows)[...r.cells].forEach((c,i)=>{if(c.tagName==='TH')c.classList.toggle('n',!!kol[i]&&kol[i][0]>kol[i][1]/2);});});},1200);
 /* lencana yang berupa angka (mis. "312 blok", "1.2 jt BCM") ditandai .n supaya tampil mono */
 try{const _d=shTreeDraw;shTreeDraw=function(){const r=_d.apply(this,arguments);try{document.querySelectorAll('#shtree .bd').forEach(b=>b.classList.toggle('n',/^[\d.,]+\s/.test(b.textContent)||/^[\d.,]+$/.test(b.textContent)));}catch(_){}return r;};}catch(_){}
})();
