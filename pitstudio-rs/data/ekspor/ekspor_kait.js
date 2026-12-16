// Kunci jawaban hookTrim (a21): fungsi diambil apa adanya dari web-src-ps/a21*.js lalu dijalankan pada polyline acak
// berkait (belokan tajam di beberapa meter terakhir, panjang ruas beragam). Data sintetis, deterministik (mulberry32).
// Pakai: node ekspor_kait.js <web-src-ps> <keluaran.json>  (lalu gzip -9 → kait_k.json.gz)
const fs=require('fs'),path=require('path');const [src,out]=process.argv.slice(2);
const f=fs.readdirSync(src).find(n=>/^a21.*\.js$/.test(n));const t=fs.readFileSync(path.join(src,f),'utf8');
const i0=t.indexOf('function hookTrim(');let i=t.indexOf('{',i0),d=0;for(;i<t.length;i++){if(t[i]==='{')d++;else if(t[i]==='}'&&--d===0)break;}
const hookTrim=new Function(t.slice(i0,i+1)+';return hookTrim;')();
let a=20261216;const R=()=>{a|=0;a=a+0x6D2B79F5|0;let x=Math.imul(a^a>>>15,1|a);x=x+Math.imul(x^x>>>7,61|x)^x;return ((x^x>>>14)>>>0)/4294967296;};
const K=[];for(let c=0;c<600;c++){const n=3+Math.floor(R()*40);let x=500000+R()*1000,y=9100000+R()*1000,z=200+R()*100,h=R()*6.283;const P=[];
 const step=[0.3,1,2,5][c%4];for(let k=0;k<n;k++){P.push([x,y,z]);const kait=(k<4||k>n-5)&&R()<0.5;h+=kait?(R()-0.5)*4:(R()-0.5)*0.3;const s=step*(0.3+R()*1.5);x+=s*Math.cos(h);y+=s*Math.sin(h);z+=(R()-0.5)*0.2;}
 const Q=hookTrim(P.map(p=>p.slice()));K.push({p:P,q:Q});}
const ubah=K.filter(k=>k.q.length!==k.p.length).length;fs.writeFileSync(out,JSON.stringify(K));console.log('kasus',K.length,'terpangkas',ubah);
