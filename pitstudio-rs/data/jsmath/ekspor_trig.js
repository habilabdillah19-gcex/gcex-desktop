// Kunci jawaban Math.sin / cos / tan / atan2 / acos / atan / exp Chromium (Playwright) untuk ps_core::jsmath.
// Sampel deterministik (mulberry32): sudut derajat→radian 0–360 (pola Pit Studio), radian acak ±20, kecil, dekat kelipatan π/2.
// Pakai: node ekspor_trig.js <keluaran.json>   (lalu gzip -9 -n)
const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage();
const r=await p.evaluate(()=>{let a=20261219;const R=()=>{a|=0;a=a+0x6D2B79F5|0;let x=Math.imul(a^a>>>15,1|a);x=x+Math.imul(x^x>>>7,61|x)^x;return ((x^x>>>14)>>>0)/4294967296;};
 const X=[];for(let i=0;i<3000;i++)X.push(R()*360*Math.PI/180);for(let i=0;i<3000;i++)X.push((R()-0.5)*40);for(let i=0;i<1000;i++)X.push((R()-0.5)*1e-3);
 for(let i=0;i<1000;i++)X.push(Math.round((R()-0.5)*40)*Math.PI/2+(R()-0.5)*1e-6);for(let i=0;i<91;i++)X.push(i*Math.PI/180);
 const T=X.map(x=>[x,Math.sin(x),Math.cos(x),Math.tan(x)]);
 const A=[];for(let i=0;i<4000;i++){const y=(R()-0.5)*(i%3?2:2000),x=(R()-0.5)*(i%4?2:2000);A.push([y,x,Math.atan2(y,x)]);}
 const C=[];for(let i=0;i<3000;i++){const v=i<2900?(R()*2-1):1-R()*1e-6;C.push([v,Math.acos(v),Math.atan(v*50)]);}
 return {T,A,C};});
require('fs').writeFileSync(process.argv[2],JSON.stringify(r));await b.close();})();
