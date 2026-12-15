/* a107 (v25): SOLID BLOK STRIP MINING + ANIMASI ALAT di Pit Schedule (16 Des 2026, pemilik: "dalam mode schedulling dapat
   menampilkan solid block strip mining … opsi aktifkan layer solid block … animasi pergerakan alat/loader maupun hauler").
   1) Tampilan 3D rencana: Blok | Solid | Permukaan (+ Lapisan "Solid blok (strip mining)"). Solid = tiap kotak hitung × bench
      menjadi prisma padat dari lantai blok sampai topografi; puncaknya mengikuti topografi (tinggi simpul = rata-rata kotak
      sekitar → mulus) dan dipotong tepat di elevasi bench (batas bench lurus, tanpa gerigi); dinding hanya pada sisi terbuka;
      garis batas di tepi atas hanya bila strip/blok tetangga berbeda. Blok yang sudah digali s/d periode terpilih hilang.
      Topografi di dalam area & desain pit dipudarkan seperti mode Permukaan. Klik blok tetap bisa (mode Klik blok).
   2) warna 3D: + "per bench" (biru = bench bawah → merah = bench atas).
   3) Animasi alat: loader (excavator backhoe) tiap fleet berpindah blok demi blok mengikuti urutan gali periode terpilih
      (lama di tiap blok sebanding volumenya); di Solid, blok hilang begitu selesai digali. Hauler (dump truck) bolak-balik
      loader → mulut pit (tepi area terdekat) → dump di luar area. ▶ lini waktu menunggu loader menyelesaikan satu periode.
      Ini visualisasi urutan & arah gerak, bukan simulasi waktu siklus. */
