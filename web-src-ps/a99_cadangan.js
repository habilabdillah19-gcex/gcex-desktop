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
function bkDb(){return BK.db||(BK.db=new Promise((ok,no)=>{try{const r=indexedDB.open('pitstudio_cadangan',1);r.onupgradeneeded=()=>{r.result.createObjectStore('cadangan',{keyPath:'id',autoIncrement:true});};r.onsuccess=()=>ok(r.result);r.onerror=()=>no(r.error);}catch(e){no(e);}}));}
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
async function bkAuto(why){try{if(bkKosong()||(typeof DMO!=='undefined'&&DMO.on))return false;return await bkPut(bkSnap(),why||'otomatis');}catch(e){console.warn('[Pit Studio] cadangan otomatis gagal:',e);return false;}}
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
