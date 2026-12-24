// Kunci a59 tpcPaint: warna tiap titik topografi untuk beberapa skema / matahari. Pakai: node ekspor_warna.js <ps_T.html> <k.pit.json>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const b=await chromium.launch(),p=await b.newPage();p.on('dialog',d=>d.accept());await p.goto('file://'+process.argv[2]);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',process.argv[3]);await p.waitForTimeout(2500);
 const V=[{},{sk:'spektrum',hs:false},{sk:'tanah',az:135,alt:30,k:1},{sk:'abu',az:270,alt:75,k:0.25},{sk:'satu',one:'#3b82f6',az:0,alt:15,k:0.8}];
 const D={sk:'alami',one:'#b7c49a',hs:true,az:315,alt:45,k:0.6,kon:true,kc:'#5a4630'},R={v:[]};
 for(const v of V){const o={...D,...v};const c=await p.evaluate(o=>{window.__o=o;return window.__T(`(()=>{const s=TP[0];delete s.show;delete s.Tshow;Object.assign(TPC,window.__o);tpBuild(s);const C=s.mesh.geometry.attributes.color;return {n:C.count,xyz:Array.from(s.tin.X).map((x,i)=>[x,s.tin.Y[i],s.tin.Z[i]]),T:Array.from(s.tin.T),O,c:Array.from(C.array)};})()`);},o);
  R.xyz=c.xyz;R.T=c.T;R.O=c.O;R.v.push({o,c:c.c.map(x=>+x.toFixed(6))});console.log(JSON.stringify(v),c.n,c.c.slice(0,3));}
 fs.writeFileSync('data/warna/topo.json.gz',zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
