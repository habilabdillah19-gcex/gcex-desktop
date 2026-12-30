/* ================= Blok INDUK octree dipecah ke sub-blok minimum (Reporting BM & ringkasan per RL) =================
   Umpan balik Mine Design Accuracy (15 Des 2026; acuan Pit Studio 0.1.39 gtSubMin / gtSubN): block model Surpac octree
   menyimpan blok induk besar (mis. 48 x 48 x 24 m) di area seragam. Menguji PUSAT blok induk langsung terhadap RL, poligon,
   permukaan, DTM, atau bench membuat blok yang terpotong dihitung utuh atau hilang utuh (Plan September 41.668 vs
   +-96.850 bcm). Seperti Surpac, blok dipecah ke ukuran sub-blok MINIMUM dan tiap sub-blok dinilai dari pusatnya; bagian
   volume = jumlah sub-blok yang lolos / jumlah sub-blok. Blok yang sudah berukuran minimum tetap satu titik (pusatnya).

   P08 (docs/BATAS_PERMUKAAN_SUBBLOK.md butir 4a, 4b, 4d):
   - ukuran minimum TIDAK lagi diambil dari blok yang kebetulan termuat. Urutannya: isian pemakai -> header .mdl (akar / 2^L)
     -> blok terkecil di seluruh berkas (dicatat pembaca sebelum filter: m.mdl.fL) -> blok terkecil termuat + peringatan.
     Bila header lebih halus daripada blok terkecil di berkas, keduanya ditulis di hasil sampai pemakai memilih;
   - nilai permukaan disimpan per koordinat XY yang sebenarnya, bukan per 0,5 m;
   - blok induk dihitung per KOLOM: permukaan dibaca sekali per kolom, jumlah pusat Z yang lolos dihitung dari selangnya.
     Tidak ada lagi batas 65.536 sub-blok.
   Padanan: backend/gcex_backend/laporan.py dan mdl_io.bench_summary (Python), blockmodel-rs/bm-core/src/reporting.rs (Rust). */
function rpSubF(v){return String(+(+v).toFixed(4)).replace('.',',');}
function rpSubD(a){return a.map(rpSubF).join('\u00d7')+' m';}
/* tingkat octree L di header .mdl: tiga int32 (1, tingkat blok pengguna, L) sesudah nama model; 0 = tidak ada / tidak dikenali */
function rpSubL(M){return M&&window.mdlTingkat?mdlTingkat(M.hraw,M.nmB):0;}/* web-src/mdlattr.js */
/* semua calon ukuran minimum + yang dipakai: {x,y,z, src, hdr, file, muat, beda, awas} */
function rpSubInfo(m,U){var a=Infinity,b=Infinity,c=Infinity;for(var q=0;q<m.n;q++){var u=m.sx[q],v=m.sy[q],w=m.sz[q];if(u>0&&u<a)a=u;if(v>0&&v<b)b=v;if(w>0&&w<c)c=w;}
  var M=m.mdl||{},RT=M.root,t=function(L){return [RT[0]*Math.pow(2,-L),RT[1]*Math.pow(2,-L),RT[2]*Math.pow(2,-L)];},R={muat:[a,b,c],hdr:null,file:null,beda:false,awas:''};
  var hal=function(s){return !(a<s[0]*(1-1e-6)||b<s[1]*(1-1e-6)||c<s[2]*(1-1e-6));};/* tidak ada blok termuat yang lebih kecil dari s */
  if(RT){var L=rpSubL(M);if(M.fL>0&&hal(t(M.fL)))R.file=t(M.fL);if(L&&!(M.fL>L)&&hal(t(L)))R.hdr=t(L);}
  else R.file=R.muat;/* bukan .mdl (CSV / buatan aplikasi): seluruh blok ada di memori */
  R.beda=!!(RT&&R.hdr&&R.file&&R.hdr[0]<R.file[0]*(1-1e-6));
  var md=U&&U.subMode||'',I=U&&U.subMin,s,k;
  if(md==='isi'&&I&&I.length===3&&I.every(function(x){return +x>0;})){s=I.map(Number);k='isi';}
  else if(md==='berkas'&&R.file){s=R.file;k='file';}
  else if(R.hdr){s=R.hdr;k='hdr';}
  else if(R.file){s=R.file;k='file';}
  else{s=R.muat;k='muat';}
  R.x=s[0];R.y=s[1];R.z=s[2];R.k=k;R.src={isi:'isian pemakai',hdr:'header .mdl',file:RT?'blok terkecil di berkas .mdl':'blok terkecil di model',muat:'blok terkecil yang termuat'}[k];
  if(k==='muat')R.awas='PERHATIAN: ukuran sub-blok minimum berkas tidak diketahui, dipakai blok terkecil yang termuat; import ulang .mdl atau isi ukurannya di Block Model \u203a Sub-blok minimum';
  else if(R.beda&&md!=='header'&&md!=='berkas'&&k==='hdr')R.awas='PERHATIAN: sub-blok minimum menurut header '+rpSubD(R.hdr)+', blok terkecil di berkas '+rpSubD(R.file)+'; pilih salah satu di Block Model \u203a Sub-blok minimum';
  return R;}
