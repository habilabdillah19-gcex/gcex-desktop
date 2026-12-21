/* Demo W · Optimasi pit shell (Edit Otomatis → 7) — tutorial langkah demi langkah (pemilik 12 Des 2026: "video tutorial dengan detail").
   Memakai Pit final demo + block model fiktif urat (bab J/K). Modul sesudah a99c: indeks bab lama tetap (W = 22). */
try{DMCH.push({id:'W',nm:'Optimasi pit shell: poligon area, parameter, tabel shell, area rugi, shell → desain (pendalaman + pushback), kaji ulang pit final (shrinkage)',run:async()=>{
 await dmTopo();if(!DMO.fin){await dmFinalDesign();await dmFinalStr();}for(const[k,v]of Object.entries(DGEO))dmSet(k,v);
 const lihat=id=>{try{const e=$(id);if(e)e.scrollIntoView({block:'center',behavior:'smooth'});}catch(_){}},S='W · Optimasi pit shell',VW=[DCX,DCY,290,620,0.85],PL=[DCX,DCY,290,620,0],tunggu=async()=>{for(let i=0;i<900&&$('pshgo').disabled;i++)await dW(100);await dW(400);dmWin('edw7');};
 /* 1. pengantar */
 await dmCap(S+' 1','Cari perluasan pit paling untung','Dari pit eksisting: pendalaman, pushback, atau keduanya — dihitung dari block model.');await dmCam(VW,1500);
 /* 2. pit eksisting */
 await dmCap(S+' 2','Pit eksisting','Pit final dimuat di Edit pit (Edit Otomatis → Impor pit).');dmWin();await dmClick('#tabs [data-t=edit]');
 await dmLoad('epf','pit_final_latihan.str',DMO.fin);await dW(2200);
 /* 3. block model */
 await dmCap(S+' 3','Block model & atribut','Impor → Block model: atribut kadar (Au) dan SG dipakai untuk nilai tiap blok.');await dmBmSiap();await dW(400);
 try{winShow($('bmw'),true);await dmPoint('#gtat');dmRip();await dW(900);await dmPoint('#gtsg');dmRip();await dW(900);winShow($('bmw'),false);}catch(_){}
 /* 4. buka menu */
 await dmCap(S+' 4','Buka Edit Otomatis → 7','Menu langkah ketujuh: Optimasi pit shell (pendalaman + pushback).');await dmClick('#mbea',{after:500});
 {const it=CM?[...CM.children].find(e=>/Optimasi pit shell/.test(e.textContent)):null;if(it)await dmClick(it,{after:400});else edOpen(6);}try{cmClose();}catch(_){}dmWin('edw7');
 /* 5. poligon area */
 await dmCap(S+' 5','Gambar poligon area','Batas wilayah yang boleh diperluas (pushback & pendalaman) — di sini seluruh sekeliling pit.');await dmCam(PL,1300);
 const Z=(window.__DWZ||[[-330,-230],[330,-230],[330,230],[-330,230]]).map(q=>DP(q[0],q[1]));await dmPoint('#pshpg');dmRip();await dmDraw(Z,true,220);dmDrawClear();window.__PS3.shell.poly([Z]);await dW(500);dmWin('edw7');await dmPoint('#pshpi');await dW(700);
 /* 6. ekonomi */
 await dmCap(S+' 6','Parameter ekonomi','Harga emas, recovery, cut-off, biaya proses per ton ore, biaya tambang per ton, SG pengganti.');
 for(const [id,v] of [['pshhg','3000'],['pshrc','80'],['pshco','0.5'],['pshpr','25'],['pshmn','3'],['pshsg','2.7']])await dmIsi(id,v);
 /* 7. geometri */
 await dmCap(S+' 7','Parameter geometri','Sudut lereng, lebar lantai minimum, SR maksimum, level pola lereng, ukuran blok kubus, kedalaman di bawah lantai.');
 for(const [id,v] of [['pshang','45'],['pshw','25'],['pshsr','4'],['pshlv','1'],['pshb','10'],['pshd','40']])await dmIsi(id,v);
 /* 8. hitung */
 await dmCap(S+' 8','Hitung shell','Pencarian lantai pushback (logika kajian Z4): tiap RL & tiap komponen lantai dicoba dengan min-cut.');await dmClick('#pshgo');await tunggu();
 await dmCap(S+' 8','Membaca tabel kandidat lantai','Baris tebal = nilai terbesar dengan SR di bawah batas; garis hitam = shell bertangga di 3D.');lihat('pshres');await dW(500);await dmPoint('#pshres');await dmCam(VW,1400);await dmOrbit(60,2600);
 /* 9. bandingkan shell */
 const R0=window.__PS3.shell.sum();
 if(R0&&R0.best>=0){const kecil=R0.kand.findIndex((s,k)=>k!==R0.best);if(kecil>=0){await dmCap(S+' 9','Bandingkan kandidat lantai lain','Klik baris lain: lantai di RL berbeda memberi bentuk, tonase dan SR berbeda.');dmWin('edw7');
   lihat('pshres');await dW(400);await dmClick('#pshres [name=pshsel][value="'+kecil+'"]');await dmCam(VW,1200);await dW(1400);dmWin('edw7');await dmClick('#pshres [name=pshsel][value="'+R0.best+'"]');await dW(900);}}
 /* 10. area rugi */
 await dmCap(S+' 10','Bila area rugi','Biaya tambang dinaikkan ekstrem: shell tidak dibentuk, Pit Studio menyebut penyebab & saran.');dmWin('edw7');await dmIsi('pshmn','400');await dmClick('#pshgo');await tunggu();lihat('pshres');await dW(500);await dmPoint('#pshres .warn');await dW(2600);
 await dmCap(S+' 10','Kembali ke biaya normal','Biaya tambang 3 USD/t, hitung ulang.');await dmIsi('pshmn','3');await dmClick('#pshgo');await tunggu();
 /* 11. jadikan desain */
 if(!$('pshds').disabled){await dmCap(S+' 11','Jadikan desain','Lantai shell menjadi dasar pit final; bench, berm & jalan dibangun ke atas sampai topografi.');lihat('pshds');await dW(400);await dmClick('#pshds');await dW(1200);dmWin('edw7');lihat('pshdr');await dW(500);await dmPoint('#pshdr');
  await dmCap(S+' 11','Desain vs shell','Ore, SR dan nilai desain dibandingkan dengan shell optimumnya.');await dW(1800);
  await dmCap(S+' 11','Ekspor shell STR/DTM','Permukaan shell + outline crest & lantai untuk Surpac, dengan cek volume (< 1%).');lihat('pshex');await dW(400);await dmPoint('#pshex');dmRip();pshEksporUI(false);await dW(600);lihat('pshxr');await dmPoint('#pshxr');await dW(1800);
  /* 12. hasil */
  await dmCap(S+' 12','Hasil desain','String bench, berm, lantai & jalan siap diedit, diterima, dan diekspor STR/DTM.');dmWin();await dmCam(VW,1400);await dmOrbit(140,5200,0.08);
  await dmCap(S+' 12','Laporan block model','Grade × Tonnage pit hasil edit diperbarui otomatis: ore tambahan & SR baru.');try{await dmPoint('#agbar');}catch(_){}await dW(2200);}
 /* 13. kaji ulang pit final (0.1.41): block model diperbarui → sisa pit final di bawah as-built dinilai ulang, shell boleh mengecil */
 try{await dmCap(S+' 13','Kaji ulang pit final','Block model diperbarui? Mode Kaji ulang menilai ulang sisa pit final di bawah topografi as-built — pit boleh mengecil (shrinkage).');
  dmWin('edw7');lihat('pshmd');await dW(400);await dmPoint('#pshmd');dmRip();{const e=$('pshmd');e.value='ulang';e.dispatchEvent(new Event('change'));}await dW(900);
  await dmCap(S+' 13','Hitung ulang','Hanya blok di atas topografi as-built yang dianggap tergali; blok lain di dalam pit final boleh dibuang bila rugi.');await dmClick('#pshgo');await tunggu();lihat('pshres');await dW(500);await dmPoint('#pshres');await dW(1600);
  if(!$('pshds').disabled){await dmCap(S+' 13','Jadikan desain baru (dari lantai shell)','Desain baru dibangun dari lantai shell ke atas, lalu dibandingkan dengan pit final lama.');lihat('pshds');await dW(400);await dmClick('#pshds');await dW(1200);dmWin('edw7');lihat('pshdr');await dW(500);await dmPoint('#pshdr');await dW(2200);
   dmWin();await dmCam(VW,1400);await dmOrbit(90,3600,0.08);}}
 finally{try{const e=$('pshmd');e.value='push';e.dispatchEvent(new Event('change'));}catch(_){}}
 dmWin();}});}catch(_){}