const ALT={on:false,spd:1,g:null,raf:0,key:'',t0:0,T:0,fin:false,plan:null,dug:null,nd:0,ex:[],tk:[]};
function plSolidOn(){try{return !!(PL.on&&PL.vw==='solid'&&MB.R&&SCH.grid);}catch(_){return false;}}
/* potong poligon [E,N,h] pada h=lv, simpan sisi atas (h ≥ lv) atau bawah — Sutherland–Hodgman (sama dengan versi native) */
function slPotong(P,lv,atas){const ok=h=>atas?h>=lv:h<=lv,r=[];for(let i=0;i<P.length;i++){const a=P[i],b=P[(i+1)%P.length];if(ok(a[2]))r.push(a);if(ok(a[2])!==ok(b[2])){const t=(lv-a[2])/(b[2]-a[2]);r.push([a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,lv]);}}return r;}
function plSolidMesh(){const R=MB.R,Gd=SCH.grid;if(!R||!Gd||!R.L)return null;const {nx,ny,z0}=Gd,bh=R.bhE,r=PL.res,cur=PL.cur,NX=nx+1;
 const KSB=new Map();for(const o of R.L)KSB.set(o.k+'|'+o.s+'|'+o.b,o);
 const sOf=c=>R.cs[c]<-1e8?null:R.cs[c]-R.smin+1,bOf=c=>R.cb[c]<-1e8?null:R.cb[c]-R.bmin+1;
 const fl=c=>{const v=R.fl[c];return v>-1e8&&isFinite(v)?v:NaN;},ok=c=>isFinite(z0[c])&&isFinite(fl(c))&&R.cs[c]>-1e8;
 /* tinggi simpul: topo & lantai blok (kotak blok), topo saja (semua kotak) untuk tutupan di luar strip */
 const HT=new Float64Array(NX*(ny+1)).fill(NaN),HF=HT.slice(),HZ=HT.slice();
 for(let nj=0;nj<=ny;nj++)for(let ni=0;ni<=nx;ni++){let st=0,sf=0,n=0,sz=0,m=0;for(const [di,dj] of [[0,0],[1,0],[0,1],[1,1]]){const i=ni-di,j=nj-dj;if(i<0||j<0||i>=nx||j>=ny)continue;const c=j*nx+i;if(isFinite(z0[c])){sz+=z0[c];m++;}if(!ok(c))continue;st+=z0[c];sf+=fl(c);n++;}
  const q=nj*NX+ni;if(n){HT[q]=st/n;HF[q]=sf/n;}if(m)HZ[q]=sz/m;}
 const gone=o=>{if(!r||cur<0)return false;const p=r.done.get(o.key);if(p==null||p>cur)return false;if(p<cur)return true;return ALT.dug?ALT.dug.has(o.key):true;};
 const CI=[[0,0],[1,0],[1,1],[0,1]],nid=(i,j,n)=>(j+CI[n][1])*NX+i+CI[n][0],memo=new Map();
 const tampak=(c,k)=>{const mk=c*100000+(k+50000);if(memo.has(mk))return memo.get(mk);let res=null;const s=sOf(c),b=bOf(c);
  if(s!=null&&b!=null){const o=KSB.get(k+'|'+s+'|'+b);if(o&&!gone(o)){const kb=k*bh,kt=kb+bh;let ada=false;if(ok(c))ada=Math.min(z0[c],kt)>Math.max(fl(c),kb)+1e-6;
    if(!ada){const i=c%nx,j=(c-i)/nx;for(let n=0;n<4;n++){const id=nid(i,j,n);if(Math.min(HT[id],kt)-Math.max(HF[id],kb)>1e-3){ada=true;break;}}}if(ada)res=o;}}
  memo.set(mk,res);return res;};
 const pos=[],col=[],fb=[],ed=[],pos2=[],col2=[],Ld=new THREE.Vector3(0.35,0.85,0.4).normalize(),e1=new THREE.Vector3(),e2=new THREE.Vector3(),cc=new Map();
 let TC=new THREE.Color('#d9d5b4');const FC=new THREE.Color('#b9b2a4');
 /* tutupan kotak di luar strip memakai warna topografi aktif (bila warnanya seragam) agar menyatu dengan sekitarnya */
 try{let f=null;for(const t of TP){if(!t.on||!t.g||f)continue;t.g.traverse(o=>{if(!f&&o.isMesh&&o.material&&!o.material.vertexColors&&o.material.color)f=o.material.color;});}if(f)TC=f.clone();}catch(_){}
 const colOf=o=>{let v=cc.get(o.key);if(!v){v=new THREE.Color(plColOf(o));cc.set(o.key,v);}return v;};
 const tri=(a,b,c2,rgb,k,key)=>{e1.subVectors(b,a);e2.subVectors(c2,a);e1.cross(e2);const L=e1.length();if(!(L>1e-9))return;e1.multiplyScalar(1/L);const sh=(0.58+0.42*Math.abs(e1.dot(Ld)))*(k||1);
  /* segitiga tanpa blok (tutupan topografi di luar strip, lantai pit) → mesh terpisah yang TIDAK ikut dipilih: klik tembus ke blok */
  if(key==null){for(const q of [a,b,c2]){pos2.push(q.x,q.y,q.z);col2.push(rgb.r*sh,rgb.g*sh,rgb.b*sh);}return;}
  for(const q of [a,b,c2]){pos.push(q.x,q.y,q.z);col.push(rgb.r*sh,rgb.g*sh,rgb.b*sh);}fb.push(key);};
 const poli=(vs,rgb,k,key)=>{for(let i=1;i<vs.length-1;i++)tri(vs[0],vs[i],vs[i+1],rgb,k,key);};
 const quad=(A,B,C2,D,rgb,k,key)=>{tri(A,B,C2,rgb,k,key);tri(A,C2,D,rgb,k,key);};
 const SS=[[0,1,0,-1,0.92],[1,2,1,0,0.8],[2,3,0,1,0.92],[3,0,-1,0,0.8]];
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i;if(!isFinite(z0[c]))continue;const Q=CI.map(u=>schCorner(Gd,i+u[0],j+u[1]));
  if(!ok(c)){/* kotak di luar strip: tutup dengan permukaan topografi (topo di dalam area dipudarkan) */poli(Q.map((q,n)=>V(q[0],q[1],isFinite(HZ[nid(i,j,n)])?HZ[nid(i,j,n)]:z0[c])),TC,1,null);continue;}
  let hmin=fl(c),hmax=z0[c];const ht=[],hf=[];for(let n=0;n<4;n++){const id=nid(i,j,n);ht.push(HT[id]);hf.push(HF[id]);hmin=Math.min(hmin,HF[id]);hmax=Math.max(hmax,HT[id]);}
  const k0=Math.floor(hmin/bh),k1=Math.ceil(hmax/bh)-1;let ada=false;
  for(let k=k0;k<=k1;k++){const o=tampak(c,k);if(!o)continue;const kb=k*bh,kt=kb+bh,zt=[],zb=[];
   for(let n=0;n<4;n++){zt.push(Math.min(kt,Math.max(kb,ht[n])));zb.push(Math.min(zt[n],Math.min(kt,Math.max(kb,hf[n]))));}
   if(zt.every((t,n)=>t-zb[n]<1e-3))continue;ada=true;const rgb=colOf(o),key=o.key,v=(n,h)=>V(Q[n][0],Q[n][1],h);
   const adaAtas=!!tampak(c,k+1),poly=Q.map((q,n)=>[q[0],q[1],ht[n]]);
   /* puncak: topografi di dalam rentang bench (dipotong tepat di elevasi bench) + bagian datar di puncak bench bila bench atas tidak tampak */
   poli(slPotong(slPotong(poly,kb,true),kt,false).map(p=>V(p[0],p[1],p[2])),rgb,1,key);
   if(!adaAtas)poli(slPotong(poly,kt,true).map(p=>V(p[0],p[1],kt)),rgb,1,key);
   const atas=adaAtas&&zt.every(h=>h>kt-1e-3),bawah=!!tampak(c,k-1)&&zb.every(h=>h<kb+1e-3);
   if(!bawah)quad(v(0,zb[0]),v(3,zb[3]),v(2,zb[2]),v(1,zb[1]),rgb,0.7,key);
   for(const [a,b,di,dj,sh] of SS){const ni=i+di,nj=j+dj,inb=ni>=0&&nj>=0&&ni<nx&&nj<ny,nc=nj*nx+ni,nb=inb?tampak(nc,k):null;
    if(!nb&&(zt[a]-zb[a]>1e-3||zt[b]-zb[b]>1e-3))quad(v(a,zb[a]),v(b,zb[b]),v(b,zt[b]),v(a,zt[a]),rgb,sh,key);
    const beda=!inb||sOf(nc)!==sOf(c)||bOf(nc)!==bOf(c);if(!atas&&beda){const A=v(a,zt[a]+0.15),B=v(b,zt[b]+0.15);ed.push(A.x,A.y,A.z,B.x,B.y,B.z);}}}
  /* semua blok kotak ini sudah digali → lantai pit */
  if(!ada)poli(Q.map((q,n)=>V(q[0],q[1],hf[n])),FC,1,null);}
 if(!pos.length&&!pos2.length)return null;
 let fill=null;if(pos2.length){const g2=new THREE.BufferGeometry();g2.setAttribute('position',new THREE.Float32BufferAttribute(pos2,3));g2.setAttribute('color',new THREE.Float32BufferAttribute(col2,3));
  fill=new THREE.Mesh(g2,new THREE.MeshBasicMaterial({vertexColors:true,side:THREE.DoubleSide,polygonOffset:true,polygonOffsetFactor:2,polygonOffsetUnits:2}));fill.renderOrder=2;fill.userData.lk='fill';fill.userData.plsolid=1;fill.userData.plfill=1;plFillPick(fill);}
 const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute(pos,3));g.setAttribute('color',new THREE.Float32BufferAttribute(col,3));
 const me=new THREE.Mesh(g,new THREE.MeshBasicMaterial({vertexColors:true,side:THREE.DoubleSide,polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1}));me.renderOrder=3;me.userData.lk='fill';me.userData.plsolid=1;
 let ln=null;if(ed.length){const lg=new THREE.BufferGeometry();lg.setAttribute('position',new THREE.Float32BufferAttribute(ed,3));ln=new THREE.LineSegments(lg,new THREE.LineBasicMaterial({color:0x3d2608}));ln.renderOrder=4;ln.userData.lk='frame';}
 return {me,ln,fb,fill};}
