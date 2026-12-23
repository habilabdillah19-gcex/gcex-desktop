// Kunci jawaban multi-area + staging (Pit Studio HTML): stg.pit.json (mode stage, pit final latihan) dengan BASE.extra dari
// skenario multi_k.json.gz, Buat staging (runNew) tanpa / dengan jalan → string, volume, keterangan.
// Pakai: node ekspor_multi_stage.js <ps_html_dengan___T> <stg.pit.json> <multi_k.json.gz> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,fp,mk,out]=process.argv.slice(2);const K=JSON.parse(zlib.gunzipSync(fs.readFileSync(mk)));
 const ling=(x,y,a,b,n)=>Array.from({length:n},(_,i)=>[x+a*Math.cos(2*Math.PI*i/n),y+b*Math.sin(2*Math.PI*i/n)]);
 const ekor=[{kind:'line',src:[[500928.8,9100634.5],[501002.5,9100662.3]],vein:true,noRamp:true,w:18}],atas=[{kind:'poly',src:ling(500960,9100640,28,18,10),z:265}];
 const SK={stg_luar:[K.dua_area.extra,false],stg_urat:[K.urat_dekat.extra,false],stg_ekor:[ekor,false],stg_atas:[atas,false],stg_ekor_jalan:[ekor,true],stg_atas_jalan:[atas,true]};
 const b=await chromium.launch();const R={};
 for(const [nm,[src,ron]] of Object.entries(SK)){const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
  p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
  await p.goto('file://'+html);await p.waitForTimeout(2000);
  const j=JSON.parse(fs.readFileSync(fp,'utf8'));j.stg.base.extra=src;j.rOn=ron;const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.setInputFiles('#pjo',f);await p.waitForTimeout(4000);
  R[nm]=await p.evaluate(ron=>window.__T(`(()=>{$('rOn').checked=${ron};let err=null;try{runNew();}catch(e){err=e.message;}
   if(err)return {err};const X=curR();const S=X.S.map(s=>({t:s.t,z:s.z,pts:s.pts}));return {rOn:${ron},extra:BASE.extra.map(a=>({kind:a.kind,src:a.src,z:a.z,vein:a.vein,noRamp:a.noRamp,w:a.w})),S,mode:MODE,vol:volOf(X).tot,warn:(X.warn||[]).slice()};})()`),ron);
  R[nm].extra=src;R[nm].rOn=ron;fs.unlinkSync(f);console.log(nm,R[nm].err||('string '+R[nm].S.length+' vol '+Math.round(R[nm].vol)),errs.join(' | ').slice(0,200));await p.close();}
 await b.close();fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R)));})();
