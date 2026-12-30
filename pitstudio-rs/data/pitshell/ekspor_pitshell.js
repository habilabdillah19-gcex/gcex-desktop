// Kunci paritas Optimasi pit shell (a99b PSC, Pit Studio HTML 0.1.39) — data SINTETIS (urat fiktif, PRNG tetap), dijalankan di Chromium.
// Pakai: node ekspor_pitshell.js <a99b_shellcore.js terformat> <pitshell_k.json[.gz]>
//        node ekspor_pitshell.js … <pitshell_campur.json.gz> campur   (0.1.54: blok berukuran campuran, tidak sejajar voxel)
const fs=require('fs'),zlib=require('zlib'),{chromium}=require('playwright');
(async()=>{const src=fs.readFileSync(process.argv[2],'utf8'),out=process.argv[3];const br=await chromium.launch();const pg=await br.newPage();
const R=await pg.evaluate(([src,CMP])=>{const PSC=new Function(src+';return PSC;')();
 let s=12345;const rnd=()=>{s=(s*1103515245+12345)%2147483648;return s/2147483648;};
 const mk=(nx,ny,nz,B,pitDepth,wilFrac)=>{const x0=1000,y0=5000,zb=100,topo=[],pit=[],wil=[];
  for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const t=zb+nz*B-2-3*Math.sin(i/4)-2*Math.cos(j/3)-rnd();topo.push(t);
   const d=Math.hypot(i-nx/2,j-ny/2);pit.push(pitDepth>0&&d<nx/5?t-pitDepth:Infinity);wil.push(i>=nx*(1-wilFrac)/2&&i<nx*(1+wilFrac)/2?1:0);}
  // blok 5 m (sub-blok di dalam voxel B) dengan urat miring fiktif
  const b={x:[],y:[],z:[],vol:[],sg:[],gr:[]},bs=B/2;
  for(let k=0;k<nz*2;k++)for(let j=0;j<ny*2;j++)for(let i=0;i<nx*2;i++){const x=x0+(i+0.5)*bs,y=y0+(j+0.5)*bs,z=zb+(k+0.5)*bs;
   const dv=Math.abs((i-nx)*0.8+(k-nz)*0.6+ (j-ny)*0.2);const g=dv<3?2.5+rnd()*3:dv<6?0.6+rnd():rnd()*0.3;
   b.x.push(x);b.y.push(y);b.z.push(z);b.vol.push(bs*bs*bs);b.sg.push(rnd()<0.1?NaN:2.5+rnd()*0.3);b.gr.push(rnd()<0.02?NaN:g);}
  b.n=b.x.length;return {g:{x0,y0,zb,nx,ny,nz,B,topo,pit,wil},b};};
 const S=[['dasar',[20,16,12,10,0,1],{ang:45,level:1,W:20,sr:8,top:10,rf:[1]}],
  ['pit_rf',[22,18,12,10,12,0.7],{ang:40,level:2,W:30,sr:6,top:5,rf:[0.8,1,1.3]}],
  ['angK',[18,18,14,10,0,1],{ang:45,level:2,W:20,sr:10,top:10,rf:[1,1.5],angK:'x'}],
  ['srketat',[16,14,10,10,8,1],{ang:50,level:1,W:10,sr:1.5,top:10,rf:[1]}]];
 const ec0={cut:0.5,rec:0.9,price:1800,proc:12,mine:2.5,sgc:2.6};
 /* blok campuran: 80 x 80 x 40 m dibelah acak sampai 5 x 5 x 2,5 m, digeser 1,3 / 2,1 / 0,7 m dari voxel */
 const cmp=D=>{const {x0,y0,zb,nx,ny,nz,B}=D.g,b={x:[],y:[],z:[],vol:[],sg:[],gr:[],sx:[],sy:[],sz:[]},bl=(x,y,z,s)=>{const dv=Math.abs((x-x0)/B-nx/2+((z-zb)/B-nz/2)*0.6);
   if(s>5&&rnd()<(dv<4+s/B?0.8:0.15)){const h=s/4;for(const i of [-h,h])for(const j of [-h,h])for(const k of [-h/2,h/2])bl(x+i,y+j,z+k,s/2);return;}
   b.x.push(x);b.y.push(y);b.z.push(z);b.sx.push(s);b.sy.push(s);b.sz.push(s/2);b.vol.push(s*s*s/2);b.sg.push(rnd()<0.1?NaN:2.5+rnd()*0.3);b.gr.push(rnd()<0.02?NaN:dv<3?2+rnd()*3:rnd()*0.3);};
  for(let x=x0-38.7;x<x0+nx*B+40;x+=80)for(let y=y0-37.9;y<y0+ny*B+40;y+=80)for(let z=zb+0.7;z<zb+nz*B+20;z+=40)bl(x,y,z,80);b.n=b.x.length;return b;};
 if(CMP)S.splice(0,S.length,['blok_campur',[14,12,8,10,10,0.8],{ang:45,level:1,W:20,sr:8,top:10,rf:[1]}]);
 const o=[];for(const [nm,a,op] of S){const D=mk(...a);if(CMP)D.b=cmp(D);const ec=Object.assign({},ec0);if(nm==='angK'){op.angK=Array.from({length:a[2]},(_,k)=>38+k*1.37);ec.mineK=Array.from({length:a[2]},(_,k)=>2+0.11*k);ec.dOre=1.5;}
  const V=PSC.agg(D.g,D.b,ec);const r=PSC.run(V,D.g,ec,op);
  const A=x=>Array.from(x).map(v=>Number.isFinite(v)?v:null);
  o.push({nm,g:Object.assign({},D.g,{topo:A(D.g.topo),pit:A(D.g.pit)}),b:nm==='dasar'||CMP?{s:CMP?D.b.x.map((_,i)=>[D.b.sx[i],D.b.sy[i],D.b.sz[i]]):null,x:D.b.x,y:D.b.y,z:D.b.z,vol:D.b.vol,sg:A(D.b.sg),gr:A(D.b.gr)}:null,ec,op,
   V:{ton:A(V.ton),ore:A(V.ore),met:A(V.met),wv:A(V.wv),st:Array.from(V.st)},pola:PSC.polaLereng(op.ang,a[3],op.level),
   r:{best:r.best,nKand:r.nKand,nodes:r.nodes,skala:r.skala,kand:r.kand.map(k=>Object.assign({},k,{cells:Array.from(k.cells)})),shell:r.shell.map(k=>Object.assign({},k,{cells:k.cells?Array.from(k.cells):null}))}});}
 return o;},[src,process.argv[4]==='campur']);
for(const q of R)console.log(q.nm,'kand',q.r.nKand,'best',q.r.best,'nodes',q.r.nodes,'skala',q.r.skala,'shell',q.r.shell.map(s=>s.kosong?'-':s.cells.length).join(','));
const s=JSON.stringify(R);fs.writeFileSync(out,out.endsWith('.gz')?zlib.gzipSync(s,{level:9}):s);console.log('byte',s.length);await br.close();})();
