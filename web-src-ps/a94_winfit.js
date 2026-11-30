/* a94: JENDELA MENGAMBANG SELALU DI DALAM AREA 3D (pemilik 30 Nov 2026: "panel popup memotong panel kanan… pastikan tidak terjadi lagi").
   Jendela mengambang (.flw) adalah anak #cv, jadi bagian yang melewati tepi #cv terpotong oleh panel kanan / kiri.
   Penyebab: lebar / posisi jendela ditetapkan saat area 3D masih lebar (panel Properti sempit atau tertutup, jendela diubah ukurannya,
   atau diseret), lalu area 3D menyempit. Kini tiap jendela yang tampil dijepit ke dalam #cv: saat ditampilkan, saat area 3D berubah
   ukuran (panel dibuka / dilebarkan, jendela browser diubah), dan sesudah diseret atau diubah ukurannya. */
function flFit(w){if(!w||w.parentElement!==cv||w.classList.contains('docked'))return;const cs=getComputedStyle(w);if(cs.display==='none'||cs.position!=='absolute')return;
 const p=cv.getBoundingClientRect(),m=6,I=w.classList.contains('shfl')?'important':'',set=(k,v)=>{if(w.style.getPropertyValue(k)!==v||w.style.getPropertyPriority(k)!==I)w.style.setProperty(k,v,I);};if(p.width<120||p.height<120)return;
 let r=w.getBoundingClientRect();if(r.width>p.width-2*m){set('width',Math.round(p.width-2*m)+'px');r=w.getBoundingClientRect();}
 if(r.height>p.height-2*m){set('max-height',Math.round(p.height-2*m)+'px');if(cs.overflowY==='visible')set('overflow-y','auto');r=w.getBoundingClientRect();}
 let L=r.left-p.left,T=r.top-p.top;const L2=Math.max(m,Math.min(L,p.width-m-r.width)),T2=Math.max(m,Math.min(T,p.height-m-r.height));
 if(Math.abs(L2-L)>0.5){set('left',Math.round(L2)+'px');w.style.right='auto';}if(Math.abs(T2-T)>0.5){set('top',Math.round(T2)+'px');w.style.bottom='auto';}}
function flFitAll(){for(const w of cv.querySelectorAll(':scope > .flw'))try{flFit(w);}catch(_){}}
(function(){let t=0;const go=()=>{if(t)return;t=requestAnimationFrame(()=>{t=0;flFitAll();});};
 try{new ResizeObserver(go).observe(cv);}catch(_){}addEventListener('resize',go);addEventListener('pointerup',()=>setTimeout(go,0));
 try{new MutationObserver(L=>{for(const q of L)if(q.target.classList&&q.target.classList.contains('flw')){go();return;}}).observe(cv,{attributes:true,attributeFilter:['style','class'],childList:true,subtree:false});
  const sub=new MutationObserver(go),hook=()=>{for(const w of cv.querySelectorAll(':scope > .flw'))if(!w._ff){w._ff=1;sub.observe(w,{attributes:true,attributeFilter:['style','class']});}};hook();new MutationObserver(hook).observe(cv,{childList:true});}catch(_){}
 try{window.__PS3.fit={all:flFitAll,out:()=>{const p=cv.getBoundingClientRect(),o=[];for(const w of cv.querySelectorAll(':scope > .flw')){const cs=getComputedStyle(w);if(cs.display==='none'||w.classList.contains('docked'))continue;const r=w.getBoundingClientRect();if(r.left<p.left-1||r.right>p.right+1||r.top<p.top-1||r.bottom>p.bottom+1)o.push([w.id,Math.round(r.left-p.left),Math.round(r.top-p.top),Math.round(r.right-p.right),Math.round(r.bottom-p.bottom)]);}return o;}};}catch(_){}})();
