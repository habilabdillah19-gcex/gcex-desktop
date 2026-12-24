// Kunci a60 / a84: blok terpilih (b3Run), jumlah & ton per kelas, warna, kelas otomatis per unsur. Demo Pit Schedule (prepK) + berkas .mdl.
// Pakai: node ekspor_bm3d.js <ps_T.html> <keluaran.json> <berkas.mdl> [atribut kadar] [atribut sg]
const {siap}=require('../laporan_bm/sch.js'),fs=require('fs'),path=require('path'),zlib=require('zlib');
(async()=>{const {b,p,errs}=await siap(process.argv[2]);const by=[...fs.readFileSync(process.argv[4])],attr=process.argv[5]||'au',sg=process.argv[6]||'sg';
await p.evaluate(async([by,nm,attr,sg])=>window.__T(`(async(by,nm,attr,sg)=>{await gtLoad(new File([Uint8Array.from(by)],nm));GT.attr=attr;GT.sg=sg;})`)(by,nm,attr,sg),[by,path.basename(process.argv[4]),attr,sg]);
const d=await p.evaluate(()=>window.__T(`(async()=>{const nm=[];const V={};localStorage.removeItem('psUnsurKls');UF.kls={};
 const run=async(k,o)=>{Object.assign(B3,{ka:'',flt:[],hideK:{},hide:{},attr:GT.attr,mode:'kelas',ramp:'viridis',lo:'',hi:'',inDes:true,zlo:'',zhi:'',fmin:'',fmax:'',op:1,gap:0.06,on:true},o);B3.ds=$('gdds')&&$('gdds').value||'';await b3Run();const m=GT.m,s=B3.sel,st=B3.stat,c=B3.mesh?B3.mesh.instanceColor.array:[],q=[];let h=0;s.forEach((b,i)=>{h=(h*31+Math.round((m.x[b]*7+m.y[b]*3+m.z[b]*11)*8))%1000000007;});
  for(let i=0;i<s.length;i+=Math.max(1,Math.floor(s.length/150))){const b=s[i];q.push([m.x[b],m.y[b],m.z[b],+c[i*3].toFixed(5),+c[i*3+1].toFixed(5),+c[i*3+2].toFixed(5)]);}
  V[k]={o,n:st.n,t:st.t,c:st.c,v:[st.vmin,st.vmax],z:[st.zmin,st.zmax],h,q,lohi:B3.lohi||null};};
 await run('kelas',{});const names=Object.keys(GT.m.num),lain=names.find(n=>n!==GT.attr&&n!==GT.sg)||GT.sg;
 await run('semua',{inDes:false});await run('hide',{hide:{0:true,2:true}});await run('rl',{zlo:300,zhi:330});
 for(const r of Object.keys(B3R))await run('grad_'+r,{mode:'grad',ramp:r,attr:r==='panas'?lain:GT.attr});
 await run('grad_batas',{mode:'grad',lo:0.3,hi:1.2});await run('ka',{ka:lain});await run('ka_hide',{ka:lain,hideK:{[lain]:{1:true,3:true}}});
 await run('flt_rng',{flt:[{a:GT.attr,md:'rng',lo:'0.2',hi:'1.5',h:{}},{a:lain,md:'rng',lo:'',hi:'',h:{}}]});
 await run('flt_kls',{flt:[{a:lain,md:'kls',h:{0:true,w:true}},{a:GT.attr,md:'kls',h:{1:true}}]});
 return {names,lain,attr:GT.attr,sg:GT.sg,sgc:GT.sgc,kls:UF.kls,rules:GT.rules,mn:GT.m.n,v:V};})()`));
fs.writeFileSync(process.argv[3],zlib.gzipSync(JSON.stringify(d),{level:9}));for(const [k,v] of Object.entries(d.v))console.log(k,v.n,v.c.join('/'),v.h);console.log(d.names.join(),d.lain,JSON.stringify(d.kls).slice(0,300),d.mn,errs.join('\n'));await b.close();})();
