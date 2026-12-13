/* a99h · Kartu demo ringkas & tidak menghalangi (13 Des 2026, pemilik: "kartu demo tidak usah diperbesar. Malah dibuat tidak mencolok
   dan tidak menghalangi viewport atau panel (posisi dinamis menempati display yang kosong)").
   - Kartu 300 px, grafit transparan, tanpa bayangan; teks 11–12 px (tidak diperbesar), tombol kendali satu baris kecil.
   - Halangan juga mencakup kotak melayang lain di atas 3D (ringkasan pit, tombol ukur, dll.).
   - Posisi: hanya di dalam area 3D (#cv), jadi tidak pernah menutup panel kiri/kanan, menu, atau status bar. Dari 6 posisi
     (4 sudut + tengah atas/bawah) dipilih yang paling sedikit menimpa jendela mengambang, Legenda, menu terbuka, sorotan demo
     (.dmoHi) dan kursor demo. Kartu baru pindah bila tempatnya sekarang tertimpa dan ada tempat yang lebih lega.
   - Warna ditulis rgb(), bukan hex, supaya tidak digeser pemeta Palet warna (a73).
   - Saat kursor demo melintas di atas kartu, kartu memudar. */
(function(){const st=document.createElement('style');st.id='psDmKartu';st.textContent=
`#dmoBar{left:auto;bottom:auto;transform:none!important;width:300px;max-width:calc(100vw - 40px);background:rgba(34,39,46,.84);color:rgb(230,232,235);border:1px solid rgba(255,255,255,.08);border-radius:3px;padding:6px 9px 6px;box-shadow:none!important;font:11px/1.4 "IBM Plex Sans","Segoe UI",system-ui,Arial,sans-serif;transition:left .3s ease,top .3s ease,opacity .2s}
#dmoBar .sec{font-size:9.5px;letter-spacing:.07em;color:rgb(201,163,92)}#dmoBar .ti{font-size:12px;font-weight:600;margin:1px 0 1px}#dmoBar .tx{color:rgb(205,210,216)}
#dmoBar .ct{position:static;display:flex;justify-content:flex-end;gap:3px;margin-top:5px}#dmoBar .ct button{background:rgba(255,255,255,.08);color:rgb(230,232,235);border-radius:2px;padding:1px 6px;font:10.5px "IBM Plex Sans","Segoe UI",system-ui,sans-serif}#dmoBar .ct button:hover{background:rgba(255,255,255,.18)}
#dmoBar .pg{height:2px;background:rgba(255,255,255,.12);margin-top:5px}#dmoBar .pg i{background:rgb(201,163,92)}
#dmoBar.rk{width:auto;border-radius:3px;padding:4px 10px}#dmoBar.rk .ti{font-size:12px}#dmoBar.rk .sec{font-size:10px}
#dmoBar.lewat{opacity:.25}`;
 setTimeout(()=>document.head.appendChild(st),0);
 const P={k:null};
 const kotak=e=>{if(!e||!e.isConnected)return null;const cs=getComputedStyle(e);if(cs.display==='none'||cs.visibility==='hidden'||+cs.opacity===0)return null;const r=e.getBoundingClientRect();return r.width>2&&r.height>2?r:null;};
 const tumpang=(a,b)=>Math.max(0,Math.min(a.r,b.right)-Math.max(a.l,b.left))*Math.max(0,Math.min(a.b,b.bottom)-Math.max(a.t,b.top));
 function halangan(){const H=[];document.querySelectorAll('.flw:not(.docked),#lgw,#schw:not(.dkd),.cmenu,.dmoHi,#shlog').forEach(e=>{if(e.closest('#side,#shL'))return;const r=kotak(e);if(r)H.push(r);});
  const v=kotak($('cv')),luas=v?v.width*v.height:1e9;
  document.querySelectorAll('#wrap>*,#cv>*,#cv~*,body>*').forEach(e=>{if(/^(dmoBar|dmoCur|dmoRip|cv|side|shL|sbar|mbar|ptb)$/.test(e.id)||e.tagName==='CANVAS'||e.tagName==='SCRIPT'||e.tagName==='STYLE')return;
   const ps=getComputedStyle(e).position;if(ps!=='absolute'&&ps!=='fixed')return;const r=kotak(e);if(r&&r.width*r.height<0.6*luas&&(!v||(r.left<v.right&&r.right>v.left&&r.top<v.bottom&&r.bottom>v.top)))H.push(r);});
  try{if(+$('dmoCur').style.opacity>0){const x=DMO.cx,y=DMO.cy;H.push({left:x-50,right:x+50,top:y-40,bottom:y+50});}}catch(_){}return H;}
 function calon(){const v0=kotak($('cv'));if(!v0)return [];const sb=kotak($('sbar')),v={left:v0.left,right:v0.right,top:v0.top,width:v0.width,bottom:sb&&sb.top<v0.bottom&&sb.top>v0.top?sb.top:v0.bottom};const b=$('dmoBar'),w=b.offsetWidth,h=b.offsetHeight,m=10;
  const L=v.left+m,R=v.right-w-m,T=v.top+m,B=v.bottom-h-m,C=v.left+(v.width-w)/2;
  return [['bl',L,B],['tl',L,T],['br',R,B],['tr',R,T],['bc',C,B],['tc',C,T]].filter(c=>c[1]>=v.left&&c[2]>=v.top).map(c=>({k:c[0],x:c[1],y:c[2],w,h}));}
 function skor(c,H){const a={l:c.x,r:c.x+c.w,t:c.y,b:c.y+c.h};return H.reduce((s,r)=>s+tumpang(a,r),0);}
 function atur(paksa){const b=$('dmoBar');if(!b||b.style.display==='none')return;const C=calon();if(!C.length)return;const H=halangan();
  C.forEach((c,i)=>c.s=skor(c,H)+i*0.5);const kini=C.find(c=>c.k===P.k);let pilih=kini;
  const best=C.reduce((a,c)=>c.s<a.s?c:a,C[0]);if(paksa||!kini||(kini.s>1&&best.s<kini.s-200))pilih=best;
  P.k=pilih.k;b.style.left=Math.round(pilih.x)+'px';b.style.top=Math.round(pilih.y)+'px';b.style.bottom='auto';
  let lewat=false;try{if(+$('dmoCur').style.opacity>0){const r=b.getBoundingClientRect();lewat=DMO.cx>r.left-8&&DMO.cx<r.right+8&&DMO.cy>r.top-8&&DMO.cy<r.bottom+8;}}catch(_){}b.classList.toggle('lewat',lewat);}
 try{const _c=dmCap;dmCap=async function(){const r=await _c.apply(this,arguments);try{atur(false);}catch(_){}return r;};}catch(_){}
 setInterval(()=>{try{if(DMO.on)atur(false);}catch(_){}},250);
 addEventListener('resize',()=>{try{atur(true);}catch(_){}});
 window.__PS3=window.__PS3||{};window.__PS3.dmKartu={atur,posisi:()=>P.k};
})();
