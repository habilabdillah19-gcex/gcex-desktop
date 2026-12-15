/* a105: PANEL RAPI menurut mode + BLOK STRIP TANPA GERIGI (14 Des 2026).
   1) Kontrol yang tidak dipakai mesin pada mode / strategi aktif disembunyikan dan muncul lagi bila modenya aktif:
      - Otomatis: "urutan bench/strip", "arah strip", "arah blok" (mesin otomatis tidak memakainya);
      - strategi dari titik pusat / dari tepi: "Pola loading dari arah" (diabaikan);
      - lereng kerja: hanya bila "bench atas lebih dulu" dicentang atau strategi pusat / tepi (dipakai untuk urutan kerucut).
   2) Blok jadwal di 3D: dulu tiap kotak hitung (¼ lebar strip) digambar sebagai prisma datar setinggi topografi kotak itu,
      sehingga tepi blok yang dipotong topografi / lantai menjadi tangga mengikuti kontur. Sekarang permukaan atas dan batas
      daylight diinterpolasi dari sudut kotak (marching squares): tepi strip × blok tetap lurus, tepi kontur menjadi garis
      halus. Volume & cadangan TIDAK berubah (hanya tampilan).
   3) Garis face position: ruas tangga yang tidak berada di garis batas blok dihaluskan (titik tengah + Chaikin). */
function apUiRapi(){const b=$('plwb');if(!b)return;const c=plCfg(),smart=c.mode==='auto'&&c.sq.smart!==false,rad=smart&&apRadial(c.sq.str);
 const row=sel=>{const e=b.querySelector(sel);return e?e.closest('.r'):null;},show=(e,v)=>{if(e)e.style.display=v?'':'none';};
 show(row('[data-ps="mode"]'),!smart);show(row('[data-ps="ds"]'),!smart);show(row('[data-as="sq.dir"]'),!rad);show($('apslw'),!!c.sq.prec||rad);}
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{apUiRapi();const s=document.querySelector('#plwb [data-as="sq.str"]');if(s&&!s._a105){s._a105=1;s.addEventListener('change',()=>setTimeout(()=>{try{apUiRapi();const h=$('apatur');if(h)h.innerHTML=apAturHint(plCfg());}catch(_){}},0));}}catch(e){console.warn('a105 ui',e);}return r;};}
{const _h=apAturHint,X=' Lereng ini juga dipakai untuk urutan kerucut strategi dari titik pusat / dari tepi.';apAturHint=function(c){const t=_h.apply(this,arguments),s=c.sq,rad=c.mode==='auto'&&apRadial(s.str);
 if(c.mode!=='auto')return !s.prec&&!s.acc?'Aturan mati: Klik blok hanya mengikuti urutan klik Anda.':t.replace(X,'').replace('Berlaku di Klik blok & Otomatis','Berlaku di Klik blok');
 if(!s.prec&&!s.acc)return rad?'Aturan mati — lereng kerja di atas tetap dipakai untuk urutan kerucut dari titik pusat / dari tepi.':t;return rad?t:t.replace(X,'');};}
/* sudut kotak: rata-rata topografi & lantai kotak di sekelilingnya */
function plMsC(){const R=MB.R,Gd=SCH.grid;if(PL._msc&&PL._msc.R===R&&PL._msc.Gd===Gd)return PL._msc;const {nx,ny}=Gd,W=nx+1,n=W*(ny+1),zc=new Float32Array(n).fill(NaN),fc=new Float32Array(n).fill(NaN);
 for(let j=0;j<=ny;j++)for(let i=0;i<=nx;i++){let sz=0,nz=0,sf=0,nf=0;for(const [di,dj] of [[-1,-1],[0,-1],[-1,0],[0,0]]){const a=i+di,b=j+dj;if(a<0||b<0||a>=nx||b>=ny)continue;const c=b*nx+a,z=Gd.z0[c],f=R.fl[c];if(z===z){sz+=z;nz++;}if(R.cs[c]>-1e8&&f===f){sf+=f;nf++;}}const q=j*W+i;if(nz)zc[q]=sz/nz;if(nf)fc[q]=sf/nf;}
 return PL._msc={R,Gd,zc,fc,W};}
