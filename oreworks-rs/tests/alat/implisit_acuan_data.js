// Pembangkit acuan Studio Implisit. Jalankan dari oreworks-rs/:
//   sed -n 9180,9653p ../app-ow/index.html > /tmp/inti.js   (blok Studio Implisit Ore Works 0.40.2)
//   node tests/alat/implisit_acuan_data.js /tmp/inti.js tests/implisit_acuan_data.json
// acuan paritas lapisan data Studio Implisit (fungsi asli HTML, data bor sintetis fiktif)
const fs=require('fs');const src=fs.readFileSync(process.argv[2],'utf8').split('\n');const ambil=(a,b)=>src.slice(a-1,b).join('\n');
globalThis.window=globalThis;globalThis.document={getElementById:()=>null};
const O=[500000,9100000,0];let sd=777;const rnd=()=>{sd=(sd*1103515245+12345)%2147483648;return sd/2147483648;};
// lubang: grid 6×5, sedikit miring; vein bidang z = 300 - 0.6(x-x0) + 0.15(y-y0), tebal 2–5 m; cabang di sisi timur
const HOLES=new Map(),ASY=new Map(),GEO=new Map(),DS=[{on:true,gcols:['LITO'],acols:['Au','Cu']}];
function cumP(p){const c=[0];for(let i=3;i<p.length;i+=3)c.push(c[c.length-1]+Math.hypot(p[i]-p[i-3],p[i+1]-p[i-2],p[i+2]-p[i-1])/10);return c;}
for(let i=0;i<6;i++)for(let j=0;j<5;j++){const id=(i===2&&j===1)?'105':'GX'+i+j,E=O[0]+1000+i*22+rnd()*3,N=O[1]+2000+j*24+rnd()*3,Z=340+rnd()*5,dx=0.12+rnd()*0.05,dy=-0.05;
 const p=[];for(let d=0;d<=120;d+=10){const k=Math.sqrt(1+dx*dx+dy*dy);p.push(((E+dx*d/k)-O[0])*10,((N+dy*d/k)-O[1])*10,((Z-d/k)-O[2])*10);}
 HOLES.set(id,{h:{id,p}});const c=cumP(p);
 const at=d=>{for(let s=0;s+1<c.length;s++)if(d<=c[s+1]){const f=(d-c[s])/(c[s+1]-c[s]);return [0,1,2].map(m=>(p[s*3+m]+(p[s*3+3+m]-p[s*3+m])*f)/10+O[m]);}};
 const A=[],G=[];let vf=null,vt=null,bf=null,bt=null;
 for(let d=0;d<120;d+=1){const q=at(d+0.5),zv=300-0.6*(q[0]-O[0]-1000)+0.15*(q[1]-O[1]-2000),tv=2+((i*7+j*3)%4);
  const inV=Math.abs(q[2]-zv)<tv/2,zb=zv-14+0.3*(q[0]-O[0]-1000),inB=i>=3&&Math.abs(q[2]-zb)<1.5;
  let au=0.05+rnd()*0.1;if(inV)au=1.2+rnd()*3;else if(Math.abs(q[2]-zv)<tv/2+3)au=0.25+rnd()*0.2;if(inB)au=0.9+rnd()*1.5;
  A.push({f:d,t:d+1,v:{Au:(rnd()<0.03?'':au.toFixed(3).replace('.',',')),Cu:(au*100).toFixed(1)}});
  if(inV){if(vf==null)vf=d;vt=d+1;}if(inB){if(bf==null)bf=d;bt=d+1;}}
 if(vf!=null)G.push({f:0,t:vf,v:{LITO:'AND'}},{f:vf,t:vt,v:{LITO:'QV'}},{f:vt,t:bf!=null?bf:120,v:{LITO:'AND'}});
 if(bf!=null)G.push({f:bf,t:bt,v:{LITO:'QVB'}},{f:bt,t:120,v:{LITO:'AND'}});
 ASY.set(id,A);GEO.set(id,G);}
