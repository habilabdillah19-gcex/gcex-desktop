// Kunci penurunan terkendali (a58 kdlClash) Pit Studio HTML 0.1.45: jalur / area acak vs tugas yang belum dijalankan.
// Pakai: node ekspor_kendali.js <ps_T.html> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,out]=process.argv.slice(2),b=await chromium.launch(),p=await b.newPage();
 await p.goto('file://'+html);await p.waitForTimeout(1500);
 const r=await p.evaluate(()=>window.__T(`(()=>{let s=12345;const R=()=>(s=(s*16807)%2147483647)/2147483647,r2=v=>Math.round(v*100)/100;
  const G=n=>{const a=r2(500000+R()*160),c=r2(9100000+R()*120),o=[[a,c,300]];for(let i=1;i<n;i++)o.push([r2(o[i-1][0]+(R()-0.5)*70),r2(o[i-1][1]+(R()-0.5)*70),300]);return o;};
  const O=[];for(let k=0;k<400;k++){$('schbx').value=[5,4,10][k%3];$('schby').value=[5,6,8][k%3];
   SCH.tasks=[0,1,2].map(i=>{const poly=R()<0.4;return {id:i+1,nm:'T'+(i+1),type:poly?'poly':'line',on:R()<0.85,nb:1+Math.floor(R()*4),pts:G(poly?4:2+Math.floor(R()*2))};});
   if(R()<0.15)SCH.tasks[0]._elev=1;const ran=SCH.tasks.map(()=>R()<0.25);KDL.ran=new Set(SCH.tasks.filter((t,i)=>ran[i]));
   const type=R()<0.35?'poly':'line',P=G(type==='poly'?4:2+Math.floor(R()*2)),nb=1+Math.floor(R()*4),t=kdlClash(type,P,{nb});
   O.push({bw:kdlBw(),tasks:SCH.tasks,ran,type,P,nb,h:t?t.nm:null});}return O;})()`));
 console.log(r.length,'kasus',r.filter(q=>q.h).length,'bentrok');fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(r),{level:9}));await b.close();})();
