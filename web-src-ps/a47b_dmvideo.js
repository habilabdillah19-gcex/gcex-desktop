/* a47b: demo untuk VIDEO per fitur (pemilik 8 Des 2026). Langkah yang riil: isian diketik huruf per huruf lewat dmIsi
   (kursor ke kolom → klik → ketik; daftar pilihan dibuka lalu dipilih; centang diklik), menu atas dibuka dengan kursor
   (dmMenuAtas), kamera mengitari hasil (dmOrbit). Caption ringkas satu baris bila DMO.ringkas (perekam video memasangnya). */
{const st=document.createElement('style');st.textContent=
 '#dmoBar.rk{bottom:20px;width:auto;max-width:calc(100vw - 60px);padding:7px 16px 8px;border-radius:20px;white-space:nowrap}'+
 '#dmoBar.rk .tx,#dmoBar.rk .ct,#dmoBar.rk .pg{display:none}#dmoBar.rk .sec{display:inline;font-size:12px;margin-right:10px}'+
 '#dmoBar.rk .ti{display:inline;font-size:15px;margin:0}'+
 '.dmoSel{position:fixed;z-index:2147483550;background:#fff;border:1px solid #868e96;border-radius:4px;box-shadow:0 4px 14px rgba(0,0,0,.25);font:13px system-ui,sans-serif;max-height:260px;overflow:hidden}'+
 '.dmoSel div{padding:3px 10px;white-space:nowrap}.dmoSel div.on{background:#1971c2;color:#fff}';document.head.appendChild(st);}
DMO.ringkas=!!window.__DMRINGKAS;
function dmRingkas(on){DMO.ringkas=!!on;const b=$('dmoBar');if(b)b.classList.toggle('rk',DMO.ringkas);}
/* caption ringkas: hanya "BAGIAN · judul"; waktu jeda mengikuti judul, bukan teks panjang yang disembunyikan */
{const _c=dmCap;dmCap=async function(sec,ti,tx){if(!DMO.ringkas)return _c.apply(this,arguments);const b=$('dmoBar');b.classList.add('rk');
  const r=await _c(sec,ti,'');$('dmoTx').textContent=tx||'';await dW(Math.min(1800,500+22*String(ti||'').length));return r;};}
/* isi satu kontrol seperti pengguna: id tanpa '#' */
async function dmIsi(id,v,o){const e=typeof id==='string'?$(id):id;if(!e)return;o=o||{};
 const vis=dmRect(e);if(!vis||e.disabled){dmSet(e.id,v);return;}
 if(e.type==='checkbox'||e.type==='radio'){if(e.checked===!!v&&e.type==='checkbox')return;await dmClick(e,{after:350});if(e.type==='checkbox'&&e.checked!==!!v){e.checked=!!v;e.dispatchEvent(new Event('change'));}return;}
 if(e.tagName==='SELECT'){if(String(e.value)===String(v)&&!o.paksa)return;await dmPoint(e);await dW(160);dmRip();
  /* daftar pilihan tiruan (select asli tidak bisa dibuka dari skrip): tampil di bawah kotak, sorot pindah ke pilihan */
  const r=dmRect(e),L=document.createElement('div');L.className='dmoSel';L.style.left=r.left+'px';L.style.top=(r.bottom+2)+'px';L.style.minWidth=r.width+'px';
  const op=[...e.options];L.innerHTML=op.map(x=>'<div'+(x.value===e.value?' class="on"':'')+'>'+esc(x.text)+'</div>').join('');document.body.appendChild(L);
  try{await dW(380);const k=op.findIndex(x=>x.value===String(v));if(k>=0){const it=L.children[k],ri=it.getBoundingClientRect();await dmMove(ri.left+Math.min(ri.width/2,60),ri.top+ri.height/2);L.querySelectorAll('.on').forEach(x=>x.classList.remove('on'));it.classList.add('on');await dW(260);dmRip();}}finally{L.remove();}
  e.value=v;e.dispatchEvent(new Event('input'));e.dispatchEvent(new Event('change'));await dW(380);return;}
 if(String(e.value)===String(v)&&!o.paksa){await dmPoint(e);await dW(220);return;}
 /* teks / angka: klik, pilih isi lama, ketik baru huruf per huruf (kotak angka diisi per awalan) */
 await dmPoint(e);dmRip();await dW(140);try{e.focus();e.select&&e.select();}catch(_){}await dW(200);
 const t=String(v);e.value='';e.dispatchEvent(new Event('input'));for(let i=1;i<=t.length;i++){e.value=t.slice(0,i);if(String(e.value)!==t.slice(0,i)&&e.type==='number'){/* awalan seperti "-" atau "1." */}e.dispatchEvent(new Event('input'));await dW(70+DMH.rnd()*55);}
 if(String(e.value)!==t)e.value=t;e.dispatchEvent(new Event('change'));try{e.blur();}catch(_){}await dW(300);}
