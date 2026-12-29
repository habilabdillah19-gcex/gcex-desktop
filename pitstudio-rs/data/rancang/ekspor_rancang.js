// Kunci jawaban a11 "Rancang Otomatis" (auCands → auRunOne → auScore → auUse) + pola "Lurus bebas" mode Batas topo (lineRamps)
// Pit Studio HTML 0.1.45 pada topografi demo K. Cache HTML (BASE._ta, BASE.PA, TMK) dikosongkan sebelum tiap kandidat.
// Pakai: node ekspor_rancang.js <ps_T.html> <k.pit.json> <stg_topo.pit.json> <keluaran.json.gz>
//        (ONLY=nama,nama → ditambahkan ke berkas lama; 3 halaman sekaligus)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const BS=[[500700,9100480],[501060,9100500],[501080,9100720],[500720,9100700]];
const B=(z,src,x)=>Object.assign({kind:'poly',src,z,mode:'topo',extra:[]},x||{});
const SK={
 pl:{base:B(240,PL),use:1},
 pl_tarik:{base:B(240,PL,{rs:[500900,9100552],rv:[0.2,1]}),dir:-1,use:1},
 bs_dangkal:{base:B(240,BS,{zBot:340}),use:1},
 // pola Lurus bebas: Buat pit biasa
 lurus:{base:B(240,BS,{zBot:330}),free:1},
 lurus_pl:{base:B(240,PL,{zBot:310}),free:1},
 lurus_tarik:{base:B(240,PL,{zBot:320,rs:[500900,9100552],rv:[-1,-0.2]}),free:1},
 stg:{stage:1},
 stg_c2:{stage:1,sb:[[500879,9100472],[501099,9100511],[501077,9100641],[500857,9100602]],sz:250},
 // sepanjang jalan pit final: searchFinEntry (pintu masuk menuju ujung atas jalan final) benar-benar dijalankan
 stg_fin:{stage:1,sb:[[500760,9100450],[500980,9100480],[500960,9100610],[500740,9100580]],sz:250},
};
(async()=>{const [html,kp,sp,out]=process.argv.slice(2);const b=await chromium.launch(),R=process.env.ONLY&&fs.existsSync(out)?JSON.parse(zlib.gunzipSync(fs.readFileSync(out))):{},Q=Object.keys(SK).filter(n=>!process.env.ONLY||process.env.ONLY.split(',').includes(n));
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const j=JSON.parse(fs.readFileSync(sk.stage?sp:kp,'utf8'));j.rOn=true;if(sk.base){j.base=sk.base;j.dir=sk.dir||1;}else{if(sk.sb){j.stg.base.src=sk.sb;j.stg.base.z=sk.sz;}sk.pit=j;}const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(sk.stage?9000:4000);fs.unlinkSync(f);const t0=Date.now();
  R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(()=>{const segar=()=>{try{delete BASE._ta;TMK=null;if(BASE.PA)BASE.PA=BASE.P;}catch(_){}};const _r=runNew;runNew=function(){segar();return _r.apply(this,arguments);};
   $('rOn').checked=true;if(!BASE.src3)BASE.src3=drape(BASE.src.map(p=>[p[0],p[1],0]));const ring=S=>S.map(s=>({t:s.t,z:s.z,n:s.pts.length,p:s.pts}));
   try{if(${!!sk.free}){$('rpat').querySelector('[data-v=free]').click();runNew();const r=curR();return {warn:r.warn||[],html:$('res').innerText,vol:r.vol&&r.vol.tot,S:ring(r.S)};}
    const C=auCands(),rows=[];AU.res=[];for(const c of C){segar();AU.b0=null;let r;const t=performance.now();try{r=auRunOne(c);}catch(e){r={c,err:e.message};}r.ms=performance.now()-t;AU.res.push(r);}
    const base=AU.res.find(r=>!r.c.mode&&!r.err);for(const r of AU.res){let s;try{s=auScore(r,base);}catch(e){s='galat';}rows.push(r.err?{nm:r.c.nm,mode:r.c.mode,err:r.err,s}:{nm:r.c.nm,mode:r.c.mode,s,floor:r.floorZ,zr:isFinite(r.zr)?r.zr:null,direct:r.direct?r.direct.zl:null,vol:r.vol,noAcc:r.noAcc,miss:!!r.miss,sb:r.sb,brk:r.brk,off:r.off,q:r.q&&{len:r.q.len,g:r.q.gradeMax,ovl:r.q.ovl},warn:r.warn,entry:r.c.entry?{pt:r.c.entry.pt,dir:r.c.entry.dir,e:r.c.entry.e,n:r.c.entry.tried}:null,ln:r.c.ln?{p:r.c.ln.rm.p0,v:r.c.ln.rm.v}:null,ms:Math.round(r.ms)});}
    let use=null;if(${!!sk.use}){let bi=-1,bs=-1e9;rows.forEach((r,i)=>{if(r.s!==null&&r.s!=='galat'&&r.s>bs){bs=r.s;bi=i;}});segar();auUse(bi);const r=curR();use={i:bi,vol:r.vol&&r.vol.tot,S:ring(r.S),rflip:RFLIP,rpat:rpat(),rs:BASE.rs||null,rv:BASE.rv||null};}
    return {rows,use};}catch(e){return {galat:e.message+e.stack};}})()`));
  const r=R[nm];fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));
  console.log(nm,((Date.now()-t0)/1000).toFixed(0)+'s',r.galat||'',r.rows?r.rows.map(q=>'\n   '+q.nm+' | '+(q.err||[q.s,'RL',q.floor,q.zr,Math.round(q.vol),'akses',q.noAcc,'sb',q.sb,'pts',q.brk,JSON.stringify(q.q),q.ms+'ms'].join(' '))).join(''):JSON.stringify(r.warn)+r.vol,r.use?'\n   use '+r.use.i:'',dlg.join(' | '));await p.close();};
 await Promise.all([0,1,2].map(async()=>{while(Q.length)await satu(Q.shift());}));await b.close();})();
