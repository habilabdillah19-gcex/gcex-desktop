/* a108 (v25): LAPORAN BLOCK MODEL TANPA DESAIN (16 Des 2026, pemilik: "report block model tidak hanya terbatas Topografi ke Desain saja,
   tetapi bisa juga report block model dengan constrain topografi dan topografi dengan batas boundary pit (sudah ada menunya)").
   Jendela Block model → baris "batas bawah": desain (cara lama, topografi → desain) | tanpa desain (semua blok di bawah topografi).
   "Tanpa desain" + batas poligon (digit / pilih string di 3D / impor .str .dxf · di dalam / di luar) = topografi dengan batas boundary pit.
   Aturan blok sama: pusat blok (cara Surpac) — pusat di bawah/pada topografi; proporsional — bagian blok di bawah topografi.
   Tanpa poligon, jendela baca = luas topografi aktif (block model besar bisa terpotong batas memori — diberi peringatan). */
function gtModeTopo(){const e=$('gdmd');return !!(e&&e.value==='topo');}
async function gtTopo(){if(!GT.file)throw new Error('Muat block model .mdl dulu.');const tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G);if(!tp)throw new Error('Muat topografi dulu.');if(GT.busy)return;GT.busy=1;
 try{const Hb=Math.max(0.5,+$('gdhb').value||10),TG=tp.G;
  const PG=GT.poly&&GT.poly.length?(Array.isArray(GT.poly[0][0])?GT.poly:[GT.poly]).filter(r=>r.length>=3):null,OUT=!!(PG&&GT.polyOut),inPG=(x,y)=>{let c=false;for(const r of PG)if(inPoly([x,y],r)){c=true;break;}return c!==OUT;};
  /* jendela baca: poligon (di dalam) atau luas topografi aktif */
  let x0=TG.x0,y0=TG.y0,x1=TG.x0+(TG.nx-1)*TG.cell,y1=TG.y0+(TG.ny-1)*TG.cell;
  if(PG&&!OUT){x0=1e18;y0=1e18;x1=-1e18;y1=-1e18;for(const r of PG)for(const p of r){x0=Math.min(x0,p[0]);x1=Math.max(x1,p[0]);y0=Math.min(y0,p[1]);y1=Math.max(y1,p[1]);}}
  let zhi=-1e18,zlo=1e18;for(let j=0;j<TG.ny;j++)for(let i=0;i<TG.nx;i++){const z=TG.Z[j*TG.nx+i];if(!(z===z))continue;const x=TG.x0+i*TG.cell,y=TG.y0+j*TG.cell;if(x<x0||x>x1||y<y0||y>y1)continue;if(PG&&!inPG(x,y))continue;if(z>zhi)zhi=z;if(z<zlo)zlo=z;}
  if(!(zhi>-1e17))throw new Error(PG?(OUT?'Tidak ada topografi di luar poligon batas.':'Poligon batas tidak mengenai topografi aktif. Pilih / digit poligon di atas area topografi, atau hapus batas.'):'Topografi aktif kosong.');
  /* dasar jendela: dasar block model bila diketahui dari kepala .mdl, selain itu 2000 m di bawah titik topografi terendah */
  let zb=zlo-2000;try{const H=GT.H||{};const c=[H.zmin,H.z0,H.zo,H.oz,H.zorig].find(v=>isFinite(v));if(isFinite(c))zb=Math.min(zb,c);}catch(_){}
  await gtEnsure({x0:x0-TG.cell,x1:x1+TG.cell,y0:y0-TG.cell,y1:y1+TG.cell,zlo:zb,zhi,tp,c:Math.max(1,TG.cell)});const m=GT.m;if(!m.num[GT.attr])throw new Error('Atribut kadar "'+GT.attr+'" tidak ada di block model.');
  const Gr=m.num[GT.attr],SGa=GT.sg?m.num[GT.sg]:null,SX=GT.sx?m.num[GT.sx]:null,prop=GT.rule==='prop',EX=gtExCols(m),fT=pxTopoFn(tp);
  /* aturan Surpac / GC-Ex (rpbm.js rpRun): TIN topografi (string dirapatkan 2 m); di luar cakupan segitiga = DI LUAR DTM → blok tidak dilaporkan
     (tanpa isian raster). Raster hanya bila TIN presisi mati / tidak bisa dibuat. */
  const zt=fT?fT:(x,y)=>gridZ(TG,x,y),NEG=()=>-Infinity;let nExt=0;
  /* lolos: pusat di poligon (INSIDE / OUTSIDE), lalu pusat ≤ topografi (pusat blok: utuh) atau proporsi volume di bawah topografi (n × n kolom, rpsfrac.js) */
  const L=[];let bmin=1e18;
  for(let b=0;b<m.n;b++){const x=m.x[b],y=m.y[b],cz=m.z[b],hz=m.sz[b]/2,ex=m.sx[b]/2,ey=m.sy[b]/2;if(x+ex<x0-1e-6||x-ex>x1+1e-6||y+ey<y0-1e-6||y-ey>y1+1e-6)continue;/* 0.1.39: tumpang-tindih menurut LUAS blok (blok induk) */
   if(gtSubBesar(m,b)){/* 0.1.39: blok induk octree → sub-blok minimum (a36 gtEachSub); bench dari pusat sub-blok */const W=new Map(),isi=(k,f)=>W.set(k,(W.get(k)||0)+f);let inP=false,inD=false;
    gtEachKol(m,b,(sx,sy,Q)=>{if(PG&&!inPG(sx,sy))return;inP=true;if(prop&&fT){if(gtKolSinar(Q,fT,NEG,sx,sy,Hb,isi))inD=true;return;}const z=zt(sx,sy);if(!(z===z))return;inD=true;if(prop){gtKolBagi(Q,-Infinity,z,Hb,isi);return;}const [a,e]=gtKolRentang(Q,-Infinity,z,false);gtKolBench(Q,a,e,Hb,isi);});
    if(inP&&!inD)nExt++;for(const [kb,fw] of W){const zc=(kb+0.5)*Hb;L.push(b,fw,zc);if(zc<bmin)bmin=zc;}continue;}
   if(PG&&!inPG(x,y))continue;let f=1;
   if(!prop){const z=zt(x,y);if(!(z===z)){nExt++;continue;}if(cz>z)continue;}
   else if(fT){f=pxFrac(fT,NEG,x,y,cz,m.sx[b],m.sy[b],m.sz[b]);if(!(f>0))continue;}
   else{const z=zt(x,y);if(!(z===z)){nExt++;continue;}const top=Math.min(z,cz+hz),bot=cz-hz;if(!(top>bot))continue;f=Math.min(1,(top-bot)/(2*hz));}
   L.push(b,f,cz);if(cz<bmin)bmin=cz;}
  if(!L.length)throw new Error('Tidak ada blok model di bawah topografi'+(PG?(OUT?' di luar poligon batas.':' di dalam poligon batas.'):'.'));
  const kT=Math.ceil(zhi/Hb),NB=kT-Math.floor(bmin/Hb)+1,out=[],VO=[],XV=[];let nIn=0;
  for(let q=0;q<L.length;q+=3){const b=L[q],f=L[q+1],cz=L[q+2];let sg=SGa?SGa[b]:GT.sgc;if(!(sg>=0))sg=GT.sgc;const g=Gr[b],bi=Math.max(0,Math.min(NB-1,kT-1-Math.floor(cz/Hb)));
   out.push(bi,0,gtCls(g),m.sx[b]*m.sy[b]*m.sz[b]*sg*f,g,gtCat(SX?SX[b]:NaN),0);VO.push(m.sx[b]*m.sy[b]*m.sz[b]*f);gtExPush(XV,EX,b);nIn++;}
  GTV.set(out,VO);GTX.set(out,{nm:EX.nm,v:XV});GTC.set(out,gtCatNames());
  const B=[];for(let i=0;i<NB;i++){const top=(kT-i)*Hb;B.push({a:i,b:i,lab:'Bench RL '+schF(top,1)+' → '+schF(top-Hb,1)});}
  const nm='Block model di bawah topografi'+(PG?(OUT?' (di luar poligon batas)':' (dalam poligon batas)'):'');
  GT.dres={out,B,np:NB,nm,polyOut:OUT,nIn,unc:0,vol:VO,poly:PG?PG.map(r=>r.map(p=>[p[0],p[1]])):null,topo:true};
  const A=gtAgg({out,B,np:NB,fl:false}),keep=[];A.rows.forEach((r,i)=>{let s=0;for(const v of r[0].t)s+=v;if(s>0)keep.push(i);});A.B=keep.map(i=>B[i]);A.rows=keep.map(i=>A.rows[i]);
  const H=gtHtml(A,'Total di bawah topografi','Bench');$('gdtb').innerHTML=H.h;
  $('gdsum').innerHTML='<b>Block model di bawah topografi</b> "'+esc(tp.nm)+'" (tanpa desain): '+H.sum+' · '+nIn.toLocaleString('id-ID')+' blok'+(prop?' (proporsional '+PX.n+' × '+PX.n+' kolom: bagian blok di bawah topografi, cara GC-Ex)':' (pusat blok di bawah/pada topografi, blok utuh — cara Surpac)')+(nExt?'<br><span style="color:#6c757d">'+nExt.toLocaleString('id-ID')+' blok di luar cakupan DTM topografi tidak dilaporkan (seperti Surpac).</span>':'')+
   (PG?'<br><b style="color:#e8590c">Dibatasi poligon batas — '+(OUT?'DI LUAR':'di dalam')+'</b> ('+(PG.length>1?PG.length+' poligon · ':'')+PG.reduce((n,r)=>n+r.length,0)+' titik · '+schF(PG.reduce((a,r)=>a+gpArea(r),0)/1e4,2)+' ha'+(GT.polyNm?' · '+esc(GT.polyNm):'')+'): hanya blok yang pusatnya '+(OUT?'di luar':'di dalam')+' poligon.':'<br><span style="color:#6c757d">Tanpa poligon: seluruh block model di bawah topografi aktif. Batasi dengan boundary pit lewat baris "batas poligon".</span>')+
   '<br>'+H.dest+'<br><span style="color:#6c757d">'+(fT?'permukaan TIN presisi seperti GC-Ex / DTM Surpac (topografi'+(tp.L?', string dirapatkan 2 m':'')+')':'permukaan raster (cara lama) — aktifkan TIN presisi agar sama dengan Surpac')+'</span>';}
 finally{GT.busy=0;}}
{const _g=gtDesign;gtDesign=function(){if(gtModeTopo())return gtTopo();return _g.apply(this,arguments);};}
/* baris "batas bawah" di jendela Block model */
{const _w=gtWin;gtWin=function(){const r=_w.apply(this,arguments);try{if(!$('gdmd')){const ds=$('gdds');if(ds){
  ds.insertAdjacentHTML('beforebegin','<span title="Batas bawah laporan: desain (topografi → desain) atau tanpa desain (semua blok di bawah topografi; bisa dibatasi boundary pit lewat batas poligon)">batas bawah <select id="gdmd"><option value="des">desain</option><option value="topo">tanpa desain (di bawah topografi)</option></select></span> ');
  const md=$('gdmd'),sync=()=>{const t=md.value==='topo';ds.disabled=t;ds.title=t?'Tidak dipakai: laporan tanpa desain':'';const lg=ds.closest('fieldset')&&ds.closest('fieldset').querySelector('legend');if(lg)lg.textContent=t?'Laporan block model (di bawah topografi)':'Laporan desain (topografi → desain)';};
  md.addEventListener('change',()=>{sync();GT.dres=null;try{$('gdtb').innerHTML='';$('gdsum').innerHTML='';}catch(_){}});sync();}}}catch(e){console.warn('gdmd',e);}return r;};}
{const N={
"batas bawah":["lower limit","límite inferior","wates handap"],
"desain":["design","diseño","desain"],
"tanpa desain (di bawah topografi)":["no design (below topography)","sin diseño (bajo la topografía)","tanpa desain (di handapeun topografi)"],
"Laporan block model (di bawah topografi)":["Block model report (below topography)","Informe del modelo de bloques (bajo la topografía)","Laporan block model (di handapeun topografi)"],
"Batas bawah laporan: desain (topografi → desain) atau tanpa desain (semua blok di bawah topografi; bisa dibatasi boundary pit lewat batas poligon)":["Report lower limit: design (topography → design) or no design (all blocks below topography; can be limited by a pit boundary via the boundary polygon)","Límite inferior del informe: diseño (topografía → diseño) o sin diseño (todos los bloques bajo la topografía; se puede limitar con un límite de tajo mediante el polígono)","Wates handap laporan: desain (topografi → desain) atawa tanpa desain (sadaya blok di handapeun topografi; bisa diwatesan boundary pit ngaliwatan poligon wates)"],
"Tidak dipakai: laporan tanpa desain":["Not used: report without design","No se usa: informe sin diseño","Teu dipaké: laporan tanpa desain"]};
 try{for(const k in N)if(!I18N[k])I18N[k]=N[k];}catch(_){}}
