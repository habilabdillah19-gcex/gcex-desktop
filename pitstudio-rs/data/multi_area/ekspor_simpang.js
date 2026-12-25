// Kunci jawaban label RL 3D (a5 labels), "Simpang jalan RL" (a26 lnkJct) dan pengecualian sambungan jalan di jalan penghubung (a26 roadCheck).
// Pakai: node ekspor_simpang.js <ps_T.html> <k.pit.json> <keluaran.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const ling=(x,y,a,b,n)=>Array.from({length:n},(_,i)=>[x+a*Math.cos(2*Math.PI*i/n),y+b*Math.sin(2*Math.PI*i/n)]);
const poli=(src,x)=>Object.assign({kind:'poly',src},x||{}),B=(z,src,extra)=>({kind:'poly',src,z,mode:'bot',extra});
const A1=ling(500740,9100560,45,35,10),A2=ling(500960,9100620,45,35,9),LK={a:[500784,9100572],b:[500917,9100608],z:260,g:0};
const T=(x,y,z,o)=>poli(ling(x,y,9,7,6),Object.assign({z},o||{}));
const SK={
 demo:{base:null,rOn:true,lnk:null},
 simpang:{base:B(260,A1,[poli(A2,{noRamp:true}),T(500850.5,9100590,266.9)]),rOn:true,lnk:LK},
 simpang_g12:{base:B(260,A1,[poli(A2,{noRamp:true}),T(500838,9100587,266.7,{})]),rOn:true,lnk:Object.assign({},LK,{g:12})},
 simpang_265:{base:B(260,A1,[poli(A2),T(500832,9100585,265)]),rOn:true,lnk:LK},
 rl_beda:{base:B(260,A1,[poli(A2,{noRamp:true}),T(500850.5,9100590,270)]),rOn:true,lnk:LK},
};
(async()=>{const [html,kp,out]=process.argv.slice(2);const b=await chromium.launch(),R={},Q=Object.keys(SK);
 const satu=async nm=>{const sk=SK[nm],p=await b.newPage({viewport:{width:1200,height:700}});const dlg=[];p.on('dialog',d=>{dlg.push(d.message().slice(0,200));d.accept();});p.on('pageerror',e=>dlg.push('PAGEERR '+e.message));
  const j=JSON.parse(fs.readFileSync(kp,'utf8'));j.rOn=sk.rOn;if(sk.base)j.base=sk.base;const f=out+'.'+nm+'.pit.json';fs.writeFileSync(f,JSON.stringify(j));
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',f);await p.waitForTimeout(3500);fs.unlinkSync(f);const u=sk.lnk;
  R[nm]=Object.assign({},sk,await p.evaluate(s=>window.__T(s),`(()=>{$('rOn').checked=${sk.rOn};${u?`__PS3.lnk.set(${JSON.stringify(u.a)},${JSON.stringify(u.b)},${u.z},${u.g});__PS3.lnk.on(true);`:''}
   try{runNew();}catch(e){return {err:e.message};}const X=curR(),L=[];const _r=rlLabel;rlLabel=(t,E,N,Z,c)=>L.push([t,E,N,Z,c]);try{labels(X.S);}finally{rlLabel=_r;}const q=roadCheck(X),t=tidyGet();
   /* ruas buatan: pangkal di punggungan jalan penghubung (dikecualikan), di luar lebarnya, RL beda, dan sambungan biasa */
   let buatan=null;if(LNK.on&&LNK.a){const G=lnkGeo(),at=(s,d)=>[LNK.a[0]+G.ux*s-G.uy*d,LNK.a[1]+G.uy*s+G.ux*d],C=[],tb=(s,d,z,s2,d2,z2)=>C.push([[...at(s2,d2),z2],[...at(s,d),z]]);
    tb(50,0,lnkZ(50),50,60,lnkZ(50)+5);tb(60,29,lnkZ(60)+0.5,60,80,lnkZ(60)+6);tb(70,31,lnkZ(70),70,85,lnkZ(70)+6);tb(80,-5,lnkZ(80)+0.8,80,-60,lnkZ(80)+6);tb(-3,0,lnkZ(0),-60,0,lnkZ(0)+6);tb(66,0,lnkZ(66),66,-50,lnkZ(66)+5);
    for(const c of C.slice()){const e=c[1];C.push([[e[0]+7+C.length,e[1]+3,e[2]+0.1],[e[0]+90,e[1]+40,e[2]-9]]);}
    const R={B:C.map(c=>({zt:c[1][2],roads:[{in:c.map(p=>[p[0]-3,p[1],p[2]]),out:c.map(p=>[p[0]+3,p[1],p[2]])}]})),S:X.S,tin:X.tin,foot:X.foot};
    const g1=roadCheck(R);LNK.on=false;const g0=roadCheck(R);LNK.on=true;buatan={c:C,w:RAMP().W,rG:+$('rG').value,mentah:g0.gaps,gaps:g1.gaps,lnkJ:g1.lnkJ||0};}
   return {buatan,label:L,gaps:q&&q.gaps,lnkJ:q&&q.lnkJ||0,brk:t&&t.brk,S:X.S.map(s=>({t:s.t,z:s.z,pts:s.pts})),vol:volOf(X).tot,warn:(X.warn||[]).slice()};})()`));
  const r=R[nm];console.log(nm,r.err||[r.S.length,Math.round(r.vol),JSON.stringify(r.gaps),r.lnkJ,JSON.stringify(r.buatan&&[r.buatan.mentah,r.buatan.gaps,r.buatan.lnkJ]),JSON.stringify(r.brk),r.label.map(l=>l[0]).join(',')].join(' | '),dlg.join(' | '));await p.close();};
 await Promise.all([0,1,2,3,4].map(async()=>{while(Q.length)await satu(Q.shift());}));
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