async function dmIsiBanyak(pasang){for(const [k,v] of pasang)await dmIsi(k,v);}
/* menu atas: klik nama menu, lalu item yang teksnya cocok */
async function dmMenuAtas(nama,re){const m=[...document.querySelectorAll('.shmt')].find(b=>b.textContent.trim()===nama);if(!m)throw new Error('menu '+nama+' tidak ada');
 await dmClick(m,{after:500});const it=[...document.querySelectorAll('.shi')].find(x=>x.offsetParent&&(re instanceof RegExp?re.test(x.textContent):x.textContent.includes(re)));
 if(!it){try{shClose();}catch(_){}throw new Error('item menu '+re+' tidak ada');}await dmClick(it,{after:600});return it;}
/* kamera mengitari sasaran sekarang: sudut (derajat) dalam ms; condong kamera berubah halus (dTilt) */
async function dmOrbit(deg,ms,dTilt){const T0=CT.target.clone(),off=C.position.clone().sub(T0),r=off.length(),a0=Math.atan2(off.x,off.z),h0=Math.asin(Math.max(-1,Math.min(1,off.y/r)));
 const T=(ms||5000)/DMO.spd,dt=(dTilt||0);let t=0,l=performance.now();
 while(t<T){if(DMO.stop)throw DMO_STOP;if(DMO.skip){DMO.skip=false;throw DMO_SKIP;}const n=performance.now();if(!DMO.pause)t+=n-l;l=n;const k=Math.min(1,t/T),e=k<.5?2*k*k:1-Math.pow(-2*k+2,2)/2;
  const a=a0+deg*Math.PI/180*e,h=Math.max(0.12,Math.min(1.5,h0+dt*Math.sin(Math.PI*k)));C.position.set(T0.x+r*Math.cos(h)*Math.sin(a),T0.y+r*Math.sin(h),T0.z+r*Math.cos(h)*Math.cos(a));C.lookAt(T0);CT.update();
  await new Promise(q=>requestAnimationFrame(q));}}
/* sorotan hasil: dekati sasaran lalu kitari (overview) */
async function dmSorot(f,deg,ms){await dmCam(f,1500);await dmOrbit(deg===undefined?70:deg,ms||5200,0.18);}
try{window.__PS3.demo.ringkas=dmRingkas;}catch(_){}

/* gerak kamera "overview" di mode video: saat caption BERIKUTNYA akan tampil, bila langkah sebelumnya ada di tabel ini,
   kamera mengitari hasil lebih dulu (hasil sudah selesai dihitung). [derajat, ms] */
const DMORB={'Topografi termuat':[50,4500],'Hasil trim & ekspor':[40,4000],'Pit final terbentuk':[75,6000],'Tampilan 3D':[60,5000],
 'Staging tahap 1':[60,5000],'Permukaan jalan':[60,5000],'Hasil':[60,5200],'Push back di dalam poligon':[50,4500],'Sump di lantai':[40,4000],
 'Sapuan dorong dinding':[40,4000],'Trim dengan poligon':[40,4000],'Pit dua lantai, tiga mulut jalan':[75,6000],'Jalan penghubung dua lantai':[50,4500],
 'Jalur gali pertama (strip utara)':[40,4000],'Desain dari face position':[60,5000],'Lihat tiap elevasi di 3D':[50,4500],'Blok berwarna di 3D':[60,5000],
 'Lihat bench di bawahnya':[40,4000],'Hasil rencana & lini waktu':[50,4500],'Warna & hillshade topografi':[60,5000],'Tampilan → Block model 3D':[60,5000],
 'Legenda di pojok 3D':[40,4000],'Pilih string di 3D':[40,4000],'3 · Topografi aktual − desain pit':[50,4500],'4 · Drape ke permukaan 3D':[70,6000],
 '1 · Klik kotak warna di panel Lapisan':[50,4500],'File → Ortofoto':[60,5000],'Shading dan relief tetap ada':[50,4500]};
{const _c=dmCap;dmCap=async function(sec,ti,tx){if(DMO.ringkas&&DMO.on){const o=DMORB[DMO.tiLalu];if(o&&ti!==DMO.tiLalu){
   const off=C.position.clone().sub(CT.target),h0=Math.asin(Math.max(-1,Math.min(1,off.y/off.length())));await dmOrbit(o[0],o[1],h0>1.2?-0.45:0.15);}}
  DMO.tiLalu=ti;return _c.apply(this,arguments);};}
