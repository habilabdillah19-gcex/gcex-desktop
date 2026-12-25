// Kunci jawaban Edit Manual (a14 MWOP, a56 putCut / smbJoin, a65 ekDo, a20 Trim & Overcut) Pit Studio HTML 0.1.45: demo K Buat pit
// (jalan) → edLoad → pilihan string → operasi. Disimpan: L masukan (bersama), pilihan, op, string & pilihan sesudahnya, label riwayat.
// Pakai: node ekspor_manual.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const errs=[];
 // 3 halaman paralel: tiap skenario memanggil edLoad dua kali (bangun ulang permukaan)
 const buka=async()=>{const p=await b.newPage({viewport:{width:1600,height:900}});p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
  return s=>p.evaluate(s=>window.__T(s),s);};const TT=await Promise.all([buka(),buka(),buka()]);
 // L0: string pit + variasi (garis terbuka dekat, celah, jalan) supaya setiap cabang terpicu
 const JD=`(()=>{$('rOn').checked=true;runNew();const r=curR();window.__L0=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(__L0,'uji',r);const S=mwS();
  const cl=S.map((s,i)=>i).filter(i=>S[i].closed&&S[i].flat),op=S.map((s,i)=>i).filter(i=>!S[i].closed);
  return {L:__L0,cl,op,n:S.map(s=>s.pts.length)};})()`;const DD=await Promise.all(TT.map(T=>T(JD))),dasar=DD[0];
 const {cl,op,n}=dasar,c1=cl[3],c2=cl[cl.length-2],top=cl[cl.length-1],o1=op.find(i=>n[i]>12),o2=op.filter(i=>i!==o1&&n[i]>6)[0];
 // siap = ubah string sebelum operasi (menciptakan celah / potongan terbuka); op = panggilan MWOP; pv = titik untuk mode pilih titik
 const SK=[
  ['sambung',[],[o1,o2],`_join()`],['sambung_poligon',[],[c1,o1],`_join()`],['sambung_satu',[],[o1],`_join()`],
  ['sambung_ujung',[],[],`smbJoin({i:${o1},j:0},{i:${o2},j:${n[o2]-1}})`],['tutup_ujung',[],[],`smbJoin({i:${o1},j:0},{i:${o1},j:${n[o1]-1}})`],
  ['putus_ruas_poligon',[],[],`putCut({si:${c1},i:4})`],['putus_ruas_garis',[],[],`putCut({si:${o1},i:5})`],['putus_ruas_awal',[],[],`putCut({si:${o1},i:0})`],
  ['putus_titik_poligon',[],[],`ekDo('brk',{si:${c1},vi:6})`],['putus_titik_garis',[],[],`ekDo('brk',{si:${o1},vi:4})`],
  ['potong_poligon',[],[c1],`_pv('cut',[{si:${c1},vi:3},{si:${c1},vi:9}])`],['potong_garis',[],[o1],`_pv('cut',[{si:${o1},vi:8},{si:${o1},vi:3}])`],['potong_beda',[],[o1,o2],`_pv('cut',[{si:${o1},vi:1},{si:${o2},vi:3}])`],
  ['potong_garis_ujung',[],[o1],`_pv('cut',[{si:${o1},vi:0},{si:${o1},vi:4}])`],
  ['luruskan',[],[c1],`_pv('straight',[{si:${c1},vi:2},{si:${c1},vi:8}])`],['luruskan_kosong',[],[c1],`_pv('straight',[{si:${c1},vi:2},{si:${c1},vi:3}])`],
  ['poligon',[],[o1,o2],`MWOP.close()`],['poligon_sudah',[],[c1],`MWOP.close()`],
  ['kurangi',[],[c1,o1],`$('mwred').value=1.5;MWOP.reduce()`],['perapat',[],[c1,o1],`$('mwden').value=1.3;MWOP.dens()`],['haluskan',[],[c1,o1],`$('mwsm').value=3;MWOP.smooth()`],
  ['offset_salin',[],[c1,o1],`$('mwoff').value=6;$('mwodz').value=-2.5;$('mwocp').checked=true;MWOP.offset()`],['offset_dalam',[],[c2],`$('mwoff').value=-7.5;$('mwodz').value=0;$('mwocp').checked=false;MWOP.offset()`],
  ['offset_habis',[],[c1],`$('mwoff').value=-900;$('mwocp').checked=false;MWOP.offset()`],['offset_garis',[],[o1],`$('mwoff').value=-4;$('mwodz').value=1;$('mwocp').checked=false;MWOP.offset()`],
  ['proj_rl',[],[o1],`$('mwpm').value='rl';$('mwprl').value=251.5;MWOP.proj()`],['proj_topo',[],[c1,o1],`$('mwpm').value='topo';MWOP.proj()`],['proj_pit',[],[top,o1],`$('mwpm').value='pit';MWOP.proj()`],
  ['balik',[],[c1,o1],`MWOP.rev()`],['hapus',[],[o1,c2],`MWOP.del()`],['kosong',[],[],`MWOP.rev()`],
  ['geser',[],[o1,c1],`$('mwmx').value=3.5;$('mwmy').value=-2;$('mwmz').value=0.5;MWOP.move()`],['salin',[],[c1],`$('mwmx').value=3.5;$('mwmy').value=-2;$('mwmz').value=0.5;MWOP.dup()`],['geser_nol',[],[c1],`$('mwmx').value=0;$('mwmy').value=0;$('mwmz').value=0;MWOP.move()`],
  ['perbaiki',[[o1,2.2,-1.1],[o2,-1.5,1.7]],[],`$('mwfx').value=3;MWOP.autofix()`],['perbaiki_celah_besar',[[o1,2.2,-1.1]],[],`$('mwfx').value=1.2;MWOP.autofix()`],
  ['trim_dalam',[],[c1],`$('mwtrm').value='dalam';$('mwtrk').checked=true;MWOP.trim()`],['trim_luar_buang',[],[c2],`$('mwtrm').value='luar';$('mwtrk').checked=false;MWOP.trim()`],
  ['trim_gambar',[],[],`TRM.pts=_kotak();$('mwtrm').value='dalam';$('mwtrk').checked=true;MWOP.trim()`],['trim_tanpa',[],[],`$('mwtrm').value='dalam';MWOP.trim()`],
  ['overcut',[['naik',6]],[],`$('mwoct').value=0.3;$('mwocb').checked=true;MWOP.over()`],['overcut_tanpa_batas',[['naik',12]],[],`$('mwoct').value=1;$('mwocb').checked=false;MWOP.over()`]];
 for(const T of TT)await T(`(()=>{window._join=()=>{SMB.on=false;return MWOP.join();};window._pv=(k,pv)=>{MWOP[k]();const cb=MWS.ppick.cb;MWS.ppick=null;MWS.pick=false;cb(pv);};window._kotak=()=>{const s=mwS()[${c2}];let x=0,y=0;const m=s.pts.length-1;for(let i=0;i<m;i++){x+=s.pts[i][0];y+=s.pts[i][1];}x/=m;y/=m;return [[x,y-400],[x+500,y-400],[x+500,y+30],[x,y+30]];};return 1;})()`);
 const R=new Array(SK.length);let nx=0;await Promise.all(TT.map(async T=>{while(nx<SK.length){const q=nx++,[nm,siap,sel,js]=SK[q];R[q]=await T(`(()=>{const L=__L0.map(s=>s.map(p=>p.slice()));for(const q of ${JSON.stringify(siap)}){if(q[0]==='naik'){for(const s of L)for(const p of s)p[2]+=q[1];}else{const s=L[q[0]],a=s[0];s[0]=[a[0]+q[1],a[1]+q[2],a[2]];}}
  edLoad(L,'uji');MWS.sel=${JSON.stringify(sel)};MWS.pv=[];SEG.s=null;const kotak=${nm==='trim_gambar'}?_kotak():null;let galat=null;const n0=EH.st.length;$('mwinf').innerHTML='';EH.next=null;
  const nm0=EH.st[EH.i];const lepas=looseEnds(mwS(),1).map(e=>[e.i,e.j,e.d]);try{${js}}catch(e){galat=e.message;}const ub=EH.st[EH.i]!==nm0;
  return {nm:'${nm}',siap:${JSON.stringify(siap)},sel:${JSON.stringify(sel)},js:${JSON.stringify(js)},kotak,lepas,galat,ubah:ub,label:ub?EH.st[EH.i].label:null,out:ub?mwS().map(s=>s.pts):null,sel1:ub?MWS.sel:null,info:$('mwinf').innerText.slice(0,400)};})()`);}}));
 // string yang tidak berubah disimpan sebagai indeks supaya kunci kecil
 const K=dasar.L.map(s=>JSON.stringify(s)),ix=new Map(K.map((k,i)=>[k,i]));for(const r of R)if(r.out)r.out=r.out.map(s=>{const i=ix.get(JSON.stringify(s));return i===undefined?s:i;});
 for(const r of R)console.log(r.nm,'|',r.label||'-','| n',r.out&&r.out.length,'baru',r.out&&r.out.filter(x=>typeof x!=='number').length,'sel',JSON.stringify(r.sel1),'lepas',r.lepas.length,'|',(r.galat||r.info).slice(0,160).replace(/\n/g,' '));
 const s=JSON.stringify({L:dasar.L,o1,o2,c1,c2,top,n,R});fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
