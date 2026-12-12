/* ================= Optimasi pit shell — mesin (tanpa DOM; diuji juga di Node) — pemilik 12 Des 2026 =================
 Logika kajian pushback Z4 (skill pit-shell-optimasi):
  1. voxel B×B×H; status: 0 = terbuka (udara / di dalam pit eksisting → sudah tergali, nilai 0), 1 = calon, 2 = dilarang (di luar poligon)
  2. nilai voxel = RF × pendapatan − biaya (pendapatan & biaya dihitung sekali dari block model)
  3. precedence lereng keseluruhan: voxel mensyaratkan voxel di atasnya dalam cakram jari-jari H / (B·tan sudut) sel
  4. max-closure = min-cut (Dinic); himpunan tergali = simpul yang terjangkau dari source di graf residual
  5. lebar lantai minimum: dari atas ke bawah, tiap level = opening(tergali ∪ terbuka, cakram) ∩ tergali, dan syarat lereng tetap dipenuhi
 Shell = batas ekonomi, BUKAN desain (tanpa bench/berm/jalan). */
const PSC=(()=>{
 function prec(B,H,ang){const t=Math.tan(Math.max(10,Math.min(80,ang))*Math.PI/180),rr=H/(B*t),L=[];
  const disk=(dk,r)=>{const R=Math.floor(r+1e-9);for(let di=-R;di<=R;di++)for(let dj=-R;dj<=R;dj++)if(di*di+dj*dj<=r*r+1e-6)L.push([dk,di,dj]);};
  if(rr>=1)disk(1,rr);else{const m=Math.ceil(1/rr-1e-9);L.push([1,0,0]);disk(m,m*rr);}return L;}
 /* cakram lantai: n = lebar/B sel; 5 sel = 5×5 tanpa sudut (pola Z4) */
 function floorDisk(W,B){const n=Math.max(1,Math.round(W/B)),h=Math.floor((n-1)/2),L=[];if(n<=1)return [[0,0]];const r2=n>=4?h*h+1:h*h*2;for(let i=-h;i<=h;i++)for(let j=-h;j<=h;j++)if(i*i+j*j<=r2)L.push([i,j]);return L;}
 /* max-closure: w[v] nilai simpul, arc v→u = v mensyaratkan u. Kembali Uint8 (1 = tergali). */
 function closure(n,w,av,au){const m=av.length,S=n,T=n+1,NN=n+2;let np=0;for(let v=0;v<n;v++)if(w[v]!==0)np++;const E=2*(m+np),to=new Int32Array(E),cap=new Float64Array(E),deg=new Int32Array(NN+1);
  for(let e=0;e<m;e++){deg[av[e]+1]++;deg[au[e]+1]++;}for(let v=0;v<n;v++)if(w[v]>0){deg[S+1]++;deg[v+1]++;}else if(w[v]<0){deg[v+1]++;deg[T+1]++;}
  for(let i=0;i<NN;i++)deg[i+1]+=deg[i];const pos=deg.slice(0,NN),rev=new Int32Array(E),INF=1e30;
  const add=(a,b,c)=>{const i=pos[a]++,j=pos[b]++;to[i]=b;cap[i]=c;to[j]=a;cap[j]=0;rev[i]=j;rev[j]=i;};
  for(let e=0;e<m;e++)add(av[e],au[e],INF);for(let v=0;v<n;v++)if(w[v]>0)add(S,v,w[v]);else if(w[v]<0)add(v,T,-w[v]);
  const lv=new Int32Array(NN),it=new Int32Array(NN),q=new Int32Array(NN),stk=new Int32Array(NN),se=new Int32Array(NN),EPS=1e-9;
  const bfs=()=>{lv.fill(-1);let h=0,t=0;q[t++]=S;lv[S]=0;while(h<t){const v=q[h++];for(let i=deg[v];i<deg[v+1];i++)if(cap[i]>EPS&&lv[to[i]]<0){lv[to[i]]=lv[v]+1;q[t++]=to[i];}}return lv[T]>=0;};
  while(bfs()){for(let i=0;i<NN;i++)it[i]=deg[i];
   /* DFS iteratif dengan penunjuk busur; tiap jalur augmentasi didorong sebesar busur terkecil */
   for(;;){let sp=0,v=S,found=false;while(true){if(v===T){found=true;break;}let adv=false;for(;it[v]<deg[v+1];it[v]++){const i=it[v],u=to[i];if(cap[i]>EPS&&lv[u]===lv[v]+1){se[sp]=i;stk[sp++]=v;v=u;adv=true;break;}}
     if(!adv){if(v===S)break;lv[v]=-1;sp--;v=stk[sp];it[v]++;}}
    if(!found)break;let f=INF;for(let k=0;k<sp;k++)f=Math.min(f,cap[se[k]]);for(let k=0;k<sp;k++){cap[se[k]]-=f;cap[rev[se[k]]]+=f;}}}
  const out=new Uint8Array(n),vis=new Uint8Array(NN);let h=0,t=0;q[t++]=S;vis[S]=1;while(h<t){const v=q[h++];for(let i=deg[v];i<deg[v+1];i++)if(cap[i]>EPS&&!vis[to[i]]){vis[to[i]]=1;q[t++]=to[i];}}
  for(let v=0;v<n;v++)out[v]=vis[v];return out;}
 /* V: {nx,ny,nz, st:Uint8 [k][j][i], prec}. Status 2 menular ke bawah lewat syarat lereng. */
 function prep(V){const {nx,ny,nz,st,prec:P}=V,id=k=>k,N=nx*ny*nz,s=st.slice();
  for(let k=nz-1;k>=0;k--)for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=(k*ny+j)*nx+i;if(s[c]!==1)continue;for(const [dk,di,dj] of P){const kk=k+dk,ii=i+di,jj=j+dj;if(kk>=nz)continue;if(ii<0||jj<0||ii>=nx||jj>=ny){s[c]=2;break;}if(s[(kk*ny+jj)*nx+ii]===2){s[c]=2;break;}}}
  const node=new Int32Array(N).fill(-1),cells=[];for(let c=0;c<N;c++)if(s[c]===1){node[c]=cells.length;cells.push(c);}
  const av=[],au=[];for(const c of cells){const i=c%nx,j=((c-i)/nx)%ny,k=(c-i-j*nx)/(nx*ny);for(const [dk,di,dj] of P){const kk=k+dk;if(kk>=nz)continue;const u=node[(kk*ny+j+dj)*nx+i+di];if(u>=0){av.push(node[c]);au.push(u);}}}
  return {s,node,cells:Int32Array.from(cells),av:Int32Array.from(av),au:Int32Array.from(au)};}
 /* bobot dibulatkan ke bilangan bulat (q = pangkat dua) — aturan yang sama dengan backend (scipy butuh int32), sehingga
   himpunan tergali identik: simpul terjangkau dari source = closure maksimum terkecil, unik untuk bobot yang sama */
 function quant(val,cells){let sa=0;for(let v=0;v<cells.length;v++)sa+=Math.abs(val[cells[v]]);let q=1;while(sa/q>1e9)q*=2;return q;}
 function solve(V,G,val){const n=G.cells.length,w=new Float64Array(n),q=quant(val,G.cells);for(let v=0;v<n;v++)w[v]=Math.floor(val[G.cells[v]]/q+0.5);const x=closure(n,w,G.av,G.au),M=new Uint8Array(V.nx*V.ny*V.nz);for(let v=0;v<n;v++)if(x[v])M[G.cells[v]]=1;return M;}
 /* filter lebar lantai; M = tergali (1), st 0 = terbuka */
 function floorFilter(V,M,D){const {nx,ny,nz,st,prec:P}=V,R=M.slice(),A=nx*ny,a=new Uint8Array(A),e=new Uint8Array(A),d=new Uint8Array(A);
  for(let k=nz-1;k>=0;k--){const o=k*A;for(let c=0;c<A;c++){let ok=R[o+c]===1;if(ok){const i=c%nx,j=(c-i)/nx;for(const [dk,di,dj] of P){const kk=k+dk;if(kk>=nz)continue;const ii=i+di,jj=j+dj;if(ii<0||jj<0||ii>=nx||jj>=ny){ok=false;break;}const u=(kk*ny+jj)*nx+ii;if(!(st[u]===0||R[u]===1)){ok=false;break;}}}R[o+c]=ok?1:0;a[c]=ok||st[o+c]===0?1:0;}
   for(let c=0;c<A;c++){const i=c%nx,j=(c-i)/nx;let ok=1;for(const [di,dj] of D){const ii=i+di,jj=j+dj;if(ii<0||jj<0||ii>=nx||jj>=ny||!a[jj*nx+ii]){ok=0;break;}}e[c]=ok;}
   d.fill(0);for(let c=0;c<A;c++)if(e[c]){const i=c%nx,j=(c-i)/nx;for(const [di,dj] of D){const ii=i+di,jj=j+dj;if(ii>=0&&jj>=0&&ii<nx&&jj<ny)d[jj*nx+ii]=1;}}
   for(let c=0;c<A;c++)if(R[o+c]&&!d[c])R[o+c]=0;}
  return R;}
 /* statistik: ton, ore, logam, volume waste, nilai pada RF 1 */
 function stats(V,M){let ton=0,ore=0,met=0,wv=0,val=0,n=0;for(let c=0;c<M.length;c++)if(M[c]){n++;ton+=V.ton[c];ore+=V.ore[c];met+=V.met[c];wv+=V.wv[c];val+=V.rev[c]-V.cost[c];}return {n,ton,ore,g:ore>0?met/ore:0,met,wv,sr:ore>0?wv/ore:Infinity,val};}
 function run(V,o){const G=prep(V),D=floorDisk(o.W,V.B),out=[];for(const rf of o.rf){const val=new Float64Array(V.rev.length);for(let c=0;c<val.length;c++)val[c]=rf*V.rev[c]-V.cost[c];const M0=solve(V,G,val),M=floorFilter(V,M0,D),s=stats(V,M);s.rf=rf;s.raw=stats(V,M0).n;s.M=M;out.push(s);}return {shells:out,nodes:G.cells.length,arcs:G.av.length};}
 /* blok → voxel menurut titik tengah (cermin aggregate() di backend/gcex_backend/pitshell.py). g: {x0,y0,zb,nx,ny,nz,B,H,topo,st};
    b: {n,x,y,z,vol,sg,gr}; e: {cut,rec,price,proc,mine,sgc} */
 function agg(g,b,e){const {nx,ny,nz,B,H}=g,N=nx*ny*nz,ton=new Float64Array(N),ore=new Float64Array(N),met=new Float64Array(N),wv=new Float64Array(N),bv=new Float64Array(N);
  for(let q=0;q<b.n;q++){const x=b.x[q],y=b.y[q],z=b.z[q],i=Math.floor((x-g.x0)/B),j=Math.floor((y-g.y0)/B),k=Math.floor((z-g.zb)/H);if(i<0||j<0||k<0||i>=nx||j>=ny||k>=nz)continue;if(z>g.topo[j*nx+i])continue;
   const c=(k*ny+j)*nx+i,v=b.vol[q];let sg=b.sg?b.sg[q]:NaN;if(!(isFinite(sg)&&sg>0))sg=e.sgc;const t=v*sg,gr=b.gr[q],isO=isFinite(gr)&&gr>=e.cut;
   ton[c]+=t;if(isO){ore[c]+=t;met[c]+=t*gr;}else wv[c]+=v;bv[c]+=v;}
  const rev=new Float64Array(N),cost=new Float64Array(N),rv=e.rec*e.price/31.1035,VV=B*B*H;
  for(let c=0;c<N;c++){let em=Math.max(0,VV-bv[c]);if(g.st[c]===0)em=0;ton[c]+=em*e.sgc;wv[c]+=em;rev[c]=met[c]*rv;cost[c]=ore[c]*e.proc+ton[c]*e.mine;}
  return {nx,ny,nz,B,H,st:g.st,ton,ore,met,wv,rev,cost};}
 return {agg,prec,floorDisk,closure,prep,quant,solve,floorFilter,stats,run};})();
if(typeof module!=='undefined')module.exports=PSC;