const activeHoles=()=>HOLES,asActive=()=>ASY,geoActive=()=>GEO;
const STP=[{on:true,E:O[0]+1040,N:O[1]+2040,Z:290,dip:58,dd:265,nm:'s1'},{on:true,E:O[0]+1500,N:O[1]+2500,Z:0,dip:30,dd:10}],stpLin=()=>false;
let SF,topoZ=()=>NaN;const SEGS=[],SC={q:null};
const scPar=()=>SC.q;
function scDist(q,E,N,Z){return q.m==='v'?(E-q.E)*q.nr[0]+(N-q.N)*q.nr[1]-q.off:Z-q.rl;}
function scProj(q,E,N,Z){return q.m==='v'?[(E-q.E)*q.u[0]+(N-q.N)*q.u[1],Z]:[E,N];}
const esc=s=>s,fmDl=()=>{},WI=[],wiAdd=o=>{WI.push(o);return o;},wiBuild=()=>{},wiList=()=>{},segar3D=()=>{},scDraw=()=>{},segarUI=()=>{};
globalThis.confirm=()=>true;
let SCS=10;const gStub=id=>id==='scs'?{value:SCS}:null;
eval(ambil(22,174).replace('const g=id=>document.getElementById(id)','const g=gStub')+'\n'+ambil(176,286)+'\n'+ambil(292,292)+'\n'+ambil(347,379)+'\n'+ambil(462,473)+'\n'+ambil(323,325)+'\n'+ambil(335,335)+
 '\nfunction kotor(){ubahVer();}\nglobalThis.API={IM,flagSet,flagKolom,usulKadar,usulHalo,selubungBaru,kontak,titik,titikLajur,lajurDom,imBuild,imPar,domBaru,serap,tarikOtomatis,flagCsv,bentang,ivLubang,runsKadar,dalamMesh};');
