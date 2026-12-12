/* ================= Edit Otomatis → 7. Optimasi pit shell (pendalaman + pushback) — pemilik 12 Des 2026 =================
 Data: pit eksisting (ED), topografi aktif, block model (GT: berkas, atribut kadar, atribut SG). Poligon area = batas perluasan.
 Desktop (backend GC-Ex aktif): blok dibaca & dihitung di backend (/pitshell/run, scipy). Browser: mesin JS PSC (a99b) — aturan identik.
 Shell → desain: dinding yang mundur → Push Back (jarak = persentil 85 jarak lateral shell dari pit eksisting, zona = sel shell baru),
 lantai yang turun → Perdalam (RL lantai shell dibulatkan ke tinggi bench; poligon sump = jejak shell bila tidak menutup lantai). */
const PSH={poly:null,res:null,sel:-1,blk:null,last:null};
function pshP(){const v=id=>parseFloat($(id).value);const p={price:v('pshhg'),rec:v('pshrc')/100,cut:v('pshco'),proc:v('pshpr'),mine:v('pshmn'),sgc:v('pshsg'),ang:v('pshang'),W:v('pshw'),sr:v('pshsr'),B:v('pshb'),H:v('pshh'),D:v('pshd')};
 for(const [k,lo] of [['price',0.01],['rec',0.01],['sgc',0.1],['ang',10],['B',1],['H',1],['W',0],['D',0]])if(!(p[k]>=lo))throw new Error('Isian tidak sah: '+k+'.');if(!(p.ang<=80))throw new Error('Sudut lereng 10–80°.');
 for(const k of ['cut','proc','mine','sr'])if(!isFinite(p[k])||p[k]<0)throw new Error('Isian tidak sah: '+k+'.');return p;}
function pshFloorZ(){const f=edFloor();if(f)return f.z;let z=1e9;for(const q of ED.base.S)if(q.flat)z=Math.min(z,q.z);return z<1e8?z:NaN;}
function pshDraw(){if(!G.psh){G.psh=new THREE.Group();W.add(G.psh);}clr(G.psh);if(!ED)return;const z0=pshFloorZ();
 if(PSH.poly)for(const r of PSH.poly)G.psh.add(Object.assign(lineObj(frC(r,(isFinite(z0)?z0:0)+0.4),'#7048e8',true,{depthTest:false}),{renderOrder:9}));
 const R=PSH.res,s=R&&PSH.sel>=0?R.shells[PSH.sel]:null;if(!s)return;const g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny,M=new Uint8Array(A*nz);for(const c of s.cells)M[c]=1;const P=[];
 /* tepi sel tergali per level (garis bertangga di RL dasar voxel) */
 for(let k=0;k<nz;k++){const z=g.zb+k*H+0.2,o=k*A;for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){if(!M[o+j*nx+i])continue;const x=g.x0+i*B,y=g.y0+j*B;
  if(i===0||!M[o+j*nx+i-1])P.push([x,y,z],[x,y+B,z]);if(i===nx-1||!M[o+j*nx+i+1])P.push([x+B,y,z],[x+B,y+B,z]);if(j===0||!M[o+(j-1)*nx+i])P.push([x,y,z],[x+B,y,z]);if(j===ny-1||!M[o+(j+1)*nx+i])P.push([x,y+B,z],[x+B,y+B,z]);}}
 if(!P.length)return;const pos=new Float32Array(P.length*3);P.forEach((p,i)=>{const v=V(p[0],p[1],p[2]);pos[i*3]=v.x;pos[i*3+1]=v.y;pos[i*3+2]=v.z;});
 const geo=new THREE.BufferGeometry();geo.setAttribute('position',new THREE.BufferAttribute(pos,3));G.psh.add(Object.assign(new THREE.LineSegments(geo,new THREE.LineBasicMaterial({color:'#ae3ec9',depthTest:false,transparent:true,opacity:0.85})),{renderOrder:8}));}