/* mode pilih blok (Klik blok / Kunci): tutupan topografi dibuat tembus pandang agar blok di belakangnya terlihat & bisa diklik */
function plFillPick(m){const on=!!PL.pick,M=m.material;if(M.transparent===on&&M.opacity===(on?0.28:1))return;M.transparent=on;M.opacity=on?0.28:1;M.depthWrite=!on;M.needsUpdate=true;m.userData.op0=M.opacity;m.userData.tr0=on;m.userData.dw0=!on;}
function plFillSync(){try{if(PL.g)for(const c of PL.g.children)if(c.userData.plfill)plFillPick(c);}catch(_){}}
function plSolidSync(){const g=PL.g;
 if(plSolidOn()&&g){for(const c of [...g.children]){if((PL.fb&&c===PL.fb.me)||c.userData.plsurf||c.userData.plsolid||(c.isLineSegments&&c.material&&c.material.vertexColors)){g.remove(c);clr(c);}}PL.fb=null;
  const S=plSolidMesh();if(S){g.add(S.me);if(S.fill)g.add(S.fill);if(S.ln)g.add(S.ln);PL.fb={me:S.me,fb:S.fb};}
  if(!PL._so){PL._so=true;try{schFade(true);schRef(true);}catch(_){}}try{MB.g&&(MB.g.visible=false);}catch(_){}try{lyxApply();}catch(_){}}
 else if(PL._so){PL._so=false;if(!PL._sf)try{schFade(false);schRef(false);}catch(_){}}}
{const _d=plDraw3d;plDraw3d=function(){const r=_d.apply(this,arguments);try{plSolidSync();}catch(e){console.warn('solid',e);}return r;};}
/* warna 3D: per bench */
{const _c=plColOf;plColOf=function(o){if(PL.col==='bench'){try{const R=MB.R;if(!PL._kr||PL._kr.R!==R){let a=1e9,b=-1e9;for(const q of R.L){a=Math.min(a,q.k);b=Math.max(b,q.k);}PL._kr={R,a,b};}
   const t=Math.max(0,Math.min(1,(o.k-PL._kr.a)/Math.max(1,PL._kr.b-PL._kr.a))),R4=['#2e59d9','#26b373','#f2d933','#d93326'],u=t*3,a=Math.min(Math.floor(u),2);
   return '#'+new THREE.Color(R4[a]).lerp(new THREE.Color(R4[a+1]),u-a).getHexString();}catch(_){}}return _c.apply(this,arguments);};}
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{const h=document.querySelector('#plvwr .hint');if(h&&PL.vw==='solid')h.textContent='Solid: blok padat strip mining dari lantai sampai topografi, berwarna sesuai "warna 3D". Blok hilang begitu digali s/d periode terpilih; Animasi alat menampilkan loader & hauler bekerja.';}catch(_){}try{for(const s of document.querySelectorAll('select[data-pcol]'))if(!s.querySelector('option[value=bench]')){const op=document.createElement('option');op.value='bench';op.textContent='per bench';s.appendChild(op);if(PL.col==='bench')s.value='bench';}}catch(_){}return r;};}
/* pilihan tampilan: Blok | Solid | Permukaan, plus tombol animasi alat */
/* fokus kamera ke area blok (sekali per grid saat Solid pertama kali dinyalakan) — blok & alat terlihat jelas */
/* titik fokus kamera memperhitungkan pembesaran vertikal (W.scale.y) */
function altFocus(E,N,Z,r,tl){try{const sy=W.scale.y||1,o2=Z-V(E,N,Z).y;window.__PS.focus(E,N,Z*sy+o2*(1-sy),r,tl);}catch(_){}}
function plSolidFokus(){try{const Gd=SCH.grid,BN=altBnd();if(PL._sfk===Gd)return;PL._sfk=Gd;let z=0,n=0;for(const v of Gd.z0)if(isFinite(v)){z+=v;n++;}
 const r=Math.hypot(Gd.nx*Gd.bx,Gd.ny*Gd.by)*0.95;altFocus(BN.c[0],BN.c[1],n?z/n:0,r*0.8,1.6);}catch(e){console.warn('fokus',e);}}