const {IM:M}=API;const R={};const ringkas=X=>({H:X.H,W:X.W,nc:X.nc,nj:X.nj,njAll:X.njAll,nsp:X.nsp,ns:X.ns,ST:X.ST,K:X.K.L.map(c=>({id:c.id,f:c.f,t:c.t,hw:[c.hw.x,c.hw.y,c.hw.z],fw:[c.fw.x,c.fw.y,c.fw.z]}))});
// 1. flag dari kolom kode
R.iv105=API.ivLubang('105');
R.runs=API.runsKadar(ASY.get('GX31'),'Au',{cut:0.5,dil:2,minL:1});
R.nKol=API.flagKolom('LITO',{QV:'Vein_A',QVB:'Cabang_B','AND':''});
R.flags1=JSON.parse(JSON.stringify(M.flags));R.doms1=M.doms.map(d=>({id:d.id,nm:d.nm,col:d.col}));R.msgKol=M.msg.flag;
// 2. usul kadar ke domain baru (lingkup semua, jangan timpa)
const d3=API.domBaru({nm:'Kadar_C'});Object.assign(M.opt,{el:'Au',cut:0.2,dil:2,minL:1.5,scope:'all',keep:true});API.usulKadar();R.flags2=JSON.parse(JSON.stringify(M.flags));R.msgKadar=M.msg.flag;
// 3. cabang: Cabang_B par = Vein_A
const dA=M.doms.find(d=>d.nm==='Vein_A'),dB=M.doms.find(d=>d.nm==='Cabang_B');dB.par=dA.id;
const KA=API.kontak(dA);R.kontakA={L:KA.L.map(c=>({id:c.id,f:c.f,t:c.t,hw:[c.hw.x,c.hw.y,c.hw.z],fw:[c.fw.x,c.fw.y,c.fw.z]})),n:KA.n};
// 4. string kontrol HW/FW untuk vein A di satu penampang + titik
const q={m:'v',E:O[0]+1050,N:O[1]+2050,az:90*Math.PI/180,azd:90,off:12,len:0,rl:0,t:5,st:10,u:[1,0],nr:[0,-1]};q.u=[Math.sin(q.az),Math.cos(q.az)];q.nr=[Math.cos(q.az),-Math.sin(q.az)];SC.q=q;
M.str.push({id:M.sid++,dom:dA.id,role:'HW',name:'Vein_A_HW_01',pts:[[O[0]+1005,O[1]+2038,302],[O[0]+1030,O[1]+2038,287],[O[0]+1031,O[1]+2038,295],[O[0]+1060,O[1]+2038,270]],vis:true,pl:{m:'v',az:90,E:q.E,N:q.N,off:12},ed:true});
M.str.push({id:M.sid++,dom:dA.id,role:'FW',name:'Vein_A_FW_01',pts:[[O[0]+1005,O[1]+2038,298],[O[0]+1060,O[1]+2038,266]],vis:true,pl:{m:'v',az:90,E:q.E,N:q.N,off:12},ed:true});
const PA=API.imPar(dA);R.titikA=ringkas(API.titik(dA,PA));
const PB=API.imPar(dB);R.titikB=ringkas(API.titik(dB,PB));
const rA=API.imBuild(dA,PA,API.titik(dA,PA));R.volA=rA.st.vol;R.nvA=rA.v.length/3;
// 5. tarik otomatis semua penampang untuk Cabang_B
M.act=dB.id;API.tarikOtomatis(true);R.msgTarik=M.msg.str;R.strTarik=M.str.filter(s=>s.auto).map(s=>({name:s.name,role:s.role,pts:s.pts,pl:s.pl}));
// 6. selubung + usul halo
const e=API.selubungBaru(dA.id);M.act=e.id;Object.assign(e.envO,{cut:0.2,dil:3,minL:1});M.opt.el='Au';API.usulHalo(e);R.envF=JSON.parse(JSON.stringify(M.envF));R.msgHalo=M.msg.flag;
R.bentangE=API.bentang(e);
// 7. lajur splay: string tertutup bentuk Y di domain baru
const dY=API.domBaru({nm:'Splay'});const qy={m:'v',az:90,E:O[0]+1050,N:O[1]+2050,off:30};
const Y2=[[0,310],[20,300],[40,296],[55,300],[60,292],[45,288],[30,286],[45,280],[60,276],[55,270],[35,276],[15,284],[0,300],[0,310]];
M.str.push({id:M.sid++,dom:dY.id,role:'HW',name:'Splay_Y_01',pts:Y2.map(p=>[q.E+p[0],q.N-30,p[1]]),vis:true,pl:qy,ed:true,tutup:true});
const TL=API.titikLajur(dY,API.imPar(dY));R.lajur=TL?TL.XS.map(x=>({nH:x.H.length,nW:x.W.length,sH:x.H.reduce((a,p)=>a+p[0]+p[1]+p[2],0),sW:x.W.reduce((a,p)=>a+p[0]+p[1]+p[2],0),nc:x.nc,ns:x.ns})):null;
// 8. serap wireframe (solid vein A) ke domain baru
SCS=15;WI.push({nm:'vein_luar.obj',v:rA.v,t:rA.t});API.serap('vein_luar.obj',null,false);R.msgSerap=M.msg.wf;const dS=M.doms[M.doms.length-1];
R.serapFlags=Object.fromEntries(Object.entries(M.flags).map(([h,l])=>[h,l.filter(f=>f[2]===dS.id)]).filter(x=>x[1].length));
R.serapStr=M.str.filter(s=>s.dom===dS.id).map(s=>({name:s.name,role:s.role,n:s.pts.length,p0:s.pts[0],pl:s.pl}));
R.csv=(()=>{let t='';const o=globalThis.fmDl;return null;})();
const rows=['HoleID,From,To,Domain'];Object.keys(M.flags).sort().forEach(id=>M.flags[id].forEach(f=>{const d=M.doms.find(x=>x.id===f[2]);if(d)rows.push([id,f[0],f[1],d.nm].join(','));}));R.csvFlag=rows.length;
R.save={v:2,doms:M.doms.map(d=>({id:d.id,nm:d.nm,col:d.col,par:d.par,env:d.env,envO:d.envO,p:d.p,vis:d.vis,eksak:d.eksak})),flags:M.flags,envF:M.envF,str:M.str,opt:M.opt,nid:M.nid,sid:M.sid,act:M.act};
// data masukan untuk Rust
R.O=O;R.holes=[...HOLES.values()].map(e=>({id:e.h.id,p:e.h.p}));R.asy=[...ASY.entries()];R.geo=[...GEO.entries()];R.stp=STP;R.q=q;R.qy=qy;R.Y2=Y2;
fs.writeFileSync(process.argv[3],JSON.stringify(R));
console.log('kol',R.nKol,R.msgKol,'\n',R.msgKadar,'\n',R.msgTarik,'\n',R.msgHalo,'\n',R.msgSerap,'\nlajur',JSON.stringify(R.lajur),'\nvolA',R.volA,'titikA',R.titikA.H.length,R.titikA.W.length,'nsp',R.titikA.nsp,'ST',R.titikA.ST.length,'titikB nj',R.titikB.nj,R.titikB.njAll);