function pshPolyInfo(){let A=0;if(PSH.poly)for(const r of PSH.poly)A+=Math.abs(cArea(r));$('pshpi').innerHTML=PSH.poly?'Poligon area: '+PSH.poly.length+' bagian · '+nf(A)+' m²':'';}
$('pshpg').onclick=()=>{if(!ED){alert('Impor pit atau pakai hasil Desain baru dulu.');return;}const zf=pshFloorZ();
 digStart('poly',ring=>{const P=cClean(ClipperLib.Clipper.SimplifyPolygons([toC(ring)],ClipperLib.PolyFillType.pftNonZero));PSH.poly=PSH.poly&&PSH.poly.length?cUnion(PSH.poly,P):P;pshPolyInfo();pshDraw();});
 if(DG&&isFinite(zf))DG.zp=zf;$('pshpi').innerHTML='<b>Gambar poligon area</b> yang boleh diperluas (pushback / pendalaman) — klik titik, Enter = selesai.';};
$('pshpc').onclick=()=>{PSH.poly=null;PSH.res=null;PSH.sel=-1;$('pshres').innerHTML='';$('pshdr').innerHTML='';$('pshds').disabled=true;$('e7st').textContent='';pshPolyInfo();pshDraw();};
/* grid voxel: status per voxel dari topografi, permukaan pit eksisting & poligon */
function pshGrid(p){const rings=PSH.poly.map(ringOf);let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const r of rings)for(const q of r){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1]);}
 const B=p.B,H=p.H;x0=Math.floor(x0/B)*B;y0=Math.floor(y0/B)*B;const nx=Math.ceil((x1-x0)/B),ny=Math.ceil((y1-y0)/B);if(nx*ny>2.5e6)throw new Error('Poligon terlalu luas untuk ukuran blok '+B+' m ('+nf(nx*ny)+' kolom) — perbesar ukuran blok hitung.');
 const zf=pshFloorZ();if(!isFinite(zf))throw new Error('Lantai pit eksisting tidak ditemukan.');const sp=surfZf(ED.base),topo=new Float64Array(nx*ny),pit=new Float64Array(nx*ny),inA=new Uint8Array(nx*ny);let ztop=-1e18;
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i,x=x0+(i+0.5)*B,y=y0+(j+0.5)*B,t=topoZ(x,y);topo[c]=isFinite(t)?t:NaN;pit[c]=isFinite(t)?Math.min(t,sp(x,y)):NaN;inA[c]=rings.some(r=>inPoly([x,y],r))?1:0;if(isFinite(t)&&inA[c])ztop=Math.max(ztop,t);}
 if(!(ztop>-1e17))throw new Error('Poligon area tidak menutup topografi.');const zb=zf-Math.ceil(p.D/H)*H,nz=Math.ceil((ztop-zb)/H)+1,A=nx*ny;if(A*nz>4e7)throw new Error('Grid voxel terlalu besar ('+nf(A*nz)+') — perbesar ukuran / tinggi blok atau kurangi kedalaman.');
 const st=new Uint8Array(A*nz);for(let k=0;k<nz;k++){const zc=zb+(k+0.5)*H;for(let c=0;c<A;c++){const t=topo[c];st[k*A+c]=!(t===t)?2:zc>t||zc>pit[c]?0:inA[c]?1:2;}}
 for(let c=0;c<A;c++)if(!(topo[c]===topo[c]))topo[c]=-1e30;/* kolom tanpa topografi: semua blok di luar */
 return {x0,y0,zb,nx,ny,nz,B,H,st,topo,zf};}
