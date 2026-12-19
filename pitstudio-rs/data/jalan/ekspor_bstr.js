// Kunci jawaban string bench dengan jalan (tahap 9b/9d) dari Pit Studio HTML 0.1.39: runNew() rOn=true, skenario sama dengan
// ekspor_jalan.js. Setiap panggilan benchStrings (pembungkus terluar) direkam per tingkat rantai pembungkusnya:
//   roadStubs(B) (a17, mengubah B.roads) → benchStrings a5 (=masukan strSmooth) → strSmooth (a16) → dewiggle a21 (=masukan dwFinal)
//   → dwFinal (a26) → djFinal (a27) → bermFix (a27) = keluaran; plus stCross / stBerm / stWave (a27) bila dipanggil (skor a92).
// Konteks per panggilan: indeks genUp (gu), penanda RDTMP / RDINW / CORNER.
// Pakai: node ekspor_bstr.js <ps_html_dengan___T> <k.pit.json> <keluaran.json[.gz]>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const SKEN=[
 ['k_jalan',``],
 ['k_jalan_bulat',``,pj=>{pj.cor='round';return pj;}],
 ['k_jalan_balik',``,pj=>{pj.dir='-1';return pj;}],
 ['k_jalan_lebar',``,pj=>{pj.prm.rW='16';pj.prm.rG='8';pj.rR='20';pj.rL='0';return pj;}],
 ['k_jalan_poligon',``,pj=>{pj.ovr=[];const c=[500900,9100600];const s=[];for(let i=0;i<7;i++){const t=i/7*2*Math.PI;s.push([c[0]+90*Math.cos(t)+(i%2?15:0),c[1]+60*Math.sin(t)]);}pj.base={kind:'poly',src:s,z:250,mode:'bot',extra:[]};return pj;}],
 ['k_jalan_tanpa_topo',``,pj=>{pj.topo=[];pj.pss='0';return pj;}],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];
 p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
 await p.goto('file://'+html);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);const R={};
 for(const [nm,mod,ubah] of SKEN){let f=pj;if(ubah){f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(ubah(JSON.parse(fs.readFileSync(pj,'utf8')))));}
  await p.setInputFiles('#pjo',f);await p.waitForTimeout(2600);if(ubah)fs.unlinkSync(f);
  R[nm]=await T(`(()=>{$('rOn').checked=true;${mod}
   const ser=(v,d)=>{d=d||0;if(d>12)return '…';if(typeof v==='number')return isFinite(v)?v:String(v);if(v===null||typeof v!=='object')return v;
    if(Array.isArray(v)){if(v.length&&v[0]&&typeof v[0]==='object'&&'X' in v[0])return v.map(q=>[q.X,q.Y]);return v.map(x=>ser(x,d+1));}
    if('X' in v&&'Y' in v)return [v.X,v.Y];const o={};for(const k of Object.keys(v)){if(v[k]===undefined||typeof v[k]==='function')continue;o[k]=ser(v[k],d+1);}return o;};
   const C=P=>P?P.map(r=>r.map(q=>[q.X,q.Y])):null;const flag=()=>({cor:CORNER,rdtmp:RDTMP,rdinw:RDINW});
   const snap=S=>S.map(s=>ser(s));const roadsB=B=>B.map(b=>(b.roads||[]).map(r=>ser(r)));
   const log=[];let gu=-1,cur=null,dep=0;
   const sv={benchStrings,roadStubs,strSmooth,dwFinal,djFinal,bermFix,stCross,stBerm,stWave,genUp};
   genUp=function(){gu++;return sv.genUp.apply(this,arguments);};
   benchStrings=function(B,floor){if(dep){return sv.benchStrings.apply(this,arguments);}dep++;
    cur={k:'bstr',gu,f:flag(),nB:B.length,floor:floor?ser(floor):null,
     Bx:B.map(b=>({rib:C(b._rib),toe0:b._toe0===undefined?'u':b._toe0===b.toe?'=':C(b._toe0),sp0:b._sp0===undefined?'u':b._sp0===b.toe?'=':C(b._sp0)})),lv:{}};log.push(cur);
    try{const S=sv.benchStrings.apply(this,arguments);cur.lv.akhir=snap(S);return S;}finally{dep--;cur=null;}};
   roadStubs=function(B){if(cur)cur.lv.rs0=roadsB(B);const n=sv.roadStubs.apply(this,arguments);if(cur){cur.lv.rs1=roadsB(B);cur.lv.rsn=ser(n);}return n;};
   strSmooth=function(S,EX){if(cur)cur.lv.dasar=snap(S);const r=sv.strSmooth.apply(this,arguments);if(cur)cur.lv.sm=snap(r);return r;};
   dwFinal=function(S){if(cur)cur.lv.dw=snap(S);const r=sv.dwFinal.apply(this,arguments);if(cur){cur.lv.dwf=snap(S);cur.lv.dwfr=ser(r);}return r;};
   djFinal=function(S){const r=sv.djFinal.apply(this,arguments);if(cur){cur.lv.djf=snap(S);cur.lv.djfr=ser(r);}return r;};
   bermFix=function(S){const r=sv.bermFix.apply(this,arguments);if(cur)cur.lv.bfxr=ser(r);return r;};
   stCross=function(S){const r=sv.stCross.apply(this,arguments);log.push({k:'stc',gu,f:flag(),r:ser(r)});return r;};
   stBerm=function(S){const r=sv.stBerm.apply(this,arguments);log.push({k:'stb',gu,f:flag(),r:ser(r)});return r;};
   stWave=function(S){const r=sv.stWave.apply(this,arguments);log.push({k:'stw',gu,f:flag(),r:{ns:r.ns,ne:r.ne,x:ser(r.x)}});return r;};
   try{runNew();}finally{for(const k in sv)eval(k+'=sv.'+k);}
   return {log,shfb:ser(window.__SHFB)};})()`);
  const r=R[nm];const n={};for(const e of r.log)n[e.k]=(n[e.k]||0)+1;console.log(nm,JSON.stringify(n),'shfb',JSON.stringify(r.shfb),'gu',Math.max(...r.log.map(e=>e.gu)));}
 // pemadatan: tingkat sm..akhir hanya string yang berubah dari tingkat sebelumnya {beda:[[i,string]]}; pts0 sama dengan pts
 // tingkat dasar → '='; rs0 dibuang (B.roads sudah diuji di jalan_k), rs1 hanya bila roadStubs mengubahnya.
 const sama=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
 for(const nm in R)for(const e of R[nm].log){if(e.k!=='bstr')continue;const L=e.lv,D=L.dasar;let prev=D;
  for(const k of ['sm','dw','dwf','djf','akhir']){const cur=L[k];if(cur.length!==prev.length)throw new Error(nm+' '+k+' jumlah string beda');
   const beda=[];cur.forEach((s,i)=>{if(!sama(s,prev[i]))beda.push([i,s]);});L[k]={beda};prev=cur;}
  for(const k of ['sm','dw','dwf','djf','akhir'])for(const [i,s] of L[k].beda)if(s.pts0&&sama(s.pts0,D[i].pts))s.pts0='=';
  if(sama(L.rs0,L.rs1))delete L.rs1;delete L.rs0;}
 let s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length,errs.filter(e=>!/GL Driver/.test(e)).join('\n')||'tanpa galat');await b.close();})();