function rpSubMin(m){return rpSubInfo(m,window.BX&&BX.m===m?BX.ui:null);}
/* keterangan untuk hasil & CSV */
function rpSubTeks(S,nPar){if(!S)return '';return (nPar?Number(nPar).toLocaleString('id-ID')+' blok induk dipecah ke sub-blok minimum ':'sub-blok minimum ')+rpSubD([S.x,S.y,S.z])+' ('+S.src+')'+(S.awas?' \u00b7 '+S.awas:'');}
/* jumlah sub-blok per sumbu [nx, ny, nz] */
function rpSubN(S,sx,sy,sz){var f=function(s,mn){var k=Math.round(s/mn);return isFinite(k)&&k>1?k:1;};return [f(sx,S.x),f(sy,S.y),f(sz,S.z)];}
/* ukuran yang jelas salah isi ditolak dengan pesan, bukan membuat aplikasi menggantung */
function rpSubCek(N,sx,sy,sz){if(N[0]*N[1]>16777216)throw new Error('Sub-blok minimum terlalu kecil: satu blok '+rpSubD([sx,sy,sz])+' menjadi '+(N[0]*N[1]).toLocaleString('id-ID')+' kolom. Perbesar di Block Model \u203a Sub-blok minimum.');}
/* nilai permukaan per kolom XY, disimpan per koordinat sebenarnya. tz / pz(x,y lokal) = Z atap / lantai atau null;
   SX[j].fn(xw,yw dunia) = [z min, z maks] atau null, side 'above' | 'below'. pz hanya berlaku bersama tz.
   hasil kolom: {t, p, s:[...], ok (tidak ada yang di luar jangkauan), hi, lo (inklusif), hx, lx (tidak inklusif)} */
function rpKolom(tz,pz,SX){var M=new Map(),n=0;return function(x,y,xw,yw){var G=M.get(x),c;if(G){c=G.get(y);if(c)return c;}else M.set(x,G=new Map());
  if(++n>2000000){M.clear();n=1;M.set(x,G=new Map());}
  c={t:0,p:0,s:[],ok:true,hi:Infinity,lo:-Infinity,hx:Infinity,lx:-Infinity};G.set(y,c);
  if(tz){var t=tz(x,y);c.t=t==null?null:t;if(t==null)c.ok=false;else c.hi=t;if(pz){var p=pz(x,y);c.p=p==null?null:p;if(p==null)c.ok=false;else c.lo=p;}}
  for(var j=0;j<SX.length;j++){var r=SX[j].fn(xw,yw);c.s.push(r||null);if(!r){c.ok=false;break;}if(SX[j].side==='above'){if(r[0]>c.lx)c.lx=r[0];}else if(r[1]<c.hx)c.hx=r[1];}
  return c;};}
