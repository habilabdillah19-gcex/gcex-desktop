/* ================= Pit Studio · cadangan otomatis project + pemeriksaan project rusak (pemilik 6 Des 2026) =================
   - 3 cadangan terakhir di IndexedDB 'pitstudio_cadangan' / 'cadangan' (BUKAN 'pitstudio': itu milik riwayat edit a14) (tidak dibatasi 5 MB seperti localStorage).
   - Dibuat saat: Simpan project · sebelum membuka project lain · otomatis tiap 3 menit bila project berubah (tidak saat demo).
   - Isi cadangan = isi berkas .pit.json yang sama dengan Simpan (semua pembungkus Simpan ikut, mis. jadwal a31):
     tombol Simpan dijalankan dengan dl() dibelokkan, jadi tidak ada logika simpan ganda.
   - Pulihkan = membuka teks cadangan lewat jalur Buka project biasa (pemeriksaan + jadwal ikut).
   - pjParse / pjCek: project diperiksa SEBELUM project yang terbuka dikosongkan; rusak → pesan jelas, project lama utuh. */
const BK={n:3,iv:180000,last:'',snap:false,db:null};
function pjParse(txt){let pj;try{pj=JSON.parse(txt);}catch(e){throw new Error('berkas rusak atau terpotong — isinya bukan JSON yang utuh ('+e.message+').');}
 const E=pjCek(pj);if(E.length)throw new Error((E[0].startsWith('bukan ')?'':'project rusak: ')+E.slice(0,5).join('; ')+(E.length>5?'; … ('+E.length+' masalah)':'')+'.');return pj;}
function pjCek(pj){const E=[],fin=v=>typeof v==='number'&&isFinite(v);
 if(!pj||typeof pj!=='object'||Array.isArray(pj))return ['isi berkas bukan project'];
 if(pj.app!=='pit-studio')return ['bukan file project Pit Studio'+(pj.app?' (berkas aplikasi "'+String(pj.app).slice(0,30)+'")':'')];
 if(!(Array.isArray(pj.O)&&pj.O.length>=3&&pj.O.slice(0,3).every(fin)))E.push('titik acuan koordinat (O) hilang / tidak sah');
 const cekL=(L,nm)=>{if(!Array.isArray(L)){E.push(nm+': daftar string tidak sah');return;}let bad=0;for(const l of L){if(!Array.isArray(l)){bad++;continue;}for(const p of l)if(!Array.isArray(p)||p.length<3||!p.slice(0,3).every(fin)||Math.abs(p[0])>1e8||Math.abs(p[1])>1e8||Math.abs(p[2])>1e6)bad++;}if(bad)E.push(nm+': '+bad+' titik tidak sah');};
 if(pj.topo!=null){if(!Array.isArray(pj.topo))E.push('topografi: bukan daftar');else pj.topo.forEach((t,i)=>{if(!t||typeof t!=='object')E.push('topografi #'+(i+1)+' rusak');else cekL(t.L,'topografi "'+String(t.nm||'#'+(i+1)).slice(0,40)+'"');});}
 if(pj.fin!=null)(pj.fin&&typeof pj.fin==='object')?cekL(pj.fin.L,'pit final'):E.push('pit final rusak');
 if(pj.edit!=null)(pj.edit&&typeof pj.edit==='object')?cekL(pj.edit.L,'pit yang diedit'):E.push('pit yang diedit rusak');
 if(pj.prm!=null&&(typeof pj.prm!=='object'||Array.isArray(pj.prm)))E.push('parameter desain rusak');
 if(pj.catch!=null&&!(pj.catch&&Array.isArray(pj.catch.V)&&Array.isArray(pj.catch.A)&&Array.isArray(pj.catch.C)))E.push('catchment rusak');
 if(pj.orto!=null&&!Array.isArray(pj.orto))E.push('ortofoto rusak');
 return E;}