/* status untuk perekam: bagian caption ikut dilaporkan (memotong video perkenalan dari bab A) */
try{const _st=window.__PS3.demo.st;window.__PS3.demo.st=()=>Object.assign(_st(),{sec:$('dmoSec').textContent});}catch(_){}
/* perkenalan menu (awal bab A): buka tiap menu atas sebentar, lalu tunjuk bagian layar */
async function dmPerkenalan(){const S='A · Perkenalan';
 await dmCap(S,'Pit Studio','Aplikasi desain pit offline: menu atas, bilah alat, peta 3D, panel Lapisan, dan Properti.');dmWin();await dmCam([DCX,DCY,300,1300,0.55],1200);
 const isi={File:'Project, impor, ortofoto, ekspor, Layout peta',Tampilan:'Arah pandang, sayatan, warna topografi, block model 3D',Desain:'Pit final, staging, jalan, Rainbow Contour, catchment',
  Edit:'Edit manual & otomatis: geser titik, push back, trim',Jadwal:'Pit Schedule, blok tambang, jadwal otomatis',Laporan:'Volume, cadangan, laporan block model',Bantuan:'Demo, panduan, bahasa, log galat'};
 for(const[m,t]of Object.entries(isi)){const b=[...document.querySelectorAll('.shmt')].find(x=>x.textContent.trim()===m);if(!b)continue;
  await dmCap(S,'Menu '+m,t);await dmClick(b,{after:200});const it=[...document.querySelectorAll('.shi')].filter(x=>x.offsetParent).slice(0,4);
  for(const x of it){await dmPoint(x,520);await dW(140);}await dW(500);try{shClose();}catch(_){}await dW(250);}
 const tunjuk=[['#ptb','Bilah alat','Alat cepat: pilih, ukur, sayat, pandangan plan / oblik, zoom.'],['#lay','Panel Lapisan','Tampil / sembunyikan lapisan; kotak warna mengganti warna garis.'],
  ['#cv','Peta 3D','Seret = putar, klik kanan = geser, roda = zoom.'],['#mbdemo','Demo','Bantuan → Demo memutar semua bab; tiap fitur punya video sendiri.']];
 for(const[sel,ti,tx]of tunjuk){if(!dmRect(dmEl(sel)))continue;await dmCap(S,ti,tx);dmHi([sel]);await dmPoint(sel);await dW(900);dmHiClear();}
 if(dmRect(dmEl('#cv'))){await dmCap(S,'Kamera 3D','Putar, dekati, dan lihat dari samping.');await dmOrbit(80,5200,-0.35);}}

/* MINE PLAN (pemilik 8 Des 2026): akses = ujung jalan angkut di timur laut area latihan. Kolom blok terdekat akses jadi
   awal drop cut; kolom berikut di strip yang sama (menjauhi akses) turun satu bench lebih dalam → tangga jalan masuk. */
function dmAkses(pt){const R=MB.R,Gd=SCH.grid;if(!R||!Gd)return null;pt=pt||HXD(600800,9200885);
 const cen=o=>schCorner(Gd,(o.i0+o.i1+1)/2,(o.j0+o.j1+1)/2),d2=o=>{const c=cen(o);return Math.hypot(c[0]-pt[0],c[1]-pt[1]);};
 const ada=(s,b)=>R.L.some(o=>o.s===s&&o.b===b),o0=R.L.slice().sort((x,y)=>d2(x)-d2(y))[0];
 const ar=ada(o0.s,o0.b+1)&&(!ada(o0.s,o0.b-1)||d2(R.L.find(o=>o.s===o0.s&&o.b===o0.b+1))>d2(o0))?1:-1;
 const s1=ada(o0.s+1,o0.b)?o0.s+1:o0.s-1;return {s:o0.s,b:o0.b,ar,s1,cen};}
/* tombol Demo: semua bab (dulu daftar dibuat sebelum bab N–V terdaftar → tombolnya tidak ada) + Perkenalan menu */
function dmoPerkenalan(){if(DMO.on)return;const c={id:'0',nm:'Perkenalan menu',run:async()=>{await dmTopo();await dmPerkenalan();}};DMCH.push(c);
 const r=dmoPlay(DMCH.length-1,DMCH.length);Promise.resolve(r).finally(()=>{const i=DMCH.indexOf(c);if(i>=0)DMCH.splice(i,1);});}
function dmListe(){const w=$('dmoList');if(!w)return;w.innerHTML='<div class="fl"><button class="sm" data-dmo="intro">&#9654; Menu</button><span>&nbsp;Perkenalan menu: menu atas, panel, kamera 3D</span></div>'+
 DMCH.map((c,i)=>'<div class="fl"><button class="sm" data-dmo="'+i+'">&#9654; '+c.id+'</button><span>&nbsp;'+esc(c.nm)+'</span></div>').join('');
 w.querySelectorAll('[data-dmo]').forEach(b=>b.onclick=()=>b.dataset.dmo==='intro'?dmoPerkenalan():dmoPlay(+b.dataset.dmo,+b.dataset.dmo+1));}
setTimeout(dmListe,0);/* sesudah semua modul (bab N–V) terdaftar */
try{window.__PS3.demo.daftar=()=>DMCH.map(c=>c.id);}catch(_){}
