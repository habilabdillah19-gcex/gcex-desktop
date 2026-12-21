// Kunci Edit pit → Perdalam dengan poligon sump (a6 runDeepen + ED.dzone, #edzr jalan ke sump, #edzf lantai minimum sump)
// Pit Studio HTML 0.1.39, demo K. Pakai: node ekspor_sump.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s);const R=[];
 // [nama, rOn, kedalaman, fraksi x zona (kiri..kanan), jalan ke sump, lantai sump]
 const SK=[['sump_jalan_10',true,10,[0.0,0.5],true,5],['sump_tanpa_jalan_10',true,10,[0.0,0.5],false,5],['sump_jalan_20',true,20,[0.3,0.9],true,10],
  ['sump_pit_tanpa_jalan',false,15,[0.2,0.6],true,5],['sump_luar',true,10,[1.5,2.0],true,5]];
 for(const [nm,ron,dz,fx,zr,zf] of SK)R.push(await T(`(()=>{$('rOn').checked=${ron};runNew();const r=curR();
  const L=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(L,'uji',r);ED.out=null;
  const f=edFloor();let x0=1e9,x1=-1e9,y0=1e9,y1=-1e9;for(const q of f.S)for(const p of q.pts){x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}
  const a=x0+(x1-x0)*${fx[0]},bb=x0+(x1-x0)*${fx[1]};const Z=[[[a,y0-30],[bb,y0-30],[bb,y1+30],[a,y1+30]]];ED.dzone=Z.map(r=>toC(r));
  $('edzr').checked=${zr};$('edzf').value=${zf};const zt=f.z-${dz};
  let galat=null;try{runDeepen(f,zt);}catch(e){galat=e.message;}const o=ED.out;ED.dzone=null;
  return {nm:'${nm}',ron:${ron},L,zt,Z,edzr:${zr},edzf:${zf},galat,res:$('edres').innerText,
   out:o&&{S:o.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:o.foot,zmin:o.zmin,n:o.kpi.n,vol:o.vol.tot}};})()`));
 for(const r of R)console.log(r.nm,'out',r.out&&r.out.S.length,'n',r.out&&r.out.n,r.galat||'',r.res.slice(0,250).replace(/\n/g,' | '));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));console.log(errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
