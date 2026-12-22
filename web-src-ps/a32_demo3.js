/* a32: Demo bab J — Pit Schedule: jalur gali per fleet (bench-by-bench), sump pojok utara, hauling DT (simulasi 19 Nov 2026).
   Memakai topografi & pit dua lantai FIKTIF dari bab I (dijalankan cepat bila belum ada). */
/* 30 Nov 2026 (pemilik): bab J–P berpatokan pada pit final bab B, bukan pit segi enam bab I (bab I hanya contoh desain). Koordinat lama di sekitar lantai A pit segi enam dipetakan kaku ke sumbu lokal pit final; RL kamera digeser HXZ. */
const HXD=(x,y)=>DP(x-600680,y-9200800-60),HXZ=72,dmPfOk=()=>{try{return !!RES&&!!RES.__pf&&TP.some(t=>/topo_latihan\.str/.test(t.nm));}catch(_){return false;}};
async function dmPitFinal(){try{pjReset();$('pjn').textContent='Pit final latihan';}catch(_){}/* sisa bab I: jalan penghubung dua lantai & 'jalan tiap area berdiri sendiri' */try{LNK.on=false;LNK.a=null;LNK.b=null;LNK.rc=null;const e=$('lnkon');if(e)e.checked=false;}catch(_){}dmSet('rsolo',false);window.__NOJOIN=0;dmTopoReset();await dmTopo();await dmFinalDesign();if(RES)RES.__pf=1;}
DMCH.push({id:'J',nm:'Pit Schedule — jadwal per fleet, grade × tonnage, desain face position',run:async()=>{
 const ok=()=>{try{return !!RES&&dmPfOk();}catch(_){return false;}};
 if(!ok()){await dmCap('J · Pit Schedule','Menyiapkan pit final','Bab J memakai topografi & pit final dari bab B — dibangun cepat lebih dulu.');const sp=DMO.spd,cp=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp;dmShot=sh;}}
 const tz=p=>{const z=topoZ(p[0],p[1]);return [p[0],p[1],isFinite(z)?z:250];};
 const BND=[HXD(600560,9200720),HXD(600800,9200720),HXD(600800,9200880),HXD(600560,9200880)].map(tz),L1=[HXD(600565,9200868),HXD(600795,9200868)].map(tz),SU=[HXD(600585,9200842),HXD(600640,9200842)].map(tz),HR=[HXD(600800,9200885),HXD(600820,9201000),HXD(600900,9201150),HXD(600950,9201250)].map(tz);
 const lay=(re,on)=>{for(const l of document.querySelectorAll('#lay input[type=checkbox]'))if(re.test(l.parentElement.innerText)&&l.checked!==on)l.click();};
 dmWin();try{$('sayw').style.display='none';}catch(_){}schReset();lay(/Permukaan pit|Label RL|Garis potong/,false);
 await dmCap('J · Pit Schedule','Menu Pit Schedule','Simulasi penjadwalan gali seperti Minex: area dibagi blok tambang, jalur gali per fleet, kapasitas alat (unit, jam, PA, UA), lapis demi lapis.');
 await dmCam([...HXD(600680,9200800),240+HXZ,520,0.8],1400);await dmClick('#mbsch');{const w=$('schw');w.style.left='12px';w.style.top='78px';}await dW(400);
 await dmCap('J · 1 Blok tambang','Bench 10 × strip 20 × blok 40 m','Cukup isi ukuran blok tambang. Kotak hitung di dalamnya (5 × 5 m, lapis 2,5 m) dibuat otomatis oleh sistem dan pas ke batas fase.');await dmIsi('mbbh','10',{paksa:true});await dmIsi('mbsw','20',{paksa:true});await dmIsi('mbbl','40',{paksa:true});
 await dmCap('J · 2 Batas fase','Poligon batas fase','Poligon hanya membatasi — kotak hitung di luar batas tidak pernah digali. Penggalian dilakukan lewat tarik jalur gali.');
 await dmCam([...HXD(600680,9200800),240+HXZ,420,0],1200);await dmClick('#schap',{noFire:true});await dmDraw(BND,true,250);schPh().bnd=BND.map(q=>q.slice());dmDrawClear();schTasks();schDrawStatic();await dW(500);
 /* MINE PLAN (pemilik 8 Des 2026): bukan jalur "turun n flitch dari permukaan" (lantai mengikuti topografi), tetapi
    KLIK BLOK TAMBANG — tiap blok membawa lantai bench-nya sendiri (mbz) sehingga galian rata per bench. Urutan blok:
    (1) drop cut / ramp dari ujung jalan angkut (timur laut): kolom blok berurutan, tiap kolom turun satu bench lebih dalam
    → tangga yang membentuk jalan masuk; (2) pelebaran bench dari atas ke bawah, menjauh dari kaki ramp. */
 await dmCap('J · 3 Blok tambang','Hitung blok tambang','Batas fase dipotong menjadi blok bench 10 m × strip 20 m × 40 m; tiap blok punya lantai RL bench-nya sendiri.');
 try{caraOpen();}catch(_){}await dW(500);await mbCalc(true);for(let q=0;q<40&&!MB.R;q++)await dRaw(250);try{$('mbw').style.display='none';}catch(_){}
 const R=MB.R,Gd=SCH.grid,cen=o=>schCorner(Gd,(o.i0+o.i1+1)/2,(o.j0+o.j1+1)/2),kz=o=>o.k*R.bhE,ks=[...new Set(R.L.map(o=>o.k))].sort((x,y)=>y-x);
 const kol=new Map();for(const o of R.L){const kk=o.s+'|'+o.b;(kol.get(kk)||kol.set(kk,[]).get(kk)).push(o);}for(const c of kol.values())c.sort((x,y)=>y.k-x.k);
 /* kolom drop cut: mulai dari kolom terdekat ujung jalan angkut, maju sepanjang strip itu menjauhi jalan */
 const d2=(o,p)=>{const c=cen(o);return Math.hypot(c[0]-p[0],c[1]-p[1]);},o0=R.L.slice().sort((x,y)=>d2(x,HR[0])-d2(y,HR[0]))[0];
 const arah=[...kol.keys()].some(kk=>kk===o0.s+'|'+(o0.b+1))&&(()=>{const q=kol.get(o0.s+'|'+(o0.b+1));return q&&d2(q[0],HR[0])>d2(o0,HR[0]);})()?1:-1;
 const urut=[],sudah=new Set(),masuk=o=>{if(!sudah.has(o.key)){sudah.add(o.key);urut.push(o);}};
 /* 0.1.43 (mine planner): tidak menggali parit tangga sampai dasar dulu — tiap bench: drop cut di kolom ramp bench itu, lalu bench dilebarkan penuh, baru turun */
 const rampK=new Map();ks.forEach((k,st)=>{const c=kol.get(o0.s+'|'+(o0.b+arah*st));const o=c&&c.find(q=>q.k===k);if(o)rampK.set(k,o);});
 /* pelebaran: bench demi bench dari atas; tiap bench menyebar (BFS) dari blok bench itu yang sudah terbuka (kaki ramp) */
 for(const k of ks){const B=R.L.filter(o=>o.k===k);const M=new Map(B.map(o=>[o.s+'|'+o.b,o]));let Q=rampK.has(k)?[rampK.get(k)]:B.filter(o=>sudah.has(o.key));if(!Q.length)Q=[B.slice().sort((x,y)=>d2(x,HR[0])-d2(y,HR[0]))[0]];
  const lihat=new Set(Q.map(o=>o.key));Q=Q.slice();while(Q.length){const o=Q.shift();masuk(o);for(const [ds,db] of [[0,1],[0,-1],[1,0],[-1,0]]){const q=M.get((o.s+ds)+'|'+(o.b+db));if(q&&!lihat.has(q.key)){lihat.add(q.key);Q.push(q);}}}
  for(const o of B)masuk(o);}
 try{window.__PS3._urutJ=urut.map(o=>o.k);}catch(_){}
 await dmCap('J · 4 Ramp / drop cut','Klik blok: mulai dari ujung jalan angkut','Mode "Klik blok": urutan klik = urutan gali. Blok pertama di ujung jalan angkut (timur laut) = drop cut. Bench itu dilebarkan dulu; bench berikutnya dibuka satu blok lebih jauh di strip yang sama — ramp turun bertahap, bukan sumur.');
 await dmCam([...HXD(600700,9200800),245+HXZ,430,0.55],1400);try{mbPick(true);}catch(_){}await dW(300);
 let nTampil=0;
 for(const o of urut){const c=cen(o),z=kz(o)+2;if(nTampil<10){const sp=dmScr(c[0],c[1],z);await dmMove(sp[0],sp[1]);await dW(160);dmRip();nTampil++;}mbSchedAdd(o);if(nTampil<=10)await dW(260);
  if(nTampil===10){nTampil++;await dmCap('J · 5 Bench demi bench','Pelebaran dari atas ke bawah','Sisa blok diklik dengan pola yang sama: bench teratas selesai dulu, menyebar dari kaki ramp; baru bench di bawahnya. Lantai tiap blok = RL bench → teras rata.');}}
 try{mbPick(false);}catch(_){}schTasks();schDrawStatic();await dW(600);
 /* hasil dilihat dari permukaan galian, bukan kotak blok: warna blok dimatikan (bisa dinyalakan lagi di jendela Blok tambang) */try{MB.col='off';MB.userCol=true;mbDraw();}catch(_){}
 await dmCap('J · 6 Fleet A1','Alat & ketersediaan','2× Excavator kelas 200 t; jam jadwal 11 jam/shift, PA 90 %, UA 80 % → ±11.700 BCM/shift. Isian fleet berlaku untuk semua blok di antreannya.');
 {const e=document.querySelector('#sched [data-k=alat]');if(e)await dmIsi(e,'ex200',{paksa:true});}{const e=document.querySelector('#sched [data-k=nu]');if(e)await dmIsi(e,'2',{paksa:true});}await dmPoint('#sched [data-k=pa]');await dW(300);await dmPoint('#sched [data-k=ua]');await dW(500);
 await dmCap('J · 6 Fleet A1','Hauling: DT 90 t + jalur angkut','Pilih alat angkut, lalu gambar jalur angkut ke dump. Kebutuhan DT dihitung ulang tiap jam dari jarak & posisi gali.');
 {const e=document.querySelector('#sched [data-k=hk]');if(e)await dmIsi(e,'r90',{paksa:true});}
 await dmCam([...HXD(600800,9201000),250+HXZ,620,0.5],1200);await dmClick('#sched [data-a=hr]',{noFire:true});await dmDraw(HR,false,250);dmDrawClear();for(const t of SCH.tasks)if(t.type==='line'&&(t.grp||'A1')==='A1')t.hr=HR.map(q=>q.slice());schTasks();schDrawStatic();await dW(400);
 await dmCap('J · 7 Pratinjau','Urutan blok','Sebelum dijalankan: jejak blok yang diklik tampil di 3D — tangga ramp dari timur laut, lalu bench melebar.');await dmCam([...HXD(600680,9200800),240+HXZ,380,0.75],1400);await dW(1200);
 await dmCap('J · 8 Jalankan','Simulasi per jam','Tiap jam: alat menggali blok sesuai kapasitas sampai lantai bench blok itu; lereng antar-blok 60° dijaga.');
 await dmClick('#schrun');await dW(800);
 await dmCap('J · 9 Hasil','Putar per shift','Slider & Putar: ramp turun dari ujung jalan angkut, lalu tiap bench melebar dengan lantai rata (kontur teras + label RL). Excavator & DT ikut bergerak.');
 await dmIsi('schun','s');await dmIsi('schspd','8');schSet(-1);await dmCam([...HXD(600680,9200800),232+HXZ,340,0.8],1200);await dmClick('#schpl');
 for(let i=0;i<14&&SCH.play;i++)await dRaw(500);await dmCam([...HXD(600640,9200830),232+HXZ,260,0.9],1600);for(let i=0;i<20&&SCH.play;i++)await dRaw(500);schStop();schSet(SCH.bd.length-1);
 await dmCap('J · 9 Hasil','Periode per bench','Periode bisa per jam, shift, hari, minggu, bulan, flitch, atau bench — tabel volume & CSV ikut periode itu.');{const e=$('schun');await dmPoint(e);e.value='b';e.dispatchEvent(new Event('change'));}await dW(500);
 {const d=$('schtb').closest('details');if(d){d.open=true;}}await dmPoint('#schtb');await dW(1600);{const d=$('schtb').closest('details');if(d)d.open=false;}
 await dmCap('J · 10 Hauling','DT di jalur angkut','DT muat di excavator → angkut → dump (bak terangkat) → kembali. Kebutuhan DT tiap fleet tampil di ringkasan.');await dmCam([...HXD(600760,9200990),245+HXZ,520,0.7],1600);await dW(3500);
 if(window.__DMJK)return;
 await dmCap('J · 11 Sayatan','Penampang bench','Sayatan N–S: topografi (hijau), pit final (biru), permukaan jadwal (jingga) — lantai bench rata bertingkat tiap 10 m.');
 await dmCam([...HXD(600640,9200800),232+HXZ,330,0.85],1200);try{window.__PS3.say.set(HXD(600610,9200715),HXD(600610,9200885));}catch(_){}await dW(3500);try{$('sayw').style.display='none';sayLine3D();}catch(_){}
 await dmCap('J · 12 Grade × Tonnage','Block model .mdl','Muat block model Surpac (.mdl): hanya blok di area jadwal yang dibaca. Cara Surpac — blok dihitung saat permukaan gali melewati titik pusatnya. Data demo fiktif.');
 gtMount();{const d=$('gtbox');d.open=true;const b=$('schbd');b.scrollTop=b.scrollHeight;}await dmPoint('#gtld');dmRip();await gtLoad(dmMdlUrat());for(let i=0;i<120&&(GT.busy||!GT.res);i++)await dRaw(250);{const b=$('schbd');b.scrollTop=b.scrollHeight;}await dW(1200);
 await dmCap('J · 12 Grade × Tonnage','Laporan per periode','Per bench (atau jam / shift / hari …): ton @ g/t tiap kelas kadar, waste, SR, logam — kelas & tujuan memakai preset GC-Ex Block Model. Bisa dirinci per fleet, ekspor CSV.');await dmPoint('#gttb');await dW(1800);
 {const e=$('gtfl');await dmPoint(e);e.checked=true;e.dispatchEvent(new Event('change'));}for(let i=0;i<40&&GT.busy;i++)await dRaw(250);await dW(1600);{const e=$('gtfl');e.checked=false;e.dispatchEvent(new Event('change'));}
 await dmCap('J · 12 Grade × Tonnage','Warna kelas material','Permukaan galian diwarnai menurut kelas blok yang tergali: merah = HG, hijau = LG, cokelat = waste.');{const e=$('schcm');e.value='kls';e.dispatchEvent(new Event('change'));}schSet(SCH.bd.length-1);await dmCam([...HXD(600680,9200800),232+HXZ,330,0.85],1400);await dW(2600);{const e=$('schcm');e.value='rl';e.dispatchEvent(new Event('change'));}$('gtbox').open=false;
 await dmCap('J · 13 Desain','Desain dari face position','Dari permukaan akhir fase, sistem mencoba beberapa simulasi (batas digeser, lantai, pola jalan) dan merekomendasikan desain yang volumenya paling dekat dengan jadwal.');
 {const b=$('schbd');b.scrollTop=b.scrollHeight;}await dmClick('#schfd');for(let i=0;i<480&&SCHFD.busy;i++)await dRaw(250);{const b=$('schbd');b.scrollTop=b.scrollHeight;}await dmPoint('#schfdr');await dW(3000);
 await dmCap('J · 14 Fase','Kunci & lanjut fase','Setelah satu fase selesai, permukaan akhirnya menjadi topografi awal fase berikut — nomor shift & tanggal bersambung.');await dmPoint('#schph [data-a=nx]');await dW(1500);
 lay(/Permukaan pit|Label RL|Garis potong/,true);
 await dmCap('Selesai','Demo selesai','Semua desain di demo ini memenuhi empat tolok ukur kerapian; Pit Schedule mensimulasikan penggalian per fleet. Tekan Stop untuk mengembalikan pengaturan.');await dW(2500);}});