plVw=function(v){PL.vw=v==='surf'?'surf':v==='solid'?'solid':'blok';if(PL.vw==='solid')plSolidFokus();
 if(PL.vw==='surf'){if(PL.pick){PL.pick=false;try{$('cv').style.cursor='';}catch(_){}}if(PL.res&&PL.cur<0)PL.cur=0;PL.on=true;}if(PL.vw==='solid')PL.on=true;
 plDraw3d();plTL();try{plUi();}catch(_){}try{layRender();}catch(_){}
 try{schMsg(PL.vw==='surf'?'Permukaan jadwal: pilih periode di lini waktu (◀ ▶ atau klik kartu periode) — permukaan berubah mengikuti galian s/d periode itu.':PL.vw==='solid'?'Solid blok strip mining: blok padat dari lantai sampai topografi; blok yang sudah digali s/d periode terpilih hilang.':'Tampilan blok tambang.');}catch(_){}};
plVwSeg=function(){const b=(v,t,tt)=>'<button data-vw="'+v+'" class="'+(PL.vw===v||(v==='blok'&&PL.vw!=='surf'&&PL.vw!=='solid')?'on':'')+'" title="'+tt+'">'+t+'</button>';
 return '<span class="plvw" title="Tampilan 3D hasil rencana">'+b('blok','Blok','Blok tambang (kerangka & warna)')+b('solid','Solid','Solid blok strip mining: blok padat dari lantai sampai topografi')+b('surf','Permukaan','Permukaan galian per periode')+'</span>'+
  (PL.res?' <span class="plvw"><button data-alt="1" class="'+(ALT.on?'on':'')+'" title="Animasi alat: loader & hauler bergerak mengikuti urutan gali periode terpilih">Animasi alat</button>'+(ALT.on?'<button data-alts="1" title="Kecepatan animasi">'+ALT.spd+'×</button>':'')+'</span>':'');};
