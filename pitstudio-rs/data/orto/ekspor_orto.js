// Kunci a96 ortofoto: uv + bayangan tiap titik topografi demo K (orMesh) untuk foto lurus, terputar, dan tanpa shading; affine hasil
// pengecilan world file (orFiles); jumlah segitiga tertempel. Pakai: node ekspor_orto.js <ps_T.html> <k.pit.json>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const b=await chromium.launch(),p=await b.newPage();p.on('dialog',d=>d.accept());p.on('pageerror',e=>console.log('ERR',e.message));await p.goto('file://'+process.argv[2]);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',process.argv[3]);await p.waitForTimeout(2500);
 const T=s=>p.evaluate(s=>window.__T(s),s),R={v:[],aff:[]};
 for(const v of [{aff:[1.4,0,0,-1.4,500300,9100900],shade:true,tpc:{}},{aff:[1.2,0.35,0.35,-1.2,500250,9100700],shade:true,tpc:{az:120,alt:30,k:1}},{aff:[2,0,0,-2,500600,9100500],shade:true,tpc:{az:200,alt:60,k:0.1}},{aff:[1,0,0,-1,500500,9100700],shade:false,tpc:{}}]){
  const r=await T(`(()=>{const v=${JSON.stringify(v)};const s=TP[0];delete s.show;delete s.Tshow;Object.assign(TPC,{az:315,alt:45,k:0.6},v.tpc);tpBuild(s);const cn=document.createElement('canvas');cn.width=600;cn.height=450;const o=orAdd({nm:'x.png',img:cn,w:600,h:450,aff:v.aff,shade:v.shade});const g=o.m[0].geometry,u=g.attributes.uv.array,c=g.attributes.color.array,q=[];for(let i=0;i<g.attributes.uv.count;i+=37)q.push([i,+u[i*2].toFixed(6),+u[i*2+1].toFixed(6),+c[i*3].toFixed(6)]);const t=o.tri;orDel(o);return {q,t};})()`);R.v.push({...v,w:600,h:450,...r});console.log(r.t,r.q.length);}
 // gambar 5000 × 3000 → 4096 px: affine baru
 await T('window.__TO=orLoadImg');
 const a=await T(`(async()=>{const c=document.createElement('canvas');c.width=5000;c.height=3000;const bl=await new Promise(r=>c.toBlob(r,'image/png'));const m=await orFiles([new File([bl],'Foto.png'),new File(['0.25\\n0.01\\n0.02\\n-0.25\\n500400.125\\n9100800.875'],'foto.pgw')]);const o=ORT[0];return {m,w:o.w,h:o.h,aff:o.aff,full:o.full};})()`);console.log(a);R.aff.push({W:5000,H:3000,world:'0.25\n0.01\n0.02\n-0.25\n500400.125\n9100800.875',...a});
 fs.writeFileSync('data/orto/orto.json.gz',zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
