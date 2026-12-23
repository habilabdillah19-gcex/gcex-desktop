// Kunci jawaban "Kerapian string & permukaan" (a11 tidyGet) + "Cari pengaturan yang lebih rapi" (tidySearch, a19 tidyMore, a21) HTML 0.1.45.
// Cache topoMask (TMK) dan topoAbove (BASE._ta) dikosongkan sebelum tiap runNew: di HTML keduanya tetap milik pengaturan pertama saat
// sudut / bentuk ujung urat diganti, dan batas staging (FIN) tetap dibangun dengan sudut lama (di sini dibangun ulang), sehingga angka yang diuji beda dari project yang disimpan dengan pengaturan itu lalu dibuka ulang.
// Pakai: node ekspor_rapi.js <ps_T.html> <k.pit.json> <stg.pit.json> <dua.pit.json> <keluaran.json.gz>   (ONLY=nama,nama → ditambahkan ke berkas lama; 3 halaman sekaligus)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const B=(mode,z,src,x)=>Object.assign({kind:'poly',src,z,mode,extra:[]},x||{});
const SK={
 urat_bot:{f:0,ubah:{rOn:true}},
 pl_top:{f:0,ubah:{rOn:true,base:B('top',330,PL,{zBot:290})}},
 pl_topo:{f:0,ubah:{rOn:true,base:B('topo',240,PL,{zBot:290})}},
 pl_bulat:{f:0,ubah:{rOn:false,cor:'round',base:B('bot',270,PL)}},
 dua:{f:2,ubah:{rOn:true}},
 stg:{f:1,ubah:{rOn:true},stage:true},
};
(async()=>{const [html,...a]=process.argv.slice(2),out=a.pop();const b=await chromium.launch(),R=process.env.ONLY&&fs.existsSync(out)?JSON.parse(zlib.gunzipSync(fs.readFileSync(out))):{},Q=Object.keys(SK).filter(n=>!process.env.ONLY||process.env.ONLY.split(',').includes(n));
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const j=Object.assign(JSON.parse(fs.readFileSync(a[sk.f],'utf8')),sk.ubah);const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(3500);fs.unlinkSync(f);const t0=Date.now();
  if(sk.stage)await p.evaluate(l=>{window.__FL=l;},j.fin.L);
  const e=await p.evaluate(s=>window.__T(s),`(()=>{try{${sk.stage?"clickMode('stage');":''}
   const _r=runNew;runNew=function(){try{TMK=null;}catch(_){}try{for(const q of areas())delete q._ta;}catch(_){}if(window.__FL)finFromL(window.__FL,'fin');return _r.apply(this,arguments);};runNew();tidySearch();return '';}catch(e){return e.message;}})()`);
  if(!e)await p.waitForFunction(()=>window.__T('!TIDY_BUSY&&!!TIDY_RES'),null,{timeout:900000,polling:500});
  R[nm]=Object.assign({},sk,{err:e},await p.evaluate(s=>window.__T(s),`(()=>{const T=TIDY_RES;return T&&{best:T.best,rows:T.rows.map(r=>({nm:tidyNm(r.o),o:r.o,err:r.err,c:r.c}))};})()`));
  const r=R[nm];console.log(nm,((Date.now()-t0)/1000).toFixed(0)+'s',e,'best',r.best,dlg.join(' | '));for(const q of r.rows||[])console.log('  ',q.nm,q.err||JSON.stringify([q.c.zj,q.c.brk,q.c.dang,q.c.crossDz,q.c.noReason,q.c.wavy,q.c.rr,q.c.step,Math.round(q.c.vol),q.c.zf]));fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));/* simpan tiap skenario: proses panjang */await p.close();};
 await Promise.all([0,1,2].map(async()=>{while(Q.length)await satu(Q.shift());}));
 await b.close();})();
