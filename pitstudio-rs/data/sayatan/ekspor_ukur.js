// Kunci alat Ukur (a49 ukText/ukBear/ukFmt, Pit Studio HTML 0.1.39) — fungsi disalin apa adanya, dijalankan di Chromium (Playwright): Math.atan2 Node ≠ Chromium.
// Pakai: node ekspor_ukur.js <a49_ukur.js terformat> <ukur_k.json>
const fs=require('fs');const src=fs.readFileSync(process.argv[2],'utf8');const m=src.match(/function ukFmt[\s\S]*?\nfunction ukDraw/)[0].replace(/\nfunction ukDraw$/,'');
const {chromium}=require('playwright');(async()=>{const br=await chromium.launch();const pg=await br.newPage();const P=[[[0,0,0],[30,40,5]],[[100,200,300],[100,200,300]],[[0,0,10],[-3,4,9.96]],[[1234.5,9876.5,250],[5234.5,-876.5,180.04]],
[[0,0,0],[0,-5,-1e-3]],[[0,0,0],[-7,-7,7]],[[0,0,0],[0.005,0,2]],[[10,10,10],[12345678,10,-0.05]],[[0,0,0],[-1,1e-9,0.25]],[[5,5,5],[5,5,4.96]],[[0,0,0],[0.004,0.003,-0.04]]];
const o=await pg.evaluate(([m,P])=>{const f=new Function(m+';return ukText;')();return P.map(([a,b])=>{const r=f(a,b);return {a,b,h:r.h,s:r.s,dz:r.dz,an:r.an,az:r.az,teks:r.html.replace(/<\/?b>/g,''),pendek:r.short};});},[m,P]);await br.close();
fs.writeFileSync(process.argv[3],JSON.stringify(o,null,0));for(const q of o)console.log(q.teks,'|',q.pendek);})();