function bkDb(){return BK.db||(BK.db=new Promise((ok,no)=>{try{const r=indexedDB.open(BK.nama||'pitstudio_cadangan',1);r.onupgradeneeded=()=>{r.result.createObjectStore('cadangan',{keyPath:'id',autoIncrement:true});};r.onsuccess=()=>ok(r.result);r.onerror=()=>no(r.error);}catch(e){no(e);}}));}
function bkTx(mode,fn){return bkDb().then(db=>new Promise((ok,no)=>{const tx=db.transaction('cadangan',mode),st=tx.objectStore('cadangan');let out;const q=fn(st);if(q)q.onsuccess=()=>{out=q.result;};tx.oncomplete=()=>ok(out);tx.onerror=()=>no(tx.error);tx.onabort=()=>no(tx.error);}));}
async function bkAll(){const L=await bkTx('readonly',st=>st.getAll());return (L||[]).sort((a,b)=>b.t-a.t);}
async function bkPut(txt,why){if(!txt||typeof txt!=='string')return false;if(!BK.last){try{const L=await bkAll();BK.last=L[0]?L[0].txt:'';}catch(_){}}if(txt===BK.last)return false;BK.last=txt;
 let nm='project';try{nm=JSON.parse(txt).name||nm;}catch(_){}
 /* tambah + pangkas ke BK.n dalam SATU transaksi: dulu dua transaksi, daftar sempat berisi 4 (CI 7 Des 2026, uji 12) */
 await bkTx('readwrite',st=>{st.add({t:Date.now(),why,nm,n:txt.length,txt});const q=st.getAll();q.onsuccess=()=>{q.result.sort((a,b)=>b.t-a.t||b.id-a.id).slice(BK.n).forEach(e=>st.delete(e.id));};return null;});
 try{if($('bkw')&&$('bkw').style.display!=='none')bkIsi();}catch(_){}return true;}
function bkKosong(){return !TP.length&&!FIN&&!BASE&&!ED;}
/* isi .pit.json persis seperti tombol Simpan, tanpa mengunduh */
function bkSnap(){let out=null;const _dl=dl;BK.snap=true;dl=function(data,nm){if(typeof data==='string'&&/\.pit\.json$/i.test(nm||'')){out=data;return;}return _dl.apply(this,arguments);};try{$('pjs').onclick();}finally{dl=_dl;BK.snap=false;}return out;}
async function bkAuto(why){try{if(bkKosong()||(typeof DMO!=='undefined'&&DMO.on&&!BK.demo))return false;return await bkPut(bkSnap(),why||'otomatis');}catch(e){console.warn('[Pit Studio] cadangan otomatis gagal:',e);return false;}}
async function bkSebelumBuka(nm){return bkAuto('sebelum membuka '+String(nm||'').slice(0,60));}
setInterval(()=>{bkAuto('otomatis');},BK.iv);
/* Simpan project → ikut dicadangkan (isi akhir, termasuk jadwal yang disisipkan a31) */
{const b=$('pjs');if(b&&b.onclick){const _s=b.onclick;b.onclick=function(){if(BK.snap)return _s.apply(this,arguments);const _dl=dl;dl=function(data,nm){if(typeof data==='string'&&/\.pit\.json$/i.test(nm||''))bkPut(data,'simpan').catch(e=>console.warn('[Pit Studio] cadangan simpan gagal:',e));return _dl.apply(this,arguments);};try{return _s.apply(this,arguments);}finally{dl=_dl;}};}}
function bkPulih(e){const i=$('pjo'),dt=new DataTransfer();dt.items.add(new File([e.txt],String(e.nm||'cadangan').replace(/[^\w\-]+/g,'_')+'.pit.json',{type:'application/json'}));i.files=dt.files;return i.onchange({target:i});}
function bkWin(){let w=$('bkw');if(w)return w;w=document.createElement('div');w.id='bkw';w.className='flw win';w.style.width='460px';
 w.innerHTML='<div class="flh"><b><span class="cr">File &#8250; </span>Cadangan otomatis</b><span class="sp"></span><button class="x">&#10005;</button></div><div class="flb">'+
 '<div class="hint">'+BK.n+' cadangan terakhir project, dibuat saat Simpan, sebelum membuka project lain, dan otomatis tiap '+Math.round(BK.iv/60000)+' menit bila project berubah. Tersimpan di komputer ini (bukan di berkas project).</div>'+
 '<div id="bkls"></div><div class="fl"><span style="flex:1"></span><button class="sm" id="bknow" title="Buat cadangan keadaan sekarang">Cadangkan sekarang</button></div></div>';
 const iw=$('iw');(iw&&iw.parentNode?iw.parentNode:document.body).insertBefore(w,iw||null);w.querySelector('.x').onclick=()=>winShow(w,false);try{flDrag(w);}catch(_){}try{dockInit();}catch(_){}
 $('bknow').onclick=async()=>{const ok=await bkAuto('manual');if(!ok)$('bkls').insertAdjacentHTML('afterbegin','<div class="hint">'+(bkKosong()?'Project masih kosong.':'Tidak ada perubahan sejak cadangan terakhir.')+'</div>');};return w;}
