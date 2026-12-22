// Kunci jawaban Geoteknik per bench (a62) Pit Studio HTML 0.1.44: project demo K tanpa jalan, daftar bench diisi
// (__PS3.gb.fill = gbFill), beberapa baris diubah (Tipe berm Standar / Catch / Tanpa, Muka °, Berm m, Zona), lalu runNew.
// Disimpan per skenario: baris OVR per bench persis (NaN → kunci dihilangkan), string S hasil, volume volOf(RES).
// Pakai: node ekspor_geotek.js <ps_html_dengan___T> <k.pit.json> <geotek_k.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const SKEN=[
 ['isi_saja',[]],
 ['catch_tanpa',[[2,'bt','catch'],[5,'bt','none'],[8,'bt','catch']]],
 ['muka_berm',[[1,'A',55],[3,'bt','std'],[3,'_B',9],[6,'A',75],[10,'bt','std']]],
 ['zona',[[0,'zn','@z'],[4,'zn','@z'],[4,'bt','catch'],[7,'zn','@z'],[7,'A',60]]],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const R={};
 for(const [nm,ub] of SKEN){await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2600);
  R[nm]=await p.evaluate(a=>window.__T(`(()=>{const ub=${JSON.stringify(a)};$('rOn').checked=false;
   try{runNew();}catch(_){}OVR=OVR.filter(o=>!o.bench);if(ub.some(u=>u[2]==='@z')){SECT.length=0;SECT.push({nm:'Zona uji lemah',ring:[[0,0],[10,0],[10,10]],z0:NaN,z1:NaN,A:42,B:7,N:1});}window.__PS3.gb.fill();const zn=(window.SECT||[]).map(s=>s.nm);
   for(const [i,k,v] of ub)window.__PS3.gb.set(i,k,v==='@z'?zn[0]:v);
   const ovr=OVR.map(o=>{const q={};for(const k in o){const v=o[k];if(typeof v==='number'&&!isFinite(v))continue;q[k]=v;}return q;});
   runNew();const S=RES.S.map(s=>({t:s.t,z:s.z,pts:s.pts}));const v=volOf(RES);
   const sect=SECT.map(o=>{const q={};for(const k in o){const v=o[k];if(typeof v==='number'&&!isFinite(v))continue;q[k]=v;}return q;});return {ovr,sect,zona:zn,S,vol:v.tot,nb:window.__PS3.gb.rows().length};})()`),ub);
  console.log(nm,'bench',R[nm].nb,'string',R[nm].S.length,'vol',Math.round(R[nm].vol),'zona',R[nm].zona.join('|'));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log(errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
