// Ekspor input + hasil apRun (Pit Studio HTML) untuk beberapa variasi pengaturan → kunci jawaban port Rust.
// Kunci 0.1.45 (aturan bawaan prec / acc / ramp / lead2 menyala, blok terkunci) dikemas jadi data/jadwal/v45.json.gz {input, hasil[]}.
// Pakai: node ekspor_jadwal.js <file_uji.html> <folder_keluar>   (file uji dibuat dengan mkt.sh, memuat window.__T)
const {siap}=require(process.env.SCH||'./sch.js');const fs=require('fs');
const VAR=[
 ['bawaan',{}],
 ['ore_sr4',{tg:{srmax:4}}],
 ['ore_sr3_p50',{tg:{srmax:3,srpct:50}}],
 ['lama_sr4',{sq:{str:'lama'},tg:{srmax:4}}],
 ['lama_dir90',{sq:{str:'lama',dir:'90'}}],
 ['lama_nolvl_bcm',{sq:{str:'lama'},tg:{lvl:false,bcm:5000,srmax:5}}],
 ['pusat_prec25',{sq:{str:'pusat',prec:true,slope:25}}],
 ['pusat_prec35_acc',{sq:{str:'pusat',prec:true,slope:35,acc:true},tg:{srmax:4}}],
 ['tepi_prec25',{sq:{str:'tepi',prec:true,slope:25}}],
 ['pusat_pit',{sq:{str:'pusat',pola:'pit'}}],
 ['pusat_persegi_titik',{sq:{str:'pusat',pola:'persegi',cx:'@cx',cy:'@cy'}}],
 ['ore_prec_acc_maxd1',{sq:{prec:true,acc:true,sep:0,maxd:1}}],
 ['grade',{tg:{lock:'grade',gmin:'@gmin',gmax:'@gmax',srpct:60}}],
 ['oremax',{tg:{ore:'@ore',oremax:'@oremax'}}],
 ['oks',{tg:{lock:'oks',sulf:40,sulftol:10,scut:1,srpct:50}}],
 ['minggu',{cal:{t:'minggu'},tg:{srmax:4}}],
 ['dua_fleet',{fl2:true,tg:{srmax:5}}],
 // blok terkunci (PL.lock): bench teratas kolom ke-7 dan ke-20 + kunci periode jauh
 ['kunci_atas',{lock:1}],
 ['kunci_atas_sr4',{lock:1,sq:{prec:true,slope:30,ramp:true},tg:{srmax:4}}],
 ['expo0_sep3',{sq:{expo:0,sep:3}}],
];
(async()=>{const [file,out]=process.argv.slice(2);const {b,p,errs}=await siap(file);
 const r=await p.evaluate(VAR=>window.__T(`(()=>{const VAR=${JSON.stringify(VAR)};
 const R=MB.R,G=SCH.grid,X0=plBlocks();
 // kolom sulfur sintetis (deterministik) agar kuncian oksida/sulfida bisa diuji
 R.xn=['S'];for(const o of R.L){const h=((o.s*73856093)^(o.b*19349663)^(o.k*83492791))>>>0;o.xa={S:(h%1000)/400};}
 const c=plCfg(),base=JSON.parse(JSON.stringify({tg:c.tg,sq:c.sq,cal:c.cal,fl:c.fl}));
 const B=X0.B;const og=B.filter(o=>o.ore>0).map(o=>o.g).sort((a,b)=>a-b),gm=og[og.length>>1];
 let tO=0;for(const o of B)tO+=o.ore||0;
 const sub={'@gmin':+(gm*0.85).toFixed(3),'@gmax':+(gm*1.15).toFixed(3),'@ore':Math.round(tO/60),'@oremax':Math.round(tO/40)};
 const {P:XY}=apXY(B,G);let cx=0,cy=0;for(const o of B){const q=XY.get(o.key);cx+=q[0];cy+=q[1];}sub['@cx']=+(cx/B.length+30).toFixed(2);sub['@cy']=+(cy/B.length-20).toFixed(2);
 const fix=o=>{for(const k in o)if(typeof o[k]==='string'&&o[k] in sub)o[k]=sub[o[k]];return o;};
 const nf=v=>v==null||!isFinite(v)?null:v;
 const input={blok:B.map(o=>({key:o.key,k:o.k,s:o.s,b:o.b,vol:o.vol,ore:o.ore||0,met:o.met||0,g:nf(o.g),waste:o.waste||0,wv:o.wv==null?null:o.wv,i0:o.i0,i1:o.i1,j0:o.j0,j1:o.j1,s_attr:o.xa.S})),
  grid:{nx:G.nx,ny:G.ny,cx:Array.from(G.cx,nf),cy:Array.from(G.cy,nf),ux:G.ux,uy:G.uy,vx:G.vx,vy:G.vy},bh:apBh(),xn:R.xn,jalan:(typeof apRampPts==='function'&&apRampPts())||[]};
 const hasil=[];
 for(const [nm,v] of VAR){
  PL.cfg.tg=fix(Object.assign({},base.tg,v.tg||{}));PL.cfg.sq=fix(Object.assign({},base.sq,v.sq||{}));PL.cfg.cal=Object.assign({},base.cal,v.cal||{});
  PL.cfg.fl=JSON.parse(JSON.stringify(base.fl));if(v.fl2){PL.cfg.fl[0].role='ore';PL.cfg.fl.push(Object.assign({},PL.cfg.fl[0],{nm:'Fleet B',role:'waste',n:2}));}
  const cfg=plCfg();const F=plFleets();const N=cfg.cal.t==='shift'?5000:cfg.cal.t==='hari'?3000:cfg.cal.t==='minggu'?600:150;const cal=plCal(N).map(q=>({lab:q.lab,shifts:q.shifts}));
  const kol=new Map();for(const q of B){const c=q.s+'|'+q.b;if(!kol.has(c)||kol.get(c).k<q.k)kol.set(c,q);}const atas=[...kol.values()];PL.lock=new Map(v.lock?[[atas[20].key,2],[atas[7].key,0],[atas[33].key,5],['bukan|blok|1',1]]:[]);
  let res,err=null;try{res=apRun();}catch(e){err=e.message;}
  const o={nama:nm,tg:cfg.tg,sq:cfg.sq,lock:[...PL.lock.entries()],fleet:F.map(f=>({cap:plFcap(f),role:f.role||'any'})),cal,galat:err};
  if(res){o.periode=res.P.map(q=>({lab:q.lab,blok:q.blocks,vol:q.vol,ore:q.ore,met:q.met,su:q.su,wv:q.wv,wt:q.wt,viol:q.viol,miss:!!q.missL,tail:!!q.tail,fu:q.fu}));
   o.stop=res.stop?{lab:res.stop.lab,miss:res.stop.miss,allow:res.stop.allow,left:res.stop.left}:null;o.selesai=res.done.size;o.sisa=res.left.length;o.n_relax=res.nRelax|0;o.ok_pct=res.okPct;o.meleset=plRep().rows.filter(q=>!(q.okO&&q.okS&&q.okG)).length;}
  hasil.push(o);}
 PL.cfg.tg=base.tg;PL.cfg.sq=base.sq;PL.cfg.cal=base.cal;PL.cfg.fl=base.fl;
 PL.lock=new Map();return {input,hasil};})()`),VAR);
 fs.writeFileSync(out+'/input.json',JSON.stringify(r.input));
 for(const h of r.hasil){fs.writeFileSync(out+'/v_'+h.nama+'.json',JSON.stringify(h));console.log(h.nama.padEnd(22),h.galat?'GALAT '+h.galat:('periode '+h.periode.length+' selesai '+h.selesai+' sisa '+h.sisa+(h.stop?' STOP '+h.stop.lab:'')+' relax '+h.n_relax));}
 console.log(errs.join('\n')||'tanpa error');await b.close();})();
