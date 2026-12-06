/* ================= Pit Studio · jendela Log galat (Bantuan → Log galat) — pemilik 6 Des 2026 ================= */
function glWin(){let w=$('glw');if(w)return w;w=document.createElement('div');w.id='glw';w.className='flw win';w.style.width='560px';
 w.innerHTML='<div class="flh"><b><span class="cr">Bantuan &#8250; </span>Log galat</b><span class="sp"></span><button class="x">&#10005;</button></div><div class="flb">'+
 '<div class="hint">Galat yang terjadi saat Pit Studio dipakai, terbaru di atas. Nomor baris sudah diterjemahkan ke berkas sumber (mis. <code>a97_catchment.js:123</code>). Kirim berkas log ini saat melaporkan masalah.</div>'+
 '<div class="fl"><button class="sm" id="glun" title="Simpan semua catatan galat ke berkas teks">&#128190; Unduh berkas log</button><button class="sm" id="glsl">Salin</button><button class="sm" id="glfd" title="Buka folder log aplikasi desktop (berkas gcex-&lt;tanggal&gt;.log)">Buka folder log</button><span style="flex:1"></span><button class="sm" id="glks">Kosongkan</button></div>'+
 '<pre id="glls" style="max-height:340px;overflow:auto;font-size:11px;white-space:pre-wrap;margin:6px 0 0;background:#f8f9fa;border:1px solid #dee2e6;border-radius:4px;padding:6px"></pre></div>';
 const iw=$('iw');(iw&&iw.parentNode?iw.parentNode:document.body).insertBefore(w,iw||null);w.querySelector('.x').onclick=()=>winShow(w,false);try{flDrag(w);}catch(_){}try{dockInit();}catch(_){}
 $('glun').onclick=()=>dl(glTeks(),'PitStudio_galat_'+today()+'.log','text/plain');
 $('glsl').onclick=()=>{try{navigator.clipboard.writeText(glTeks());}catch(_){}};
 $('glfd').style.display=window.gcexDesktop&&gcexDesktop.openLogs?'':'none';$('glfd').onclick=()=>{try{gcexDesktop.openLogs();}catch(_){}};
 $('glks').onclick=()=>{GLG.L.length=0;try{localStorage.removeItem(GLG.key);}catch(_){}glIsi();glTanda();};return w;}
function glTeks(){return 'Pit Studio '+(window.GCEX_VER||'')+' — log galat, diunduh '+new Date().toISOString()+'\n'+navigator.userAgent+'\n\n'+(GLG.L.length?GLG.L.slice().reverse().map(glTxt).join('\n\n'):'(tidak ada galat tercatat)')+'\n';}
function glIsi(){const e=$('glls');if(e)e.textContent=GLG.L.length?GLG.L.slice().reverse().map(glTxt).join('\n\n'):'Tidak ada galat tercatat.';}
function glOpen(){const w=glWin();glIsi();GLG.lihat=new Date().toISOString();glTanda();winShow(w,true);}
/* penanda kecil di pojok kiri bawah saat ada galat baru (bukan console.error biasa) */
function glTanda(){let t=$('glpil');const n=GLG.L.filter(e=>e.k!=='konsol'&&(!GLG.lihat||e.t>GLG.lihat)).length;
 if(!n){if(t)t.remove();return;}if(!t){t=document.createElement('div');t.id='glpil';t.style.cssText='position:fixed;left:10px;bottom:34px;z-index:60;background:#c92a2a;color:#fff;font:12px/1.3 sans-serif;padding:5px 10px;border-radius:12px;cursor:pointer;box-shadow:0 1px 4px rgba(0,0,0,.25)';t.title='Buka Bantuan → Log galat';t.onclick=()=>{GLG.lihat=new Date().toISOString();glOpen();};document.body.appendChild(t);}
 t.textContent='⚠ '+n+' galat — lihat log';}
GLG.lihat=new Date().toISOString();/* galat dari sesi sebelumnya tidak memunculkan penanda */
try{window.__PS3.galat={list:()=>GLG.L.map(e=>({k:e.k,m:e.m,txt:glTxt(e)})),teks:glTeks,open:glOpen,map:glMap,kosong:()=>{GLG.L.length=0;try{localStorage.removeItem(GLG.key);}catch(_){}}};}catch(_){}
