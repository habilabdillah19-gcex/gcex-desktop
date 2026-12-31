// Pembangkit acuan Studio Implisit mode Stratified / Laterit. Jalankan dari oreworks-rs/:
//   node tests/alat/strata_acuan.js ../app-ow/index.html tests/strata_acuan.json
// (fungsi asli HTML Ore Works 0.40.2; data laterit sintetis fiktif)
const fs=require('fs');const src=fs.readFileSync(process.argv[2],'utf8').split('\n');
const cari=p=>{const i=src.findIndex(l=>l.startsWith(p));if(i<0)throw new Error('tidak ketemu '+p);return i+1;};
const ambil=(a,b)=>src.slice(a-1,b).join('\n');
globalThis.window=globalThis;globalThis.document={getElementById:()=>null,createElement:()=>({style:{}})};
const O=[500000,9100000,0];let sd=4242;const rnd=()=>{sd=(sd*1103515245+12345)%2147483648;return sd/2147483648;};
const topoA=(E,N)=>{const x=E-O[0]-2000,y=N-O[1]-3000;return 200+0.05*x-0.03*y+3*Math.sin(x/40);};
let topoZ=(E,N)=>{const x=E-O[0]-2000,y=N-O[1]-3000;return (x<-5||y<-5||x>200||y>170)?NaN:topoA(E,N);};
// lubang tegak grid 8×7 (25 m): TS / LIM / SAP / BRK; sebagian berakhir di SAP (tersensor), sebagian tanpa LIM
const HOLES=new Map(),ASY=new Map(),GEO=new Map(),DS=[{on:true,gcols:['ZONE'],acols:['Ni','Co','Fe','MgO']}];
for(let i=0;i<8;i++)for(let j=0;j<7;j++){const id='LT'+i+j,E=O[0]+2000+i*25+rnd()*4,N=O[1]+3000+j*25+rnd()*4,Z=topoA(E,N);
 const ts=1+Math.round(rnd()*4)/2,lim=(i===0&&j<3)?0:3+Math.round((6+4*Math.sin(i/2)+3*Math.cos(j/1.7)+rnd()*3)*2)/2,sap=4+Math.round((8+3*Math.sin((i+j)/3)+rnd()*4)*2)/2;
 const cens=(i+j)%7===3,TD=cens?ts+lim+sap*0.6:ts+lim+sap+3+Math.round(rnd()*4);
 const p=[];for(let d=0;d<=Math.ceil(TD);d+=Math.ceil(TD)/2)p.push((E-O[0])*10,(N-O[1])*10,(Z-d-O[2])*10);
 HOLES.set(id,{h:{id,p}});
 const G=[],A=[];const add=(f,t,k)=>{if(t>f)G.push({f,t:Math.min(t,TD),v:{ZONE:k}});};
 add(0,ts,i===5?'TOP':'TS');add(ts,ts+lim,'LIM');add(ts+lim,ts+lim+sap,j===4?'SAP2':'SAP');add(ts+lim+sap,TD,'BRK');
 for(let d=0;d<TD;d+=1){const t=Math.min(TD,d+1),m=d+0.5,z=m<ts?0:m<ts+lim?1:m<ts+lim+sap?2:3;
  const ni=[0.4,1.3,1.9,0.3][z]+rnd()*0.4,co=[0.02,0.12,0.06,0.01][z]+rnd()*0.02,fe=[30,45,18,8][z]+rnd()*5,mg=[1,2,18,35][z]+rnd()*3;
  A.push({f:d,t,v:{Ni:rnd()<0.03?'':ni.toFixed(2),Co:co.toFixed(3),Fe:fe.toFixed(1).replace('.',','),MgO:mg.toFixed(1)}});}
 GEO.set(id,G);ASY.set(id,A);}
function cumP(p){const c=[0];for(let i=3;i<p.length;i+=3)c.push(c[c.length-1]+Math.hypot(p[i]-p[i-3],p[i+1]-p[i-2],p[i+2]-p[i-1])/10);return c;}
const activeHoles=()=>HOLES,asActive=()=>ASY,geoActive=()=>GEO;
const STP=[],stpLin=()=>false;let SF;const SEGS=[],SC={q:null};const scPar=()=>SC.q;
function scDist(){return 0;}function scProj(){return [0,0];}
const esc=s=>s,WI=[],wiAdd=o=>{WI.push(o);return o;},wiBuild=()=>{},wiList=()=>{},segar3D=()=>{},scDraw=()=>{},segarUI=()=>{};
const DL={};const fmDl=(t,nm)=>{DL[nm]=t;};
globalThis.confirm=()=>true;const gStub=()=>null;
function stDirs(s){const a=s.strike*Math.PI/180,dd=(s.strike+90)*Math.PI/180,dp=s.dip*Math.PI/180,u=[Math.sin(a),Math.cos(a),0],d=[Math.cos(dp)*Math.sin(dd),Math.cos(dp)*Math.cos(dd),-Math.sin(dp)],n=[u[1]*d[2]-u[2]*d[1],u[2]*d[0]-u[0]*d[2],u[0]*d[1]-u[1]*d[0]];return {u,d,n};}
// sesar: satu bidang titik (strike 20 / dip 75) & satu mesh (bidang miring kecil)
const STR=[{id:7,nm:'F1',E:O[0]+2090,N:O[1]+3080,Z:190,strike:20,dip:75},
 {id:9,nm:'F2',mesh:{v:[O[0]+2150,O[1]+2990,150,O[0]+2160,O[1]+3200,150,O[0]+2140,O[1]+3200,260,O[0]+2130,O[1]+2990,260],t:[0,1,2,0,2,3]}}];