document.addEventListener('click',e=>{const a=e.target.closest&&e.target.closest('[data-alt],[data-alts]');if(!a)return;e.stopPropagation();e.preventDefault();
 if(a.dataset.alts){ALT.spd=ALT.spd>=4?1:ALT.spd*2;ALT.key='';plTL();try{plUi();}catch(_){}return;}altToggle();},true);
/* Lapisan: Solid blok */
{const _l=window.layRender;window.layRender=function(){const r=_l.apply(this,arguments);try{const el=$('layb');if(!el||!MB.R||!SCH.grid||!(PL.on||PL.res))return r;
  const d=document.createElement('div');d.className='lrow';d.innerHTML='<input type="checkbox"'+(plSolidOn()?' checked':'')+'><i style="background:#d98c26"></i><span class="t" title="Solid blok (strip mining)">Solid blok (strip mining)</span>';
  d.querySelector('input').onchange=e=>plVw(e.target.checked?'solid':'blok');el.appendChild(d);}catch(e){console.warn('lay solid',e);}return r;};}
/* ---------- animasi alat ---------- */
function altToggle(v){ALT.on=v===undefined?!ALT.on:!!v;
 if(ALT.on){if(!PL.res){ALT.on=false;try{schMsg('Animasi alat: jalankan jadwal dulu (langkah 3 → ▶ Jalankan).',1);}catch(_){}return;}PL.on=true;if(PL.cur<0)PL.cur=0;ALT.key='';altLoop();
  try{schMsg('Animasi alat: loader & hauler bergerak mengikuti urutan gali periode terpilih. ▶ di lini waktu memutar periode demi periode.');}catch(_){}}
 else{ALT.dug=null;ALT.plan=null;ALT.key='';if(ALT.raf){cancelAnimationFrame(ALT.raf);ALT.raf=0;}if(ALT.g)ALT.g.visible=false;}
 plDraw3d();plTL();try{plUi();}catch(_){}}
function altBnd(){const R=MB.R,Gd=SCH.grid;if(ALT._bnd&&ALT._bnd.R===R&&ALT._bnd.Gd===Gd)return ALT._bnd;const {nx,ny,z0}=Gd,P=[];let cx=0,cy=0,n=0;
 const sv=c=>R.cs[c]>-1e8&&isFinite(z0[c]);
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i;if(!sv(c))continue;const w=schCorner(Gd,i+0.5,j+0.5);cx+=w[0];cy+=w[1];n++;
  if(i===0||j===0||i===nx-1||j===ny-1||!sv(c-1)||!sv(c+1)||!sv(c-nx)||!sv(c+nx))P.push([w[0],w[1],z0[c]]);}
 return ALT._bnd={R,Gd,P,c:[cx/Math.max(1,n),cy/Math.max(1,n)]};}
function altPlan(){const r=PL.res,R=MB.R,Gd=SCH.grid,CM=plCells(),cur=PL.cur;if(!r||cur<0||!R||!Gd||!CM||!r.P[cur])return null;
 const P0=r.P[cur],bh=R.bhE,{nx}=Gd,F=new Map();
 for(const key of P0.blocks){const o=R.M.get(key);if(!o)continue;const kb=o.k*bh,kt=kb+bh;let x=0,y=0,z=0,n=0;
  for(const c of CM.get(o.s+'|'+o.b)||[]){const z0=Gd.z0[c];if(!isFinite(z0))continue;const top=Math.min(z0,kt),bot=Math.max(R.fl[c],kb);if(top<=bot+1e-3)continue;const i=c%nx,j=(c-i)/nx,w=schCorner(Gd,i+0.5,j+0.5);x+=w[0];y+=w[1];z+=top;n++;}
  if(!n)continue;const f=(r.fleetOf&&r.fleetOf.get(key))||0;let a=F.get(f);if(!a)F.set(f,a={f,B:[],V:0});const vv=Math.max(1,o.vol||1);a.B.push({key,x:x/n,y:y/n,z:z/n,v:vv});a.V+=vv;}
 const BN=altBnd(),S=plSurfZ(cur),fleets=[];let nmax=1;
 for(const a of F.values()){let acc=0;for(const q of a.B){q.t0=acc/a.V;acc+=q.v;q.t1=acc/a.V;}nmax=Math.max(nmax,a.B.length);
  /* mulut pit = tepi area terdekat ke blok pertama; dump 60 m di luar tepi */const q0=a.B[0];let ex=null,dm=1e18;for(const p of BN.P){const d=(p[0]-q0.x)**2+(p[1]-q0.y)**2;if(d<dm){dm=d;ex=p;}}
  if(!ex)ex=[q0.x,q0.y,q0.z];let ux=ex[0]-BN.c[0],uy=ex[1]-BN.c[1];const ul=Math.hypot(ux,uy)||1;ux/=ul;uy/=ul;const dx=ex[0]+ux*60,dy=ex[1]+uy*60,dz=topoZ(dx,dy);
  fleets.push({f:a.f,B:a.B,ex,dp:[dx,dy,isFinite(dz)?dz:ex[2]]});}
 const T=Math.max(5,Math.min(16,3+0.35*nmax))/ALT.spd;return {fleets,S,T};}
