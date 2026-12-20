// Kunci jawaban staging (tahap 10) dari Pit Studio HTML 0.1.39.
// 1) buka project demo K (k.pit.json), Buat pit (pit final dengan jalan) → L = string pit final
// 2) tulis project staging stg.pit.json: fin = {nm, L}, stg = area staging (urat K bagian awal), mode = stage
// 3) buka stg.pit.json (HTML: finFromL) lalu rekam FIN (level, footP, grid raster) dan limAt / rasSec di banyak RL
// Pakai: node ekspor_stage.js <ps_html_dengan___T> <k.pit.json> <folder_keluaran>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib'),path=require('path');
(async()=>{const [html,kp,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);
 await p.setInputFiles('#pjo',kp);await p.waitForTimeout(2600);
 const L=await T(`(()=>{$('rOn').checked=true;runNew();return curR().S.map(s=>s.pts);})()`);
 const pj=JSON.parse(fs.readFileSync(kp,'utf8'));const s=pj.base.src;
 pj.fin={nm:'Pit final K',L};pj.stg={base:{kind:'line',src:s.slice(0,3),z:240,mode:'bot',extra:[]},rstart:null,srl:'',zmax:''};pj.mode='stage';
 const fp=path.join(out,'stg.pit.json');fs.writeFileSync(fp,JSON.stringify(pj));
 await p.setInputFiles('#pjo',fp);await p.waitForTimeout(4000);
 // varian 'potong': string bench di atas RL 290 dipangkas (30 % titik awal dibuang, cincin ditutup tali lurus) dan jalan di atas RL 290 dipotong —
 // seperti pit final Surpac yang dipotong topografi; memicu level bertambal (cum) dan koridor tepi jalan terbuka
 const cut=L=>{const o=[];for(const s of L){const z0=Math.min(...s.map(p=>p[2])),z1=Math.max(...s.map(p=>p[2]));
  if(z1-z0<0.3){if(z0>=290&&s.length>8){const a=Math.floor(s.length*0.3),q=s.slice(a,s.length-1);q.push(q[0].slice());o.push(q);}else o.push(s);}
  else{let cur=[];for(const p of s){if(p[2]<=290)cur.push(p);else{if(cur.length>1)o.push(cur);cur=[];}}if(cur.length>1)o.push(cur);}}return o;};
 const R={};
 for(const [v,LL] of [['asli',null],['potong',cut(L)]]){
 R[v]=await T(`(()=>{const LL=${JSON.stringify(LL)};if(LL)finFromL(LL,'potong');const C=P=>P?P.map(r=>r.map(q=>[q.X,q.Y])):null;
  FIN.rc=new Map();FIN.rs=null;FIN.cum=null;// cache segar: hasil limAt/rasSec bergantung urutan panggilan
  const lv=FIN.lv.map(l=>({z:l.z,P:C(l.P),C:C(l.C)}));const G=FIN.rg.G;
  const lim=[];for(let z=FIN.zmin-5;z<=FIN.zmax+12.6;z+=2.5)for(const k of ['T','C'])lim.push({z,k,L:C(limAt(z,k))});
  for(const l of FIN.lv)for(const k of ['T','C'])lim.push({z:l.z,k,L:C(limAt(l.z,k))});
  const ras=[];for(const z of [240,245,242.5,251,263.7,263.701,263.704,280,301.2])ras.push({z,P:C(rasSec(z))});
  return {L:LL,O,mode:MODE,lv,footP:C(FIN.footP),zmin:FIN.zmin,zmax:FIN.zmax,grid:LL?null:{nx:G.nx,ny:G.ny,x0:G.x0,y0:G.y0,cell:G.cell,Z:Array.from(G.Z).map(v=>isFinite(v)?v:null)},
   lim,ras,patched:[...(FIN.patched||[])],snap:$('sfsnap').value};})()`);
 console.log(v,'lv',R[v].lv.length,'lim',R[v].lim.length,'patched',R[v].patched.join(','));}
 fs.writeFileSync(path.join(out,'fin_k.json.gz'),zlib.gzipSync(JSON.stringify(R),{level:9}));
 console.log(errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