// awal blok Studio Implisit: baris `const g=id=>…` terakhir sebelum `const SLPAL` adalah baris I+22 (I = 9179 pada HTML 0.40.2)
const iSl=cari('const SLPAL');let iG=-1;src.forEach((l,i)=>{if(i<iSl&&l.startsWith('const g=id=>document.getElementById(id),T_='))iG=i+1;});
const I=iG-22,c=k=>I+k;
eval(ambil(c(22),c(174)).replace('const g=id=>document.getElementById(id)','const g=gStub')+'\n'+ambil(c(176),c(286))+'\n'+ambil(c(292),c(292))+'\n'+ambil(c(347),c(379))+'\n'+ambil(c(462),c(473))+'\n'+ambil(c(323),c(325))+'\n'+ambil(c(335),c(335))+
 '\nconst slKotor=()=>{};\n'+ambil(cari('const SLPAL'),cari('function slHapusWi')-1)+'\n'+ambil(cari('function slPreset'),cari('function slPreset')+1)+'\n'+ambil(cari('function slEkspor'),cari('/* kontak atap lapisan')-1)+
 '\nglobalThis.API={SL,slPreset,slBangunGrid,slSolid,slPermukaan,slKadar,slEkspor,slData,slSesar};');
const {SL}=API;const R={};
const ring=(X)=>({x0:X.x0,y0:X.y0,cell:X.cell,nx:X.nx,ny:X.ny,nmask:X.mask.reduce((a,b)=>a+b,0),S:X.S.map(s=>{let a=0,n=0,b=0;s.forEach((v,k)=>{if(isFinite(v)){a+=v;n++;b+=v*((k%97)+1);}});return [n,a,b];}),
 nT:X.nT,hasB:X.hasB,st:X.st,vol:X.vol,topo:X.topo,nf:X.nf});
// 1. preset laterit
SL.kol='ZONE';API.slPreset('lat');R.L1=JSON.parse(JSON.stringify(SL.L));R.els1=SL.els.slice();R.base1=SL.o.base;
// 2. bangun: atap dari topografi, lantai dari ketebalan
SL.o.cell=6;SL.o.ext=20;
const X1=API.slBangunGrid();SL.R=X1;R.H1=X1.H;R.g1=ring(X1);R.msg1=SL.msg;
X1.solid=[];for(let l=0;l<X1.nT;l++)X1.solid.push(API.slSolid(X1,l));
R.sol1=X1.solid.map(m=>({nv:m.v.length/3,nt:m.t.length/3,sv:m.v.reduce((a,b)=>a+b,0)-O[0]*0,t:Array.from(m.t.slice(0,60)),tt:Array.from(m.t.slice(-30))}));
const B1=API.slPermukaan(X1,X1.S[X1.nT]);R.dasar1={nv:B1.v.length/3,nt:B1.t.length/3,t:Array.from(B1.t.slice(0,30))};
X1.kadar=API.slKadar(X1);R.kadar1=X1.kadar;
API.slEkspor('csv');R.csv1=DL['Laporan_lapisan.csv'];API.slEkspor('grid');R.grid1=DL['Grid_permukaan_lapisan.csv'];
// 3. kontak elevasi, lantai elevasi, sesar F1 & F2, IDW p=3 nmax=6
Object.assign(SL.o,{top:'kontak',sm:'elev',fs:[7,9],p:3,nmax:6,ext:12,cell:4});
const X2=API.slBangunGrid();R.g2=ring(X2);R.H2=X2.H.map(h=>({id:h.id,c:h.L.map(r=>r&&r.c)}));
// 4. top 'topo' wajib tetapi topografi dimatikan → pesan; tanpa batuan dasar
topoZ=()=>NaN;Object.assign(SL.o,{top:'topo',sm:'tebal',fs:[],base:false,ext:15,cell:7});SL.msg='';
const X3=API.slBangunGrid();R.g3=ring(X3);R.msg3=SL.msg;
// 5. simpan
R.save={kol:SL.kol,L:SL.L,o:SL.o,els:SL.els,op:SL.op,ctc:SL.ctc,dibangun:true};
R.O=O;R.holes=[...HOLES.values()].map(e=>({id:e.h.id,p:e.h.p}));R.asy=[...ASY.entries()];R.geo=[...GEO.entries()];R.str=STR;R.acols=DS[0].acols;
fs.writeFileSync(process.argv[3],JSON.stringify(R));
console.log('L',R.L1.map(l=>l.nm+':'+l.codes.join('/')).join(' | '),'els',R.els1,'\nvol1',R.g1.vol,'st',JSON.stringify(R.g1.st[0]),'\nvol2',R.g2.vol,'\nvol3',R.g3.vol,R.msg3,'\nkadar',JSON.stringify(R.kadar1));
