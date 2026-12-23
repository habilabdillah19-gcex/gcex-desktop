// Kunci jawaban a12 "Front galian bulanan" (planRun / planAccept) Pit Studio HTML 0.1.45: pit dasar = hasil Staging demo K.
// Batas raster pit final (FIN.rc/rcs/rs/rb/cum) dikosongkan sebelum tiap desain front: di HTML potongan itu tersimpan terhadap
// permukaan kerja bulan lama, native selalu menghitung ulang (lihat MIGRASI.md).
// Pakai: node ekspor_front.js <ps_T.html> <stg.pit.json> <keluaran.json.gz>   (ONLY=nama,nama · 3 halaman sekaligus)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
// timur laut pit staging (di antara tapak staging dan pit final), selatan, dan lantai staging
const TL=[[500850,9100690],[500990,9100690],[501040,9100760],[500900,9100775]],TG=[[501040,9100500],[501140,9100540],[501150,9100640],[501060,9100660]];
const LT=[[500690,9100470],[500760,9100460],[500860,9100540],[500870,9100600],[500800,9100580],[500720,9100530]];
const SK={
 // dinding runcing dengan jalan yang benar-benar dibangun di dalam pit
 runcing_jalan:{rc:[80,60,88,4,2,0],pref:'atas',bulan:[{zb:300,f:[{ring:TL}]}]},
 drop_otomatis:{fin:0,bulan:[{zb:300,f:[{ring:[[500850,9100690],[501040,9100690],[501080,9100800],[500860,9100800]]}]},{zb:290,t:20000,f:[{drop:1}]}]},
 satu:{bulan:[{zb:320,f:[{ring:TL}]}]},
 satu_sambung:{pref:'atas',bulan:[{zb:320,f:[{ring:TL}]}]},
 dua_auto:{pref:'atas',bulan:[{zb:315,t:400000,auto:1,f:[{ring:TL},{ring:TG,zb:330,w:40}]},{zb:305,t:300000,auto:1,f:[{ring:TL}]}]},
 runcing:{rc:[80,60,88,4,2,0],bulan:[{zb:320,f:[{ring:TG}]}]},
 kotak:{rc:[80,60,88,4,2,1],pref:'atas',bulan:[{zb:325,f:[{ring:TG}]}]},
 drop:{pref:'atas',bulan:[{zb:235,f:[{drop:1,s:'bawah',lf:20}]}]},
 drop_arah:{fin:0,bulan:[{zb:230,t:50000,f:[{drop:1,s:'bawah',v:[0.8,0.6]}]}]},
 lantai:{fin:0,pref:'bawah',bulan:[{zb:230,t:900000,auto:1,f:[{ring:LT}]}]},
};
(async()=>{const [html,sp,out]=process.argv.slice(2);const b=await chromium.launch(),R=process.env.ONLY&&fs.existsSync(out)?JSON.parse(zlib.gunzipSync(fs.readFileSync(out))):{},Q=Object.keys(SK).filter(n=>!process.env.ONLY||process.env.ONLY.split(',').includes(n));
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,400));d.accept();});p.on('console',m=>{if(m.type()==='warning'&&/TypeError|undefined/.test(m.text()))p.peringatan='WARN '+m.text().slice(0,200);});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',sp);await p.waitForTimeout(9000);const t0=Date.now();
  R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(async()=>{const sk=${JSON.stringify(sk)};window.__NOCONF=1;const bersih=()=>{if(!FIN)return;for(const k of ['rcs','rs','rb','cum'])delete FIN[k];FIN.rc=new Map();/* rasSec memakai FIN.rc.has tanpa membuatnya */};
   const _fc=finClamp;finClamp=function(){bersih();return _fc.apply(this,arguments);};
   $('rOn').checked=true;runNew();const r=curR();let hi=null,lo=null;for(const q of r.B)for(const x of (q.roads||[])){/* atas = ujung atas jalan pit final di permukaan; bawah = ujung bawah jalan staging di lantai */for(const q of x.in)if(!hi||q[2]>hi[2])hi=q.slice();if(x.fin||!x.out||x.out.length!==x.in.length)continue;for(const k of [0,x.in.length-1]){const m=[(x.in[k][0]+x.out[k][0])/2,(x.in[k][1]+x.out[k][1])/2,x.in[k][2]];if(!lo||m[2]<lo[2])lo=m;}}
   const L=r.S.map(s=>s.pts.map(p=>p.slice()));edLoad(L,'uji',r);$('mode').querySelector('[data-m="edit"]').click();const P2=window.__PS3.plan2,tt=q=>q==='atas'?hi.slice(0,2):q==='bawah'?lo.slice(0,2):q;
   if(sk.rc){$('epwOn').checked=true;['epwA','epwA0','epwA1','epwB','epwN'].forEach((id,i)=>{$(id).value=sk.rc[i];});$('epwBox').checked=!!sk.rc[5];}$('epfin').checked=sk.fin!==0;
   const G=ED.base.tin.G,o={L,hi,lo,mode:MODE,epd:$('epd').value,wm:wallMeasure(ED.base.S),dasar:{vol:ED.base.vol.tot,nx:G.nx,ny:G.ny,foot:ED.base.foot},bulan2:[]};
   if(sk.pref)P2.pref(tt(sk.pref));for(const m of sk.bulan){for(const f of m.f)f.drop?P2.drop(tt(f.s),f.v,f.zb,f.w,f.lf):P2.add(f.ring,f.zb,f.w);const t=performance.now(),tolak=(async()=>{const W=q=>new Promise(r=>setTimeout(r,q));/* planRun yang ditolak lewat alert tidak pernah memanggil done */do await W(500);while(PLAN.busy);await W(500);})();window.__al='';window.alert=q=>{window.__al=q;};await Promise.race([P2.run(m.zb,m.t||0,m.tol||10,!!m.auto),tolak]);const M=PLAN.cur;if(!M){o.bulan2.push({err:window.__al||$('epres').innerText});break;}
    const ak=M.acc&&M.acc.map(a=>a&&({ok:a.ok,start:a.start,len:a.len,gmax:a.gmax,path:a.path,z0:a.z0,zf:a.zf,steep:a.steep,fill:a.fill,gap:a.gap,at:a.at,inFront:a.inFront,ax:a.ax&&{lenOld:a.ax.lenOld,lenNew:a.ax.lenNew,gOld:a.ax.gOld,gNew:a.ax.gNew,wOld:a.ax.wOld}}));
    o.bulan2.push({ms:Math.round(performance.now()-t),sum:M.sum,vol:M.vol.tot,zmin:M.zmin,fr:M.fr.map(f=>({pushback:!!f.pushback,variant:f.variant,over:f.over,v:f.v,d:f.d,zb:f.zb,zf:f.zf,area:f.area,capped:!!f.capped,warn:f.warn,ring:f.ring})),chk:M.chk,fin:M.fin,rq:M.rq&&{len:M.rq.len,gaps:M.rq.gaps,g:M.rq.gradeMax,n:M.rq.pieces},rend:M.rend,acc:ak,foot:M.foot,S:M.S.map(s=>({t:s.t,z:s.z,p:s.pts}))});P2.accept();{/* teks .str bulan ini terhadap permukaan kerja SEBELUM bulan ini (di HTML WS sudah memuat bulan itu sendiri, lihat MIGRASI.md) */const d0=dl,ws=WS.slice();WS.length=PLAN.months.length;let got=null;dl=d=>{got=d;};try{P2.exp(PLAN.months.length-1);}finally{dl=d0;WS.length=0;WS.push(...ws);}if(got&&typeof got!=='string')got=await got.text();o.bulan2[o.bulan2.length-1].str=got;}}
   return o;})()`),{dlg});
  const x=R[nm];console.log(nm,p.peringatan||'',Math.round((Date.now()-t0)/1000)+' dtk',JSON.stringify({hi:x.hi,lo:x.lo,dlg:x.dlg}),x.bulan2.map(m=>JSON.stringify(m.err||{sum:Math.round(m.sum),zmin:m.zmin,fr:m.fr.map(f=>[f.variant,f.pushback,Math.round(f.v),f.d,f.zf,f.warn]),chk:m.chk.map(c=>c.lvl+' '+c.msg),acc:m.acc&&m.acc.map(a=>[a.ok,a.len,a.inFront,a.at])})).join('\n   '));await p.close();fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));};
 let i=0;await Promise.all([0,1,2].map(async()=>{while(i<Q.length){const n=Q[i++];try{await satu(n);}catch(e){console.log(n,'GAGAL',e.message.slice(0,600));}}}));await b.close();console.log('SELESAI');})();