/* satu titik terhadap kolomnya: '' = lolos, 'ext' = di luar jangkauan, 'surf' = di luar batas (urutan: atap, lantai, DTM tambahan) */
function rpKolomUji(c,z,tz,pz,SX){
  if(tz){if(c.t===null)return 'ext';if(z>c.t)return 'surf';if(pz){if(c.p===null)return 'ext';if(z<c.p)return 'surf';}}
  for(var j=0;j<SX.length;j++){var r=c.s[j];if(!r)return 'ext';if(SX[j].side==='above'?z<=r[0]:z>=r[1])return 'surf';}
  return '';}
/* selang indeks pusat sub-blok [a, b] yang lolos kolom c. zc = Z pusat tiap lapis (naik), z0/dz = pusat pertama & jaraknya */
var RPSEL=[0,-1];
function rpSelang(c,zc,z0,dz,a,b){if(c.hi<Infinity||c.hx<Infinity){var h=Math.floor((Math.min(c.hi,c.hx)-z0)/dz)+1;if(h<b)b=h;while(b>=a&&(zc[b]>c.hi||zc[b]>=c.hx))b--;}
  if(b>=a&&(c.lo>-Infinity||c.lx>-Infinity)){var l=Math.floor((Math.max(c.lo,c.lx)-z0)/dz)-1;if(l>a)a=l;while(a<=b&&(zc[a]<c.lo||zc[a]<=c.lx))a++;}
  RPSEL[0]=a;RPSEL[1]=b;}
/* Blok induk dipecah nx x ny x nz. Q: {ox, oy, z0, z1, poly(xl,yl,xw,yw) -> lolos?, kol, SF, dom(i,xl,yl,z) -> lolos?, key(z) | null}.
   Hasil {ks: grup menurut urutan pertama kali lolos, acc: jumlah sub-blok lolos (atau jumlah proporsi) per grup, sf: ada yang sebagian}. */
var RPLV={z:[],d:[],g:[]};
function rpSubBlok(m,i,N,Q){var nx=N[0],ny=N[1],nz=N[2],bx=m.sx[i],by=m.sy[i],bz=m.sz[i],dx=bx/nx,dy=by/ny,dz=bz/nz,X0=m.x[i]-bx/2+dx/2,Y0=m.y[i]-by/2+dy/2,Z0=m.z[i]-bz/2+dz/2,
    zc=RPLV.z,D=RPLV.d,g=RPLV.g,c,lo=0,hi=nz-1,ks=[],gk=[],R={ks:ks,acc:[],sf:false},kali=1;
  rpSubCek(N,bx,by,bz);
  for(c=0;c<nz;c++)zc[c]=nz>1?Z0+c*dz:m.z[i];
  if(Q.z0===Q.z0)while(lo<=hi&&zc[lo]<Q.z0)lo++;if(Q.z1===Q.z1)while(hi>=lo&&zc[hi]>Q.z1)hi--;
  if(lo>hi)return R;
  /* grup tiap lapis: hanya bergantung Z */
  for(c=lo;c<=hi;c++){var k=Q.key?Q.key(zc[c]):'';if(!gk.length||gk[gk.length-1]!==k){gk.push(k);}g[c]=gk.length-1;}
  var ng=gk.length,urut=[],ada=[],jm=[];for(c=0;c<ng;c++){ada[c]=false;jm[c]=0;}
  if(!Q.poly&&!Q.kol&&!Q.dom&&!Q.SF){kali=nx*ny;nx=1;ny=1;}/* hanya batas Z / bench: semua kolom sama */
  for(c=lo;c<=hi+1;c++)D[c]=0;
  var sel=!Q.SF&&!Q.dom;
  for(var a=0;a<nx;a++){var xw=N[0]>1?X0+a*dx:m.x[i],xl=xw-Q.ox;for(var b=0;b<ny;b++){var yw=N[1]>1?Y0+b*dy:m.y[i],yl=yw-Q.oy,p=lo,q=hi;
    if(Q.poly&&!Q.poly(xl,yl,xw,yw))continue;
    if(Q.kol){var K=Q.kol(xl,yl,xw,yw);if(!K.ok)continue;rpSelang(K,zc,Z0,dz,p,q);p=RPSEL[0];q=RPSEL[1];if(p>q)continue;}
    if(sel){D[p]+=1;D[q+1]-=1;for(c=g[p];c<=g[q];c++)if(!ada[c]){ada[c]=true;urut.push(c);}continue;}
    var W=Q.SF?Q.SF.kolom(xl,yl,dx,dy):null;
    for(c=p;c<=q;c++){var f=1;if(W){f=Q.SF.nilai(W,zc[c],dz).f;if(!(f>0))continue;}if(Q.dom&&!Q.dom(i,xl,yl,zc[c]))continue;
      if(f<1)R.sf=true;if(!ada[g[c]]){ada[g[c]]=true;urut.push(g[c]);}jm[g[c]]+=f;}}}
  if(sel){var s=0;for(c=lo;c<=hi;c++){s+=D[c];jm[g[c]]+=s*kali;}}
  for(c=0;c<urut.length;c++){ks.push(gk[urut[c]]);R.acc.push(jm[urut[c]]);}
  return R;}

