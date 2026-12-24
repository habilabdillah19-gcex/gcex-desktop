// Pembangkit acuan Studio Implisit. Jalankan dari oreworks-rs/:
//   sed -n 9180,9653p ../app-ow/index.html > /tmp/inti.js   (blok Studio Implisit Ore Works 0.40.2)
//   node tests/alat/implisit_acuan_mesin.js /tmp/inti.js tests/implisit_acuan_mesin.json
// acuan paritas mesin Studio Implisit: jalankan fungsi asli HTML (inti.js baris eig3..dalamMesh) pada data sintetis
const fs=require('fs');const src=fs.readFileSync(process.argv[2],'utf8').split('\n');
const ambil=(a,b)=>src.slice(a-1,b).join('\n');
let SF;let TOPOZ=null;const topoZ=(x,y)=>TOPOZ?TOPOZ(x,y):NaN;
eval(ambil(148,156)+'\n'+ambil(176,286)+'\nglobalThis.imBuild=imBuild;globalThis.dalamMesh=dalamMesh;');
// pembangkit acak deterministik
let sd=12345;const rnd=()=>{sd=(sd*1103515245+12345)%2147483648;return sd/2147483648;};
function vein(nx,ny,opt){const H=[],W=[],K=[];
 for(let i=0;i<nx;i++)for(let j=0;j<ny;j++){const x=1000+i*25+rnd()*4,y=2000+j*25+rnd()*4;
  const mid=300-0.6*(x-1000)+0.15*(y-2000)+rnd()*2,t=2+rnd()*3+(opt.tebal?0.04*(x-1000):0);
  const hw={x:x+0.2*t,y,z:mid+t/2},fw={x:x-0.2*t,y,z:mid-t/2};H.push([hw.x,hw.y,hw.z,1]);W.push([fw.x,fw.y,fw.z,1]);K.push({id:'DH'+i+'_'+j,f:50,t:50+t,ok:true,hw,fw,tb:t});}
 if(opt.str){for(let k=0;k<12;k++){const x=1010+k*8,y=2000+opt.str,m=300-0.6*(x-1000)+0.15*(y-2000);H.push([x,y,m+1.8,0]);W.push([x,y,m-1.8,0]);}}
 const ST=(opt.st||[]).map(s=>{const dr=Math.PI/180,de=s[3]*dr,az=s[4]*dr;return {c:[s[0],s[1],s[2]],n:[Math.sin(de)*Math.sin(az),Math.sin(de)*Math.cos(az),Math.cos(de)]};});
 return {H,W,nc:K.length,nj:0,njAll:0,K:{L:K,n:null},nsp:0,ns:opt.str?1:0,ST};}
const kasus=[
 {nm:'dasar',X:vein(5,4,{}),P:{}},
 {nm:'string_struktur',X:vein(4,4,{str:30,st:[[1040,2040,280,55,270]]}),P:{res:3,smo:2}},
 {nm:'adaptif_aniso',X:vein(6,3,{tebal:true}),P:{adp:true,adpK:3,aS:80,aD:30,pitch:15,aoi:12,pinD:8}},
 {nm:'manual_tcap',X:vein(4,5,{}),P:{ori:'man',dip:55,ddir:265,tCap:3,minT:1.5,smo:0,rob:false}},
 {nm:'topo',X:vein(5,4,{}),P:{res:2.5},topo:true},
];
const IMDEF={minT:1,pinD:5,aoi:null,res:2,smo:1,rob:true,top:'topo',ori:'auto',dip:60,ddir:0,aS:50,aD:50,pitch:0,adp:false,adpK:4,join:true,joinD:30,src:'both',str:true,strR:25};
const out=[];
for(const k of kasus){if(k.topo){SF=[{on:true,kind:'topo',tin:{X:[0],T:[0],z0:0,z1:0}}];TOPOZ=(x,y)=>290-0.02*(x-1000);}else{SF=undefined;TOPOZ=null;}
 const P=Object.assign({},IMDEF,k.P),R=imBuild(null,P,k.X),In=dalamMesh(R.v,R.t);
 const uji=[];for(let i=0;i<40;i++){const x=1000+rnd()*120,y=2000+rnd()*100,z=300-0.6*(x-1000)+0.15*(y-2000)+(rnd()-0.5)*8;uji.push([x,y,z,In(x,y,z)]);}
 const st=Object.assign({},R.st);delete st.ms;
 out.push({nm:k.nm,P:k.P,topo:!!k.topo,X:{H:k.X.H,W:k.X.W,K:k.X.K.L,ST:k.X.ST,nc:k.X.nc,ns:k.X.ns},nv:R.v.length/3,nt:R.t.length/3,v:Array.from(R.v.slice(0,30)),vsum:R.v.reduce((a,b)=>a+b,0),t:Array.from(R.t.slice(0,30)),fr:R.fr,st,kol0:R.peta.kol[0].slice(0,5),uji});}
fs.writeFileSync(process.argv[3],JSON.stringify(out));
console.log(out.map(o=>o.nm+' nv='+o.nv+' nt='+o.nt+' vol='+o.st.vol.toFixed(3)+' nin='+o.st.nin+'/'+o.st.nfl+' clamp='+o.st.clamp).join('\n'));
