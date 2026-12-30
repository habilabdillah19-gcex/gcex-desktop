/* ================= Optimasi pit shell — mesin (tanpa DOM; diuji juga di Node) — pemilik 12 Des 2026 =================
 Port JS paket tools/pitshell (logika kajian pushback Z4 / opt3) untuk Pit Studio tanpa backend; backend memakai paket Python-nya
 langsung (backend/gcex_backend/pitshell.py). Paritas diuji di backend/tests/test_pitshell.py.
  - agg: blok → voxel kubus B (titik tengah); frac = ore / (B³·SG), grade = logam / ore (konvensi kajian)
  - polaLereng (precedence.pola_lereng), busur + larang tepi (precedence.busur), Pemecah (mincut.Pemecah: paksa / larang /
    terlarang transitif, nilai dibulatkan half-even / skala), cariLantai (floor_search.cari_lantai), statistik (value.statistik)
 Larik model [i][j][k] C-order: q = (i*NY + j)*NZ + k. Shell = batas ekonomi, BUKAN desain (tanpa bench/berm/jalan). */
function PSCF(){/* a100: pabrik — dimuat juga ke Web Worker (pshJalan) */
 const INF=2**30;
 /* ---------- agregasi blok → voxel (cermin aggregate() backend). g: {x0,y0,zb,nx,ny,nz,B,topo,pit}; b: {n,x,y,z,vol,sg,gr};
    e: {cut,rec,price,proc,mine,sgc}. Larik Pit Studio (nz,ny,nx): c = (k*ny+j)*nx+i. */
  /* 0.1.54: b.sx/sy/sz (ukuran blok) → volume blok dibagi ke voxel menurut irisannya dan dipotong topografi kolom, jadi volumenya kekal
     berapa pun ukuran bloknya; dulu satu blok utuh (blok gabungan bisa ratusan meter) masuk ke satu voxel. Tanpa ukuran: titik pusat. */
 function wadah(g){const N=g.nx*g.ny*g.nz,L=()=>new Float64Array(N);return {ton:L(),ore:L(),met:L(),wv:L(),bv:L(),uk:false};}
 /* satu sumbu → [voxel, bagian blok di voxel itu] */
 function iris(c,s,o,B,m){const L=[],a=c-s/2,b=c+s/2,i0=Math.max(0,Math.floor((a-o)/B)),i1=Math.min(m-1,Math.floor((b-o)/B));for(let i=i0;i<=i1;i++){const f=(Math.min(b,o+(i+1)*B)-Math.max(a,o+i*B))/s;if(f>1e-9)L.push([i,f]);}return L;}
 /* tambah blok ke wadah S, hanya voxel level k0 … k1−1 (blok yang dibaca per lapisan RL tidak terhitung dua kali) */
 function isi(S,g,b,e,k0,k1){const {nx,ny,nz,B}=g,H=B,{ton,ore,met,wv,bv}=S;if(k0==null){k0=0;k1=nz;}S.uk=!!b.sx;
  for(let q=0;q<b.n;q++){const x=b.x[q],y=b.y[q],z=b.z[q],gr=b.gr[q],isO=isFinite(gr)&&gr>=e.cut;let sg=b.sg?b.sg[q]:NaN;if(!(isFinite(sg)&&sg>0))sg=e.sgc;
   const ke=(c,v)=>{const t=v*sg;ton[c]+=t;if(isO){ore[c]+=t;met[c]+=t*gr;}else wv[c]+=v;bv[c]+=v;};
   if(!b.sx){const i=Math.floor((x-g.x0)/B),j=Math.floor((y-g.y0)/B),k=Math.floor((z-g.zb)/H);if(i<0||j<0||k<k0||i>=nx||j>=ny||k>=k1)continue;if(z>g.topo[j*nx+i])continue;ke((k*ny+j)*nx+i,b.vol[q]);continue;}
   const X=iris(x,b.sx[q],g.x0,B,nx),Y=X.length?iris(y,b.sy[q],g.y0,B,ny):X;if(!Y.length)continue;const sz=b.sz[q],za=z-sz/2,zb=z+sz/2,ka=Math.max(k0,Math.floor((za-g.zb)/H)),kb=Math.min(k1-1,Math.floor((zb-g.zb)/H));
   for(const [j,fy] of Y)for(const [i,fx] of X){const zt=Math.min(zb,g.topo[j*nx+i]);for(let k=ka;k<=kb;k++){const f=(Math.min(zt,g.zb+(k+1)*H)-Math.max(za,g.zb+k*H))/sz;if(f>1e-9)ke((k*ny+j)*nx+i,b.vol[q]*fx*fy*f);}}}}
 function agg(g,b,e){const S=wadah(g);isi(S,g,b,e);return tutup(S,g,e);}
 /* ruang voxel di bawah topografi & pit yang tidak terisi blok = waste (SG konstanta) */
 function tutup(S,g,e){const {nx,ny,nz,B}=g,H=B,N=nx*ny*nz,{ton,ore,met,wv,bv}=S;
  const VV=B*B*H,st=new Uint8Array(N);
  for(let k=0;k<nz;k++){const zc=g.zb+(k+0.5)*H;for(let c2=0;c2<nx*ny;c2++){const c=k*nx*ny+c2,lim=Math.min(g.topo[c2],g.pit[c2]);st[c]=zc<=lim?1:0;let em=Math.max(0,(S.uk?B*B*(Math.min(g.topo[c2],zc+H/2)-(zc-H/2)):VV)-bv[c]);if(S.uk&&em<1e-6*VV)em=0;if(!st[c])em=0;ton[c]+=em*e.sgc;wv[c]+=em;}}
  return {nx,ny,nz,B,ton,ore,met,wv,st};}
 /* ---------- precedence ---------- */
 function cakramL(sudut,B,dz){const r=dz*B/Math.tan(sudut*Math.PI/180),R=Math.ceil(r/B)+1,S=new Set();for(let dj=-R;dj<=R;dj++)for(let di=-R;di<=R;di++)if(Math.hypot(di*B,dj*B)<=r+1e-6)S.add(di+','+dj);return S;}
 function polaLereng(sudut,B,level){const A={},Re={},out=[];const L=Math.max(1,Math.round(level));
  for(let m=1;m<=L;m++){const P=cakramL(sudut,B,m),imp=new Set();for(let k=1;k<m;k++)for(const a of A[k]){const [a1,a2]=a.split(',').map(Number);for(const b of Re[m-k]){const [b1,b2]=b.split(',').map(Number);imp.add((a1+b1)+','+(a2+b2));}}
   const baru=[...P].filter(t=>!imp.has(t)).map(t=>t.split(',').map(Number)).sort((p,q)=>p[1]-q[1]||p[0]-q[0]);A[m]=new Set(baru.map(t=>t[0]+','+t[1]));Re[m]=new Set([...imp,...A[m]]);for(const [di,dj] of baru)out.push([di,dj,m]);}
  return out;}
 function cakramLantai(W,B){const r=W/2,R=Math.floor(r/B+1e-9),L=[];for(let dx=-R;dx<=R;dx++)for(let dy=-R;dy<=R;dy++)if(Math.hypot(dx*B,dy*B)<=r+1e-6)L.push([dx,dy]);return L;}
 const CR=[[0,0],[1,0],[-1,0],[0,1],[0,-1]];
 /* ---------- morfologi 2D [i][j] (scipy, tepi = 0; SE simetris) ---------- */
 function dil(M,NX,NY,SE){const o=new Uint8Array(NX*NY);for(let i=0;i<NX;i++)for(let j=0;j<NY;j++){if(!M[i*NY+j])continue;for(const [a,b] of SE){const ii=i+a,jj=j+b;if(ii>=0&&jj>=0&&ii<NX&&jj<NY)o[ii*NY+jj]=1;}}return o;}
 function ero(M,NX,NY,SE){const o=new Uint8Array(NX*NY);for(let i=0;i<NX;i++)for(let j=0;j<NY;j++){let ok=1;for(const [a,b] of SE){const ii=i+a,jj=j+b;if(ii<0||jj<0||ii>=NX||jj>=NY||!M[ii*NY+jj]){ok=0;break;}}o[i*NY+j]=ok;}return o;}
 const opn=(M,NX,NY,SE)=>dil(ero(M,NX,NY,SE),NX,NY,SE);
 /* label konektivitas silang (2D: 4 tetangga, 3D: 6 tetangga), nomor menurut kemunculan pertama dalam urutan C (= scipy.ndimage.label) */
 function label(M,dims){const N=M.length,L=new Int32Array(N),st=[];let n=0;const D=dims.length,str=[];let s=1;for(let d=D-1;d>=0;d--){str[d]=s;s*=dims[d];}
  for(let p=0;p<N;p++){if(!M[p]||L[p])continue;n++;L[p]=n;st.push(p);while(st.length){const q=st.pop();for(let d=0;d<D;d++){const c=Math.floor(q/str[d])%dims[d];
     if(c>0){const u=q-str[d];if(M[u]&&!L[u]){L[u]=n;st.push(u);}}if(c<dims[d]-1){const u=q+str[d];if(M[u]&&!L[u]){L[u]=n;st.push(u);}}}}}
  return {L,n};}
 /* ---------- max-flow Dinic: busur (u→v, kap); kembali {flow, reach} ---------- */
 function maxflow(NN,U,Vv,C,S,T){const m=U.length,deg=new Int32Array(NN+1);for(let e=0;e<m;e++){deg[U[e]+1]++;deg[Vv[e]+1]++;}for(let i=0;i<NN;i++)deg[i+1]+=deg[i];
  const pos=deg.slice(0,NN),to=new Int32Array(2*m),cap=new Float64Array(2*m),rev=new Int32Array(2*m);
  for(let e=0;e<m;e++){const a=U[e],b=Vv[e],i=pos[a]++,j=pos[b]++;to[i]=b;cap[i]=C[e];to[j]=a;cap[j]=0;rev[i]=j;rev[j]=i;}
  const lv=new Int32Array(NN),it=new Int32Array(NN),q=new Int32Array(NN),stk=new Int32Array(NN),se=new Int32Array(NN);let flow=0;
  const bfs=()=>{lv.fill(-1);let h=0,t=0;q[t++]=S;lv[S]=0;while(h<t){const v=q[h++];for(let i=deg[v];i<deg[v+1];i++)if(cap[i]>0&&lv[to[i]]<0){lv[to[i]]=lv[v]+1;q[t++]=to[i];}}return lv[T]>=0;};
  while(bfs()){for(let i=0;i<NN;i++)it[i]=deg[i];
   for(;;){let sp=0,v=S,found=false;while(true){if(v===T){found=true;break;}let adv=false;for(;it[v]<deg[v+1];it[v]++){const i=it[v],u=to[i];if(cap[i]>0&&lv[u]===lv[v]+1){se[sp]=i;stk[sp++]=v;v=u;adv=true;break;}}
     if(!adv){if(v===S)break;lv[v]=-1;sp--;v=stk[sp];it[v]++;}}
    if(!found)break;let f=Infinity;for(let k=0;k<sp;k++)f=Math.min(f,cap[se[k]]);for(let k=0;k<sp;k++){cap[se[k]]-=f;cap[rev[se[k]]]+=f;}flow+=f;}}
  const reach=new Uint8Array(NN);let h=0,t=0;q[t++]=S;reach[S]=1;while(h<t){const v=q[h++];for(let i=deg[v];i<deg[v+1];i++)if(cap[i]>0&&!reach[to[i]]){reach[to[i]]=1;q[t++]=to[i];}}
  return {flow,reach};}
 const rHE=x=>{const f=Math.floor(x),d=x-f;return d>0.5?f+1:d<0.5?f:(f%2===0?f:f+1);};/* np.round (half-even) */
 /* ---------- model pitshell dari voxel Pit Studio ---------- */
 function model(V,g,e){const {nx:NX,ny:NY,nz:NZ,B}=g,N=NX*NY*NZ,frac=new Float64Array(N),grade=new Float64Array(N),tc=B*B*B*e.sgc,topo=new Float64Array(NX*NY),pit=new Float64Array(NX*NY);
  for(let i=0;i<NX;i++)for(let j=0;j<NY;j++){const c2=j*NX+i,q2=i*NY+j;const t=g.topo[c2];topo[q2]=t<-1e29?NaN:t;const p=g.pit[c2];pit[q2]=isFinite(p)?p:NaN;
   for(let k=0;k<NZ;k++){const c=(k*NY+j)*NX+i,q=q2*NZ+k,o=V.ore[c];frac[q]=o/tc;grade[q]=o>0?V.met[c]/o:0;}}
  const zc=new Float64Array(NZ);for(let k=0;k<NZ;k++)zc[k]=g.zb+(k+0.5)*B;return {NX,NY,NZ,B,frac,grade,topo,pit,zc};}
 function masker(m){const {NX,NY,NZ,zc}=m,N=NX*NY*NZ,air=new Uint8Array(N),inpit=new Uint8Array(N),terbuka=new Uint8Array(N);
  for(let q2=0;q2<NX*NY;q2++){const t=m.topo[q2],p=isNaN(m.pit[q2])?t:m.pit[q2];for(let k=0;k<NZ;k++){const q=q2*NZ+k,z=zc[k];const a=z>t||isNaN(t);air[q]=a?1:0;terbuka[q]=z>p?1:0;inpit[q]=!a&&z>p?1:0;}}return {air,inpit,terbuka};}
 function nilai(m,e,inpit){const rev=e.recovery*e.harga/31.1035,N=m.frac.length,val=new Float64Array(N),pakai1=new Uint8Array(N),B3=m.B**3*e.sg,NZ=m.NZ,dO=e.dOre||0,tk=e.tambangK||null;/* a100: dOre = tambahan biaya tambang per t ore; tambangK = biaya tambang per level k */
  for(let q=0;q<N;q++){const f=m.frac[q],g=m.grade[q];const ok=g>=e.cutoff&&isFinite(f);const v1=ok?(isNaN(f)?0:f)*((isNaN(g)?0:g)*rev-e.proses-dO):0;pakai1[q]=v1>=0?1:0;val[q]=inpit[q]?0:B3*(Math.max(v1,0)-(tk?tk[q%NZ]:e.tambang));}
  return {val,pakai1};}
 function statistik(add,m,e,nb){const ton=m.B**3*e.sg;let ore=0,gm=0,n=0,nil=0;for(let q=0;q<add.length;q++){if(!add[q])continue;n++;nil+=nb.val[q];if(!nb.pakai1[q])continue;const g1=isNaN(m.grade[q])?0:m.grade[q],f=isNaN(m.frac[q])?0:m.frac[q];if(g1>=e.cutoff){const o=ton*f;ore+=o;gm+=o*g1;}}
  const tot=n*ton,limbah=tot-ore;return {tot,ore,kadar:gm/Math.max(ore,1),logam_g:gm,limbah,sr:limbah/e.sg/Math.max(ore,1),nilai:nil,n};}
 /* ---------- Pemecah (mincut.Pemecah) ---------- */
 function busur(m,keep,sumber,pola,larangTepi){const {NX,NY,NZ}=m,N=NX*NY*NZ,node=new Int32Array(N).fill(-1);let n=0;for(let q=0;q<N;q++)if(keep[q])node[q]=n++;
  const tepi=new Uint8Array(N),A=[],Bb=[];
  if(!Array.isArray(pola)){/* a100: pola per level k {P:[pola…], k:indeks pola per level} */for(let k=0;k<NZ;k++)for(const [dx,dy,dz] of pola.P[pola.k[k]])for(let i=0;i<NX;i++)for(let j=0;j<NY;j++){const q=(i*NY+j)*NZ+k;if(!(keep[q]&&sumber[q]))continue;const i2=i+dx,j2=j+dy,k2=k+dz;const dxy=i2>=0&&i2<NX&&j2>=0&&j2<NY;
   if(k2>=NZ)continue;if(!dxy){if(larangTepi)tepi[q]=1;continue;}const b=node[(i2*NY+j2)*NZ+k2];if(b>=0){A.push(node[q]);Bb.push(b);}}}else
  for(const [dx,dy,dz] of pola)for(let i=0;i<NX;i++)for(let j=0;j<NY;j++)for(let k=0;k<NZ;k++){const q=(i*NY+j)*NZ+k;if(!(keep[q]&&sumber[q]))continue;const i2=i+dx,j2=j+dy,k2=k+dz;const dxy=i2>=0&&i2<NX&&j2>=0&&j2<NY;
   if(k2>=NZ)continue;if(!dxy){if(larangTepi)tepi[q]=1;continue;}const b=node[(i2*NY+j2)*NZ+k2];if(b>=0){A.push(node[q]);Bb.push(b);}}
  return {a:Int32Array.from(A),b:Int32Array.from(Bb),tepi,node,n};}
 function pemecah(m,mk,nb,pola,larangTepi,skala){const N=mk.air.length,keep=new Uint8Array(N),src=new Uint8Array(N);for(let q=0;q<N;q++){keep[q]=mk.air[q]?0:1;src[q]=keep[q]&&!mk.inpit[q]?1:0;}
  const R=busur(m,keep,src,pola,larangTepi),n=R.n,ids=new Int32Array(n);{let k=0;for(let q=0;q<N;q++)if(keep[q])ids[k++]=q;}const lt=larangTepi?R.tepi:null;
  /* terlarang: penutup precedence (transitif) memuat blok larang tetap */const terlarang=new Uint8Array(N);
  if(lt){let bad=new Uint8Array(n);for(let v=0;v<n;v++)bad[v]=lt[ids[v]];for(;;){const baru=bad.slice();for(let e2=0;e2<R.a.length;e2++)if(bad[R.b[e2]])baru[R.a[e2]]=1;let sama=true;for(let v=0;v<n;v++)if(baru[v]!==bad[v]){sama=false;break;}if(sama)break;bad=baru;}for(let v=0;v<n;v++)if(bad[v])terlarang[ids[v]]=1;}
  const v=new Float64Array(n);let sp=0,sn=0,mx=0;for(let k=0;k<n;k++){v[k]=rHE(nb.val[ids[k]]/skala);if(v[k]>0)sp+=v[k];else sn-=v[k];mx=Math.max(mx,Math.abs(v[k]));}
  if(Math.min(sp,sn)>=INF||mx>=INF)throw new RangeError('skala');
  const P={n,keep,terlarang,layak:true,
   selesaikan(paksa,larang){const U=[],W=[],C=[],S=n,T=n+1;for(let k=0;k<n;k++){if(v[k]>0){U.push(S);W.push(k);C.push(v[k]);}else if(v[k]<0){U.push(k);W.push(T);C.push(-v[k]);}}
     for(let k=0;k<n;k++){const q=ids[k],f=mk.inpit[q]||(paksa&&paksa[q]);if(f){U.push(S);W.push(k);C.push(INF);}else if((larang&&larang[q])||(lt&&lt[q])){U.push(k);W.push(T);C.push(INF);}}
     for(let e2=0;e2<R.a.length;e2++){U.push(R.a[e2]);W.push(R.b[e2]);C.push(INF);}
     const r=maxflow(n+2,Int32Array.from(U),Int32Array.from(W),Float64Array.from(C),S,T);P.layak=r.flow>=0&&r.flow<INF;
     const out=new Uint8Array(N);for(let k=0;k<n;k++){const q=ids[k];if(r.reach[k]&&!mk.inpit[q]&&!mk.air[q])out[q]=1;}
     if(paksa)for(let q=0;q<N;q++)if(paksa[q]&&keep[q]&&!mk.inpit[q]&&!out[q]){P.layak=false;break;}return out;}};
  return P;}
 /* ---------- pencarian lantai (floor_search.cari_lantai) ---------- */
 function cariLantai(m,e,nb,pm,mk,wil,par){const {NX,NY,NZ,zc,B}=m,A2=NX*NY,N=A2*NZ,SE=par.cakram,{air,inpit,terbuka}=mk,lay=(M,k)=>{const o=new Uint8Array(A2);for(let q2=0;q2<A2;q2++)o[q2]=M[q2*NZ+k];return o;};
  let terbaik=null;const kand=[];
  for(let k=0;k<NZ;k++){if(par.prog)par.prog(k/NZ);const L=zc[k]-B/2,ter=lay(terbuka,k),ai=lay(air,k),tl=lay(pm.terlarang,k),oreL=new Uint8Array(A2);let no=0;
   for(let q2=0;q2<A2;q2++){oreL[q2]=nb.val[q2*NZ+k]>0&&wil[q2]&&!ter[q2]&&!ai[q2]?1:0;no+=oreL[q2];}if(no<par.minOre)continue;
   const cand=dil(oreL,NX,NY,SE);for(let q2=0;q2<A2;q2++)cand[q2]=cand[q2]&&wil[q2]&&!ai[q2]&&!ter[q2]&&!tl[q2]?1:0;
   const u=new Uint8Array(A2);for(let q2=0;q2<A2;q2++)u[q2]=cand[q2]||ter[q2];const op=opn(u,NX,NY,SE);for(let q2=0;q2<A2;q2++)cand[q2]=op[q2]&&cand[q2]?1:0;
   const lb=label(cand,[NX,NY]);
   for(let cc=1;cc<=lb.n;cc++){const lantai=new Uint8Array(A2);let nl=0,no2=0;for(let q2=0;q2<A2;q2++)if(lb.L[q2]===cc){lantai[q2]=1;nl++;if(oreL[q2])no2++;}if(no2<par.minOre)continue;
    const paksa=new Uint8Array(N),kerucut=new Uint8Array(N);for(let q2=0;q2<A2;q2++)if(lantai[q2])paksa[q2*NZ+k]=1;
    let cur=lantai;for(let kk=k;kk<NZ;kk++){for(let q2=0;q2<A2;q2++)if(cur[q2])kerucut[q2*NZ+kk]=1;cur=dil(cur,NX,NY,CR);}
    const larang=new Uint8Array(N);for(let q2=0;q2<A2;q2++)for(let kk=0;kk<NZ;kk++){const q=q2*NZ+kk;let x=(!(wil[q2]||inpit[q])&&!kerucut[q])||zc[kk]<L;if(kk===k&&!lantai[q2]&&!inpit[q])x=true;larang[q]=x?1:0;}
    let layak=true,add=null;
    for(let it=0;it<par.maksIter;it++){add=pm.selesaikan(paksa,larang);if(!pm.layak){layak=false;break;}
     const lb3=label(add,[NX,NY,NZ]),buruk=new Uint8Array(N),kmin=new Int32Array(lb3.n+1).fill(1e9),kenaP=new Uint8Array(lb3.n+1);
     for(let q=0;q<N;q++){const c=lb3.L[q];if(!c)continue;const kq=q%NZ;if(kq<kmin[c])kmin[c]=kq;if(paksa[q])kenaP[c]=1;}
     const opCache=new Map();let ada=false;
     for(let c=1;c<=lb3.n;c++){const kk=kmin[c];if(kenaP[c]&&kk===k)continue;let op2=opCache.get(kk);if(!op2){const reg=new Uint8Array(A2);for(let q2=0;q2<A2;q2++)reg[q2]=terbuka[q2*NZ+kk]||add[q2*NZ+kk];op2=opn(reg,NX,NY,SE);opCache.set(kk,op2);}
      for(let q2=0;q2<A2;q2++){const q=q2*NZ+kk;if(lb3.L[q]===c&&!op2[q2]){buruk[q]=1;ada=true;}}}
     if(!ada)break;for(let q=0;q<N;q++)if(buruk[q]&&!paksa[q]&&!kerucut[q])larang[q]=1;}
    if(!layak)continue;
    const st=statistik(add,m,e,nb),kd={rl:L,komp:cc,sel:nl,st,mask:par.simpanMask?add:null};kand.push(kd);
    if(st.sr<par.srMaks&&st.ore>0&&(terbaik===null||st.nilai>terbaik.st.nilai)){if(terbaik&&!par.simpanMask)terbaik.mask=null;terbaik=kd;terbaik.mask=add;}}}
  kand.sort((p,q)=>q.st.nilai-p.st.nilai);return {terbaik,kand};}
 /* ---------- jalankan (cermin run() backend) ---------- */
 function run(V,g,ec,o){const e={harga:ec.price,recovery:ec.rec,cutoff:ec.cut,proses:ec.proc,tambang:ec.mine,sg:ec.sgc,dOre:ec.dOre||0,tambangK:ec.mineK||null},m=model(V,g,ec),mk=masker(m),nb=nilai(m,e,mk.inpit);
  /* a100: o.angK = sudut per level k (geoteknik per RL) → satu pola per kelompok sudut (0,1°) */let pola;if(o.angK){const key=[],P=[],kk=new Int32Array(m.NZ);for(let k=0;k<m.NZ;k++){const a=Math.round(o.angK[k]*10)/10;let x=key.indexOf(a);if(x<0){x=key.length;key.push(a);P.push(polaLereng(a,m.B,o.level||1));}kk[k]=x;}pola={P,k:kk};}else pola=polaLereng(o.ang,m.B,o.level||1);
  const pem=nb2=>{let sk=10;for(;;){try{return {pm:pemecah(m,mk,nb2,pola,true,sk),sk};}catch(x){if(!(x instanceof RangeError)||sk>1e9)throw x;sk*=10;}}};
  const rfs=(o.rf||[]).slice().sort((a,b)=>a-b),nP=1+rfs.filter(r=>Math.abs(r-1)>1e-9).length,prog=o.prog||null;let pas=0;const pr=t=>prog?f=>prog((pas+f)/nP,t):null;
  const P0=pem(nb),pm=P0.pm,skala=P0.sk;
  const {NX,NY,NZ}=m,wil=new Uint8Array(NX*NY);for(let i=0;i<NX;i++)for(let j=0;j<NY;j++)wil[i*NY+j]=g.wil[j*NX+i];
  const R=cariLantai(m,e,nb,pm,mk,wil,{cakram:cakramLantai(o.W,m.B),srMaks:o.sr,minOre:2,maksIter:10,simpanMask:true,prog:pr('harga dasar')});pas++;
  const flat=M=>{const c=[];for(let k=0;k<NZ;k++)for(let j=0;j<NY;j++)for(let i=0;i<NX;i++)if(M[(i*NY+j)*NZ+k])c.push((k*NY+j)*NX+i);return Int32Array.from(c);};
  const top=(o.top||10),T=R.kand.slice(0,top),out=T.map(kd=>({rl:kd.rl,komp:kd.komp,sel:kd.sel,ton:kd.st.tot,ore:kd.st.ore,g:kd.st.kadar,wv:kd.st.limbah/e.sg,sr:kd.st.sr,val:kd.st.nilai,cells:flat(kd.mask)}));
  /* a100: shell bersarang — lantai terbaik (SR < batas) pada harga × RF, digabung kumulatif (RF naik) → selalu bersarang; statistik pada harga dasar */
  const shell=[];let uni=null;
  for(const rf of rfs){let ter;if(Math.abs(rf-1)<1e-9)ter=R.terbaik;else{const e2=Object.assign({},e,{harga:e.harga*rf}),nb2=nilai(m,e2,mk.inpit);ter=cariLantai(m,e2,nb2,pem(nb2).pm,mk,wil,{cakram:cakramLantai(o.W,m.B),srMaks:o.sr,minOre:2,maksIter:10,simpanMask:false,prog:pr('RF '+rf.toFixed(2))}).terbaik;pas++;}
   if(!ter||!ter.mask){shell.push({rf,kosong:true});continue;}if(!uni)uni=ter.mask.slice();else for(let q=0;q<uni.length;q++)if(ter.mask[q])uni[q]=1;
   const st=statistik(uni,m,e,nb);let kb=NZ;for(let q=0;q<uni.length;q++)if(uni[q]&&q%NZ<kb)kb=q%NZ;
   shell.push({rf,rl:m.zc[kb]-m.B/2,komp:0,sel:ter.sel,ton:st.tot,ore:st.ore,g:st.kadar,wv:st.limbah/e.sg,sr:st.sr,val:st.nilai,cells:flat(uni)});}
  if(prog)prog(1,'selesai');
  return {kand:out,best:R.terbaik?T.indexOf(R.terbaik):-1,nKand:R.kand.length,nodes:pm.n,skala,shell};}
 return {agg,wadah,isi,tutup,polaLereng,cakramLantai,label,maxflow,rHE,model,masker,nilai,statistik,pemecah,cariLantai,run};}const PSC=PSCF();
if(typeof module!=='undefined')module.exports=PSC;