/* ---------- pilihan di panel Block Model (dipakai kedua aplikasi; tersimpan bersama proyek lewat BX.ui) ---------- */
function bxSubSet(k,v){var U=BX.ui;if(!U||!BX.m)return;if(k==='mode'){U.subMode=v;if(v==='isi'&&!(U.subMin&&U.subMin.length===3)){var S=rpSubInfo(BX.m,null);U.subMin=[S.x,S.y,S.z];}}
  else{var x=parseFloat(String(v).replace(',','.'));if(x>0)U.subMin[k]=x;}
  bxPanel();if(window.SA&&SA.dirty)SA.dirty();}
(function(){var _p=window.bxPanel;if(!_p)return;bxPanel=function(){var r=_p.apply(this,arguments);try{var b=$('bxBody'),st=$('bxStat');if(!b||!st||!BX.m||!BX.ui||$('bxSub'))return r;
  var U=BX.ui,S=rpSubInfo(BX.m,U),md=U.subMode||'',opt=function(v,t){return '<option value="'+v+'"'+(md===v?' selected':'')+'>'+t+'</option>';},A=rpSubInfo(BX.m,null),d=document.createElement('div');d.id='bxSub';
  d.innerHTML='<div class=f style="margin-top:6px"><label>Sub-blok minimum</label><select onchange="bxSubSet(\'mode\',this.value)">'+opt('','Otomatis: '+rpSubD([A.x,A.y,A.z])+' ('+A.src+')')+
    (S.hdr?opt('header','Header .mdl: '+rpSubD(S.hdr)):'')+(S.file?opt('berkas',(BX.m.mdl&&BX.m.mdl.root?'Blok terkecil di berkas: ':'Blok terkecil di model: ')+rpSubD(S.file)):'')+opt('isi','Isi sendiri')+'</select></div>'+
    (md==='isi'?'<div class="g3 f">'+['X','Y','Z'].map(function(t,k){return '<div><label>'+t+' (m)</label><input type=number min=0 step=any value="'+(U.subMin?U.subMin[k]:'')+'" onchange="bxSubSet('+k+',this.value)"></div>';}).join('')+'</div>':'')+
    '<div class=hint>Reporting BM dan Ringkasan per RL memecah blok induk ke ukuran ini di batas permukaan, poligon, RL, dan bench, seperti Surpac.</div>'+(S.awas?'<div class=warn>&#9888; '+S.awas.replace(/&/g,'&amp;').replace(/</g,'&lt;')+'</div>':'');
  st.parentNode.insertBefore(d,st);}catch(e){console.error(e);}return r;};})();
