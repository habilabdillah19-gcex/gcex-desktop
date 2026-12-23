// Kunci jawaban multi-area (BASE.extra, a3 "Tambah area pit lain") Pit Studio HTML 0.1.44: demo K tanpa jalan + area
// poligon tambahan (fiktif) di project, dibuka lewat Buka project, runNew. Disimpan: extra, string S, volume volOf.
// DEBUG=1: varian dua_area mentah / hanya satu tahap (+) / tanpa satu tahap (−) perapian string untuk melacak selisih.
// Pakai: node ekspor_multi.js <ps_html_dengan___T> <k.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const ling=(cx,cy,rx,ry,n)=>Array.from({length:n},(_,i)=>{const t=i/n*2*Math.PI;return [cx+rx*Math.cos(t)+(i%3?0:6),cy+ry*Math.sin(t)];});
const MENTAH=['__NOSMS','__NODW','__NODWF','__NODJ','__NOBERMFIX','__NOPOL','__NONEST3','__NONEST2','__NODESPIKE','__NODEDUP','__NOSTUB','__NOSTUB2','__NOHOOK'];
const VEIN=[[500650.77880928316,9100465.552480625],[500739.1626569348,9100533.208193423],[500853.5816495951,9100574.06518938],[500928.80175881844,9100634.5295191],[501002.5268795705,9100662.271302931]];
// urat demo K digeser tegak lurus jurus umum (arah SW→NE) sejauh d m; ujung dipotong 15 % agar urat lebih pendek
const geser=d=>{const a=VEIN[0],b=VEIN[VEIN.length-1],L=Math.hypot(b[0]-a[0],b[1]-a[1]),nx=-(b[1]-a[1])/L,ny=(b[0]-a[0])/L;return VEIN.slice(1).map(p=>[p[0]+nx*d,p[1]+ny*d]);};
const SKEN0={
 dua_area:[{kind:'poly',src:ling(500960,9100470,45,30,10)}],
 rl_beda:[{kind:'poly',src:ling(500700,9100660,40,35,9),z:260}],
 tumpang:[{kind:'poly',src:ling(500800,9100560,35,50,11),z:250}],
 atas_satu:[{kind:'poly',src:ling(500960,9100470,45,30,10),zTop:300}],
 atas_dua:[{kind:'poly',src:ling(500700,9100660,40,35,9),z:255,zTop:310}],
 urat_dekat:[{kind:'line',src:geser(30),vein:true,noRamp:true,w:15}],
 urat_jauh:[{kind:'line',src:geser(85),vein:true,noRamp:true,w:12}],
 urat_rl_lain:[{kind:'line',src:geser(-35),vein:true,noRamp:true,w:15,z:255}],
 tiga_area:[{kind:'poly',src:ling(500960,9100470,45,30,10)},{kind:'poly',src:ling(500700,9100660,40,35,9),z:255}],
};
const SKEN=Object.assign({},SKEN0,...['dua_area','rl_beda','tiga_area','urat_dekat','atas_dua'].map(k=>({[k+'_jalan']:SKEN0[k]})));
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const R={};
 for(const [nm0,ex] of Object.entries(SKEN))for(const mentah of [false,...(process.env.DEBUG?[true,'sms',...MENTAH.map(f=>'-'+f),...MENTAH.map(f=>'+'+f)]:[])]){if(mentah&&nm0!==(process.env.DBGNM||'dua_area'))continue;if(process.env.ONLY&&nm0!==process.env.ONLY)continue;if(process.env.HANYA&&mentah&&!(mentah===true||(typeof mentah==='string'&&mentah[0]==='+')))continue;if(process.env.TANPA&&mentah&&!(typeof mentah==='string'&&mentah[0]==='-'))continue;const nm=nm0+(typeof mentah==='string'&&mentah[0]==='+'?'_hanya'+mentah.slice(4):typeof mentah==='string'&&mentah[0]==='-'?'_tanpa'+mentah.slice(4):mentah==='sms'?'_sms':mentah?'_mentah':'');const j=JSON.parse(fs.readFileSync(pj,'utf8'));j.base.extra=ex;const jl=nm0.endsWith('_jalan');if(nm0.startsWith('atas_dua'))j.base.zTop=330;j.rOn=jl;const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.setInputFiles('#pjo',f);await p.waitForTimeout(2600);fs.unlinkSync(f);
  R[nm]=await p.evaluate(m=>window.__T(`(()=>{const MT=${JSON.stringify(m)};$('rOn').checked=MT.includes('__JALAN');for(const f of MT)window[f]=1;const C=P=>P.map(r=>r.map(q=>[q.X,q.Y]));try{runNew();}finally{for(const f of MT)delete window[f];}const X=curR();const B=X.B.map(b=>({zt:b.zt,zc:b.zc,berm:b.berm,toe:C(b.toe),crest:C(b.crest)}));const S=RES.S.map(s=>({t:s.t,z:s.z,pts:s.pts}));return {RI:(()=>{try{return rampsInit().map(r=>({nm:r.nm,ai:r.ai,pt:r.pt,strike:r.strike,dir:r.dir,z0:r.z0}));}catch(e){return e.message;}})(),rOn:$('rOn').checked,veinSep:BASE.veinSep||0,PA:BASE.extra.map(a=>C(a.PA||[])).concat([C(BASE.PA||[])]),cap:window.__PS3.cap&&window.__PS3.cap(),zTop:BASE.zTop,B,BP:C(BASE.P),extra:BASE.extra.map(a=>({kind:a.kind,src:a.src,z:a.z})),S,vol:volOf(RES).tot,warn:(RES.warn||[]).slice()};})()`),(typeof mentah==='string'&&mentah[0]==='+'?MENTAH.filter(f=>f!==mentah.slice(1)):typeof mentah==='string'&&mentah[0]==='-'?[mentah.slice(1)]:mentah==='sms'?MENTAH.filter(f=>f!=='__NOSMS'):mentah?MENTAH:[]).concat(nm0.endsWith('_jalan')?['__JALAN']:[]));
  R[nm].extra=ex;console.log(nm,'string',R[nm].S.length,'vol',Math.round(R[nm].vol));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log(errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