/* Bab K — TUTORIAL khusus Pit Schedule → Grade × Tonnage.
   Kasus 1: satu area diturunkan per selang elevasi (G × T × SR tiap penurunan). Kasus 2: jalur gali per fleet (bab J 1–9) + laporan rinci. */
DMCH.push({id:'K',nm:'Tutorial: Pit Schedule → Grade × Tonnage × SR (turun per bench, per fleet, cut-off)',run:async()=>{
 const ok=()=>{try{return !!RES&&dmPfOk();}catch(_){return false;}};
 if(!ok()){await dmCap('Tutorial','Menyiapkan pit latihan','Memakai topografi & pit final fiktif dari bab B — dijalankan cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const tz=p=>{const z=topoZ(p[0],p[1]);return [p[0],p[1],isFinite(z)?z:250];},BND=[HXD(600560,9200720),HXD(600800,9200720),HXD(600800,9200880),HXD(600560,9200880)].map(tz);
 const lay=(re,on)=>{for(const l of document.querySelectorAll('#lay input[type=checkbox]'))if(re.test(l.parentElement.innerText)&&l.checked!==on)l.click();};
 const wt=async n=>{for(let i=0;i<(n||160)&&(GT.busy||!GT.res);i++)await dRaw(250);},sb=()=>{const b=$('schbd');b.scrollTop=b.scrollHeight;},bigPos=()=>{const w=$('gtrw');w.style.left='590px';w.style.top='74px';w.style.width='838px';gtBigDraw();};
 const sum=()=>{const A=gtAgg({out:GT.res.out,B:gtBand(),np:GT.res.F.sim.np,TS:GT.res.F.sim.TS,fl:false}),K=A.K;let o=0,m=0;for(let k=0;k<K;k++){o+=A.tot.t[k];m+=A.tot.gt[k];}return {o,g:o>0?m/o:0,w:A.tot.t[K]};};
 const bars=async ms=>{const n=SCH.bd.length;for(let i=0;i<n;i++){const r=document.querySelector('#gtrg rect.b[data-i="'+i+'"]');if(!r)continue;await dmPoint(r,450);dmRip();schStop();schSet(i);await dW(ms);}};
 const S1='Kasus 1 · Turun per bench',S2='Kasus 2 · Jalur gali per fleet';
 /* tutorial: beri waktu baca tiap keterangan (± 35 ms per huruf) */
 const cap0=dmCap;dmCap=async(x,y,z)=>{await cap0(x,y,z);};try{
 /* ---------- Kasus 1 ---------- */
 dmWin();try{$('sayw').style.display='none';}catch(_){}try{gtBig(false);gtOpen(false);}catch(_){}schReset();lay(/Permukaan pit|Label RL|Garis potong/,false);
 await dmCap(S1,'Kasusnya','Mine plan diminta menjadwalkan satu area: setiap penurunan elevasi menghasilkan berapa ton, kadar dan stripping ratio? Buka menu Pit Schedule.');
 await dmCam([...HXD(600680,9200800),240+HXZ,520,0.8],1400);await dmClick('#mbsch');{const w=$('schw');w.style.left='12px';w.style.top='78px';}await dW(900);
 await dmCap(S1+' 1','Batas fase = area yang dijadwalkan','Gambar poligon area di 3D; di luar poligon tidak pernah digali. Blok tambang (bench × strip × blok) langsung dibuat otomatis.');
 await dmCam([...HXD(600680,9200800),240+HXZ,420,0],1200);await dmClick('#schap',{noFire:true});await dmDraw(BND,true,250);schPh().bnd=BND.map(q=>q.slice());dmDrawClear();schTasks();schDrawStatic();await dW(700);
 await dmCap(S1+' 2','Muat block model (.mdl)','Menu Impor → Block model. File Surpac dibaca seperti di GC-Ex; hanya blok di bawah topografi dan di area kerja yang dimuat. Kelas: LG 0,4–1 g/t, HG ≥ 1 g/t, sisanya waste. Data demo fiktif.');
 gtMount();gtOpen(true);{const w=$('bmw');w.style.left='590px';w.style.right='auto';w.style.top='78px';}await dW(500);await dmPoint('#gtld');dmRip();await gtLoad(dmMdlUrat());await dW(1000);await dmPoint('#gttp');await dW(1000);$('gtkd').open=true;await dW(300);await dmPoint('#gtrl');await dW(2200);gtOpen(false);
 await dmCap(S1+' 3','Turun per bench 10 m','Tinggi bench di Blok tambang = selang penurunan. Tekan Turun per bench: seluruh area digali lapis demi lapis sampai lantai desain (lereng antar-blok dijaga), lalu dilaporkan per 10 m.');
 await dmCam([...HXD(600680,9200800),236+HXZ,360,0.85],1200);await dmType('#mbbh',10);dmSet('mbbh',10);await dmPoint('#schego');dmRip();await schElev();await wt();bigPos();await dW(1200);
 await dmCap(S1+' 4','Tiap penurunan: ton, kadar, SR','Satu baris = satu penurunan elevasi: ton @ g/t tiap kelas, waste, SR, logam. Kolom kanan = kumulatif (Σ ore, Σ kadar, Σ SR) dan kapan selang itu selesai menurut kapasitas alat.');
 await dmPoint('#gtrc');await dW(2600);await dmPoint('#gtrg');await dW(3000);await dmPoint('#gtrt');await dW(4500);
 await dmCap(S1+' 5','Lihat tiap elevasi di 3D','Klik batang / baris: permukaan area pada akhir penurunan itu. Warna = kelas material yang tergali (merah HG, hijau LG, cokelat waste) — seperti tampilan blok berwarna di Minex.');
 gtBigMin(true);{const w=$('gtrw');w.style.left='832px';w.style.top='74px';}await dmCam([...HXD(600770,9200800),236+HXZ,300,0.85],1300);await bars(2300);gtBigMin(false);bigPos();
 await dmCap(S1+' 6','Ubah bench: 5 m','Ganti tinggi bench lalu tekan lagi. Dengan 5 m terlihat lebih rinci di elevasi mana ore mulai muncul dan SR turun.');
 await dmType('#mbbh',5);dmSet('mbbh',5);await dmPoint('#schego');dmRip();GT.res=null;await schElev();await wt();bigPos();await dW(900);await dmPoint('#gtrg');await dW(2600);await dmPoint('#gtrt');await dW(3600);
 await dmCap(S1+' 7','Waktu mengikuti alat','Kolom "selesai" dihitung dari alat area ini (unit, jam, PA, UA). Ubah alat atau jumlah unit di kartu area → jadwal & laporan dihitung ulang. Tombol CSV mengekspor tabelnya.');
 await dmPoint('#schtl');await dW(2600);await dmPoint('#gtrcsv');await dW(1800);gtBig(false);dmSet('mbbh',10);
 /* ---------- Kasus 2: bab J langkah 1–9 ---------- */
 await dmCap(S2,'Bila urutan gali ditentukan per alat','Kasus kedua: arah & urutan gali ditentukan sendiri — tarik jalur gali untuk tiap fleet. Laporan yang sama lalu bisa dirinci per periode dan per fleet.');await dW(2600);
 {const e=$('schcm');e.value='rl';e.dispatchEvent(new Event('change'));}
 try{$('schbd').scrollTop=0;$('schw').style.width='';$('gtbox').open=false;schOpen(false);}catch(_){}
 window.__DMAUTOP=1;const J=DMCH.find(c=>c.id==='J'),cp=dmCap;window.__DMJK=1;dmCap=async(a,b,c)=>cp(String(a).replace(/^J · Pit Schedule$/,S2).replace(/^J · \d+ ?/,S2+' · '),b,c);
 try{await J.run();}finally{window.__DMJK=0;dmCap=cp;window.__DMAUTOP=0;}
 try{$('sayw').style.display='none';}catch(_){}
 await dmCap(S2+' · Laporan','Laporan & grafik per periode','Block model sudah dimuat, jadi laporan langsung dihitung setiap kali jadwal dijalankan. Buka "Laporan & grafik".');
 gtMount();{const d=$('gtbox');d.open=true;sb();}await wt();sb();await dmPoint('#gtsum');await dW(1800);await dmClick('#gtbigb');bigPos();await dW(600);await dmPoint('#gtrg');await dW(2800);
 await dmCap(S2+' · Laporan','Ganti periode','Per shift, per hari, per bench … tabel, grafik dan CSV ikut berubah — terlihat kapan ore mulai keluar.');
 for(const u of ['s','d','b']){const e=$('gtru2');await dmPoint(e);dmRip();e.value=u;e.dispatchEvent(new Event('change'));await dW(u==='b'?1800:3000);}
 await dmCap(S2+' · Laporan','Rincian per fleet','Centang "per fleet": tiap periode dipecah menurut fleet yang menggali blok itu — fleet mana membawa ore, mana mengupas waste.');
 {const e=$('gtrf');await dmPoint(e);dmRip();e.checked=true;e.dispatchEvent(new Event('change'));}await dW(600);await dmPoint('#gtrt');await dW(4200);{const e=$('gtrf');e.checked=false;e.dispatchEvent(new Event('change'));}
 await dmCap(S2+' · Jejak','Jejak jalur: tampil atau mati','Tiap jalur punya ikon mata di daftar Jalur gali; ada juga "tampil semua / sembunyikan semua / hanya terakhir" dan pilihan jejak semua fleet, fleet aktif, atau mati.');
 gtBig(false);{const e=$('schcm');e.value='rl';e.dispatchEvent(new Event('change'));}schSet(SCH.bd.length-1);await dmCam([...HXD(600680,9200800),236+HXZ,330,0.5],1200);
 SCH.sel='g:A1';SCH.jOpen=true;schTasks();schEdit();{const b=$('schbd');const j=$('schjl');if(j)b.scrollTop=Math.max(0,j.offsetTop-80);}await dW(900);
 for(const m of ['0','2','1']){const b=document.querySelector('#schjl [data-lva="'+m+'"]');if(b){await dmPoint(b);dmRip();b.click();{const bb=$('schbd'),j=$('schjl');if(j)bb.scrollTop=Math.max(0,j.offsetTop-80);}await dW(1900);}}
 {const b=document.querySelector('#schjl [data-lv]');if(b){await dmPoint(b);dmRip();b.click();await dW(1700);const b2=document.querySelector('#schjl [data-lv]');if(b2)b2.click();}}
 {const e=$('schtr');await dmPoint(e);dmRip();e.value='off';e.dispatchEvent(new Event('change'));await dW(1700);e.value='all';e.dispatchEvent(new Event('change'));await dW(900);}SCH.jOpen=false;schEdit();
 const s0=sum();await dmCap(S2+' · Cut-off','Uji cut-off','Cut-off LG 0,4 g/t: ore '+schF(s0.o)+' t @ '+s0.g.toFixed(2)+' g/t. Naikkan batas bawah LG ke 0,6 g/t — laporan langsung dihitung ulang.');
 gtBig(true);bigPos();gtOpen(true);{const w=$('bmw');w.style.left='60px';w.style.right='auto';w.style.top='120px';w.style.zIndex=58;}$('gtkd').open=true;await dW(500);await dmType('#gtrl input[data-k=lo][data-i="0"]',0.6);{const e=document.querySelector('#gtrl input[data-k=lo][data-i="0"]');e.value=0.6;e.dispatchEvent(new Event('change'));}await dRaw(300);await wt(80);gtOpen(false);
 const s1=sum();await dmCap(S2+' · Cut-off','Hasil cut-off 0,6 g/t','Ore turun menjadi '+schF(s1.o)+' t, kadar naik ke '+s1.g.toFixed(2)+' g/t; '+schF(s0.o-s1.o)+' t pindah ke waste. Setelah dicoba, dikembalikan ke 0,4 g/t.');
 await dmPoint('#gtrc');await dW(4200);GT.rules[0].lo=0.4;gtRules();await gtRun().catch(()=>{});await wt(80);
 const s2=sum();GT.rule='prop';try{$('gtru').value='prop';}catch(_){}await gtRun().catch(()=>{});await wt(80);const s3=sum();
 await dmCap(S2+' · Aturan blok','Cara Surpac vs proporsional','Pusat blok (cara Surpac): '+schF(s2.o)+' t @ '+s2.g.toFixed(2)+' g/t · proporsional: '+schF(s3.o)+' t @ '+s3.g.toFixed(2)+' g/t. Laporan resmi memakai cara Surpac agar cocok dengan GC-Ex.');
 await dmPoint('#gtrc');await dW(4500);GT.rule='pusat';try{$('gtru').value='pusat';}catch(_){}await gtRun().catch(()=>{});await wt(80);
 await dmCap(S2+' · Desain','Bandingkan dengan desain','Laporan desain (topografi → pit final, per bench) memakai block model & kelas yang sama: terlihat berapa bagian ore desain yang sudah terjadwal di fase ini.');
 gtBig(false);gtOpen(true);{const w=$('bmw');w.style.left='590px';w.style.right='auto';w.style.top='78px';}$('gtkd').open=false;try{await dmIsi('gdds','res');}catch(e){if(e===DMO_STOP||e===DMO_SKIP)throw e;}await dmClick('#gdgo');for(let i=0;i<200&&(GT.busy||!GT.dres);i++)await dRaw(250);{const b=$('bmwb');b.scrollTop=b.scrollHeight;}await dmPoint('#gdsum');await dW(2200);await dmPoint('#gdtb');await dW(3800);

 await dmCap('Selesai','Tutorial selesai','Kasus 1: Batas fase → Turun per bench → G × T × SR tiap bench. Kasus 2: jalur gali per fleet → laporan per periode / fleet. Tekan Stop untuk mengembalikan pengaturan.');gtOpen(false);$('gtbox').open=false;lay(/Permukaan pit|Label RL|Garis potong/,true);await dW(3000);}finally{dmCap=cap0;window.__DMJK=0;}}});
/* block model FIKTIF untuk demo (.mdl Surpac Version 4.0): kotak blok seragam + fungsi kadar rekaan */
function dmMdlBuat(o){const bs=o.bs,O=[Math.floor(o.x0/bs[0])*bs[0],Math.floor(o.y0/bs[1])*bs[1],Math.floor(o.z0/bs[2])*bs[2]],N=[Math.ceil((o.x1-O[0])/bs[0]),Math.ceil((o.y1-O[1])/bs[1]),Math.ceil((o.z1-O[2])/bs[2])],L=Math.max(1,Math.ceil(Math.log2(Math.max(...N)))),RT=bs.map(b=>b*2**L);
 const enc=t=>Uint8Array.from(t,ch=>ch.charCodeAt(0)),P=[];let seed=7;const rnd=()=>{seed=(seed*1103515245+12345)&0x7fffffff;return seed/0x7fffffff;};
 const i32=v=>{const b=new Uint8Array(4);new DataView(b.buffer).setInt32(0,v);return b;},f64=v=>{const b=new Uint8Array(8);new DataView(b.buffer).setFloat64(0,v);return b;},z1=new Uint8Array(1);
 P.push(enc('### Block Model ###\nVersion 4.0\n'),z1,enc(o.name+'.mdl'),z1,z1,new Uint8Array(12));for(const v of [...O,...RT,...RT])P.push(f64(v));P.push(i32(0),i32(4));
 for(const [n,d] of [['au',0],['sg',2.6],['sxs',0]])P.push(enc(n),z1,i32(0),i32(2),i32(2),f64(d),z1);P.push(enc('kelas'),z1,i32(1),i32(2),enc('IIF(au<0.4,"WASTE",IIF(au<1,"LG","HG"))'),z1,i32(0));
 const n=N[0]*N[1]*N[2],B=new Uint8Array(n*32+24),dv=new DataView(B.buffer);let q=0;
 for(let ix=0;ix<N[0];ix++)for(let iy=0;iy<N[1];iy++)for(let iz=0;iz<N[2];iz++){let dg=0,ib=0,lo=0;for(let l=1;l<=L;l++){const b=L-l,d=(((ix>>b)&1)<<2)|(((iy>>b)&1)<<1)|((iz>>b)&1);if(l<=3)dg|=d<<(3*(l-1));else if(l<=9)ib|=d<<(3*(l-4));else lo|=d<<(3*(l-10));}
  const x=O[0]+(ix+.5)*bs[0],y=O[1]+(iy+.5)*bs[1],z=O[2]+(iz+.5)*bs[2],g=Math.max(0,Math.round(o.au(x,y,z,rnd)*1000)/1000);
  dv.setUint32(q,((ib<<14)|(dg<<5)|L)>>>0);dv.setUint32(q+4,lo>>>0);dv.setFloat64(q+8,g);dv.setFloat64(q+16,Math.round((2.55+0.1*Math.min(1,g/2))*1000)/1000);{const r3=rnd();dv.setFloat64(q+24,Math.round((o.sx?o.sx(x,y,z,g,r3):Math.min(3,0.3+g*0.25+0.2*r3))*1000)/1000);}q+=32;}
 B.fill(255,q,q+8);P.push(B);return new File(P,o.name+'.mdl');}
/* bab J: dua urat E–W rekaan di area pit dua lantai */
function dmMdlFiktif(){return dmMdlBuat({name:'demo_fiktif_pit_schedule',bs:[5,5,2.5],x0:600540,x1:600820,y0:9200700,y1:9200900,z0:195,z1:255,au:(x,y,z,rnd)=>{let g=0.05+0.04*rnd();for(const [y0,dip,w,pk] of [[9200790,0.35,9,3.2],[9200840,0.25,6,1.6]]){const d=Math.abs(y-(y0+(250-z)*dip));if(d<w*2)g+=pk*Math.exp(-((d/w)**2))*(0.7+0.6*rnd())*(0.8+0.4*Math.sin((x-600500)/60));}return g;}});}
/* bab A–H: urat rekaan sepanjang garis urat demo (sumbu lokal u), miring ke arah +v */
function dmMdlUrat(){let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const [u,v] of [[-460,-230],[460,-230],[460,230],[-460,230]]){const p=DP(u,v);x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}
 return dmMdlBuat({name:'demo_fiktif_urat',bs:[10,10,5],x0,x1,y0,y1,z0:225,z1:350,/* sulfur rekaan: zona oksida di atas RL ±285 (S rendah), sulfida di bawahnya */sx:(x,y,z,g,r)=>z>285+8*Math.sin(x/70)?0.1+0.25*r:Math.min(3,0.9+g*0.3+0.6*r),au:(x,y,z,rnd)=>{const du=(x-DCX)*DUX+(y-DCY)*DUY,dv=(x-DCX)*DPX+(y-DCY)*DPY;let g=0.04+0.05*rnd();if(Math.abs(du)<235){/* bijih di bawah pit final (satu mangkok, sumbu urat v ≈ −60 di lantai RL 240) */for(const [v0,dip,w,pk] of [[-84,0.3,14,3.0],[-52,0.2,9,1.4]]){const d=Math.abs(dv-(v0+(320-z)*dip));if(d<w*2)g+=pk*Math.exp(-((d/w)**2))*(0.7+0.6*rnd())*(0.75+0.35*Math.cos(du/120));}}return g;}});}
async function dmBmSiap(){gtWin();if(!GT.file||!GT.H||GT.H.name!=='demo_fiktif_urat'){await gtLoad(dmMdlUrat());}}
async function dmBmLap(id,cap1,cap2){try{if(!schDes().some(x=>x.id===id))return;await dmBmSiap();try{if(typeof AG!=='undefined'&&AG.on){for(let k=0;k<60&&!(AG.res[id]&&!AG.dirty[id]);k++)await dRaw(250);await dmCap(cap1,'Grade × Tonnage dihitung otomatis','Begitu desain jadi atau diedit, ton ore, kadar, waste dan SR langsung dihitung dari block model dan tampil di pojok kiri atas 3D — tanpa menekan tombol apa pun. Klik barisnya untuk rincian per bench.');await dmPoint('#agbar [data-ag="'+id+'"]');dmRip();await dW(1600);}}catch(e){if(e===DMO_STOP||e===DMO_SKIP)throw e;}await dmBmSiap();await dmCap(cap1,'Grade × Tonnage desain',cap2);gtOpen(true);{const w=$('bmw');w.style.left='12px';w.style.right='auto';w.style.top='78px';}await dmIsi('gdds',id,{paksa:true});await dmClick('#gdgo',{noFire:true});GT.dres=null;await gtDesign();await dmPoint('#gdtb');await dW(2600);{const b=$('bmwb');if(b)b.scrollTop=b.scrollHeight;}await dmShotL(id==='res'?'M02_laporan_pit_final':'M03_laporan_staging',cap1,'Grade × Tonnage desain',cap2);gtOpen(false);}catch(e){console.warn('demo GT',e);try{gtOpen(false);}catch(_){}}}
/* bab A: impor block model di awal; bab B & C: laporan grade × tonnage desain */
try{const A=DMCH.find(c=>c.id==='A'),B=DMCH.find(c=>c.id==='B'),C=DMCH.find(c=>c.id==='C');
 if(A){const r00=A.run;A.run=async()=>{try{if(typeof SH!=='undefined'&&SH.on){await dmCap('A · Kerangka','Menu, Project Tree, Properti','Bar menu tarik di atas; Project Tree di kiri berisi data, desain dan jadwal; halaman Properti di kanan menampilkan pengaturan; 3D selalu utuh di tengah; pesan muncul di status bar.');await dmPoint('#shbar');await dW(1200);await dmPoint('#shtree');await dW(1400);await dmPoint('#side .shph');await dW(1400);await dmPoint('#shmsg^');await dW(1100);}}catch(_){}await r00();};}
 if(A){const r0=A.run;A.run=async()=>{await r0();await dmCap('A · Block model','Impor block model (.mdl)','Menu Impor → Block model: file .mdl Surpac dibaca seperti di GC-Ex. Hanya blok di bawah topografi dan di area desain yang dimuat, sehingga model besar tetap ringan. Data demo fiktif.');
   gtOpen(true);{const w=$('bmw');w.style.left='12px';w.style.right='auto';w.style.top='78px';}await dmPoint('#gtld');dmRip();await gtLoad(dmMdlUrat());await dW(900);await dmPoint('#gttp');await dW(900);$('gtkd').open=true;await dmPoint('#gtrl');await dW(1500);await dmShotL('M01_impor_block_model','A · Block model','Impor block model (.mdl)','Menu Impor → Block model: file .mdl Surpac dibaca seperti di GC-Ex. Pilih atribut kadar & SG, aturan blok (cara Surpac = pusat blok), centang "hanya di bawah topografi", dan atur kelas kadar & tujuan (bisa impor preset GC-Ex). Data demo fiktif.');$('gtkd').open=false;gtOpen(false);};}
 if(B){const r0=B.run;B.run=async()=>{await r0();await dmBmLap('res','B · Laporan','Pit final vs topografi: ton @ g/t per kelas kadar, waste, SR dan logam tiap bench — cara Surpac (pusat blok). Kelas & tujuan memakai preset GC-Ex Block Model.');};}
 if(C){const r0=C.run;C.run=async()=>{await r0();await dmBmLap('stg','C · Laporan','Staging vs topografi: ore, waste dan SR tahap ini per bench — dasar untuk target ore bulanan.');};}}catch(e){console.warn(e);}
try{const I=DMCH.find(c=>c.id==='I');if(I){const run0=I.run;I.run=async()=>{const _cap=dmCap;dmCap=async(a,b,c)=>{if(a==='Selesai')return;return _cap(a,b,c);};try{await run0();}finally{dmCap=_cap;}};}}catch(e){}
try{const w=$('dmoList');if(w){w.innerHTML=DMCH.map((c,i)=>'<div class="fl"><button class="sm" data-dmo="'+i+'">&#9654; '+c.id+'</button><span>&nbsp;'+esc(c.nm)+'</span></div>').join('');w.querySelectorAll('[data-dmo]').forEach(b=>b.onclick=()=>dmoPlay(+b.dataset.dmo,+b.dataset.dmo+1));try{$('dmoAll').onclick=()=>dmoPlay(0,DMCH.findIndex(c=>c.id==='K'));}catch(_){}}}catch(e){}

/* Bab L — Blok tambang (bench × strip × blok): arah strip dari garis 3D, cadangan per blok, jadwal dengan klik blok */
DMCH.push({id:'L',nm:'Blok tambang: bench × strip × blok, cadangan per blok, jadwal klik blok',run:async()=>{
 const ok=()=>{try{return !!RES&&dmPfOk();}catch(_){return false;}};
 if(!ok()){await dmCap('Blok tambang','Menyiapkan pit latihan','Memakai topografi & pit final fiktif dari bab B — dijalankan cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const tz=p=>{const z=topoZ(p[0],p[1]);return [p[0],p[1],isFinite(z)?z:250];},BND=[HXD(600560,9200720),HXD(600800,9200720),HXD(600800,9200880),HXD(600560,9200880)].map(tz),DIR=[HXD(600590,9200765),HXD(600770,9200831)].map(tz);
 const lay=(re,on)=>{for(const l of document.querySelectorAll('#lay input[type=checkbox]'))if(re.test(l.parentElement.innerText)&&l.checked!==on)l.click();},S='Blok tambang',az0=$('schaz').value;
 const cap0=dmCap;dmCap=async(x,y,z)=>{await cap0(x,y,z);};
 const clickB=async(s,b)=>{const R=MB.R,col=R.L.filter(o=>o.s===s&&o.b===b).sort((a,q)=>q.k-a.k);if(!col.length)return;const o=col[0],w=schCorner(SCH.grid,(o.i0+o.i1+1)/2,(o.j0+o.j1+1)/2),q=dmScr(w[0],w[1],o.zt);await dmMove(q[0],q[1],650);dmRip();mbClick(w[0],w[1]);await dW(700);};
 try{dmWin();try{$('sayw').style.display='none';gtBig(false);gtOpen(false);schOpen(false);}catch(_){}schReset();lay(/Permukaan pit|Label RL|Garis potong|String desain/,false);
 await dmCap(S,'Seperti Minex: bench × strip × blok','Area dibagi menjadi blok tambang bernama. Yang diatur hanya ukuran blok tambang dan arah strip; kotak hitung di dalamnya dibuat sistem.');
 await dmCam([...HXD(600680,9200800),240+HXZ,420,0],1200);await dmClick('#mbsch');{const w=$('schw');w.style.left='12px';w.style.top='78px';}await dW(500);
 await dmCap(S+' 1','Batas fase & block model','Gambar Batas fase, lalu muat block model (.mdl) dari menu Impor. Data demo fiktif.');
 await dmClick('#schap',{noFire:true});await dmDraw(BND,true,250);schPh().bnd=BND.map(q=>q.slice());dmDrawClear();schTasks();schDrawStatic();gtMount();await gtLoad(dmMdlUrat());await dW(600);
 await dmCap(S+' 2','Arah strip = garis yang ditarik','Klik "Arah strip" lalu tarik garis A→B di 3D: strip dibuat sejajar garis itu. Bisa ditarik ulang kapan saja.');
 await dmClick('#mbdir',{noFire:true});await dmDraw(DIR,false,250);dmDrawClear();schAdd('dir',DIR);await dW(900);
 await dmCap(S+' 3','Ukuran blok & tabel Cadangan','Isi bench × strip × blok (10 × 20 × 40 m). Blok dibuat otomatis; tombol Cadangan membuka tabelnya. Tiap blok diberi nama, mis. B320-S4-02 = bench RL 320, strip 4, blok 2.');
 await dmPoint('#mbbh');await dW(700);await dmPoint('#mbsw');await dW(700);await dmPoint('#mbbl');await dW(700);await dmPoint('#mbtb');dmRip();await mbCalc();{const w=$('mbw');w.style.left='640px';w.style.top='74px';w.style.width='780px';}await dmCam([...HXD(600660,9200800),240+HXZ,330,0.8],1300);
 await dmCap(S+' 4','Basis data cadangan per blok','Tiap blok tambang: volume, ton @ g/t per kelas, waste, SR, logam — dihitung sekali dari block model dengan aturan Surpac. Klik judul kolom untuk mengurutkan; CSV untuk ekspor.');
 await dmPoint('#mbws');await dW(2200);await dmPoint('#mbwt');await dW(3200);{const t=document.querySelector('#mbwt th[data-s=g]');if(t){await dmPoint(t);dmRip();t.click();await dW(2600);}}
 await dmCap(S+' 5','Blok berwarna di 3D','Warna menurut kadar ore: terlihat strip mana yang kaya. Label = strip-blok · kadar.');$('mbw').style.display='none';MB.sort='nm';mbTable();await dW(2200);
 await dmCap(S+' 5','Warna SR dan kelas dominan','Ganti warna ke SR (biru rendah → merah tinggi) atau kelas dominan (merah HG, hijau LG, cokelat waste).');
 for(const v of ['sr','kls']){const e=$('mbcol');await dmPoint(e);dmRip();e.value=v;e.dispatchEvent(new Event('change'));await dW(2600);}
 await dmCap(S+' 5','Lihat bench di bawahnya','"Tampil" bisa dipindah ke bench tertentu untuk melihat isi bench yang belum terbuka.');
 {const e=$('mbvw'),o=[...e.options];for(const i of [2,4,0]){if(!o[i])continue;await dmPoint(e);dmRip();e.value=o[i].value;e.dispatchEvent(new Event('change'));await dW(i?2200:900);}}{const e=$('mbcol');e.value='kadar';e.dispatchEvent(new Event('change'));}
 await dmCap(S+' 6','Jadwalkan dengan klik blok: drop cut','Mulai dari blok di ujung jalan angkut (timur laut): bench teratas dibuka 3 blok menjauhi akses dulu (lantai kerja untuk excavator & DT), baru drop cut 1 bench di kaki ramp — bukan sumur sempit 3 bench.');
 await dmClick('#mbpk');{const A=dmAkses();if(A){for(let st=0;st<3;st++)await clickB(A.s,A.b+A.ar*st);await clickB(A.s,A.b);}}
 await dmCap(S+' 6','Fleet kedua: lebarkan bench teratas','+ Fleet membuat Fleet A2; ia melebarkan bench teratas di strip sebelah, mulai dari sisi akses (warna garis = fleet).');
 await dmClick('#schfl');{const A=dmAkses();if(A)for(let st=0;st<3;st++)await clickB(A.s1,A.b+A.ar*st);}{const e=$('mbcol');e.value='fleet';e.dispatchEvent(new Event('change'));}await dW(2200);mbPick(false);
 await dmCap(S+' 7','Jalankan','Mesin jadwal yang sama: tiap blok digali sampai dasar bench-nya menurut kapasitas alat; lereng antar-blok tetap dijaga.');
 await dmClick('#schrun');for(let i=0;i<160&&(GT.busy||!GT.res);i++)await dRaw(250);{const e=$('mbcol');e.value='kadar';e.dispatchEvent(new Event('change'));}{const b=$('schbd');b.scrollTop=b.scrollHeight;}
 schSet(-1);await dW(600);await dmClick('#schpl');for(let i=0;i<60&&SCH.play;i++)await dRaw(250);await dW(1200);
 await dmCap(S+' 8','Laporan per periode & per fleet','Laporan Grade × Tonnage dihitung dari jadwal blok itu: per shift, per bench, per fleet — cocok dengan cadangan tiap blok.');
 gtMount();$('gtbox').open=true;gtBig(true);{const w=$('gtrw');w.style.left='590px';w.style.top='74px';w.style.width='838px';}{const e=$('gtrf');e.checked=true;e.dispatchEvent(new Event('change'));}gtBigDraw();await dmPoint('#gtrg');await dW(2600);await dmPoint('#gtrt');await dW(3800);
 await dmCap('Selesai','Blok tambang selesai','Batas fase → Arah strip → Cadangan → klik blok per fleet → Jalankan → laporan. Jalur gali dan Turun per bench tetap bisa dipakai bersama.');{const e=$('gtrf');e.checked=false;e.dispatchEvent(new Event('change'));}gtBig(false);$('gtbox').open=false;lay(/Permukaan pit|Label RL|Garis potong|String desain/,true);await dW(3000);
 }finally{dmCap=cap0;try{$('schaz').value=az0;}catch(_){}}}});
try{const w=$('dmoList');if(w){w.innerHTML=DMCH.map((c,i)=>'<div class="fl"><button class="sm" data-dmo="'+i+'">&#9654; '+c.id+'</button><span>&nbsp;'+esc(c.nm)+'</span></div>').join('');w.querySelectorAll('[data-dmo]').forEach(b=>b.onclick=()=>dmoPlay(+b.dataset.dmo,+b.dataset.dmo+1));}}catch(e){}
/* Bab M — Scheduling berdiri sendiri dengan panel 4 langkah (data → blok tambang → alat & cara gali → hasil) */
DMCH.push({id:'M',nm:'Pit Schedule 4 langkah: data sendiri, batas dari desain, simpan / impor blok, klik blok berulang, laporan',run:async()=>{
 const ok=()=>{try{return !!RES&&dmPfOk();}catch(_){return false;}};
 if(!ok()){await dmCap('Pit Schedule','Menyiapkan pit latihan','Memakai topografi & pit final fiktif dari bab B — dijalankan cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const tz=p=>{const z=topoZ(p[0],p[1]);return [p[0],p[1],isFinite(z)?z:250];},BND=[HXD(600560,9200720),HXD(600800,9200720),HXD(600800,9200880),HXD(600560,9200880)].map(tz),DIR=[HXD(600590,9200765),HXD(600770,9200831)].map(tz),LN=[HXD(600585,9200735),HXD(600775,9200735)].map(tz);
 const lay=(re,on)=>{for(const l of document.querySelectorAll('#lay input[type=checkbox]'))if(re.test(l.parentElement.innerText)&&l.checked!==on)l.click();},az0=$('schaz').value;
 const cap0=dmCap;dmCap=async(x,y,z)=>{await cap0(x,y,z);};
 const clickB=async(s,b,ms)=>{const R=MB.R,col=R.L.filter(o=>o.s===s&&o.b===b).sort((a,q)=>q.k-a.k);if(!col.length)return;const o=col[0],w=schCorner(SCH.grid,(o.i0+o.i1+1)/2,(o.j0+o.j1+1)/2),q=dmScr(w[0],w[1],o.zt);await dmMove(q[0],q[1],600);dmRip();mbClick(w[0],w[1]);await dW(ms||700);};
 const step=async i=>{await dmClick('#uxs'+i+' .uxh',{noFire:true});UX.sel=i;uxSync(true);await dW(500);},wtR=async()=>{for(let i=0;i<60&&!MB.R;i++)await dRaw(200);};
 UX.keep=true;try{dmWin();try{$('sayw').style.display='none';gtBig(false);gtOpen(false);schOpen(false);$('mbw').style.display='none';}catch(_){}schReset();SCH.refId=null;lay(/Permukaan pit|Label RL|Garis potong|String desain|Bentuk awal/,false);
 await dmCap('Pit Schedule','Berdiri sendiri, 4 langkah','Pit Schedule tidak bergantung pada mode Pit final / Staging. Datanya sendiri: topografi, desain acuan, block model. Panelnya 4 langkah bernomor — judul tiap langkah memberi tahu apa yang harus dilakukan.');
 await dmCam([...DP(0,-50),250+HXZ,710,0.55],1300);await dmClick('#mbsch');{const w=$('schw');w.style.left='12px';w.style.top='78px';}uxSync(true);await dW(900);
 await dmCap('Langkah 1 · Data','Desain acuan & block model','Desain acuan dipilih dari daftar, atau diimpor (.str / .dxf) langsung di panel — menjadi lantai galian jadwal. Block model (.mdl) juga dimuat di sini. Data demo fiktif.');
 await dmPoint('#uxtp');await dW(900);await dmPoint('#uxdes');await dW(1100);await dmPoint('#uxdfb');await dW(1100);SCH.refId='res';uxSync(true);
 await dmClick('#uxbmb',{noFire:true});gtMount();await gtLoad(dmMdlUrat());uxSync(true);await dW(1300);
 await dmCap('Langkah 1 · Area','Pakai batas desain — satu klik','Batas area bisa diambil langsung dari tapak galian desain acuan: blok tambang seluruh pit langsung dibuat dan diwarnai kadar (cokelat = tanpa ore).');
 await dmClick('#uxbd');await wtR();await dW(600);for(let i=0;i<40&&MB._rc;i++)await dRaw(150);await dmCam([...DP(0,-50),250+HXZ,560,0.7],1300);await dW(2600);
 await dmCap('Langkah 1 · Area','Atau gambar sendiri area kerja','Untuk menjadwalkan sebagian saja: Batas fase, klik titik-titik di 3D, Enter. Selama menggambar, tampilan terkunci dari putaran (roda = zoom, seret kanan = geser) — petunjuknya di atas 3D.');
 await dmCam([...HXD(600680,9200800),240+HXZ,420,0],1300);await dmClick('#schap',{noFire:true});schDigStart('bnd');await dW(500);await dmDraw(BND,true,300);await dW(700);schDigEnd(false);schPh().bnd=BND.map(q=>q.slice());MB.R=null;dmDrawClear();schTasks();schDrawStatic();await wtR();await dW(900);
 await dmCap('Langkah 2 · Blok tambang','Ukuran & arah strip','Langkah 2 sudah terisi sendiri (✓). Buka bila ingin mengubah bench × strip × blok, atau menarik Arah strip di 3D — blok dihitung ulang otomatis.');
 await step(2);await dmPoint('#mbbh');await dW(600);await dmPoint('#mbbl');await dW(600);await dmClick('#mbdir',{noFire:true});schDigStart('dir');await dW(400);await dmDraw(DIR,false,300);await dW(600);schDigEnd(false);dmDrawClear();schAdd('dir',DIR);await dW(300);MB.R=null;mbAutoCalc();await wtR();await dmCam([...HXD(600660,9200800),240+HXZ,330,0.8],1300);await dW(900);
 await dmCap('Langkah 2 · Blok tambang','Simpan & impor blok','Simpan blok (.str) menyimpan batas, ukuran bench × strip × blok dan arah strip. Di proyek / laptop lain: Impor blok / batas — nama blok persis sama. Poligon batas dari Surpac juga bisa diimpor.');
 await dmPoint('#mbsv');await dW(1500);await dmPoint('#mbim');await dW(1500);{const e=$('mbcol');await dmPoint(e);dmRip();e.value='kadarb';e.dispatchEvent(new Event('change'));await dW(1500);e.value='sr';e.dispatchEvent(new Event('change'));await dW(1500);e.value='kadar';e.dispatchEvent(new Event('change'));await dW(700);}
 await dmCap('Langkah 3 · Urutan gali','Tiga cara gali','Klik blok (bawaan, manual), Otomatis (aturan + target opsional), atau Tarik jalur alat (garis gerak alat, simulasi sel rinci). Pilih di tombol atas langkah 3 — pilihan diingat.');
 await step(3);for(const v of ['klik','auto','jalur'])await dmPoint('#cara [data-cv='+v+']');await dW(500);
 {const b=document.querySelector('#cara [data-cv=klik]');await dmClick(b,{noFire:true});caraSet('klik',true);}for(let i=0;i<20&&!PL.on;i++)await dRaw(150);UX.sel=3;uxSync(true);await dW(700);
 const clickP=async(s,b,ms)=>{const R=MB.R,col=R.L.filter(o=>o.s===s&&o.b===b).sort((a,q)=>q.k-a.k);if(!col.length)return;const qd=new Set(PL.q),o=col.find(x=>!qd.has(x.key))||col[col.length-1],w=schCorner(SCH.grid,(o.i0+o.i1+1)/2,(o.j0+o.j1+1)/2),q=dmScr(w[0],w[1],o.zt);await dmMove(q[0],q[1],600);dmRip();plQClick(o,false);await dW(ms||800);};
 await dmCap('Langkah 3 · Klik blok','Klik blok sesuai urutan gali','Blok tambang tampil padat mengikuti topografi. Blok yang dipilih berwarna jingga dengan nomor urut; belum dijadwalkan sebelum ▶ Jalankan.');
 await dmCam([...HXD(600660,9200800),250+HXZ,360,0.75],1300);const AK=dmAkses();for(const [s,b] of (AK?[[AK.s,AK.b],[AK.s,AK.b+AK.ar],[AK.s,AK.b+2*AK.ar],[AK.s1,AK.b]]:[[5,3],[5,2],[4,3],[6,4]]))await clickP(s,b,900);await dW(800);
 await dmCap('Langkah 3 · Terkendali','Blok yang sama tidak bisa dipilih dua kali','Klik lagi kolom yang sudah dipilih ditolak sampai ▶ Jalankan ditekan — tidak ada blok yang turun tanpa terkendali (misalnya lupa sudah dipilih berkali-kali).');
 await clickP(AK?AK.s:5,AK?AK.b+AK.ar:3,2600);
 await dmCap('Langkah 3 · Jalankan','▶ Jalankan','Periode tersusun sendiri dari kapasitas fleet (Pengaturan unit); lama jadwal mengalir dari volume, tampilan per shift / hari / minggu / bulan.');
 {const b=document.querySelector('#plwb [data-pa=run]');if(b){await dmClick(b,{noFire:true});PL.on=true;PL.qN=PL.q.length;plRun();}}await dW(1800);
 await dmCap('Langkah 3 · Bench berikutnya','Sesudah Jalankan: turun 1 bench menjauhi akses','Bench kedua dibuka di blok kedua dan ketiga dari jalan angkut (bukan di mulut akses) — lantai rata per bench dan tangga jalan masuk terbentuk. Lalu ▶ Jalankan lagi.');
 for(const [s,b] of (AK?[[AK.s,AK.b+AK.ar],[AK.s,AK.b+2*AK.ar],[AK.s1,AK.b+AK.ar]]:[[5,3],[4,3],[5,3]]))await clickP(s,b,1000);{const b=document.querySelector('#plwb [data-pa=run]');if(b){await dmClick(b,{noFire:true});PL.qN=PL.q.length;plRun();}}await dW(1500);
 await dmCap('Langkah 4 · Hasil','Hasil rencana & lini waktu','Tabel per periode (ore, kadar, waste BCM, SR BCM/t), produktivitas fleet, sisa cadangan; putar lini waktu — blok tergali menghilang periode demi periode.');
 await step(4);await dW(500);{const b=document.querySelector('#plwr [data-pa=play]')||document.querySelector('[data-pa=play]');if(b){await dmClick(b,{noFire:true});plPlay();}}for(let i=0;i<60&&PL.play;i++)await dRaw(250);await dW(1200);
 {const b=document.querySelector('[data-pa=csv]');if(b){await dmPoint(b);await dW(1200);}}
 await dmCap('Selesai','Ringkasnya','1 Data & area → 2 Blok tambang (otomatis) → 3 Urutan gali (Klik blok terkendali / Otomatis / Tarik jalur alat) → ▶ Jalankan → 4 Hasil & laporan.');await dW(2600);try{plStop();caraSet('klik');}catch(_){}lay(/Permukaan pit|Label RL|Garis potong|String desain|Bentuk awal/,true);
 }finally{dmCap=cap0;UX.keep=false;try{$('schaz').value=az0;uxSync(true);}catch(_){}}}});
try{const w=$('dmoList');if(w){w.innerHTML=DMCH.map((c,i)=>'<div class="fl"><button class="sm" data-dmo="'+i+'">&#9654; '+c.id+'</button><span>&nbsp;'+esc(c.nm)+'</span></div>').join('');w.querySelectorAll('[data-dmo]').forEach(b=>b.onclick=()=>dmoPlay(+b.dataset.dmo,+b.dataset.dmo+1));}}catch(e){}
/* kait uji: siapkan pit final bab B + batas fase + block model fiktif (tanpa animasi) */
try{window.__PS3.demo.prepK=async()=>{const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}
 const tz=p=>{const z=topoZ(p[0],p[1]);return [p[0],p[1],isFinite(z)?z:250];};schReset();schOpen(true);schPh().bnd=[HXD(600560,9200720),HXD(600800,9200720),HXD(600800,9200880),HXD(600560,9200880)].map(tz);schTasks();schDrawStatic();gtMount();await gtLoad(dmMdlUrat());return true;};window.__PS3.demo.cam=async f=>{const sp=DMO.spd;DMO.spd=60;try{await dmCam(f,60);}finally{DMO.spd=sp;}};}catch(_){}

/* PDF tutorial: langkah bab J / K / L dipotret otomatis saat keterangan berikutnya muncul — hanya bila perekam memasang __DMSHOT */
async function dmShotL(nm,sec,ti,tx){if(!window.__DMSHOT)return;(window.__DMLOG=window.__DMLOG||[]).push({nm,sec,ti,tx});await dmShot(nm);}
function dmAutoShot(pre){if(!window.__DMSHOT||window.__DMAUTO)return {end:async()=>{}};window.__DMAUTO=1;const c0=dmCap;let cur=null,n=0;
 const flush=async()=>{if(!cur)return;const q=cur;cur=null;if(window.__DMAUTOP)return;await dmShotL(pre+String(++n).padStart(2,'0'),q[0],q[1],q[2]);};
 dmCap=async(a,b,c)=>{await flush();cur=(a==='Selesai'||/Menyiapkan pit/.test(b)||window.__DMAUTOP)?null:[a,b,c];return c0(a,b,c);};
 return {end:async()=>{try{await flush();}finally{dmCap=c0;window.__DMAUTO=0;}}};}
for(const [id,pre] of [['J','S'],['K','T'],['L','U']]){const C=DMCH.find(c=>c.id===id);if(C){const r0=C.run;C.run=async()=>{const a=dmAutoShot(pre);try{await r0();}finally{await a.end();}};}}

/* ---------- pembaruan 22 Nov malam: Sayatan dengan block model, alat Ukur (2D & 3D), pemberitahuan perubahan Grade × Tonnage ---------- */
async function dmSayUkur(P1,P2,pre){const rethrow=e=>{if(e===DMO_STOP||e===DMO_SKIP)throw e;console.warn('demo sayatan',e);};
 try{await dmCap(pre+' · Sayatan','Penampang dengan block model','Sayatan memotong topografi, desain DAN block model: blok berwarna per kelas kadar, penuh di dalam galian dan pudar di luarnya. Kepala gambar memuat azimut, panjang dan ringkasan ore / waste pada sayatan.');
  window.__PS3.say.set(P1,P2);const c=$('cv').getBoundingClientRect(),w=$('sayw');w.style.left=(c.left+10)+'px';w.style.top=(c.top+46)+'px';w.style.width=Math.max(460,c.width-20)+'px';w.style.height=Math.max(300,Math.min(470,c.height-150))+'px';await dW(600);SAY.view=null;sayDraw();await dW(2200);
  const r=()=>$('saycv').getBoundingClientRect(),hov=async(fx,fy,ms)=>{const q=r();await dmMove(q.left+q.width*fx,q.top+q.height*fy,ms);SY2.hov=[q.width*fx,q.height*fy];sayDraw();};
  await dmCap(pre+' · Sayatan','Garis bidik & kotak baca','Gerakkan kursor: RL tiap permukaan, tebal galian, dan kadar blok di bawah kursor langsung terbaca. Gulir = zoom, seret = geser, PNG = gambar siap lapor.');
  for(const [fx,fy] of [[0.3,0.45],[0.42,0.6],[0.52,0.55],[0.62,0.42]]){await hov(fx,fy,900);await dW(1100);}
  await dmCap(pre+' · Ukur','Satu tombol untuk jarak, sudut & arah','Tombol 📐 Ukur: klik dua titik → jarak datar, jarak miring, beda RL, sudut lereng (° dan %) dan arah. Tombol yang sama berlaku di penampang 2D dan di 3D.');
  await dmClick('#sayms');for(const [fx,fy] of [[0.36,0.36],[0.5,0.66]]){await hov(fx,fy,800);dmRip();SY2.ms.push(sayInv(SY2.hov[0],SY2.hov[1]));sayDraw();await dW(700);}await hov(0.66,0.3,700);await dW(2600);
  SY2.hov=null;$('sayw').style.display='none';sayLine3D();await dW(300);
  const tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G),D=schDes()[0],z=(G,p)=>{const v=gridZ(G,p[0],p[1]);return isFinite(v)?v:NaN;};if(tp&&D){const m=[(P1[0]+P2[0])/2,(P1[1]+P2[1])/2],a=[P1[0]+(m[0]-P1[0])*0.45,P1[1]+(m[1]-P1[1])*0.45],A=[a[0],a[1],z(tp.G,a)],zb=z(D.G,m),B=[m[0],m[1],isFinite(zb)?zb:z(tp.G,m)];
   if(isFinite(A[2])&&isFinite(B[2])){ukToggle(true);for(const p of [A,B]){const s=dmScr(p[0],p[1],p[2]);await dmMove(s[0],s[1],850);dmRip();UK.p.push(p);ukDraw();await dW(650);}await dmPoint('#ukres');await dW(2600);}}
  ukToggle(false);}catch(e){try{ukToggle(false);$('sayw').style.display='none';sayLine3D();}catch(_){}rethrow(e);}}
try{const B=DMCH.find(c=>c.id==='B'),F=DMCH.find(c=>c.id==='F'),M=DMCH.find(c=>c.id==='M');
 if(B){const r0=B.run;B.run=async()=>{await r0();await dmSayUkur(DP(0,-170),DP(0,170),'B');};}
 if(F){const r0=F.run;F.run=async()=>{await r0();try{if(typeof AG!=='undefined'&&AG.on&&GT.file){for(let k=0;k<40&&!(AG.res.edo&&!AG.dirty.edo);k++)await dRaw(250);await dmCap('F · Perubahan Grade × Tonnage','Pemberitahuan tiap desain berubah','Setiap kali pit diedit, ore, kadar, waste dan SR dihitung ulang dan selisihnya diberitahukan: hijau = ore bertambah / waste berkurang, merah = sebaliknya. Baris ↳ di pojok kiri atas menyimpan perubahan terakhir.');await dmPoint('#agbar');await dW(2600);}}catch(e){if(e===DMO_STOP||e===DMO_SKIP)throw e;}};}
 if(M){const r0=M.run;M.run=async()=>{await r0();try{const ph=schPh();if(ph&&ph.bnd&&ph.bnd.length>=3){let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const p of ph.bnd){x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}await dmSayUkur([(x0+x1)/2,y0-10],[(x0+x1)/2,y1+10],'M');}}catch(e){if(e===DMO_STOP||e===DMO_SKIP)throw e;}};}
}catch(e){console.warn(e);}
