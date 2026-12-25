// Kunci kategori ore, unsur lain, dan tujuan material (a36 GT.cats / GT.ex / GT.destR; gtAgg + gtCsvX) pada laporan desain & tanpa desain, dan
// preset kelas GC-Ex (gtPreset). Demo Pit Schedule (prepK), Pit Studio HTML 0.1.45.
// Pakai: node ekspor_gt_rinci.js <ps_T.html> <keluaran.json.gz> <berkas.mdl> <atribut kategori> <batas kategori> [unsur lain,…]
const {siap}=require('../laporan_bm/sch.js'),fs=require('fs'),path=require('path'),zlib=require('zlib');
const PRE={work:{ly:{destR:[{m:'LGO',sf:'yes',d:'SP Sulfida'},{m:'LGO',sf:'any',d:'SP Oksida'}]}},x:{bxui:{rAttr:'au',sfOn:true,sxsThr:1.3,dest:'Umum',rules:[{lo:0.5,hi:1.2,c:'#123456',m:'LGO'},{lo:1.2,hi:'',m:'HGO'}],pst:[{name:'Tiga kelas',p:{rAttr:'sg',rules:[{lo:'0.3',hi:'0.6',m:'MIN'},{lo:0.6,hi:1,m:'LG'},{lo:1,hi:null,m:''}],destR:[{m:'MIN',d:'Timbun'}],sxsThr:0.9}}]}}};
(async()=>{const {b,p,errs}=await siap(process.argv[2]);const by=[...fs.readFileSync(process.argv[4])],sx=process.argv[5],thr=+process.argv[6],ex=(process.argv[7]||'').split(',').filter(Boolean);
await p.evaluate(async([by,nm])=>window.__T(`(async(by,nm)=>{await gtLoad(new File([Uint8Array.from(by)],nm));GT.attr='au';GT.sg='sg';try{gtOpen(true);}catch(_){}})`)(by,nm),[by,path.basename(process.argv[4])]);
const d=await p.evaluate(([a,b,c,d])=>window.__T(`(async(sx,thr,ex,PRE)=>{const V={};
 const kat2=[{nm:'Oxide',lo:'',hi:thr},{nm:'Sulfide',lo:thr,hi:''}],kat3=[{nm:'A',lo:thr*0.9,hi:thr},{nm:'Sulfat, "B"',lo:thr,hi:thr*1.1}];
 const run=async(k,o)=>{PX.on=true;Object.assign(GT,{sx:'',sfOn:false,cats:kat2,ex:[],wdest:undefined,dest:'',destR:[{m:'LG',sf:'any',d:'Stockpile LG'},{m:'HG',sf:'any',d:'ROM'}]},o.gt);const r=await window.__PS3.bmTopo.run(o.r);if(r.err)throw new Error(r.err);
  const R=GT.dres,X={out:R.out,B:R.B,np:R.np,fl:false,nm:R.nm,vol:R.vol},a=gtAgg(X),nn=q=>[...q].map(v=>v===v?v:null),ar=q=>({v:nn([...q.t,...q.gt,...q.v,...q.xm,...q.xt]),c:q.c?q.c.map(ar):null});let s=null;const d0=dl;dl=t=>{s=t;};try{gtCsvX(X,'x');}finally{dl=d0;}
  V[k]={o:o.gt,r:o.r,nm:R.nm,hb:+$('gdhb').value||10,rows:a.rows.map(r=>ar(r[0])),tot:ar(a.tot),dl:Object.entries(a.dl),ex:a.ex,cats:a.cats,csv:s};};
 const K={sx,sfOn:true};
 await run('ex',{r:{md:'des'},gt:{ex:[...ex,sx]}});await run('kat2',{r:{md:'des'},gt:{...K,ex,destR:[{m:'LG',sf:'yes',d:'SP sulfida'},{m:'LG',sf:'any',d:'SP LG'},{m:'HG',sf:'no',d:'ROM'}],dest:'Cadangan'}});
 await run('kat3_prop',{r:{md:'des',rule:'prop'},gt:{...K,cats:kat3,ex:[sx],wdest:'Timbunan Utara'}});await run('kat2_topo',{r:{md:'topo'},gt:{...K,ex:[sx],destR:[{m:'HG',sf:'any',d:'ROM'}]}});
 /* preset */const pr=[];{const s=$('gtps');await gtPreset(new File([JSON.stringify(PRE)],'gcex_project.json'));for(let i=0;i<s.options.length;i++){s.value=i;s.onchange();pr.push({nm:s.options[i].text.split(' — ')[0],rules:GT.rules,destR:GT.destR,dest:GT.dest,cats:GT.cats,sfOn:GT.sfOn,attr:GT.attr});}}
 return {attr:'au',sg:'sg',sgc:GT.sgc,v:V,preset:PRE,pr:JSON.parse(JSON.stringify(pr))};})`)(a,b,c,d),[sx,thr,ex,PRE]);
fs.writeFileSync(process.argv[3],zlib.gzipSync(JSON.stringify(d),{level:9}));for(const [k,v] of Object.entries(d.v))console.log(k,v.rows.length,JSON.stringify(v.dl),v.tot.v.slice(0,3).map(x=>Math.round(x)).join('/'));console.log(JSON.stringify(d.pr).slice(0,900));console.log(errs.join('\n')||'tanpa error');await b.close();})();
