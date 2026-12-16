const {siap}=require('./sch.js');const fs=require('fs');
(async()=>{const {b,p,errs}=await siap(process.argv[2]);
const d=await p.evaluate(()=>window.__T(`(()=>{const r=apRun();const R=MB.R,G=SCH.grid;const X=plBlocks();
const per=new Map();r.P.forEach((P0,ix)=>{for(const k of P0.blocks)per.set(k,ix+1);});
const nodes=[];for(let j=0;j<=G.ny;j++)for(let i=0;i<=G.nx;i++){const w=schCorner(G,i,j);nodes.push(+w[0].toFixed(3),+w[1].toFixed(3));}
const r3=a=>Array.from(a,v=>v<-1e8||!isFinite(v)?null:+v.toFixed(3));
return {versi:GCEX_VER,nx:G.nx,ny:G.ny,bx:G.bx,by:G.by,az:G.az,bh:R.bhE,nodes,topo:r3(G.z0),lantai:r3(R.fl),strip:Array.from(R.cs,v=>v<-1e8?null:v-R.smin+1),blokx:Array.from(R.cb,v=>v<-1e8?null:v-R.bmin+1),
blok:X.B.map(o=>({key:o.key,k:o.k,s:o.s,b:o.b,vol:+(o.vol||0).toFixed(1),ore:+(o.ore||0).toFixed(1),g:o.g!=null?+(+o.g).toFixed(3):null,periode:per.get(o.key)||0})),
periode:r.P.map(P0=>({lab:P0.lab,ore:Math.round(P0.ore),n:P0.blocks.length})),
hitung:(()=>{const tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G),dd=schRefDes(schDes()),A=a=>Array.from(a),nn=v=>v===v?v:null;
 return {hb:+($('pH')||{}).value||null,grid:{bx:G.bx,by:G.by,ux:G.ux,uy:G.uy,vx:G.vx,vy:G.vy,s0:G.s0,t0:G.t0,h:G.h},z0:A(G.z0).map(nn),fl:A(R.fl).map(nn),
  topo_l:tp&&tp.L?tp.L:null,desain:dd?{nama:dd.nm,tin:dd.tin?{x:A(dd.tin.X),y:A(dd.tin.Y),z:A(dd.tin.Z),t:A(dd.tin.T)}:null,l:dd.L||null}:null,
  aturan:{attr:GT.attr,sg:GT.sg,sgc:GT.sgc,prop:GT.rule==='prop',sg_vol:+$('schsg').value||2.5,kelas:GT.rules.map(r=>({nama:r.m,lo:+r.lo,hi:r.hi===''||r.hi==null?null:+r.hi}))},
  bm:GT.H?GT.H.name:null};})()};})()`));
if(process.argv[4]){const u=await p.evaluate(()=>window.__T("(async()=>Array.from(new Uint8Array(await GT.file.arrayBuffer())))()"));fs.writeFileSync(process.argv[4],Buffer.from(u));console.log('mdl',process.argv[4],u.length,'byte');}
fs.writeFileSync(process.argv[3],JSON.stringify(d));console.log('nx',d.nx,'ny',d.ny,'blok',d.blok.length,'periode',d.periode.length,'bh',d.bh,'v',d.versi);console.log(JSON.stringify(d.blok.slice(0,3)));console.log(errs.join('\n')||'tanpa error');await b.close();})();