async function bkIsi(){const el=$('bkls');if(!el)return;let L=[];try{L=await bkAll();}catch(e){el.innerHTML='<div class="warn">Cadangan tidak bisa dibaca: '+esc(e.message||String(e))+'</div>';return;}
 if(!L.length){el.innerHTML='<div class="hint">Belum ada cadangan.</div>';return;}
 el.innerHTML='<table class="tb" style="width:100%"><tr><th>Waktu</th><th>Project</th><th>Sebab</th><th>Ukuran</th><th></th></tr>'+L.map((e,i)=>'<tr><td>'+esc(new Date(e.t).toLocaleString('id-ID'))+'</td><td>'+esc(e.nm)+'</td><td>'+esc(e.why)+'</td><td>'+(e.n/1024).toFixed(0)+' KB</td><td style="white-space:nowrap"><button class="sm" data-bp="'+i+'">Pulihkan</button><button class="sm" data-bu="'+i+'" title="Unduh sebagai .pit.json">&#8681;</button></td></tr>').join('')+'</table>';
 el.querySelectorAll('[data-bp]').forEach(b=>b.onclick=()=>{const e=L[+b.dataset.bp];if(!bkKosong()&&!confirm('Pulihkan cadangan '+new Date(e.t).toLocaleString('id-ID')+'?\nKeadaan sekarang dicadangkan dulu.'))return;bkPulih(e);});
 el.querySelectorAll('[data-bu]').forEach(b=>b.onclick=()=>{const e=L[+b.dataset.bu];dl(e.txt,String(e.nm||'cadangan').replace(/[^\w\-]+/g,'_')+'_cadangan_'+new Date(e.t).toISOString().slice(0,16).replace(/[-:T]/g,'')+'.pit.json','application/json');});}
function bkOpen(){const w=bkWin();bkIsi();winShow(w,true);}
try{window.__PS3.bk={now:w=>bkAuto(w||'uji'),all:()=>bkAll().then(L=>L.map(e=>({t:e.t,why:e.why,nm:e.nm,n:e.n,topo:(()=>{try{return JSON.parse(e.txt).topo.length;}catch(_){return -1;}})()}))),pulih:i=>bkAll().then(L=>bkPulih(L[i])),open:bkOpen,cek:pjCek};}catch(_){}

/* ================= demo bab V: cadangan otomatis, project rusak, log galat (0.1.23) =================
   Cadangan demo memakai basis data TERPISAH ('pitstudio_cadangan_demo') supaya cadangan pengguna tidak tergeser;
   catatan galat demo dihapus lagi di akhir. */