/* tinggi permukaan (akhir periode) di titik E,N: kotak grid → Z jadwal; di luar grid → topografi */
function altZ(S,x,y){const Gd=SCH.grid,s=x*Gd.ux+y*Gd.uy,q=x*Gd.vx+y*Gd.vy,i=Math.floor((s-Gd.s0)/Gd.bx),j=Math.floor((q-Gd.t0)/Gd.by);
 if(S&&i>=0&&j>=0&&i<Gd.nx&&j<Gd.ny){const z=S.Z[j*Gd.nx+i];if(isFinite(z))return z;}return topoZ(x,y);}
function altLoop(){if(ALT.raf)return;const f=()=>{ALT.raf=0;if(!ALT.on)return;try{altStep();}catch(e){console.error('alat',e);}ALT.raf=requestAnimationFrame(f);};ALT.raf=requestAnimationFrame(f);}
function altStep(){const ok=PL.on&&PL.res&&PL.cur>=0&&MB.R&&SCH.grid;schGrp();if(!ALT.g){ALT.g=new THREE.Group();SCH.g.add(ALT.g);}const G2=ALT.g;
 if(!ok){G2.visible=false;return;}const key=PL.res.P.length+'|'+PL.cur+'|'+ALT.spd+'|'+(PL.res.P[PL.cur]||{}).lab,now=performance.now()/1000;
 if(key!==ALT.key){ALT.key=key;ALT.plan=altPlan();ALT.t0=now;ALT.fin=false;ALT.dug=new Set();ALT.nd=0;if(plSolidOn())plDraw3d();}
 const Pn=ALT.plan;if(!Pn||!Pn.fleets.length){G2.visible=false;ALT.fin=true;return;}G2.visible=true;
 const sy=W.scale.y;G2.scale.y=1/Math.max(0.01,sy);let el=now-ALT.t0;
 if(el>=Pn.T){if(PL.play){ALT.fin=true;el=Pn.T-1e-3;}else{ALT.t0=now;el=0;ALT.dug=new Set();ALT.nd=-1;}}
 const u=Math.max(0,Math.min(0.99999,el/Pn.T)),Gd=SCH.grid,Le=Math.max(8,Math.min(18,Gd.bx*2.4)),Lt=Le*1.1;
 const put=(m,x,y,z,ang)=>{const v=V(x,y,z);m.position.set(v.x,v.y*sy,v.z);m.rotation.y=ang;m.visible=true;};
 let ne=0,nt=0,nd=0;
 for(const F of Pn.fleets){const B=F.B;let bi=B.findIndex(q=>u<q.t1);if(bi<0)bi=B.length-1;for(let i=0;i<bi;i++)ALT.dug.add(B[i].key);nd+=bi;
  const q=B[bi],pr=B[Math.max(0,bi-1)],w=(u-q.t0)/Math.max(1e-6,q.t1-q.t0),tr=bi>0?Math.min(1,w/0.2):1;
  const lx=pr.x+(q.x-pr.x)*tr,ly=pr.y+(q.y-pr.y)*tr,lz=pr.z+(q.z-pr.z)*tr;let ang=bi>0&&tr<1?Math.atan2(q.y-pr.y,q.x-pr.x):Math.atan2(F.ex[1]-ly,F.ex[0]-lx);
  let ex=ALT.ex[ne];const col=PLC[(F.f*3+1)%PLC.length];if(!ex||ex.userData.L!==Le||ex.userData.col!==col){if(ex){G2.remove(ex);clr(ex);}ex=schExc(Le,col);ex.userData.L=Le;ex.userData.col=col;ALT.ex[ne]=ex;G2.add(ex);}ne++;
  put(ex,lx,ly,lz+0.05,ang);const ph=now*2.2*ALT.spd;if(ex.userData.up)ex.userData.up.rotation.y=tr<1?0:Math.sin(ph)*1.3;if(ex.userData.bm)ex.userData.bm.rotation.z=0.62+(tr<1?0:0.18*Math.sin(ph*2));
  /* hauler: 3 unit per loader, siklus muat → angkut → dump → kembali */
  const sx=Math.cos(ang+Math.PI/2),syy=Math.sin(ang+Math.PI/2),L0=[lx+sx*Le*1.2,ly+syy*Le*1.2,lz],E=F.ex,D=F.dp,d1=Math.hypot(E[0]-L0[0],E[1]-L0[1])||1,d2=Math.hypot(D[0]-E[0],D[1]-E[1])||1,LL=d1+d2,C=2.8/ALT.spd;
  const at=dd=>{dd=Math.max(0,Math.min(LL,dd));if(dd<=d1){const t=dd/d1,x=L0[0]+(E[0]-L0[0])*t,y=L0[1]+(E[1]-L0[1])*t,zl=L0[2]+(E[2]-L0[2])*t,zs=altZ(Pn.S,x,y);return [x,y,isFinite(zs)?Math.max(zl,zs):zl,Math.atan2(E[1]-L0[1],E[0]-L0[0])];}
   const t=(dd-d1)/d2,x=E[0]+(D[0]-E[0])*t,y=E[1]+(D[1]-E[1])*t,zs=topoZ(x,y);return [x,y,isFinite(zs)?zs:E[2]+(D[2]-E[2])*t,Math.atan2(D[1]-E[1],D[0]-E[0])];};
  for(let j=0;j<3;j++){const tm=((now/C+j/3)%1);let m=ALT.tk[nt];if(!m||m.userData.L!==Lt){if(m){G2.remove(m);clr(m);}m=schTruck(Lt);ALT.tk[nt]=m;G2.add(m);}nt++;
   let p,loaded=true,tilt=0;if(tm<0.2){p=at(0);p[3]+=Math.PI;loaded=tm>0.1;}else if(tm<0.55)p=at((tm-0.2)/0.35*LL);else if(tm<0.65){p=at(LL);tilt=Math.sin((tm-0.55)/0.1*Math.PI)*0.7;loaded=tm<0.6;}else{p=at(LL-(tm-0.65)/0.35*LL);p[3]+=Math.PI;loaded=false;}
   put(m,p[0],p[1],p[2]+0.05,p[3]);if(m.userData.ld)m.userData.ld.visible=loaded;if(m.userData.bd)m.userData.bd.rotation.z=0.05+tilt;}}
 for(let i=ne;i<ALT.ex.length;i++)ALT.ex[i].visible=false;for(let i=nt;i<ALT.tk.length;i++)ALT.tk[i].visible=false;
 if(nd!==ALT.nd){ALT.nd=nd;if(plSolidOn())plDraw3d();}}