const b64e=u8=>{let s='';for(let i=0;i<u8.length;i+=0x8000)s+=String.fromCharCode.apply(null,u8.subarray(i,i+0x8000));return btoa(s);};
const b64d=(s,T)=>{const b=atob(s),u=new Uint8Array(b.length);for(let i=0;i<b.length;i++)u[i]=b.charCodeAt(i);return new T(u.buffer);};
async function pshCompute(p,g,rf,st){const D=window.gcexDesktop,f=GT.file;
 if(!PSH.blk&&D&&D.api&&f&&D.pathOf&&D.pathOf(f)){/* backend: cache .mdl + scipy */const path=D.pathOf(f);
  for(;;){const s=await D.api('/mdl/open',{path});if(s.state==='ready')break;if(s.state==='error')throw new Error(s.error||'backend gagal membaca .mdl');st('backend: membangun cache .mdl '+Math.round(s.pct||0)+'%');await new Promise(r=>setTimeout(r,600));}
  st('backend: menghitung shell…');const r=await D.api('/pitshell/run',{path,grid:{x0:g.x0,y0:g.y0,zb:g.zb,nx:g.nx,ny:g.ny,nz:g.nz,B:g.B,H:g.H},st:b64e(g.st),topo:b64e(new Uint8Array(g.topo.buffer)),attr:GT.attr,sg_col:GT.sg||null,
   econ:{cut:p.cut,rec:p.rec,price:p.price,proc:p.proc,mine:p.mine,sgc:p.sgc},W:p.W,rf,ang:p.ang});
  const N=g.nx*g.ny*g.nz,cand=b64d(r.cand,Int32Array),vox={};for(const k of ['ton','ore','met','wv']){const a=b64d(r.vox[k],Float32Array),F=new Float64Array(N);for(let q=0;q<cand.length;q++)F[cand[q]]=a[q];vox[k]=F;}
  return {via:'backend GC-Ex (scipy) · '+nf(r.blocks)+' blok',shells:r.shells.map(s=>Object.assign({},s,{cells:b64d(s.M,Int32Array),sr:s.sr==null?Infinity:s.sr})),vox,nodes:r.nodes};}
 /* browser: baca blok di kotak area (tanpa filter topografi: kolom topografi diterapkan saat agregasi, sama dengan backend) */
 let b=PSH.blk;if(!b){if(!f)throw new Error('Muat block model dulu (Impor → Block model).');const x1=g.x0+g.nx*g.B,y1=g.y0+g.ny*g.B,z1=g.zb+g.nz*g.H,c=Math.max(1,Math.min(g.B,2.5)),nx=Math.ceil((x1-g.x0)/c),ny=Math.ceil((y1-g.y0)/c);
  const PG={x0:g.x0,y0:g.y0,c,nx,ny,z:new Float32Array(nx*ny).fill(g.zb-1)};const m=await MDLSA.readMDL(f,(pc,n)=>st('membaca block model '+pc+'% · '+(n||0).toLocaleString('id-ID')+' blok'),{head:GT.H,pit:PG,topo:null,zMin:g.zb,zMax:z1,maxN:gtMaxN()});
  const vol=new Float64Array(m.n);for(let q=0;q<m.n;q++)vol[q]=m.sx[q]*m.sy[q]*m.sz[q];const gr=m.num[GT.attr];if(!gr)throw new Error('Atribut kadar "'+GT.attr+'" tidak ada di block model.');b={n:m.n,x:m.x,y:m.y,z:m.z,vol,sg:GT.sg?m.num[GT.sg]:null,gr};}
 st('menghitung shell (min-cut)…');await new Promise(r=>setTimeout(r,20));
 const V=PSC.agg(g,b,{cut:p.cut,rec:p.rec,price:p.price,proc:p.proc,mine:p.mine,sgc:p.sgc});V.prec=PSC.prec(g.B,g.H,p.ang);const R=PSC.run(V,{W:p.W,rf});
 return {via:'mesin di aplikasi · '+nf(b.n)+' blok',shells:R.shells.map(s=>{const cells=[];for(let c=0;c<s.M.length;c++)if(s.M[c])cells.push(c);delete s.M;s.cells=Int32Array.from(cells);return s;}),vox:{ton:V.ton,ore:V.ore,met:V.met,wv:V.wv},nodes:R.nodes};}
async function pshRun(){if(!ED)throw new Error('Impor pit atau pakai hasil Desain baru dulu (langkah 1).');if(!PSH.poly||!PSH.poly.length)throw new Error('Gambar poligon area dulu.');if(!TP.some(s=>s.on))throw new Error('Impor / aktifkan topografi dulu.');
 if(!PSH.blk&&!GT.file)throw new Error('Muat block model dulu (Impor → Block model) dan pilih atribut kadar.');const p=pshP(),out=$('pshres'),st=t=>{out.innerHTML='<span class="hint">'+esc(t)+'</span>';};
 st('menyiapkan grid…');await new Promise(r=>setTimeout(r,20));const g=pshGrid(p),rf=[0.7,0.8,0.9,1,1.1],t0=performance.now();const R=await pshCompute(p,g,rf,st);
 R.g=g;R.p=p;R.ms=Math.round(performance.now()-t0);let best=-1;R.shells.forEach((s,k)=>{if(s.n>0&&s.sr<=p.sr&&(best<0||s.val>R.shells[best].val))best=k;});R.best=best;PSH.res=R;PSH.sel=best>=0?best:-1;pshTable();pshDraw();$('pshdr').innerHTML='';
 $('e7st').textContent=best>=0?'✓ shell '+Math.round(R.shells[best].rf*100)+'%':'tidak ada shell';return pshSum();}
