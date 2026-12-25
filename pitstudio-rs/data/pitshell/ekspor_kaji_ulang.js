// Kunci pit shell: sudut geoteknik per RL (a100 pshSudutRL + a62), gabungan poligon wilayah (pshpg), kaji ulang pit final (pshBanding,
// a99c) dan saran bila tidak ada shell (pshRek), Pit Studio HTML 0.1.45. Kisi & shell sintetis dari pitshell_k; geoteknik dari project uji.
// Pakai: node ekspor_kaji_ulang.js <ps_T.html> <k.pit.json> <pitshell_k.json.gz> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,pj,kin,out]=process.argv.slice(2);const K=JSON.parse(zlib.gunzipSync(fs.readFileSync(kin)).toString());
 const b=await chromium.launch();const p=await b.newPage();p.on('pageerror',e=>console.log('PAGEERR',e.message));p.on('dialog',d=>d.accept());await p.goto('file://'+html);await p.waitForTimeout(2000);
 await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);
 const geo=await p.evaluate(()=>window.__T(`(()=>{const a=[];for(let z=200;z<=360;z+=1.25)a.push([z,pshSudutRL(z)]);const g=pshAngGeo(212.5,341);
   const ovr2=[{z0:300,z1:250,A:50,B:6,N:2},{z0:260,z1:280,A:NaN,B:0,N:NaN}],o0=OVR.splice(0);OVR.push(...ovr2);const c=[];for(let z=200;z<=360;z+=1.25)c.push([z,pshSudutRL(z)]);OVR.splice(0);OVR.push(...o0);
   const R=[[[500700,9100500],[500900,9100500],[500900,9100650],[500700,9100650]],[[500850,9100600],[501000,9100600],[501000,9100700],[500850,9100700]],[[501100,9100500],[501100,9100550],[501150,9100550]],[[500700,9100300],[500800,9100400],[500800,9100300],[500700,9100400]]];
   const u=[];PSH.poly=null;for(const ring of R){const P=cClean(ClipperLib.Clipper.SimplifyPolygons([toC(ring)],ClipperLib.PolyFillType.pftNonZero));PSH.poly=PSH.poly&&PSH.poly.length?cUnion(PSH.poly,P):P;let A=0;for(const r of PSH.poly)A+=Math.abs(cArea(r));u.push({r:PSH.poly.map(ringOf),A});}
   PSH.poly=null;return {O:[...O],a,g,ovr2:ovr2.map(o=>({...o,A:isNaN(o.A)?null:o.A,N:isNaN(o.N)?null:o.N})),c,ring:R,u};})()`));
 const R=[];for(const sk of K){const r=await p.evaluate(sk=>window.__T(`(()=>{const sk=${JSON.stringify(sk)},g=Object.assign({},sk.g,{topo:sk.g.topo.map(v=>v==null?NaN:v),st:sk.V.st});g.H=g.B;
   const A=g.nx*g.ny;g.pitD=new Float64Array(A);for(let j=0;j<g.ny;j++)for(let i=0;i<g.nx;i++){const d=Math.hypot(i-g.nx/2,j-g.ny/2);g.pitD[j*g.nx+i]=i===0?NaN:g.topo[j*g.nx+i]-Math.max(0,55-7*d);}
   const pr={rec:sk.ec.rec,price:sk.ec.price,proc:sk.ec.proc,mo:1.25,mine:sk.ec.mine,W:20,sr:8,md:'ulang'};
   let e=$('pshbd');if(!e){e=document.createElement('div');e.id='pshbd';document.body.appendChild(e);}
   const kand=sk.r.kand.concat(sk.r.shell),X={g,p:pr,vox:sk.V,kand,best:sk.r.best};X._mk=sk.ec.mineK?Float64Array.from(sk.ec.mineK):new Float64Array(g.nz).fill(pr.mine);X.pd=pshSisaFinal(X);PSH.res=X;
   const F=q=>[q.n,q.ton,q.ore,q.g,isFinite(q.sr)?q.sr:null,q.val],bd=[];for(let i=-1;i<kand.length;i++){PSH.sel=i;const d=pshBanding();bd.push([F(d.final),F(d.shell),F(d.pangkas),F(d.tambah)]);}
   const rek=[];const jenis=t=>!t?0:/selebar/.test(t)?1:/bernilai negatif/.test(t)?2:3,catat=()=>{const t=pshRek(),m=/terkecil ([\\d.]+)\\)\\. Naikkan SR maksimum ke > ([\\d.]+)/.exec(t);rek.push([jenis(t),m?m[1]:null,m?m[2]:null]);};
   catat();X.best=-1;catat();const k0=X.kand;X.kand=k0.map(k=>Object.assign({},k,{val:-1}));catat();X.kand=k0.filter(k=>k.rf!=null);catat();
   PSH.res=null;PSH.sel=-1;return {nm:sk.nm,pitD:Array.from(g.pitD,v=>isFinite(v)?v:null),bd,rek};})()`),sk);R.push(r);console.log(r.nm,JSON.stringify(r.bd[1]).slice(0,200),JSON.stringify(r.rek));}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify({geo,R}),{level:9}));await b.close();})();
