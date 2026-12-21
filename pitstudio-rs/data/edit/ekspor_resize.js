// Kunci jawaban Edit pit → Push Back / Shrinkage (a6 runResize) Pit Studio HTML 0.1.39: demo K Buat pit → edLoad → runResize
// (seluruh pit / di dalam poligon batas ED.dzone). Disimpan: masukan L, zona, keluaran ED.out (S, foot, zmin, n, vol), lastResize.
// Pakai: node ekspor_resize.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R=[];
 const SK=[['push_10',true,'push',10,0],['push_25',true,'push',25,0],['shrink_5',true,'shrink',5,0],['push_zona_15',true,'push',15,1],['shrink_zona_8',false,'shrink',8,1],['push_tanpa_jalan_12',false,'push',12,0],['shrink_2',true,'shrink',2,0],['shrink_tanpa_jalan_20',false,'shrink',20,0],['shrink_tanpa_jalan_6',false,'shrink',6,0],['push_40',true,'push',40,0],['push_tanpa_jalan_30',false,'push',30,0]];
 for(const [nm,ron,kind,d,zn] of SK)R.push(await T(`(()=>{$('rOn').checked=${ron};runNew();const r=curR();
  const L=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(L,'uji',r);ED.lastResize=null;ED.out=null;
  let Z=null;if(${zn}){const f=edFloor();let x0=1e9,x1=-1e9,y0=1e9,y1=-1e9;for(const q of f.S)for(const p of q.pts){x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}
   const cx=(x0+x1)/2,cy=(y0+y1)/2;Z=[[[x1-20,cy-60],[x1+250,cy-60],[x1+250,cy+60],[x1-20,cy+60]]];ED.dzone=Z.map(r=>toC(r));}else ED.dzone=null;
  let galat=null,res=null;try{res=runResize('${kind}',${d});}catch(e){galat=e.message;}
  const o=ED.out;
  return {nm:'${nm}',ron:${ron},kind:'${kind}',d:${d},L,Z,galat,res,
   out:o&&{S:o.S.map(s=>({t:s.t,z:s.z,pts:s.pts,closed:!!s.closed,flat:!!s.flat})),foot:o.foot,zmin:o.zmin,n:o.kpi.n,vol:o.vol.tot}};})()`));
 for(const r of R)console.log(r.nm,'out',r.out&&r.out.S.length,'n',r.out&&r.out.n,r.galat||'',JSON.stringify(r.res));
 const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