function pshSum(){const R=PSH.res;if(!R)return null;return {best:R.best,via:R.via,nodes:R.nodes,shells:R.shells.map(s=>({rf:s.rf,n:s.n,raw:s.raw,ton:s.ton,ore:s.ore,g:s.g,wv:s.wv,sr:s.sr,val:s.val}))};}
function pshTable(){const R=PSH.res,p=R.p,out=$('pshres');const fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d});
 let h='<table class="tb"><tr><th></th><th>Harga</th><th>Total kt</th><th>Ore kt</th><th>Kadar g/t</th><th>Au koz</th><th>SR BCM/t</th><th>Nilai jt USD</th></tr>';
 R.shells.forEach((s,k)=>{const ok=s.n>0&&s.sr<=p.sr;h+='<tr'+(k===R.best?' style="font-weight:600"':'')+'><td><input type="radio" name="pshsel" value="'+k+'"'+(k===PSH.sel?' checked':'')+(s.n?'':' disabled')+'></td><td>'+nf(p.price*s.rf)+' ('+Math.round(s.rf*100)+'%)</td><td>'+fx(s.ton/1e3,0)+'</td><td>'+fx(s.ore/1e3,0)+'</td><td>'+fx(s.g,2)+'</td><td>'+fx(s.ore*s.g/31.1035/1e3,1)+'</td><td'+(s.n&&!ok?' class="warn"':'')+'>'+(isFinite(s.sr)?fx(s.sr,2):'–')+'</td><td>'+fx(s.val/1e6,1)+'</td></tr>';});
 h+='</table><span class="hint">Hanya perluasan di luar pit eksisting (blok di dalamnya bernilai 0). Nilai dihitung pada harga '+nf(p.price)+' USD/oz. '+esc(R.via)+' · '+nf(R.nodes)+' blok calon · '+(R.ms/1000).toFixed(1)+' dtk. <b>Shell = batas ekonomi, bukan desain.</b></span>';
 const rk=pshRek();if(rk)h+='<br><span class="warn">⚠ '+rk+'</span>';out.innerHTML=h;
 out.querySelectorAll('[name=pshsel]').forEach(r=>r.onchange=()=>{PSH.sel=+r.value;pshDraw();$('pshds').disabled=false;});$('pshds').disabled=PSH.sel<0;}
/* rekomendasi bila target tidak tercapai (pemilik: wajib memberi tahu + saran) */
function pshRek(){const R=PSH.res,p=R.p,S=R.shells,base=S.find(s=>s.rf===1)||S[0];if(R.best>=0)return '';
 const pos=S.filter(s=>s.n>0);if(!pos.length){const raw=S.some(s=>s.raw>0);return raw?'Bijih ada, tetapi lantainya lebih sempit dari '+nf(p.W)+' m — coba lebar lantai minimum '+nf(Math.max(p.B,p.W-10))+' m, atau perluas poligon agar lantai muat.':
  'Tidak ada perluasan yang untung di poligon ini pada 70–110% harga '+nf(p.price)+' USD/oz (semua blok rugi setelah biaya tambang '+nf(p.mine)+' & proses '+nf(p.proc)+' USD/t). Coba: harga / recovery lebih tinggi, cut-off lebih rendah, kedalaman maksimum lebih besar, atau poligon di area bijih lain. Tidak ada shell yang dibentuk.';}
 const m=Math.min(...pos.map(s=>s.sr));return 'Semua shell melebihi SR maksimum '+nf(p.sr)+' BCM/t (terkecil '+m.toFixed(2)+'). Naikkan SR maksimum ke ≥ '+(Math.ceil(m*10)/10).toFixed(1)+' BCM/t, atau turunkan biaya / naikkan harga. Shell tetap bisa dipilih untuk dilihat.';}
$('pshgo').onclick=async()=>{const b=$('pshgo');b.disabled=true;try{await pshRun();}catch(e){console.error(e);$('pshres').innerHTML='<span class="bad">'+esc(e.message)+'</span>';}finally{b.disabled=false;}};

