// Kunci jawaban Play-Doh (a14 pdApply → runResize dengan ED.brush) Pit Studio HTML 0.1.45: demo K Buat pit → edLoad → sapuan
// di tepi lantai / dinding (titik sapuan disimpan sebelum densify 2 m). Disimpan: masukan L, zona, keluaran ED.out (S, foot, zmin, n, vol), lastResize.
// Pakai: node ekspor_kuas.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R=[];
 // [nama, jalan, dorong/tarik, d, r, sapuan (pecahan kotak lantai 0..1; di luar 0..1 = dinding)]
 const SK=[['dorong_8',true,'push',8,30,[[1.1,0.2],[1.15,0.5],[1.1,0.8]]],['dorong_5_satu_titik',true,'push',5,25,[[0.5,1.3]]],['tarik_3',true,'shrink',3,25,[[1.05,0.4],[1.05,0.7]]],['dorong_tanpa_jalan_12',false,'push',12,40,[[-0.3,0],[-0.3,1],[0.2,1.4]]],['tarik_tanpa_jalan_4',false,'shrink',4,12,[[0.3,-0.4],[0.8,-0.4]]],['tarik_kuat_lebar',false,'shrink',40,25,[[1.05,0.4],[1.05,0.7]]],['tarik_terlalu_kuat',true,'shrink',60,80,[[1.05,0.2],[1.05,0.8]]],['dorong_minimum',false,'push',0.5,3,[[1,0.5]]]];
 for(const [nm,ron,kind,d,rk,fr] of SK)R.push(await T(`(()=>{$('rOn').checked=${ron};runNew();const r=curR();
  const L=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(L,'uji',r);ED.lastResize=null;ED.out=null;ED.dzone=null;
  const f=edFloor();let x0=1e9,x1=-1e9,y0=1e9,y1=-1e9;for(const q of f.S)for(const p of q.pts){x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}
  const Z=${JSON.stringify(fr)}.map(q=>[x0+(x1-x0)*q[0],y0+(y1-y0)*q[1]]);ED.brush={pts:densify(Z.map(p=>[p[0],p[1],0]),2).map(p=>[p[0],p[1]]),r:${rk}};
  let galat=null,res=null;try{res=runResize('${kind}',${d});}catch(e){galat=e.message;}ED.brush=null;
  const o=ED.out;
  return {nm:'${nm}',ron:${ron},kind:'${kind}',d:${d},r:${rk},L,Z,galat,res,
   out:o&&{S:o.S.map(s=>({t:s.t,z:s.z,pts:s.pts,closed:!!s.closed,flat:!!s.flat})),foot:o.foot,zmin:o.zmin,n:o.kpi.n,vol:o.vol.tot}};})()`));
 for(const r of R)console.log(r.nm,'out',r.out&&r.out.S.length,'n',r.out&&r.out.n,r.galat||'',JSON.stringify(r.res));
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