/* hook uji regresi (tools/uji/uji_regresi_ps.py kasus 22) */
try{window.__PS3=window.__PS3||{};window.__PS3.bmTopo={
 run:async o=>{o=o||{};const md=$('gdmd');if(!md)return {err:'baris batas bawah tidak ada'};md.value=o.md||'topo';md.dispatchEvent(new Event('change'));GT.poly=o.poly||null;GT.polyOut=!!o.out;GT.rule=o.rule||'pusat';
  const tunggu=async()=>{for(let i=0;i<600&&GT.busy;i++)await new Promise(r=>setTimeout(r,50));};/* ganti #gdmd memicu gtDesign otomatis (GT.busy): tunggu selesai dulu, kalau tidak gtDesign langsung kembali dan GT.dres masih kosong */
  await tunggu();try{await gtDesign();}catch(e){return {err:e.message};}await tunggu();const R=GT.dres;if(!R)return {err:'laporan belum terbentuk'};let t=0,v=0;for(let i=0;i<R.out.length;i+=7)t+=R.out[i+3];for(const x of R.vol)v+=x;return {nIn:R.nIn,ton:t,vol:v,topo:!!R.topo,unc:R.unc||0,sum:$('gdsum').textContent};},
 /* hitung ulang terpisah: pusat blok ≤ TIN topografi, di luar segitiga = tidak dilaporkan; poligon (dalam) dari pusat blok */
 cek:poly=>{const m=GT.m,tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G),f=pxTopoFn(tp);if(!m||!f)return null;let n=0,v=0,ext=0;for(let b=0;b<m.n;b++){if(poly&&!inPoly([m.x[b],m.y[b]],poly))continue;const z=f(m.x[b],m.y[b]);if(!(z===z)){ext++;continue;}if(m.z[b]>z)continue;n++;v+=m.sx[b]*m.sy[b]*m.sz[b];}return {n,vol:v,ext};},
 /* permukaan di titik (x,y): [topografi, desain] seperti dipakai laporan (TIN presisi, atau raster bila mati); null = di luar cakupan */
 zz:P=>{const tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G);if(!tp)return null;const fT=pxTopoFn(tp)||((x,y)=>gridZ(tp.G,x,y)),D=schDes(),d=D.find(x=>x.id===($('gdds')||{}).value)||D[0],fD=d?(pxDesFn(d)||((x,y)=>gridZ(d.G,x,y))):null;
  return P.map(([x,y])=>{const a=fT(x,y),b=fD?fD(x,y):NaN;return [a===a?a:null,b===b?b:null];});},
 topo:()=>{const tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G);if(!tp)return null;const G=tp.G;return {x0:G.x0,y0:G.y0,x1:G.x0+(G.nx-1)*G.cell,y1:G.y0+(G.ny-1)*G.cell};},
 file:()=>!!GT.file,open:()=>{try{gtOpen(true);}catch(_){}return !!$('gdmd');}};}catch(_){}
