// Kunci jawaban desain bench demi bench (a9 IB, Bench Break) + hitungan desain terpandu (a13) Pit Studio HTML 0.1.45.
// Tiap skenario = isian project yang digabung (`pj`) + deretan perintah (`op`), keduanya disimpan di kunci dan dijalankan ulang di Rust.
// ibCommit ditahan selama perintah berjalan lalu dijalankan sekali di akhir: di HTML tiap commit menambah peringatan yang sama lagi.
// Pakai: node ekspor_ib.js <ps_T.html> <stg.pit.json> <keluaran.json.gz>   (ONLY=nama,nama)
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const BS=[[500700,9100480],[501060,9100500],[501080,9100720],[500720,9100700]],PL=[[500820,9100560],[500990,9100540],[501010,9100650],[500900,9100700],[500810,9100660]];
const A=[[500700,9100470],[500900,9100540],[500880,9100640],[500690,9100560]],C2=[[500879,9100472],[501099,9100511],[501077,9100641],[500857,9100602]];
const des=(mode,src,z,x)=>({mode:'new',base:Object.assign({kind:'poly',mode,src,z,extra:[]},x)}),stg=(mode,src,z)=>({mode:'stage',stg:{base:{kind:'poly',mode,src,z,extra:[]}}});
const T=n=>Array(n).fill(['terima']);
const SK={
 naik:{pj:{mode:'new',rOn:true},op:[...T(3),['balik',0],...T(2),['sbu',0],...T(2),['sb',0.4],...T(1),['batal'],['sb',0.4],['sbhapus',0],['on',0,false],...T(1),['on',0,true],['auto']]},
 naik_polos:{pj:{mode:'new',rOn:false},op:[...T(2),['batal'],['auto']]},
 topo_pandu:{pj:Object.assign({rOn:true,prm:{pZmin:'270'}},des('topo',BS,240)),op:[['udara'],['saran',3000000],...T(1),['seret',0,1,-14,9],['saran',600000],...T(1),['seret',0,0,900,900],['bentuk'],['seret',0,2,8,-20],...T(2),['saran',0],['zona',[[500760,9100500],[500990,9100500],[500990,9100690],[500760,9100690]]],...T(1),['saran',400000],['zona',[[500800,9100500],[501060,9100500],[501060,9100690],[500800,9100690]]],...T(1),['zonahapus',0],['batal'],['auto']]},
 topo_dalam:{pj:Object.assign({rOn:true,prm:{pZmin:'200'}},des('topo',PL,240)),op:[...T(2),['saran',1],['on',0,false],['saran',0],['on',0,true],['balik',0],['auto'],['saran',0]]},
 topo_bebas:{pj:Object.assign({rOn:true},des('topo',BS,240)),pola:'free',op:[...T(3),['saran',0],['auto']]},
 puncak:{pj:Object.assign({rOn:true},des('top',BS,330)),op:[...T(1),['arah',[501060,9100600],[500900,9100640]],...T(2),['arah',[500710,9100600],[500800,9100560]],...T(2),['arah',[500905,9100485],[500905,9100486]],['arah',[500905,9100485],[500700,9100475]],...T(1),['batal'],['auto']]},
 stg_topo:{pj:Object.assign({rOn:true},stg('topo',C2,250)),op:[['saran',0],...T(3),['saran',500000],['auto']]},
 stg_topo_a:{pj:Object.assign({rOn:false},stg('topo',A,240)),op:[...T(2),['saran',0],['auto'],['saran',0]]},
 topo_saran:{pj:Object.assign({rOn:true,dir:'-1'},des('topo',A,240)),op:[['saran',0],...T(1),['saran',60000],['cincin',[[500780,9100560],[500784,9100560],[500784,9100564]]],['bentuk'],['cincin',[[500740,9100500],[500860,9100540],[500850,9100600],[500730,9100560]]],['saran',60000],...T(1),['saran',90000],['sbu',0],['saran',120000]]},
 topo_saran2:{pj:Object.assign({rOn:true},des('topo',A,240)),op:[...T(5),['saran',0],...T(1),['saran',0]]},
 naik_sb:{pj:{mode:'new',rOn:true},op:[...T(1),['sb',0.01],...T(1),['sb',0.99],...T(1),['sb',0.4,18],['sb',0.4,150],...T(1),['sb',0.3],['arahp',[-1,0.4]],...T(1),['sb',0.5],['balik',0],...T(2),['sb',0.35],['sb',0.7],...T(1),['auto']]},
 naik_sb2:{pj:{mode:'new',rOn:true,dir:'-1'},op:[...T(2),['sbu',0],...T(1),['arahp',[0.3,-1]],...T(1),['sb',0.45,-15],...T(2),['sb',0.0],...T(2)]},
 stg_naik:{pj:{mode:'stage',rOn:true},op:[...T(4),['sbu',0],...T(2),['auto']]},
};
(async()=>{const [html,sp,out]=process.argv.slice(2);const b=await chromium.launch(),only=process.env.ONLY,R=only&&fs.existsSync(out)?JSON.parse(zlib.gunzipSync(fs.readFileSync(out))):{},Q=Object.keys(SK).filter(n=>!only||only.split(',').includes(n));
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}}),dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,300));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const pj=JSON.parse(fs.readFileSync(sp,'utf8')),prm=Object.assign({},pj.prm,sk.pj.prm);Object.assign(pj,sk.pj,{prm});const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(pj));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(9000);fs.unlinkSync(f);const t0=Date.now();
  R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(async()=>{const sk=${JSON.stringify(sk)},C=P=>(P||[]).map(r=>r.map(q=>[q.X,q.Y])),W_=ms=>new Promise(r=>setTimeout(r,ms));window.__NOCONF=1;
   window.gdHook=()=>{};const _ic=ibCommit;ibCommit=()=>{};if(sk.pola)$('rpat').querySelector('[data-v='+sk.pola+']').click();ibStart();const o={O,base:C(BASE.P),op:[],lk:[]};let I=window.IB;
   const klik=(k,i)=>$('ibrl').querySelector('['+k+'="'+i+'"]').click(),cek=(k,i,v)=>{const c=$('ibrl').querySelector('['+k+'="'+i+'"]');c.checked=v===undefined?!c.checked:v;c.onchange();};
   const lihat=()=>{const r=I.pv,q=r.bench;return {n:I.B.length,z:I.cur.z,stop:r.stop||null,warn:r.warn,mf:I.maskFail||null,mask:!!I.mask,vol:gdBenchVol(q),ramps:I.ramps.map(m=>({nm:m.nm,dir:m.dir,on:m.on,sbe:!!m.sbEnd,sbs:(m.sbs||[]).length,pt:m.pt})),bench:q&&{zt:q.zt,zc:q.zc,berm:q.berm,toe:C(q.toe),crest:C(q.crest),roads:(q.roads||[]).map(x=>[x.in,x.out])},keluar:!!(I.up&&q&&crestOut(q.crest,q.zc))};};
   o.lk.push(lihat());
   for(const x of sk.op){const y=x.slice();let ek={};window.__al='';window.alert=q=>{window.__al=q;};switch(x[0]){
     case 'terima':$('ibok').click();break;case 'batal':$('ibun').click();break;case 'auto':$('ibauto').click();break;
     case 'on':cek('data-on',x[1],x[2]);break;case 'balik':klik('data-rv',x[1]);break;case 'sbu':cek('data-se',x[1]);break;case 'sbhapus':if((I.ramps[x[1]].sbs||[]).length)klik('data-sc',x[1]);break;
     case 'sb':{/* titik pada dinding: pecahan ruas bench ini dari titik jalan */const rm=I.ramps[0],R_=ringFor(I.cur.P,rm.pt),L=prmAt(I.cur.z).H/RAMP().g,q=ringAt(R_.r,R_.c,R_.n.s+rm.dir*L*x[1]).p;let u=[0,0];if(x[2]){const c=R_.r.reduce((a,b)=>[a[0]+b[0]/R_.r.length,a[1]+b[1]/R_.r.length],[0,0]),n=Math.hypot(q[0]-c[0],q[1]-c[1]);u=[(q[0]-c[0])/n*x[2],(q[1]-c[1])/n*x[2]];}y.length=2;y[1]=[q[0]+u[0],q[1]+u[1]];ibAddSb(y[1]);break;}
     case 'arahp':{/* arah jalan dari titik jalan sekarang */const q=I.ramps[0].pt;y[0]='arah';y[1]=[q[0]+3,q[1]+2];y[2]=[q[0]+3+x[1][0]*60,q[1]+2+x[1][1]*60];$('ibdr').click();RPK(y[1]);RPK(y[2]);break;}
     case 'udara':{let k=0;while(k++<40&&I.pv&&I.pv.bench&&gdBenchVol(I.pv.bench)<1)$('ibok').click();I.hist=[];break;}
     case 'arah':$('ibdr').click();RPK(x[1]);RPK(x[2]);break;
     case 'seret':{gdEdStart();ek.ring=GD.ed.rings.map(r=>r.map(q=>q.slice()));const q=GD.ed.rings[x[1]][x[2]];q[0]+=x[3];q[1]+=x[4];gdApply();GD.ed=null;break;}
     case 'cincin':GD.ed={z:0,rings:[x[1]]};gdApply();GD.ed=null;break;
     case 'bentuk':I.mask=null;I.maskFail=null;ibPreview();break;
     case 'zona':I.brks.push({ring:x[1],z:I.cur.z});I.brk=brkUnion(I.brks);ibPreview();break;case 'zonahapus':I.brks.splice(x[1],1);I.brk=brkUnion(I.brks);ibPreview();break;
     case 'saran':{const r=I.pv;if(!r.bench)break;const L=gdLook(I,r.next,r.ramps,24),D=gdFinDist(I,r.next.P,r.bench.zt);ek={L:{n:L.n,z:L.z,stop:L.stop,floor:L.floor.map(ringOf),area:L.area,w:L.w,road:L.road},D:D&&[D.U,D.T,D.S,D.B]};
      $('gdtv').value=x[1]||'';const V0=I.B.reduce((s,q)=>s+gdBenchVol(q),0);ek.V0=V0;$('gdsg').innerHTML='';const tok=++GD.tok;gdSuggest(tok,I,L,V0,gdBenchVol(r.bench));for(let i=0;i<40;i++)await W_(40);GD.tok++;
      ek.S=[...$('gdsg').children].map(e=>e.innerText.replace(/\\s*Terapkan$/,'').replace(/\\s+/g,' ').trim());break;}
    }if(x[0]!=='saran')o.lk.push(lihat());else o.lk.push(ek);if(ek.ring)o.lk[o.lk.length-1].ring=ek.ring;if(window.__al)o.lk[o.lk.length-1].alert=window.__al;o.op.push(y);}
   ibCommit=_ic;ibCommit();const X=curR();o.akhir={B:X.B.map(q=>({zt:q.zt,zc:q.zc,berm:q.berm,toe:C(q.toe),crest:C(q.crest)})),S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),foot:X.foot,zmin:X.zmin,warn:X.warn};return o;})()`),{dlg});
  const x=R[nm];console.log(nm,Math.round((Date.now()-t0)/1000)+' dtk',JSON.stringify(dlg),'B',x.akhir.B.length,'S',x.akhir.S.length,x.lk.map((l,i)=>(i?x.op[i-1][0]:'mulai')+(l.S?JSON.stringify([l.L.n,l.L.z,l.L.stop,l.D,l.S]):':'+l.n+(l.bench?'':'!'+l.stop)+(l.mf?'~'+l.mf:'')+(l.alert?'«'+l.alert+'»':''))).join(' '));await p.close();fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));};
 let i=0;await Promise.all([0,1].map(async()=>{while(i<Q.length){const n=Q[i++];try{await satu(n);}catch(e){console.log(n,'GAGAL',e.message.slice(0,900));}}}));await b.close();console.log('SELESAI');})();