function dmToast(m){const d=document.createElement('div');d.className='dmoToast';d.style.cssText='position:fixed;left:50%;top:90px;transform:translateX(-50%);z-index:2147483560;background:#fff;border:1px solid #adb5bd;border-left:5px solid #e03131;border-radius:6px;box-shadow:0 8px 26px rgba(0,0,0,.28);padding:12px 16px;max-width:620px;font:13px/1.45 system-ui,sans-serif;white-space:pre-wrap;color:#212529';d.textContent=m;document.body.appendChild(d);return d;}
try{DMCH.push({id:'V',nm:'Cadangan otomatis, project rusak ditolak, dan log galat',run:async()=>{
 if(!dmPfOk()){await dmCap('Cadangan & log galat','Menyiapkan pit final','Memakai pit final fiktif dari bab B — dibangun cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const S='V · Cadangan & log galat',cr0=UW.crest,nm0=BK.nama,db0=BK.db,last0=BK.last,gl0=GLG.L.length,al0=window.alert;
 try{BK.nama='pitstudio_cadangan_demo';BK.db=null;BK.last='';BK.demo=true;try{const L=await bkAll();await bkTx('readwrite',st=>{L.forEach(e=>st.delete(e.id));return null;});}catch(_){}
  dmWin();await dmCam([...DP(0,-40),300,1300,0.5],1200);
  await dmCap(S,'File → Cadangan otomatis','3 versi terakhir project: saat Simpan, sebelum membuka project lain, dan otomatis tiap 3 menit bila berubah.');
  await dmMenuAtas('File',/Cadangan otomatis/);await dW(600);
  await dmCap(S,'Cadangkan sekarang','Cadangan pertama: pit final apa adanya.');await dmClick('#bknow',{after:1200});
  await dmCap(S,'Project berubah','Warna crest diganti — keadaan baru dicadangkan lagi.');try{uwSet('crest','#2f9e44');uwRedraw();}catch(_){}await dW(900);await dmClick('#bknow',{after:1400});
  await dmShotL('V01_cadangan',S,'Daftar cadangan otomatis','Waktu, nama project, sebab (simpan / otomatis / sebelum membuka), ukuran. Pulihkan membuka cadangan lewat jalur Buka project biasa; ⇩ mengunduhnya sebagai .pit.json.');
  await dmCap(S,'Pulihkan cadangan lama','Keadaan sekarang ikut dicadangkan dulu, lalu cadangan lama dibuka.');{const b=document.querySelector('#bkls [data-bp="1"]');if(b){await dmClick(b,{noFire:true});const L=await bkAll();if(L[1])await bkPulih(L[1]);await dW(2500);try{bkIsi();}catch(_){}await dW(1500);}}
  await dmCap(S,'Project rusak ditolak','Berkas terpotong atau berisi titik tidak sah ditolak SEBELUM project yang terbuka dikosongkan.');
  window.alert=m=>{const t=dmToast(m);setTimeout(()=>t.remove(),5200);};
  await dmClick('#mbar .mbb[data-w=fw]',{after:500});await dmPoint('#pjo^');await dW(400);await dmLoad('pjo','project_rusak.pit.json','{"app":"pit-studio","v":1,"O":[500000,9100000,300],"topo":[{"nm":"t","L":[[[1,2,"x"],[null,5,6]]]}]}');await dW(5600);
  await dmCap(S,'Log galat','Galat yang terjadi dicatat dengan baris kode sumbernya; penanda merah muncul di pojok kiri bawah.');dmWin();
  setTimeout(()=>{throw new Error('contoh galat untuk demo (tidak berbahaya)');},0);await dW(1200);
  {const p=$('glpil');if(p){dmHi(['#glpil']);await dW(900);dmHiClear();await dmClick(p,{after:900});}else glOpen();}
  await dmShotL('V02_log_galat',S,'Bantuan → Log galat','Nomor baris sudah diterjemahkan ke berkas sumber (mis. a99_cadangan.js:…). Unduh berkas log untuk dilampirkan saat melaporkan masalah; di aplikasi desktop galat juga tertulis ke folder log.');
  await dmPoint('#glun');dmRip();await dW(1200);
  await dmCap('Selesai','Cadangan & log galat','Cadangan tersimpan di komputer ini (bukan di berkas project). Log galat: Bantuan → Log galat.');await dW(2200);
 }finally{window.alert=al0;document.querySelectorAll('.dmoToast').forEach(e=>e.remove());try{const L=await bkAll();await bkTx('readwrite',st=>{L.forEach(e=>st.delete(e.id));return null;});}catch(_){}
  BK.nama=nm0;BK.db=db0;BK.last=last0;BK.demo=false;GLG.L.length=Math.min(GLG.L.length,gl0);try{localStorage.setItem(GLG.key,JSON.stringify(GLG.L));}catch(_){}try{glTanda();}catch(_){}try{uwSet('crest',cr0||null);}catch(_){}try{winShow($('bkw'),false);winShow($('glw'),false);}catch(_){}dmWin();}}});}catch(e){console.warn('demo V',e);}