/* ▶ lini waktu: bila animasi alat aktif, periode berikut menunggu loader selesai */
{const _p=plPlay;plPlay=function(){if(!ALT.on)return _p.apply(this,arguments);if(!PL.res)return;plStop();if(PL.cur>=PL.res.P.length-1)PL.cur=-1;if(PL.cur<0){PL.cur=0;plDraw3d();}ALT.key='';
 PL.play=setInterval(()=>{if(!ALT.on){plStop();plPlay();return;}if(!ALT.fin)return;if(PL.cur>=PL.res.P.length-1){plStop();plTL();return;}PL.cur++;ALT.fin=false;plDraw3d();plTL();},120);plTL();};}
{const N={
"Solid":["Solid","Sólido","Solid"],
"Solid blok (strip mining)":["Solid blocks (strip mining)","Bloques sólidos (minería por franjas)","Blok padet (strip mining)"],
"Animasi alat":["Equipment animation","Animación de equipos","Animasi alat"],
"per bench":["per bench","por banco","per bench"],
"Blok tambang (kerangka & warna)":["Mining blocks (frame & colour)","Bloques de minado (marco y color)","Blok tambang (rangka & warna)"],
"Solid blok strip mining: blok padat dari lantai sampai topografi":["Solid strip-mining blocks: solid from floor to topography","Bloques sólidos de minería por franjas: macizos desde el piso hasta la topografía","Blok padet strip mining: padet ti lanté nepi ka topografi"],
"Permukaan galian per periode":["Excavated surface per period","Superficie excavada por periodo","Beungeut galian per période"],
"Animasi alat: loader & hauler bergerak mengikuti urutan gali periode terpilih":["Equipment animation: loaders & haulers move along the dig order of the selected period","Animación de equipos: cargadores y camiones siguen el orden de excavación del periodo elegido","Animasi alat: loader & hauler gerak nuturkeun urutan gali période nu dipilih"],
"Solid: blok padat strip mining dari lantai sampai topografi, berwarna sesuai \"warna 3D\". Blok hilang begitu digali s/d periode terpilih; Animasi alat menampilkan loader & hauler bekerja.":["Solid: strip-mining blocks drawn solid from floor to topography, coloured by \"3D colour\". Blocks disappear once mined up to the selected period; Equipment animation shows loaders & haulers at work.","Sólido: bloques de minería por franjas macizos desde el piso hasta la topografía, coloreados según \"color 3D\". Los bloques desaparecen al extraerse hasta el periodo elegido; Animación de equipos muestra cargadores y camiones trabajando.","Solid: blok padet strip mining ti lanté nepi ka topografi, warnana nuturkeun \"warna 3D\". Blok leungit sanggeus digali nepi ka période nu dipilih; Animasi alat némbongkeun loader & hauler keur digawé."],
"Kecepatan animasi":["Animation speed","Velocidad de animación","Laju animasi"],
"Solid blok strip mining: blok padat dari lantai sampai topografi; blok yang sudah digali s/d periode terpilih hilang.":["Solid strip-mining blocks: solid from floor to topography; blocks mined up to the selected period disappear.","Bloques sólidos de minería por franjas: macizos desde el piso hasta la topografía; los bloques extraídos hasta el periodo elegido desaparecen.","Blok padet strip mining: padet ti lanté nepi ka topografi; blok nu geus digali nepi ka période nu dipilih leungit."],
"Animasi alat: jalankan jadwal dulu (langkah 3 → ▶ Jalankan).":["Equipment animation: run the schedule first (step 3 → ▶ Run).","Animación de equipos: ejecute primero el programa (paso 3 → ▶ Ejecutar).","Animasi alat: jalankeun jadwal heula (léngkah 3 → ▶ Jalankeun)."],
"Animasi alat: loader & hauler bergerak mengikuti urutan gali periode terpilih. ▶ di lini waktu memutar periode demi periode.":["Equipment animation: loaders & haulers move along the dig order of the selected period. ▶ on the timeline plays period by period.","Animación de equipos: cargadores y camiones siguen el orden de excavación del periodo elegido. ▶ en la línea de tiempo reproduce periodo a periodo.","Animasi alat: loader & hauler gerak nuturkeun urutan gali période nu dipilih. ▶ di garis waktu muterkeun période demi période."]};
 try{for(const k in N)if(!I18N[k])I18N[k]=N[k];}catch(_){}}

