// 0.1.42 aturan tambang (sq.ramp drop cut, sq.lead2 lantai kerja, kuncian Grade lackG). Ekspor input + hasil apRun (Pit Studio HTML) untuk beberapa variasi pengaturan → kunci jawaban port Rust.
// Pakai: node ekspor_jadwal.js <file_uji.html> <folder_keluar>   (file uji dibuat dengan mkt.sh, memuat window.__T)
const {siap}=require(process.env.SCH||'./sch.js');const fs=require('fs');
const VAR=[
 ['ramp',{sq:{str:'ore',prec:false,acc:false,ramp:true,lead2:0}}],
 ['lead3',{sq:{str:'ore',prec:false,acc:false,ramp:false,lead2:3}}],
 ['ramp_lead3_acc',{sq:{str:'ore',prec:false,acc:true,ramp:true,lead2:3}}],
 ['bawaan_baru',{sq:{prec:true,acc:true,ramp:true,lead2:3,ds:1,db:1}}],
 ['lama_ramp_lead5',{sq:{str:'lama',prec:false,acc:false,ramp:true,lead2:5},tg:{srmax:4}}],
 ['grade_ramp',{sq:{prec:false,acc:false,ramp:true,lead2:3},tg:{lock:'grade',gmin:'@gmin',gmax:'@gmax',srpct:60}}],
 ['grade_tinggi',{sq:{prec:false,acc:true,ramp:true,lead2:2},tg:{lock:'grade',gmin:'@gmin2',srpct:50}}],
];
(async()=>{const [file,out]=process.argv.slice(2);const {b,p,errs}=await siap(file);
 const r=await p.evaluate(VAR=>window.__T(`(()=>{const VAR=${JSON.stringify(VAR)};
 const R=MB.R,G=SCH.grid,X0=plBlocks();
 // kolom sulfur sintetis (deterministik) agar kuncian oksida/sulfida bisa diuji
 R.xn=['S'];for(const o of R.L){const h=((o.s*73856093)^(o.b*19349663)^(o.k*83492791))>>>0;o.xa={S:(h%1000)/400};}
 const c=plCfg(),base=JSON.parse(JSON.stringify({tg:c.tg,sq:c.sq,cal:c.cal,fl:c.fl}));
 const B=X0.B;const og=B.filter(o=>o.ore>0).map(o=>o.g).sort((a,b)=>a-b),gm=og[og.length>>1];
 let tO=0;for(const o of B)tO+=o.ore||0;
 const sub={'@gmin':+(gm*0.85).toFixed(3),'@gmax':+(gm*1.15).toFixed(3),'@ore':Math.round(tO/60),'@oremax':Math.round(tO/40),'@gmin2':+(og[Math.floor(og.length*0.8)]).toFixed(3)};
 const {P:XY}=apXY(B,G);let cx=0,cy=0;for(const o of B){const q=XY.get(o.key);cx+=q[0];cy+=q[1];}sub['@cx']=+(cx/B.length+30).toFixed(2);sub['@cy']=+(cy/B.length-20).toFixed(2);
 const fix=o=>{for(const k in o)if(typeof o[k]==='string'&&o[k] in sub)o[k]=sub[o[k]];return o;};
 const nf=v=>v==null||!isFinite(v)?null:v;
 const input={blok:B.map(o=>({key:o.key,k:o.k,s:o.s,b:o.b,vol:o.vol,ore:o.ore||0,met:o.met||0,g:nf(o.g),waste:o.waste||0,wv:o.wv==null?null:o.wv,i0:o.i0,i1:o.i1,j0:o.j0,j1:o.j1,s_attr:o.xa.S})),
  grid:{nx:G.nx,ny:G.ny,cx:Array.from(G.cx,nf),cy:Array.from(G.cy,nf),ux:G.ux,uy:G.uy,vx:G.vx,vy:G.vy,bx:G.bx||null,by:G.by||null},bh:apBh(),xn:R.xn,jalan:apRampPts()};
 const hasil=[];
 for(const [nm,v] of VAR){
  PL.cfg.tg=fix(Object.assign({},base.tg,v.tg||{}));PL.cfg.sq=fix(Object.assign({},base.sq,v.sq||{}));PL.cfg.cal=Object.assign({},base.cal,v.cal||{});
  PL.cfg.fl=JSON.parse(JSON.stringify(base.fl));if(v.fl2){PL.cfg.fl[0].role='ore';PL.cfg.fl.push(Object.assign({},PL.cfg.fl[0],{nm:'Fleet B',role:'waste',n:2}));}
  const cfg=plCfg();const F=plFleets();const N=cfg.cal.t==='shift'?5000:cfg.cal.t==='hari'?3000:cfg.cal.t==='minggu'?600:150;const cal=plCal(N).map(q=>({lab:q.lab,shifts:q.shifts}));
  let res,err=null;try{res=apRun();}catch(e){err=e.message;}
  const o={nama:nm,tg:cfg.tg,sq:cfg.sq,fleet:F.map(f=>({cap:plFcap(f),role:f.role||'any'})),cal,galat:err};
  if(res){o.periode=res.P.map(q=>({lab:q.lab,blok:q.blocks,vol:q.vol,ore:q.ore,met:q.met,su:q.su,wv:q.wv,wt:q.wt,miss:!!q.missL,tail:!!q.tail,fu:q.fu}));
   o.stop=res.stop?{lab:res.stop.lab,miss:res.stop.miss,allow:res.stop.allow,left:res.stop.left}:null;o.selesai=res.done.size;o.sisa=res.left.length;o.n_relax=res.nRelax|0;o.ok_pct=res.okPct;o.buka=(PL._buka||[]).map(q=>[q.k,q.ramp,q.atas,q.adaAtas]);}
  hasil.push(o);}
 PL.cfg.tg=base.tg;PL.cfg.sq=base.sq;PL.cfg.cal=base.cal;PL.cfg.fl=base.fl;
 return {input,hasil};})()`),VAR);
 fs.writeFileSync(out+'/input.json',JSON.stringify(r.input));
 for(const h of r.hasil){fs.writeFileSync(out+'/v_'+h.nama+'.json',JSON.stringify(h));console.log(h.nama.padEnd(22),h.galat?'GALAT '+h.galat:('periode '+h.periode.length+' selesai '+h.selesai+' sisa '+h.sisa+(h.stop?' STOP '+h.stop.lab:'')+' relax '+h.n_relax));}
 console.log(errs.join('\n')||'tanpa error');await b.close();})();
