// Kunci Layout peta (a7 lyDraw) Pit Studio HTML 0.1.45: semua perintah kanvas (garis, isian, teks, klip) direkam berurutan.
// measureText diganti lebar tetap 0,5 × ukuran per huruf (tebal 0,55) supaya tidak bergantung font.
// Pakai: node ekspor_layout.js <ps_T.html> <k.pit.json> <stg.pit.json>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
(async()=>{const [html,kp,sp]=process.argv.slice(2),b=await chromium.launch(),R=[];
 const REK=`(()=>{const P=CanvasRenderingContext2D.prototype;window.__rek=function(fn){const ops=[];let sub=[],st=[],m={x:0,y:0,r:0},klip=0;const o={};const ke=(x,y)=>m.r?[m.x+y,m.y-x]:[m.x+x,m.y+y];
  const cat=(k,f)=>{o[k]=P[k];P[k]=f;};const sz=f=>+/([\\d.]+(?:e-?\\d+)?)px/.exec(f)[1],bd=f=>/bold|600/.test(f);let halo=null;
  cat('beginPath',function(){sub=[];});cat('moveTo',function(x,y){sub.push([ke(x,y)]);});cat('lineTo',function(x,y){sub[sub.length-1].push(ke(x,y));});cat('closePath',function(){const s=sub[sub.length-1];s.push(s[0].slice());});
  cat('arc',function(x,y,r){sub.push(['arc',x,y,r]);});cat('rect',function(x,y,w,h){sub.push([ke(x,y),ke(x+w,y),ke(x+w,y+h),ke(x,y+h),ke(x,y)]);});
  const dash=c=>c.getLineDash();
  cat('stroke',function(){ops.push(['s',sub.map(s=>s.slice()),this.strokeStyle,this.lineWidth,dash(this)]);});cat('fill',function(){ops.push(['f',sub.map(s=>s.slice()),this.fillStyle].concat(this.globalAlpha===1?[]:[this.globalAlpha]));});
  cat('drawImage',function(g,x,y,w,h){if(arguments.length===9){const q=[...arguments];ops.push(['i',...ke(q[5],q[6]),q[7],q[8],this.globalAlpha,q[3],q[4]]);return;}ops.push(['i',...ke(x,y),w,h,this.globalAlpha,g.width,g.height]);});cat('strokeText',function(){halo=[this.strokeStyle,this.lineWidth];});
  cat('fillRect',function(x,y,w,h){ops.push(['f',[[ke(x,y),ke(x+w,y),ke(x+w,y+h),ke(x,y+h),ke(x,y)]],this.fillStyle].concat(this.globalAlpha===1?[]:[this.globalAlpha]));});cat('strokeRect',function(x,y,w,h){ops.push(['s',[[ke(x,y),ke(x+w,y),ke(x+w,y+h),ke(x,y+h),ke(x,y)]],this.strokeStyle,this.lineWidth,dash(this)]);});
  cat('fillText',function(t,x,y){ops.push(['t',t,...ke(x,y),m.r,sz(this.font),bd(this.font),this.fillStyle,this.textAlign,this.textBaseline].concat(halo?[halo]:[]));halo=null;});
  cat('measureText',function(t){return {width:t.length*sz(this.font)*(bd(this.font)?0.55:0.5)};});
  cat('save',function(){st.push([{...m},klip]);o.save.call(this);});cat('restore',function(){const q=st.pop();m=q[0];if(klip>q[1]){ops.push(['r']);klip=q[1];}o.restore.call(this);});cat('clip',function(){klip++;ops.push(['c',sub.map(s=>s.slice())]);});
  cat('translate',function(x,y){[m.x,m.y]=ke(x,y);});cat('rotate',function(a){if(a!==-Math.PI/2)throw new Error('rotasi');m.r=1;});
  try{fn();}finally{for(const k in o)P[k]=o[k];}
  /* jalur panjang diringkas: [jumlah jalur, jumlah titik, Σx, Σy, Σ(x+y)·bobot] */const rk=s=>{const n=s.reduce((a,q)=>a+(q[0]==='arc'?0:q.length),0);if(n<=12)return s;let j=0,a=0,b=0,c=0;for(const q of s)for(const p of q){const w=j++%97+1;a+=p[0];b+=p[1];c+=(p[0]+p[1])*w;}return {n:s.length,p:n,s:[a,b,c]};};for(const q of ops)if('sfc'.includes(q[0]))q[1]=rk(q[1]);return ops;};return 1;})()`;
 const buka=async pj=>{const p=await b.newPage({viewport:{width:1600,height:900}});p.on('dialog',d=>d.accept());p.on('pageerror',e=>console.log('PAGEERR',e.message));await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2500);const T=s=>p.evaluate(s=>window.__T(s),s);await T(REK);return T;};
 const rek=async(T,nm,pj,isi)=>{const r=await T(`(()=>{const I=${JSON.stringify(isi)};LY.fixed=0;for(const id of ['lyt','lys','lya','lyc','lyd','lyo','lyn','lyk'])$(id).value='';$('lyki').value=5;$('lbrl').checked=true;for(const k in I)if(k==='geser')continue;else if(k==='lbrl')$('lbrl').checked=I[k];else $(k).value=I[k];lyShow(true);if(I.lyk)$('lyk').value=I.lyk;if(I.geser)[LY.v.cx,LY.v.cy]=[LY.v.cx+I.geser[0],LY.v.cy+I.geser[1]];/* volume di panel HTML bisa basi (lihat MIGRASI.md): hitung ulang dari permukaan akhir */const r0=curR();if(r0)r0.vol=volOf(r0);const ops=window.__rek(lyDraw);
   return {ops,png:RB.res&&window.__rek(()=>{const b=HTMLCanvasElement.prototype.toBlob;HTMLCanvasElement.prototype.toBlob=()=>{};try{rbPng();}finally{HTMLCanvasElement.prototype.toBlob=b;}}),rb:RB.res&&{bb:RB.res.bb,cell:RB.res.cell,vp:RB.res.vp,vn:RB.res.vn,nmA:RB.res.A,nmB:RB.res.B,op:RB.op,step:RB.res.step,cus:!!RB.res.cus,...Object.fromEntries(['x0','y0','x1','y1','nx','ny','k0','k1'].map(k=>[k,RB.res[k]])),br:Array.from({length:RB.res.k1-RB.res.k0+2},(_,i)=>{const v=RB.res.eLo(i);return isFinite(v)?v:null;}),kol:Array.from({length:RB.res.k1-RB.res.k0+1},(_,i)=>RB.res.colK(RB.res.k0+i)),C:RB.res.C.map(c=>[c.k,c.rgb])},ct:CTM.res&&{op:CTM.op,...Object.fromEntries(['x0','y0','x1','y1','nx','ny','cell'].map(k=>[k,CTM.res[k]])),lines:CTM.res.lines.map(l=>({a:l.a,p:l.p})),C:CTM.res.C.map(c=>({k:c.k,nm:c.nm,xy:c.xy,area:c.area,col:c.col})),pg:CTM.pg&&{V:CTM.pg.V,A:CTM.pg.A}},S:LY.v.S,cx:LY.v.cx,cy:LY.v.cy,isi:Object.fromEntries(['lyp','lyt','lys','lya','lyc','lyd','lyo','lyn','lyk','lyki'].map(i=>[i,$(i).value])),lbrl:$('lbrl').checked,pjn:$('pjn').textContent,tgl:new Date().toLocaleDateString('id-ID',{day:'2-digit',month:'short',year:'numeric'}),fshow:$('fshow')&&$('fshow').checked};})()`);console.log(nm,r.ops.length,r.S,r.tgl);R.push({nm,pj,...r});};
 let T=await buka(kp);await T('RES=null');
 await rek(T,'bentuk_awal','k',{lyp:'A4P',lbrl:true});
 await T(`(()=>{$('rOn').checked=true;runNew();})()`);
 await rek(T,'k_A4L','k',{lyp:'A4L'});
 await rek(T,'k_A3P_isi','k',{lyp:'A3P',lyt:'Peta desain pit final tahap satu dengan judul panjang yang terbungkus',lys:'Rancangan latihan',lya:'Andi',lyc:'Budi',lyd:'Citra',lyo:'Tambang Fiktif Nusantara Raya Sejahtera Abadi Makmur',lyn:'PS-001',lyki:'2'});
 await rek(T,'k_A3L_skala','k',{lyp:'A3L',lyk:'777',lyki:'0',lbrl:false,geser:[35,-20]});
 // Rainbow Contour (interval tetap dan kelas sendiri) dan catchment (dengan poligon + label) di Layout peta
 await T(`(()=>{const s=rbSurf();window.__PS3.rb.run(s[0].id,s[1].id,{step:20,mode:'int'});})()`);await rek(T,'k_rainbow','k',{lyp:'A4L'});
 await T(`(()=>{const s=rbSurf();window.__PS3.rb.run(s[1].id,s[0].id,{mode:'cus',br:'-100, -52.5, -10, 0'});})()`);await rek(T,'k_rainbow_kelas','k',{lyp:'A3P',lbrl:false});
 await T(`(()=>{window.__PS3.rb.clear();window.__PS3.ct.run(ctSurf()[0].id,{cell:8});})()`);await rek(T,'k_catch','k',{lyp:'A4L'});
 await T('cpMake()');await rek(T,'k_catch_poligon','k',{lyp:'A3L'});
 T=await buka(sp);await T(`(()=>{runNew();})()`);await T(`MODE`).then(m=>console.log('mode',m));
 await rek(T,'stg_A4L','stg',{lyp:'A4L'});
 fs.writeFileSync('data/layout/layout.json.gz',zlib.gzipSync(JSON.stringify(R,(k,v)=>typeof v==='number'&&!Number.isInteger(v)?+v.toFixed(3):v),{level:9}));await b.close();})();