{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);plFillSync();return r;};}
/* hook uji regresi (tools/uji/uji_regresi_ps.py kasus 21) */
try{window.__PS3=window.__PS3||{};window.__PS3.solid={vw:v=>{plVw(v);return PL.vw;},pick:on=>{PL.pick=on?'q':false;PL.on=true;plDraw3d();plUi();return PL.pick;},
 stat:()=>{if(!PL.fb||!PL.g)return null;const me=PL.fb.me,fi=PL.g.children.find(c=>c.userData.plfill),n=me.geometry.attributes.position.count/3;let ok=0,bad=0;for(const k of PL.fb.fb){if(k!=null&&MB.R.M.get(k))ok++;else bad++;}
  /* sapuan layar: titik yang mengenai mesh blok vs tertutup tutupan (cara lama: tutupan ikut satu mesh dan menghalangi) */const rc=new THREE.Raycaster();let hit=0,tutup=0;
  for(let y=0.05;y<0.95;y+=0.03)for(let x=0.05;x<0.95;x+=0.03){rc.setFromCamera(new THREE.Vector2(x*2-1,-(y*2-1)),C);const hb=rc.intersectObject(me,false)[0],hf=fi?rc.intersectObject(fi,false)[0]:null;if(hb&&MB.R.M.get(PL.fb.fb[hb.faceIndex])){hit++;if(hf&&hf.distance<hb.distance)tutup++;}}
  return {tri:n,fb:PL.fb.fb.length,ok,bad,fill:!!fi,fillOp:fi?fi.material.opacity:null,fillDW:fi?fi.material.depthWrite:null,hit,tutup,q:(PL.q||[]).length};},
 titik:()=>{if(!PL.fb)return null;const rc=new THREE.Raycaster(),bb=R.domElement.getBoundingClientRect();for(let y=0.3;y<0.8;y+=0.02)for(let x=0.25;x<0.75;x+=0.02){rc.setFromCamera(new THREE.Vector2(x*2-1,-(y*2-1)),C);const h=rc.intersectObject(PL.fb.me,false)[0];if(h&&MB.R.M.get(PL.fb.fb[h.faceIndex]))return [bb.left+x*bb.width,bb.top+y*bb.height];}return null;},
 klik:key=>{const o=MB.R.M.get(key);if(!o)return false;plQClick(o,false);return (PL.q||[]).includes(o.key)||PL.q.length>0;},keys:()=>[...new Set(PL.fb?PL.fb.fb:[])].slice(0,5)};}catch(_){}
