/* a99f · Aksesibilitas (13 Des 2026, pemilik — tahap 3 tampilan "Industri"):
   1) Project Tree bisa dipakai dengan keyboard: Tab masuk ke tree, ↑/↓ pindah baris, ← lipat / → buka grup, Enter/Spasi = buka,
      Home/End = baris pertama/terakhir. Atribut role=tree/treeitem + aria-expanded/aria-selected untuk pembaca layar.
   2) Tombol yang hanya berisi simbol (», ✕, –, 📐 …) dan isian tanpa label diberi aria-label dari title / teks di dekatnya.
   (skala UI: panel Lapisan di dalam Project Tree dulu terkena zoom dua kali — #shL dan .flw — sehingga 120 % tampil 144 %)
   3) Tampilan → Kurangi gerakan: animasi/transisi mati, kursor demo melompat langsung tanpa riak klik. Diingat (psRM);
      bawaan mengikuti pengaturan Windows (prefers-reduced-motion). */
(function(){
 const tree=()=>document.getElementById('shtree');
 /* ---------- 1) tree keyboard ---------- */
 let fokusK=null;
 const baris=()=>[...tree().querySelectorAll('.shn')];
 const kunci=n=>n.dataset.g?'g:'+n.dataset.g:'k:'+n.dataset.k;
 function aria(){const t=tree();if(!t)return;t.setAttribute('role','tree');t.setAttribute('aria-label','Project Tree');
  const R=baris();let ada=false;R.forEach(n=>{n.setAttribute('role','treeitem');const nm=(n.querySelector('.nm')||n).textContent.trim(),bd=(n.querySelector('.bd')||{}).textContent||'';
   n.setAttribute('aria-label',nm+(bd.trim()?', '+bd.trim():''));if(n.dataset.g)n.setAttribute('aria-expanded',n.querySelector('.tw').textContent.trim()==='▾'?'true':'false');
   else{n.setAttribute('aria-level','2');n.setAttribute('aria-selected',n.classList.contains('act')?'true':'false');}
   const f=fokusK&&kunci(n)===fokusK;n.tabIndex=f?0:-1;if(f)ada=true;});
  if(!ada&&R.length){const a=R.find(n=>n.classList.contains('act'))||R[0];a.tabIndex=0;}
  if(fokusK&&t.contains(document.activeElement)===false&&t.dataset.kb==='1'){const n=R.find(n=>kunci(n)===fokusK);if(n)n.focus();}}
 try{const _d=shTreeDraw;shTreeDraw=function(){const r=_d.apply(this,arguments);try{aria();}catch(_){}return r;};}catch(_){}
 function pasangTree(){const t=tree();if(!t||t.dataset.akses)return;t.dataset.akses='1';
  t.addEventListener('focusin',e=>{const n=e.target.closest('.shn');if(n){fokusK=kunci(n);t.dataset.kb='1';}});
  t.addEventListener('focusout',()=>{setTimeout(()=>{if(!t.contains(document.activeElement))t.dataset.kb='';},0);});
  t.addEventListener('keydown',e=>{const n=e.target.closest('.shn');if(!n)return;const R=baris(),i=R.indexOf(n);let j=-1;
   const ke=m=>{if(m>=0&&m<R.length){R.forEach(x=>x.tabIndex=-1);R[m].tabIndex=0;R[m].focus();fokusK=kunci(R[m]);}};
   if(e.key==='ArrowDown')j=i+1;else if(e.key==='ArrowUp')j=i-1;else if(e.key==='Home')j=0;else if(e.key==='End')j=R.length-1;
   else if(e.key==='Enter'||e.key===' '){e.preventDefault();n.click();return;}
   else if(e.key==='ArrowLeft'||e.key==='ArrowRight'){e.preventDefault();if(n.dataset.g){const buka=n.getAttribute('aria-expanded')==='true';if((e.key==='ArrowLeft')===buka)n.click();}
    else if(e.key==='ArrowLeft'){for(let m=i-1;m>=0;m--)if(R[m].dataset.g){ke(m);break;}}return;}
   else return;e.preventDefault();ke(j);});}
 /* ---------- 2) label untuk pembaca layar ---------- */
 const adaHuruf=s=>/\p{L}{2,}/u.test(s||'');
 function label(){document.querySelectorAll('button:not([aria-label]),button[data-al]').forEach(b=>{if(adaHuruf(b.textContent))return;const t=(b.title||'').trim();if(t){const v=t.split(/[—\n]/)[0].trim();if(b.getAttribute('aria-label')!==v)b.setAttribute('aria-label',v);b.dataset.al='1';}});
  document.querySelectorAll('input:not([type=hidden]):not([aria-label]),select:not([aria-label])').forEach(x=>{if(x.labels&&x.labels.length&&adaHuruf(x.labels[0].textContent))return;
   let t=(x.title||x.placeholder||'').trim();if(!t){const p=x.previousElementSibling;if(p&&/^(SPAN|LABEL|B|SMALL)$/.test(p.tagName))t=p.textContent.trim();}
   if(!t){const l=x.closest('label,.row,.fl,tr');if(l)t=(l.querySelector('label,span,td,b')||{}).textContent||'';t=t.trim();}
   if(!t&&x.parentElement)t=x.parentElement.textContent.trim();
   if(t)x.setAttribute('aria-label',t.replace(/\s+/g,' ').slice(0,80));});}
 /* ---------- 3) kurangi gerakan ---------- */
 let RM=null;try{const v=localStorage.getItem('psRM');RM=v===null?null:v==='1';}catch(_){}
 const rmAktif=()=>RM===null?!!(window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches):RM;
 function rmTerap(){document.body.classList.toggle('psRM',rmAktif());}
 const st=document.createElement('style');st.id='psAkses';st.textContent=
`body.psRM *,body.psRM *::before,body.psRM *::after{transition:none!important;animation:none!important;scroll-behavior:auto!important}
body.psRM #dmoRip{display:none!important}
body.shx[data-fz] #shL .flw>*,body.shx[data-fz] #side .flw>*{zoom:1!important}
#shtree .shn:focus-visible{outline:2px solid #9A620C!important;outline-offset:-2px}`;
 try{const _m=dmMove;dmMove=async function(x,y,ms){if(rmAktif()){try{$('dmoCur').style.opacity=1;}catch(_){}dmoCurAt(x,y);await new Promise(r=>setTimeout(r,60));return;}return _m.apply(this,arguments);};}catch(_){}
 function tombolRM(){if(document.getElementById('mbrm'))return;const fz=document.getElementById('mbfz');if(!fz)return;const b=document.createElement('button');b.id='mbrm';b.className='mbb';
  const tulis=()=>{const a=rmAktif();b.textContent=(a?'☑':'☐')+' Kurangi gerakan';b.setAttribute('aria-pressed',a?'true':'false');};
  b.title='Matikan animasi dan gerak kursor demo (berguna untuk mata yang mudah lelah / pusing)';b.onclick=()=>{RM=!rmAktif();try{localStorage.setItem('psRM',RM?'1':'0');}catch(_){}rmTerap();tulis();};
  tulis();fz.insertAdjacentElement('afterend',b);try{if(typeof CASC_ID!=='undefined'&&!CASC_ID.includes('mbrm'))CASC_ID.push('mbrm');}catch(_){}}
 const tik=()=>{try{pasangTree();aria();label();tombolRM();}catch(_){}};
 setTimeout(()=>{document.head.appendChild(st);rmTerap();tik();},0);setInterval(tik,1500);
 window.__PS3=window.__PS3||{};window.__PS3.akses={gerak:(x,y)=>dmMove(x,y),rm:rmAktif,setRM:v=>{RM=v;rmTerap();},aria,label};
})();