/* jarak bertanda sudut kotak ke Batas fase (+ = di dalam), dihitung malas & disimpan */
function plMsD(i,j){const M=plMsC(),q=j*M.W+i;if(!M.dd)M.dd=new Map();let v=M.dd.get(q);if(v!==undefined)return v;const bn=schPh().bnd,Gd=SCH.grid;if(!bn||bn.length<3){M.dd.set(q,1e9);return 1e9;}
 const w=schCorner(Gd,i,j);let m=1e18;for(let a=0;a<bn.length;a++){const A=bn[a],B=bn[(a+1)%bn.length],dx=B[0]-A[0],dy=B[1]-A[1],L2=dx*dx+dy*dy,t=L2>0?Math.max(0,Math.min(1,((w[0]-A[0])*dx+(w[1]-A[1])*dy)/L2)):0,ex=A[0]+dx*t-w[0],ey=A[1]+dy*t-w[1],d=ex*ex+ey*ey;if(d<m)m=d;}
 v=(schPip(bn,w[0],w[1])?1:-1)*Math.sqrt(m);M.dd.set(q,v);return v;}
/* satu blok jadwal: atas + dinding (batas blok & Batas fase) + garis tepi; kotak dipotong halus oleh tinggi > 0 dan batas > 0 */
function plMsBlok(o,cells,rgb,now,bt,tt,pos,col,fb,ed,edC){const Gd=SCH.grid,R=MB.R,{nx,ny}=Gd,M=plMsC(),W=M.W,lc=now?[1,0.85,0]:[0.12,0.14,0.16],J0=Math.round(Gd.t0/Gd.by),I0=Math.round(Gd.s0/Gd.bx);
 const own=c=>{const i=c%nx,j=(c-i)/nx;return Math.floor((J0+j)/R.ns)-R.smin+1===o.s&&Math.floor((I0+i)/R.nk)-R.bmin+1===o.b;};
 /* kotak kolom + kotak tetangga di luar Batas fase yang secara indeks masih milik blok ini (agar tepi batas bisa dipotong halus) */
 const S=new Set(cells);for(const c of cells){const i=c%nx,j=(c-i)/nx;for(let dj=-1;dj<=1;dj++)for(let di=-1;di<=1;di++){const a=i+di,b=j+dj;if(a<0||b<0||a>=nx||b>=ny)continue;const n=b*nx+a;if(!S.has(n)&&R.cs[n]<-1e8&&Gd.z0[n]===Gd.z0[n]&&own(n))S.add(n);}}
 const tri=(A,B,C,sh)=>{for(const q of [A,B,C]){pos.push(q.x,q.y,q.z);col.push(rgb.r*sh,rgb.g*sh,rgb.b*sh);}fb.push(o.key);},seg=(A,B)=>{ed.push(A.x,A.y,A.z,B.x,B.y,B.z);edC.push(...lc,...lc);};
 const P3=(v,z)=>{const w=schCorner(Gd,v.u,v.v);return V(w[0],w[1],z);},lerp=(a,b,t)=>({u:a.u+(b.u-a.u)*t,v:a.v+(b.v-a.v)*t,t:a.t+(b.t-a.t)*t,b:a.b+(b.b-a.b)*t,h:a.h+(b.h-a.h)*t,d:a.d+(b.d-a.d)*t});
 /* Sutherland–Hodgman berlabel: lab[i] = asal ruas i→i+1 (0..3 sisi kotak, 'h' daylight, 'd' Batas fase) */
 const clip=(V0,L0,f,nl)=>{const V1=[],L1=[];for(let k=0;k<V0.length;k++){const A=V0[k],B=V0[(k+1)%V0.length],ia=A[f]>1e-3,ib=B[f]>1e-3;
   if(ia){V1.push(A);L1.push(L0[k]);}if(ia!==ib){const I=lerp(A,B,(A[f]-1e-3)/(A[f]-B[f]));V1.push(I);L1.push(ia?nl:L0[k]);}}return [V1,L1];};
 for(const c of S){const i=c%nx,j=(c-i)/nx,cr=[[i,j],[i+1,j],[i+1,j+1],[i,j+1]];
  let Vx=cr.map(u=>{const q=u[1]*W+u[0],z=M.zc[q],f=M.fc[q],t=Math.min(z===z?z:Gd.z0[c],tt),b=Math.max(f===f?f:R.fl[c],bt);return {u:u[0],v:u[1],t,b,h:t-b,d:plMsD(u[0],u[1])};}),Lx=[0,1,2,3];
  if(!Vx.some(v=>v.h>1e-3)||!Vx.some(v=>v.d>1e-3))continue;
  [Vx,Lx]=clip(Vx,Lx,'h','h');if(Vx.length<3)continue;[Vx,Lx]=clip(Vx,Lx,'d','d');if(Vx.length<3)continue;
  const T=Vx.map(v=>P3(v,v.t)),B=Vx.map(v=>P3(v,v.b));for(let m=1;m+1<T.length;m++)tri(T[0],T[m],T[m+1],1);
  const nb=[[j>0?c-nx:-1,j>0],[c+1,i<nx-1],[c+nx,j<ny-1],[c-1,i>0]];
  for(let k=0;k<Vx.length;k++){const k2=(k+1)%Vx.length,l=Lx[k];
   if(l==='h'){seg(T[k],T[k2]);continue;}
   const wall=l==='d'||!(nb[l][1]&&S.has(nb[l][0]));if(!wall)continue;
   tri(B[k],B[k2],T[k2],0.68);tri(B[k],T[k2],T[k],0.68);seg(T[k],T[k2]);}}}
