// Kunci jawaban Edit pit → Perdalam (a6 runDeepen) Pit Studio HTML 0.1.39: demo K Buat pit → "pakai hasil Desain baru"
// (efrom → edLoad) → runDeepen ke beberapa RL target (dengan/tanpa jalan). Disimpan: masukan L, S (oldS + ktRestore), est,
// rampMeasure, keluaran ED.out (S, foot, zmin), peringatan.  Pakai: node ekspor_perdalam.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out,sel]=process.argv.slice(2);/* sel='h2': kedalaman bukan kelipatan tinggi bench (a52, HTML 0.1.45) */const SK=sel&&sel!=='h2'?[[sel,true,15]]:/* nama lain: satu skenario 15 m dari project yang diberikan */sel==='h2'?[['h2_jalan_12',true,12],['h2_jalan_4',true,4],['h2_tanpa_jalan_18',false,18]]:[['jalan_10',true,10],['jalan_25',true,25],['tanpa_jalan_15',false,15]];const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R=[];
 for(const [nm,ron,dz] of SK)R.push(await T(`(()=>{$('rOn').checked=${ron};runNew();const r=curR();
  const L=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(L,'uji',r);
  const f=edFloor();const zt=f.z-${dz};let ms=null;
  const _rm=rampMeasure;rampMeasure=function(){const x=_rm.apply(this,arguments);ms=x;return x;};
  let galat=null;try{runDeepen(f,zt);}catch(e){galat=e.message;}finally{rampMeasure=_rm;}
  const o=ED.out;const res=$('edres').innerText;
  return {nm:'${nm}',ron:${ron},L,zt,S:ED.base.S.map(s=>({z:s.z,flat:s.flat,pure:s.pure,closed:s.closed,area:s.area,pts:s.pts})),est:{H:ED.est.H,A:ED.est.A,B:ED.est.B,N:ED.est.N,zref:ED.zref},
   ms,galat,out:o&&{S:o.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:o.foot,zmin:o.zmin,n:o.kpi.n,vol:o.vol.tot},res};})()`));
 for(const r of R)console.log(r.nm,'S',r.S.length,'out',r.out&&r.out.S.length,r.galat||'',JSON.stringify(r.ms),r.res.slice(0,300).replace(/\n/g,' | '));
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