/* ---------- shell → desain: Push Back (dinding) lalu Perdalam (lantai) ---------- */
function pshCellsPoly(list,g,grow){if(!list.length)return [];const B=g.B,P=list.map(c=>{const x=g.x0+c[0]*B,y=g.y0+c[1]*B;return toC([[x,y],[x+B,y],[x+B,y+B],[x,y+B]]);});let U=cBool(P,[],ClipperLib.ClipType.ctUnion);if(grow)U=cOff(U,grow);return U;}
function pshEval(R,surf){/* tonase di antara permukaan pit eksisting dan permukaan desain, dari voxel calon */const g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny,v=R.vox,rv=R.p.rec*R.p.price/31.1035;let ton=0,ore=0,met=0,wv=0;
 const zs=new Float64Array(A);for(let j=0;j<ny;j++)for(let i=0;i<nx;i++)zs[j*nx+i]=surf(g.x0+(i+0.5)*B,g.y0+(j+0.5)*B);
 for(let k=0;k<nz;k++){const zc=g.zb+(k+0.5)*H;for(let c=0;c<A;c++){const q=k*A+c;if(g.st[q]!==1)continue;if(!(zc>zs[c]))continue;ton+=v.ton[q];ore+=v.ore[q];met+=v.met[q];wv+=v.wv[q];}}
 return {ton,ore,g:ore>0?met/ore:0,sr:ore>0?wv/ore:Infinity,val:met*rv-ore*R.p.proc-ton*R.p.mine};}