/* face position: ruas tangga yang bukan garis batas blok dihaluskan */
function plFaceHalus(L){const R=MB.R,Gd=SCH.grid,P=L.map(s=>s.split(',').map(Number));if(P.length<3||!R)return P;const I0=Math.round(Gd.s0/Gd.bx),J0=Math.round(Gd.t0/Gd.by),md=(a,m)=>((a%m)+m)%m;
 const onB=(a,b)=>a[1]===b[1]?md(J0+a[1],R.ns)===0:a[0]===b[0]?md(I0+a[0],R.nk)===0:false,n=P.length-1,closed=L[0]===L[n];
 const chaikin=(Q,it)=>{for(let r=0;r<it;r++){if(Q.length<3)return Q;const O=[Q[0]];for(let m=0;m+1<Q.length;m++){const a=Q[m],b=Q[m+1];O.push([0.75*a[0]+0.25*b[0],0.75*a[1]+0.25*b[1]],[0.25*a[0]+0.75*b[0],0.25*a[1]+0.75*b[1]]);}O.push(Q[Q.length-1]);Q=O;}return Q;};
 const sb=[];for(let m=0;m<n;m++)sb.push(onB(P[m],P[m+1]));
 if(!sb.some(Boolean)){if(!closed)return chaikin([P[0],...P.slice(0,n).map((p,m)=>[(p[0]+P[m+1][0])/2,(p[1]+P[m+1][1])/2]),P[n]],2);const Q=P.slice(0,n).map((p,m)=>[(p[0]+P[m+1][0])/2,(p[1]+P[m+1][1])/2]);Q.push(Q[0]);const S=chaikin(Q,2);S[S.length-1]=S[0];return S;}
 let st=0;if(closed){st=sb.indexOf(true);}const seq=[];for(let m=0;m<n;m++){const k=closed?(st+m)%n:m;seq.push(k);}
 const out=[];let run=null;const flush=end=>{if(!run)return;const Q=[run.a,...run.mid,end];const S=chaikin(Q,2);for(const p of S.slice(out.length?1:0))out.push(p);run=null;};
 for(const k of seq){const a=P[k],b=P[k+1];if(sb[k]){flush(a);if(!out.length)out.push(a);out.push(b);}else{if(!run)run={a:out.length?out[out.length-1]:a,mid:[]};run.mid.push([(a[0]+b[0])/2,(a[1]+b[1])/2]);}}
 flush(closed?P[seq[0]]:P[n]);return out;}
try{window.__PS3.rapi={ui:()=>apUiRapi(),halus:L=>plFaceHalus(L)};}catch(_){}
/* tampilan blok tambang (sebelum jadwal): ubin per kotak hitung dulu datar → bertangga mengikuti kontur. Sudut ubin kini
   rata-rata tinggi kotak tetangga; pada tampilan permukaan, ubin dipotong di elevasi batas bench sehingga batas warna antar
   bench = garis kontur halus, bukan tangga kotak. */
