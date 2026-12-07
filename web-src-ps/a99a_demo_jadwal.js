/* ================= demo bab U: jadwal otomatis — kuncian & pola loading dari arah (pemilik 3 & 8 Des 2026) ================= */
try{DMCH.push({id:'U',nm:'Jadwal otomatis: kuncian SR / Grade / oksida-sulfida dan pola loading dari arah',run:async()=>{
 const ok=()=>{try{return !!RES&&dmPfOk()&&!!GT.file;}catch(_){return false;}};
 if(!ok()){await dmCap('Jadwal otomatis','Menyiapkan pit latihan','Memakai pit final & block model fiktif — disiapkan cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await window.__PS3.demo.prepK();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const S='U · Jadwal otomatis',c0=JSON.parse(JSON.stringify(plCfg()));
 const f=k=>document.querySelector('#plwb [data-ak="'+k+'"]'),fs=k=>document.querySelector('#plwb [data-as="'+k+'"]'),fc=k=>document.querySelector('#plwb [data-pc="'+k+'"]');
 const buka=()=>document.querySelectorAll('#plwb details').forEach(d=>d.open=true);
 const lihat=async e=>{if(!e)return;try{e.scrollIntoView({block:'center'});}catch(_){}await dW(250);};
 const jalankan=async(nm)=>{const rb=document.querySelector('#plwb [data-pa=run]');if(rb){await lihat(rb);await dmClick(rb);}for(let i=0;i<60&&!$('apsum');i++)await dRaw(200);await dW(1200);const sm=$('apsum');if(sm){await lihat(sm);dmHi(['#apsum']);await dW(2600);dmHiClear();if(nm)await dmShotL(nm,S,'Hasil jadwal otomatis',sm.textContent.slice(0,220));}};
 try{
  try{rsSchAll();}catch(_){}caraOpen();await dW(600);try{await mbCalc(true);}catch(_){}try{$('mbw').style.display='none';}catch(_){}
  await dmCam([...DP(0,-50),235+HXZ,780,0.55],1300);
  await dmCap(S,'Pit Schedule → cara Otomatis','Sistem memilih urutan blok sendiri: blok atas habis dulu, kupas waste supaya ore tetap terbuka.');
  {const b=document.querySelector('#cara [data-cv=auto]');if(b&&dmRect(b))await dmClick(b);else caraSet('auto',true);}await dW(900);buka();await dW(300);
  await dmCap(S,'Loading dari sisi jalan angkut','Mine plan: front gali dibuka dari sisi akses (timur laut) lalu mundur menjauhinya.');buka();await lihat(fs('sq.dir'));await dmIsi(fs('sq.dir'),'45');await dW(400);buka();
  await dmCap(S,'Periode bulanan','Kuncian Grade dan oksida / sulfida butuh beberapa blok per periode — pakai mingguan atau bulanan.');
  await lihat(fc('t'));await dmIsi(fc('t'),'bulan');await dW(500);buka();
  /* 1 kuncian Grade */
  await dmCap(S,'1 · Kuncian Grade','Kadar rata-rata ore tiap bulan wajib 1,2–1,8 g/t di ≥ 85 % periode.');
  await lihat(fs('tg.lock'));await dmIsi(fs('tg.lock'),'grade');await dW(400);buka();
  await lihat(f('tg.gmin'));await dmIsi(f('tg.gmin'),'1.2',{paksa:true});await dmIsi(f('tg.gmax'),'1.8',{paksa:true});await lihat(f('tg.srpct'));await dmIsi(f('tg.srpct'),'85',{paksa:true});
  await jalankan('Z01_kunci_grade');await dmOrbit(50,4500,0.12);
  /* 2 kuncian oksida / sulfida */
  await dmCap(S,'2 · Kuncian oksida / sulfida','Porsi ore sulfida tiap bulan 30 % ± 10; blok sulfida bila kolom sulfur (SXS) ≥ 0,8.');buka();
  await lihat(fs('tg.lock'));await dmIsi(fs('tg.lock'),'oks');await dW(400);buka();
  await lihat(f('tg.sulf'));await dmIsi(f('tg.sulf'),'30',{paksa:true});await dmIsi(f('tg.sulftol'),'10',{paksa:true});
  await lihat(fs('tg.sattr'));await dmIsi(fs('tg.sattr'),'sxs');buka();await lihat(f('tg.scut'));await dmIsi(f('tg.scut'),'0.8',{paksa:true});
  await jalankan('Z02_kunci_oks');
  await dmCap(S,'Periode "dimaklumi"','Bulan-bulan awal belum ada sulfida yang terbuka — tidak dihitung meleset; penggalian diarahkan untuk membukanya.');await dW(1200);
  /* 3 pola loading dari arah */
  await dmCap(S,'3 · Pola loading dari Utara','Front gali mulai dari sisi utara lalu maju ke selatan — seperti memilih arah pembentukan jalan.');buka();
  await lihat(fs('tg.lock'));await dmIsi(fs('tg.lock'),'sr');buka();await lihat(fs('sq.dir'));await dmIsi(fs('sq.dir'),'0');await jalankan('Z03_arah_utara');
  await dmCam([...DP(0,-50),235+HXZ,700,0.7],1400);await dmOrbit(70,5500,0.1);
  await dmCap(S,'Bandingkan: dari Selatan','Urutan blok berbalik: penggalian mulai dari sisi selatan.');buka();await lihat(fs('sq.dir'));await dmIsi(fs('sq.dir'),'180');await jalankan('Z04_arah_selatan');
  await dmCam([...DP(0,-50),235+HXZ,700,0.7],1400);await dmOrbit(-70,5500,0.1);
  await dmCap('Selesai','Jadwal otomatis','Kuncian (SR / Grade / oksida-sulfida) wajib dipenuhi; sasaran lain tetap diarahkan. Lewat jatah meleset → jadwal berhenti dan memberi tahu.');await dW(2200);
 }finally{try{const c=plCfg();Object.assign(c.tg,c0.tg);Object.assign(c.sq,c0.sq);Object.assign(c.cal,c0.cal);plSave();}catch(_){}try{plStop();}catch(_){}try{const tl=$('pltl');if(tl)tl.style.display='none';}catch(_){}}}});}catch(e){console.warn('demo U',e);}
