// Kunci jawaban a18 "Bandingkan ramp di luar poligon" (roRun: cara A + cara B) Pit Studio HTML 0.1.45 pada topografi demo K.
// Cache topoAbove (BASE._ta) dan geometri area (BASE.PA) disegarkan sebelum tiap runNew: di HTML keduanya masih milik poligon lama
// saat poligon diperluas (jalan dimulai di tepi poligon lama), sehingga hasilnya berbeda dari project yang sama yang dibuka ulang
// (cacat HTML, dicatat di MIGRASI.md). Percobaan kedua cara B (pintu bebas) juga dimulai dari desain sekarang: roRunB HTML membaca
// curR() yang saat itu masih berisi percobaan terkunci terakhir. Pit Rust = pit project yang dibuka ulang.
// Pakai: node ekspor_ramp_luar.js <ps_T.html> <k.pit.json> <keluaran.json.gz> <stg.pit.json>   (ONLY=nama,nama → sebagian, digabung; 4 halaman sekaligus)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const BS=[[500700,9100480],[501060,9100500],[501080,9100720],[500720,9100700]];
const VEIN=[[500650.8,9100465.6],[500739.2,9100533.2],[500853.6,9100574.1],[500928.8,9100634.5],[501002.5,9100662.3]]; // garis urat: hanya cara A yang berlaku
const B=(mode,z,src,x)=>Object.assign({kind:'poly',src,z,mode,extra:[]},x||{});
const SK={
 top_pl:{base:B('top',330,PL)},
 top_pl_zmin:{base:B('top',330,PL,{zBot:290})},
 top_bs:{base:B('top',320,BS,{zBot:290})},
 top_urat:{base:{kind:'line',src:VEIN,z:300,mode:'top',extra:[]}},
 topo_pl:{base:B('topo',240,PL)},
 topo_bs:{base:B('topo',240,BS,{zBot:300})},
 topo_pl_cw:{base:B('topo',240,PL,{zBot:290}),dir:-1},
 // `stg` = jenis desain Staging (project ke-2: stg.pit.json, dengan batas pit final)
 stg_top:{stg:1,base:B('top',330,PL,{zBot:290})},
 stg_topo:{stg:1,base:B('topo',240,[[500879,9100472],[501099,9100511],[501077,9100641],[500857,9100602]],{zBot:280})},
 stg_topo_pl:{stg:1,base:B('topo',240,PL)},
};
(async()=>{const [html,kp,out,sp]=process.argv.slice(2);const b=await chromium.launch(),R=process.env.ONLY&&fs.existsSync(out)?JSON.parse(zlib.gunzipSync(fs.readFileSync(out))):{},Q=Object.keys(SK).filter(n=>!process.env.ONLY||process.env.ONLY.split(',').includes(n));
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const j=JSON.parse(fs.readFileSync(sk.stg?sp:kp,'utf8'));j.rOn=true;if(sk.stg){j.mode='stage';j.stg={base:sk.base};}else j.base=sk.base;j.dir=sk.dir||1;const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(sk.stg?14000:3500);fs.unlinkSync(f);const t0=Date.now();
  R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(()=>{const _r=runNew;runNew=function(){try{delete BASE._ta;if(BASE.PA)BASE.PA=BASE.P;}catch(_){}return _r.apply(this,arguments);};const _b=roRunB;roRunB=function(){if(window.__ROFREE)runNew();return _b.apply(this,arguments);};$('rOn').checked=true;
   try{if(BASE.mode==='topo')BASE.src3=drape(BASE.src.map(p=>[p[0],p[1],0]));runNew();const c=roRun();const A=RO.res;return {cmp:c,ring:c.method==='B'?RO.ring:null,ent:c.method==='B'?RO.ent:null,rob:window.__ROB||'',A:A&&{S:A.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),vol:A.vol.tot}};}catch(e){return {err:e.message};}})()`));
  const r=R[nm],c=r.cmp;console.log(nm,((Date.now()-t0)/1000).toFixed(0)+'s',r.err||[c.method,'lantai',c.ain.toFixed(0),'→',c.aout.toFixed(0),'vol',c.vin.toFixed(0),'→',c.vout.toFixed(0),'keluar',c.oD.toFixed(1),JSON.stringify([c.tI,c.tO]),c.lab,'|',c.noteB||'',r.rob].join(' '),dlg.join(' | '));await p.close();};
 await Promise.all([0,1,2,3].map(async()=>{while(Q.length)await satu(Q.shift());}));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
