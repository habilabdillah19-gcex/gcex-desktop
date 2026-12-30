// Kunci jawaban lereng menurut azimut + transisi antarzona (a115) Pit Studio HTML 0.1.53: project demo K, tiap skenario
// mengubah `saz` / `sazl` / `sect` / `ovr` / `rOn` / bentuk awal, lalu runNew. Disimpan: isian, string S hasil, volume volOf(RES), dan tabel CSV.
// Pakai: node ekspor_azimut.js <ps_html_dengan___T> <k.pit.json> <keluaran.json.gz> [skenario,…]
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const Z=(a,b,x)=>Object.assign({nm:a+'-'+b,az0:a,az1:b},x);
const S3=[Z(315,45,{A:50,B:6}),Z(45,135,{A:70}),Z(180,270,{A:45,B:8,z0:270,z1:320})];
const zona=(b,A,B)=>{const x=b.map(q=>q[0]),y=b.map(q=>q[1]),mx=(Math.min(...x)+Math.max(...x))/2,x1=Math.max(...x)+400,y0=Math.min(...y)-400,y1=Math.max(...y)+400;return [{nm:'Timur',ring:[[mx,y0],[x1,y0],[x1,y1],[mx,y1]],A,B}];};
/* puncak pit / batas topo: poligon tak beraturan ± 480 × 360 m di dalam topografi demo K */
const poli=x=>Object.assign({kind:'poly',src:[[500590,9100400],[500860,9100380],[501060,9100470],[501040,9100660],[500900,9100740],[500640,9100720],[500560,9100560]]},x);
const SK={
 dasar:pj=>({rOn:false,saz:S3,sazl:20}),
 dasar_jalan:pj=>({rOn:true,saz:S3,sazl:20}),
 tegas_per_bench:pj=>({rOn:false,saz:S3,sazl:0,ovr:[{z0:300,z1:305,bench:true,bt:'catch',zn:''},{z0:310,z1:315,bench:true,bt:'',zn:'',A:55},{z0:260,z1:290,A:60}]}),
 zona_transisi:pj=>({rOn:false,sazl:30,sect:zona(pj.base.src,45,7)}),
 puncak:pj=>({rOn:false,saz:S3,sazl:20,base:poli({mode:'top',z:350}),prm:Object.assign({},pj.prm,{pZmin:'300'})}),
 topo:pj=>({rOn:false,saz:S3,sazl:20,base:poli({mode:'topo',z:240}),prm:Object.assign({},pj.prm,{srl:'290'})}),
 topo_jalan:pj=>({rOn:true,saz:S3,sazl:20,base:poli({mode:'topo',z:240}),prm:Object.assign({},pj.prm,{srl:'290'})}),
};
(async()=>{const [html,pjf,out,pilih]=process.argv.slice(2);const b=await chromium.launch();const R={},pj0=JSON.parse(fs.readFileSync(pjf));
 const L=Object.keys(SK).filter(k=>!pilih||pilih.split(',').includes(k));
 await Promise.all(L.map(async nm=>{const p=await b.newPage({viewport:{width:1600,height:900}});const errs=[];p.on('pageerror',e=>errs.push('PAGEERR '+e.message));p.on('dialog',d=>{errs.push('DIALOG '+d.message().slice(0,200));d.accept();});
  const ub=SK[nm](pj0),f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(Object.assign({},pj0,ub)));await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(2000);
  const r=await p.evaluate(()=>window.__T(`(()=>{const t0=performance.now();runNew();const dt=performance.now()-t0;return {dt,S:RES.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),vol:volOf(RES).tot,csv:azCSV(RES),warn:RES.warn||[]};})()`));fs.unlinkSync(f);
  R[nm]={ubah:ub,S:r.S,vol:r.vol,csv:r.csv};console.log(nm,'string',r.S.length,'vol',Math.round(r.vol),(r.dt/1000).toFixed(1)+' dtk',errs.filter(e=>!/GL Driver/.test(e)).join(' | '));await p.close();}));
 const U={};for(const k of L)U[k]=R[k];fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(U),{level:9}));await b.close();})();