function mbClip(P,f){const O=[];for(let k=0;k<P.length;k++){const A=P[k],B=P[(k+1)%P.length],ia=A[f]>=0,ib=B[f]>=0;if(ia)O.push(A);if(ia!==ib){const t=A[f]/(A[f]-B[f]),I={};for(const key in A)if(typeof A[key]==='number')I[key]=A[key]+(B[key]-A[key])*t;O.push(I);}}return O;}
/* surf = tampilan permukaan (pita bench dipotong di elevasi batas bench); selain itu tampilan satu bench kv (tepi daylight dipotong
   mengikuti kontur). Keduanya: tepi Batas fase dipotong halus (kotak tetangga di luar batas ikut dihitung lalu dipotong). */
function mbTiles(TL,Gd,pos,col,blk,bh,surf,kv){const R=MB.R,{nx,ny}=Gd,m=new Map(),M=plMsC(),W=M.W,J0=Math.round(Gd.t0/Gd.by),I0=Math.round(Gd.s0/Gd.bx);
 for(const t of TL)m.set(t[1]*nx+t[0],t);
 const add=[];for(const t of TL){for(let dj=-1;dj<=1;dj++)for(let di=-1;di<=1;di++){const a=t[0]+di,b2=t[1]+dj;if(a<0||b2<0||a>=nx||b2>=ny)continue;const n=b2*nx+a;if(m.has(n)||R.cs[n]>-1e8||!(Gd.z0[n]===Gd.z0[n]))continue;
  const s=Math.floor((J0+b2)/R.ns)-R.smin+1,b=Math.floor((I0+a)/R.nk)-R.bmin+1;let z;if(surf)z=Gd.z0[n]+0.35;else{const top=Math.min(Gd.z0[n],(kv+1)*bh),bot=Math.max(R.fl[n],kv*bh);if(!(top>bot+1e-6))continue;z=top+0.35;}
  const rgb=blk(surf?Math.floor((z-0.35-1e-4)/bh):kv,s,b);if(!rgb)continue;const q=[a,b2,z,{rgb},s,b];m.set(n,q);add.push(q);}}
 for(const q of add)TL.push(q);
 const zc=(a,b)=>{let s=0,n=0;for(const [di,dj] of [[-1,-1],[0,-1],[-1,0],[0,0]]){const a2=a+di;if(a2<0||a2>=nx)continue;const q=m.get((b+dj)*nx+a2);if(q){s+=q[2];n++;}}return n?s/n:NaN;};
 const toV=p=>{const w=schCorner(Gd,p.u,p.v);return V(w[0],w[1],p.z);},put=(P,rgb)=>{const Q=P.map(toV);for(let k=1;k+1<Q.length;k++)for(const q of [Q[0],Q[k],Q[k+1]]){pos.push(q.x,q.y,q.z);col.push(rgb[0],rgb[1],rgb[2]);}};
 const dclip=P=>P.length>=3?mbClip(P.map(p=>Object.assign({},p,{f:p.d})),'f'):P;
 for(const [i,j,z,e,s,b] of TL){const cr=[[i,j],[i+1,j],[i+1,j+1],[i,j+1]];
  if(surf){const C=cr.map(([a,b2])=>{const v=zc(a,b2);return {u:a,v:b2,z:v===v?v:z,d:plMsD(a,b2)};}),zr=C.map(p=>p.z-0.35),k0=Math.floor((Math.min(...zr)-1e-4)/bh),k1=Math.floor((Math.max(...zr)-1e-4)/bh);
   for(let k=k0;k<=k1;k++){let P=C;if(k0!==k1){P=mbClip(P.map(p=>Object.assign({},p,{f:p.z-0.35-k*bh})),'f');P=mbClip(P.map(p=>Object.assign({},p,{f:(k+1)*bh-(p.z-0.35)})),'f');}P=dclip(P);if(P.length>=3)put(P,blk(k,s,b)||e.rgb);}continue;}
  const tt=(kv+1)*bh,bt=kv*bh;let P=cr.map(([a,b2])=>{const q=b2*W+a,zt=M.zc[q],fl=M.fc[q],t=Math.min(zt===zt?zt:z-0.35,tt),bo=Math.max(fl===fl?fl:-1e18,bt);return {u:a,v:b2,z:t+0.35,f:t-bo-1e-3,d:plMsD(a,b2)};});
  P=dclip(mbClip(P,'f'));if(P.length>=3)put(P,blk(kv,s,b)||e.rgb);}}