function pshDesign(){const R=PSH.res;if(!R||PSH.sel<0)throw new Error('Hitung shell dan pilih satu shell dulu.');if(!ED)throw new Error('Pit eksisting tidak ada.');const s=R.shells[PSH.sel],g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny;
 const M=new Uint8Array(A*nz);for(const c of s.cells)M[c]=1;const fz=pshFloorZ(),dz0=ED.dzone,zu0=ED.zoneUsed,msg=[];
 let res={push:null,deep:null};try{
 /* 1. pendalaman dulu: lantai shell di bawah lantai eksisting → Perdalam ke RL bench terdekat (engine Perdalam melebarkan lantai sendiri
    sesuai geoteknik); poligon sump = jejak shell bila tidak menutup lantai */
 let kb=1e9;for(const c of s.cells)kb=Math.min(kb,Math.floor(c/A));const zs=g.zb+kb*H,f=edFloor();
 if(f&&zs<f.z-H/2){const Hb=prmAt(f.z-0.01).H||H,n=Math.max(1,Math.round((f.z-zs)/Hb)),zt=f.z-n*Hb;const kf=Math.max(0,Math.min(nz-1,Math.floor((f.z-H/2-g.zb)/H))),foot=[];for(let c=0;c<A;c++)if(M[kf*A+c])foot.push([c%nx,Math.floor(c/nx)]);
  let C=[];for(const q of f.S)C=C.length?cUnion(C,[toC(q.pts.slice(0,-1))]):[toC(q.pts.slice(0,-1))];let aF=0,aS=0;for(const r of C)aF+=Math.abs(cArea(r));const SZ=cInter(pshCellsPoly(foot,g,B/2),C);for(const r of SZ)aS+=Math.abs(cArea(r));
  ED.dzone=foot.length&&aS<0.8*aF?SZ:null;const fz0=$('edzf').value;$('edzf').value=R.p.W;try{runDeepen(f,zt);}finally{$('edzf').value=fz0;}res.deep={zt,zone:!!ED.dzone};
  msg.push('<b>Perdalam</b> lantai RL '+f1(f.z)+' → '+f1(zt)+(ED.dzone?' di jejak shell (sump '+nf(aS)+' m²)':' seluruh lantai')+'.');if(ED.out&&ED.out.zmin>zt+0.5)msg.push('<span class="warn">⚠ Pendalaman berhenti di RL '+f1(ED.out.zmin)+' (lantai / jalan tidak muat sampai RL '+f1(zt)+').</span>');if(ED.out)edAccept();}
 /* 2. pushback: blok shell yang BELUM tergali oleh desain sekarang → jarak lateral ke sel yang sudah tergali pada level yang sama */
 const sf=surfZf(ED.base),zsf=new Float64Array(A);for(let j=0;j<ny;j++)for(let i=0;i<nx;i++)zsf[j*nx+i]=sf(g.x0+(i+0.5)*B,g.y0+(j+0.5)*B);
 const lat=[],dist=[],RMAX=Math.ceil(200/B),dug=(k,c)=>{const zc=g.zb+(k+0.5)*H;return zc>zsf[c]&&zc<g.topo[c];};
 for(let k=0;k<nz;k++){const o=k*A;for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i;if(!M[o+c]||dug(k,c))continue;lat.push([i,j]);let bd=1e9;
   for(let r=1;r<=RMAX&&r<bd;r++){for(let dj=-r;dj<=r;dj++)for(let di=-r;di<=r;di++){if(Math.max(Math.abs(di),Math.abs(dj))!==r)continue;const ii=i+di,jj=j+dj;if(ii<0||jj<0||ii>=nx||jj>=ny)continue;if(dug(k,jj*nx+ii)){const d=Math.hypot(di,dj);if(d<bd)bd=d;}}}
   if(bd<1e9)dist.push(bd*B);}}
 if(dist.length>=3){dist.sort((a,b)=>a-b);const Z=cInter(pshCellsPoly(lat,g,B),PSH.poly).filter(r=>Math.abs(cArea(r))>1);
  /* jarak dicoba di persentil 50 / 70 / 85 / 95; dipakai yang nilai desainnya terbesar (bench, berm & jalan ikut dihitung) */
  const pc=q=>Math.max(2,Math.round(dist[Math.min(dist.length-1,Math.floor(dist.length*q))]-B/2)),cand=[...new Set([pc(0.5),pc(0.7),pc(0.85),pc(0.95)])];
  if(Z.length&&cand.some(x=>x>=2)){const go=x=>{ED.out=null;ED.dzone=Z;ED.zoneUsed=false;ED.lastResize=null;runResize('push',x);return pshEval(R,surfZf(ED.out||ED.base)).val;};let bd=null,bv=-Infinity;const tr=[];
   for(const x of cand){const v=go(x);tr.push(nf(x)+' m → '+(v/1e6).toFixed(1)+' jt');if(v>bv){bv=v;bd=x;}}if(bd!==cand[cand.length-1])go(bd);
   res.push={d:bd,n:lat.length,coba:cand};msg.push('<b>Push Back</b> '+nf(bd)+' m di zona dinding shell yang belum tergali ('+nf(lat.length)+' blok; dicoba '+tr.join(', ')+' USD).');}}
 }finally{ED.dzone=dz0;ED.zoneUsed=zu0;try{edzDraw();}catch(_){}}
 if(!res.push&&!res.deep)throw new Error('Shell terpilih tidak mengubah pit (tidak ada blok di luar pit eksisting).');
 const out=ED.out||ED.base,E=pshEval(R,surfZf(out)),sv=s.val||1;res.eval=E;
 const fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d});
 let h=msg.join('<br>')+'<div class="kpi"><div><b>'+fx(E.ore/1e3,0)+'</b><span>ore kt desain ('+(s.ore>0?Math.round(E.ore/s.ore*100):0)+'% shell)</span></div><div><b>'+(isFinite(E.sr)?fx(E.sr,2):'–')+'</b><span>SR BCM/t (shell '+(isFinite(s.sr)?fx(s.sr,2):'–')+')</span></div><div><b>'+fx(E.val/1e6,1)+'</b><span>jt USD ('+Math.round(E.val/sv*100)+'% shell)</span></div></div>';
 if(E.val<0.7*s.val)h+='<span class="warn">⚠ Nilai desain &lt; 70% nilai shell: bench, berm & jalan memakan banyak waste. Coba sudut lereng optimasi yang sama dengan geoteknik desain, atau lebar lantai minimum lebih besar agar shell lebih realistis.</span><br>';
 h+='<span class="hint">Hasil ada di langkah 4/5 (string bench, berm, jalan). Laporan lengkap: Laporan → Grade × Tonnage pada desain hasil edit.</span>';$('pshdr').innerHTML=h;$('e7st').textContent='✓ desain';return res;}
$('pshds').onclick=()=>{try{pshDesign();}catch(e){console.error(e);$('pshdr').innerHTML='<span class="bad">'+esc(e.message)+'</span>';}};
try{window.__PS3.shell={poly:rings=>{PSH.poly=cBool(rings.map(r=>toC(r)),[],ClipperLib.ClipType.ctUnion);pshPolyInfo();pshDraw();},blocks:b=>{PSH.blk=b;},set:o=>{for(const k in o){const e=$(k);if(e)e.value=o[k];}},
 run:()=>pshRun(),sum:()=>pshSum(),pick:k=>{PSH.sel=k;pshDraw();},design:()=>{const r=pshDesign();return {push:r.push,deep:r.deep,eval:r.eval,zmin:ED.out?ED.out.zmin:null};},floor:()=>pshFloorZ()};}catch(_){}
