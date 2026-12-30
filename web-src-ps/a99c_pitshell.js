/* ================= Edit Otomatis → 7. Optimasi pit shell (pendalaman + pushback) — pemilik 12 Des 2026 =================
 Data: pit eksisting (ED), topografi aktif, block model (GT: berkas, atribut kadar, atribut SG). Poligon area = wilayah lantai pushback.
 Optimasi = paket tools/pitshell (logika kajian pushback Z4 / opt3): pola lereng multi-level, larang tepi, pencarian lantai per level &
 per komponen (lebar lantai = opening cakram), kandidat terbaik = nilai terbesar dengan SR < batas. Mesin = port JS PSC (a99b),
 hasil identik dengan paket Python (diuji). Lereng shell boleh keluar poligon (kerucut lantai).
 Shell → desain: lantai yang turun → Perdalam; dinding yang mundur → Push Back (jarak dipilih menurut nilai desain). */
const PSH={poly:null,res:null,sel:-1,blk:null,last:null};
function pshP(){const v=id=>parseFloat($(id).value);const p={price:v('pshhg'),rec:v('pshrc')/100,cut:v('pshco'),proc:v('pshpr'),mine:v('pshmn'),sgc:v('pshsg'),ang:v('pshang'),W:v('pshw'),sr:v('pshsr'),B:v('pshb'),D:v('pshd'),level:Math.round(v('pshlv')),md:$('pshmd').value==='ulang'?'ulang':'push',mo:v('pshmo')||0,mz:v('pshmz')||0,mr:v('pshmr'),as:$('pshas').value==='geo'?'geo':'manual',rfOn:$('pshrf').checked,rf0:v('pshrf0'),rf1:v('pshrf1'),rfs:v('pshrfs')};p.H=p.B;
 for(const [k,lo] of [['price',0.01],['rec',0.01],['sgc',0.1],['ang',10],['B',1],['W',0],['D',0],['level',1]])if(!(p[k]>=lo))throw new Error('Isian tidak sah: '+k+'.');if(!(p.ang<=80))throw new Error('Sudut lereng 10–80°.');if(p.level>6)throw new Error('Level pola lereng 1–6.');
 for(const k of ['cut','proc','mine','sr','mo','mz'])if(!isFinite(p[k])||p[k]<0)throw new Error('Isian tidak sah: '+k+'.');pshPRf(p);return p;}
function pshFloorZ(){const f=edFloor();if(f)return f.z;let z=1e9;for(const q of ED.base.S)if(q.flat)z=Math.min(z,q.z);return z<1e8?z:NaN;}
/* tepi bagian pit final yang dipangkas (kaji ulang), merah, per level */
function pshGarisPangkas(R,s){const g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny,D=R.pd.M,M=new Uint8Array(A*nz);for(let q=0;q<D.length;q++)M[q]=D[q];if(s&&s.cells)for(const c of s.cells)M[c]=0;const P=[];
 for(let k=0;k<nz;k++){const z=g.zb+k*H+0.3,o=k*A;for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){if(!M[o+j*nx+i])continue;const x=g.x0+i*B,y=g.y0+j*B;
  if(i===0||!M[o+j*nx+i-1])P.push([x,y,z],[x,y+B,z]);if(i===nx-1||!M[o+j*nx+i+1])P.push([x+B,y,z],[x+B,y+B,z]);if(j===0||!M[o+(j-1)*nx+i])P.push([x,y,z],[x+B,y,z]);if(j===ny-1||!M[o+(j+1)*nx+i])P.push([x,y+B,z],[x+B,y+B,z]);}}
 if(!P.length)return;const pos=new Float32Array(P.length*3);P.forEach((p,i)=>{const v=V(p[0],p[1],p[2]);pos[i*3]=v.x;pos[i*3+1]=v.y;pos[i*3+2]=v.z;});
 const geo=new THREE.BufferGeometry();geo.setAttribute('position',new THREE.BufferAttribute(pos,3));G.psh.add(Object.assign(new THREE.LineSegments(geo,new THREE.LineBasicMaterial({color:'#c92a2a',depthTest:false})),{renderOrder:8,name:'pangkas'}));}
function pshDraw(){if(!G.psh){G.psh=new THREE.Group();W.add(G.psh);}clr(G.psh);const z0=ED?pshFloorZ():(PSH.res?PSH.res.g.zf:NaN);
 if(PSH.poly)for(const r of PSH.poly)G.psh.add(Object.assign(lineObj(frC(r,(isFinite(z0)?z0:0)+0.4),'#7048e8',true,{depthTest:false}),{renderOrder:9}));
 const R=PSH.res,s=R&&PSH.sel>=0?R.kand[PSH.sel]:null;if(R&&R.pd&&R.vox)pshGarisPangkas(R,s);if(PSH.desBaru&&PSH.desBaru.S)for(const q of PSH.desBaru.S)if(q.pts&&q.pts.length>1)G.psh.add(Object.assign(lineObj(q.pts,'#2b8a3e',false,{depthTest:false}),{renderOrder:9,name:'desbaru'}));if(!s||!s.cells)return;const g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny,M=new Uint8Array(A*nz);for(const c of s.cells)M[c]=1;const P=[];
 /* tepi sel tergali per level (garis bertangga di RL dasar voxel) */
 for(let k=0;k<nz;k++){const z=g.zb+k*H+0.2,o=k*A;for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){if(!M[o+j*nx+i])continue;const x=g.x0+i*B,y=g.y0+j*B;
  if(i===0||!M[o+j*nx+i-1])P.push([x,y,z],[x,y+B,z]);if(i===nx-1||!M[o+j*nx+i+1])P.push([x+B,y,z],[x+B,y+B,z]);if(j===0||!M[o+(j-1)*nx+i])P.push([x,y,z],[x+B,y,z]);if(j===ny-1||!M[o+(j+1)*nx+i])P.push([x,y+B,z],[x+B,y+B,z]);}}
 if(!P.length)return;const pos=new Float32Array(P.length*3);P.forEach((p,i)=>{const v=V(p[0],p[1],p[2]);pos[i*3]=v.x;pos[i*3+1]=v.y;pos[i*3+2]=v.z;});
 const geo=new THREE.BufferGeometry();geo.setAttribute('position',new THREE.BufferAttribute(pos,3));G.psh.add(Object.assign(new THREE.LineSegments(geo,new THREE.LineBasicMaterial({color:'#111111',depthTest:false})/* 14 Des 2026: hitam tegas (dulu ungu transparan, bentrok dengan viridis) */),{renderOrder:8}));}
function pshPolyInfo(){let A=0;if(PSH.poly)for(const r of PSH.poly)A+=Math.abs(cArea(r));$('pshpi').innerHTML=PSH.poly?'Poligon area: '+PSH.poly.length+' bagian · '+nf(A)+' m²':'';}
$('pshpg').onclick=()=>{if(!ED){alert('Impor pit atau pakai hasil Desain baru dulu.');return;}const zf=pshFloorZ();
 digStart('poly',ring=>{const P=cClean(ClipperLib.Clipper.SimplifyPolygons([toC(ring)],ClipperLib.PolyFillType.pftNonZero));PSH.poly=PSH.poly&&PSH.poly.length?cUnion(PSH.poly,P):P;pshPolyInfo();pshDraw();});
 if(DG&&isFinite(zf))DG.zp=zf;$('pshpi').innerHTML='<b>Gambar poligon area</b> yang boleh diperluas (pushback / pendalaman) — klik titik, Enter = selesai.';};
$('pshpc').onclick=()=>{PSH.poly=null;PSH.res=null;PSH.sel=-1;$('pshres').innerHTML='';$('pshdr').innerHTML='';$('pshds').disabled=true;$('e7st').textContent='';pshPolyInfo();pshDraw();};
/* grid voxel kubus B: kotak poligon + penyangga lereng (kerucut lantai boleh keluar poligon); per kolom topografi, pit eksisting, poligon */
function pshGrid(p){const rings=PSH.poly.map(ringOf);let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const r of rings)for(const q of r){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1]);}
 const B=p.B,zf=pshFloorZ();if(!isFinite(zf))throw new Error('Lantai pit eksisting tidak ditemukan.');
 let ztop=-1e18;for(const r of rings)for(const q of r){const t=topoZ(q[0],q[1]);if(isFinite(t))ztop=Math.max(ztop,t);}{const t=topoZ((x0+x1)/2,(y0+y1)/2);if(isFinite(t))ztop=Math.max(ztop,t);}
 if(!(ztop>-1e17))throw new Error('Poligon area tidak menutup topografi.');const zb=zf-Math.ceil(p.D/B)*B;if(p.as==='geo'){const a=pshAngGeo(zb,ztop);p.ang=a.min;p.angMax=a.max;}const buf=Math.ceil((ztop-zb)/Math.tan(p.ang*Math.PI/180)/B+1)*B;
 x0=Math.floor((x0-buf)/B)*B;y0=Math.floor((y0-buf)/B)*B;x1+=buf;y1+=buf;const nx=Math.ceil((x1-x0)/B),ny=Math.ceil((y1-y0)/B);if(nx*ny>2.5e6)throw new Error('Area terlalu luas untuk ukuran blok '+B+' m ('+nf(nx*ny)+' kolom) — perbesar ukuran blok hitung.');
 const sp=surfZf(ED.base),A=nx*ny,topo=new Float64Array(A),pit=new Float64Array(A),wil=new Uint8Array(A);
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i,x=x0+(i+0.5)*B,y=y0+(j+0.5)*B,t=topoZ(x,y);topo[c]=isFinite(t)?t:-1e30;pit[c]=isFinite(t)?Math.min(t,sp(x,y)):NaN;wil[c]=rings.some(r=>inPoly([x,y],r))?1:0;if(isFinite(t))ztop=Math.max(ztop,t);}
 const nz=Math.ceil((ztop-zb)/B)+1;if(A*nz>4e7)throw new Error('Grid voxel terlalu besar ('+nf(A*nz)+') — perbesar ukuran blok atau kurangi kedalaman.');
 p.angK=p.as==='geo'?Float64Array.from({length:nz},(_,k)=>pshSudutRL(zb+(k+0.5)*B)):null;p.zref=isFinite(p.mr)?p.mr:ztop;
 return {x0,y0,zb,nx,ny,nz,B,H:B,topo,pit,wil,zf,zref:p.zref};}
const b64e=u8=>{let s='';for(let i=0;i<u8.length;i+=0x8000)s+=String.fromCharCode.apply(null,u8.subarray(i,i+0x8000));return btoa(s);};
const b64d=(s,T)=>{const b=atob(s),u=new Uint8Array(b.length);for(let i=0;i<b.length;i++)u[i]=b.charCodeAt(i);return new T(u.buffer);};
async function pshCompute(p,g,st){const D=window.gcexDesktop,f=GT.file,ec=pshEc(p,g),N=g.nx*g.ny*g.nz;
 /* blok yang mengenai kotak grid; topografi per kolom diterapkan saat agregasi. 0.1.54: mesin selalu di aplikasi. Desktop: blok diambil dari
    cache backend per lapisan RL (lapisan dibelah bila melewati batas blok per muatan), browser: berkas dibaca langsung. */
 let b=PSH.blk;if(!b){if(!f)throw new Error('Muat block model dulu (Impor → Block model).');const x1=g.x0+g.nx*g.B,y1=g.y0+g.ny*g.B,kotak=[g.x0,x1,g.y0,y1],maxN=gtMaxN();
  const S=PSC.wadah(g);let n=0;const masuk=(m,k0,k1)=>{const gr=m.num[GT.attr];if(!gr)throw new Error('Atribut kadar "'+GT.attr+'" tidak ada di block model.');const vol=new Float64Array(m.n);for(let q=0;q<m.n;q++)vol[q]=m.sx[q]*m.sy[q]*m.sz[q];
   PSC.isi(S,g,{n:m.n,x:m.x,y:m.y,z:m.z,sx:m.sx,sy:m.sy,sz:m.sz,vol,sg:GT.sg?m.num[GT.sg]:null,gr},ec,k0,k1);
   if(k0==null)n+=m.n;else for(let q=0;q<m.n;q++){const k=Math.max(0,Math.floor((m.z[q]-m.sz[q]/2-g.zb)/g.B));if(k>=k0&&k<k1)n++;}/* blok lintas lapisan dihitung sekali */};
  const path=D&&D.api&&D.apiBin&&D.pathOf?D.pathOf(f):'';
  if(path){for(;;){const s=await D.api('/mdl/open',{path});if(s.state==='ready')break;if(s.state==='error')throw new Error(s.error||'backend gagal membaca .mdl');st('backend: membangun cache .mdl '+Math.round(s.pct||0)+'%');await new Promise(r=>setTimeout(r,600));}
   /* batas backend dihitung dari seluruh lapisan RL model (bukan kotak area): satu level yang masih "melebihi" diminta tanpa batas, lalu jumlah aslinya diperiksa */
   const ambil=async(k0,k1)=>{const zMin=g.zb+k0*g.B,zMax=g.zb+k1*g.B,satu=k1-k0<2;st('backend: mengambil blok RL '+f1(zMin)+' – '+f1(zMax)+' …');
    const r=await D.apiBin('/mdl/subset',{path,z_min:zMin,z_max:zMax,bbox:kotak,max_n:satu?null:maxN}),nb=+(r.headers['x-gcex-n']||0);
    if(r.headers['x-gcex-capped']==='1'){const h=(k0+k1)>>1;await ambil(k0,h);await ambil(h,k1);return;}
    if(nb>maxN)throw new Error(nf(nb)+' blok di RL '+f1(zMin)+' melebihi batas memori — perkecil poligon area atau ukuran blok hitung.');
    if(nb)masuk(await MDLSA.readMDL(new File([r.buf],f.name),null,{kotak,topo:null,zMin,zMax}),k0,k1);};
   await ambil(0,g.nz);}
  else{const m=await MDLSA.readMDL(f,(pc,n)=>st('membaca block model '+pc+'% · '+(n||0).toLocaleString('id-ID')+' blok'),{head:GT.H,kotak,topo:null,zMin:g.zb,zMax:g.zb+g.nz*g.B,maxN});
   if(m.mdl&&m.mdl.over)throw new Error(nf(m.mdl.over)+' blok melebihi batas memori, hasil shell tidak akan lengkap — perkecil poligon area atau kedalaman, atau pakai versi desktop.');masuk(m);}
  if(!n)throw new Error('Tidak ada blok model di area dan rentang RL yang dioptimasi.');b={n,S};}
 st('mencari lantai pushback (min-cut per kandidat)…');await new Promise(r=>setTimeout(r,20));
 const {V,R,ww}=await pshJalan(g,b,ec,{W:p.W,sr:p.sr,ang:p.ang,level:p.level,angK:p.angK||null,rf:p.rfOn?p.rfL:null},st);
 return {via:'mesin di aplikasi'+(ww?' (Web Worker)':'')+' · '+nf(b.n)+' blok',kand:R.kand.concat(R.shell||[]),best:R.best,nKand:R.nKand,vox:{ton:V.ton,ore:V.ore,met:V.met,wv:V.wv},st:V.st,nodes:R.nodes};}
/* nilai shell pada tonase blok sebenarnya (SG per blok) — dasar yang sama dengan pshEval (desain) */
function pshNilaiA(R,cells){const v=R.vox,fv=pshValQ(R);let ton=0,ore=0,met=0,wv=0,val=0;for(const q of cells){ton+=v.ton[q];ore+=v.ore[q];met+=v.met[q];wv+=v.wv[q];val+=fv(q);}return {ton,ore,g:ore>0?met/ore:0,sr:ore>0?wv/ore:Infinity,val};}
async function pshRun(){/* kaji ulang (14 Des 2026, pemilik: pit final bisa MENGECIL bila block model update memutus ore): hanya blok di atas topografi
   as-built yang dianggap tergali; blok di antara as-built dan desain pit final dinilai ulang dan boleh dibuang. Caranya: kolom pit = topografi
   (berlaku sama di mesin JS dan backend). Desain pit final disimpan sebagai g.pitD untuk perbandingan. */if(!ED)throw new Error('Impor pit atau pakai hasil Desain baru dulu (langkah 1).');if(!PSH.poly||!PSH.poly.length)throw new Error('Gambar poligon area dulu.');if(!TP.some(s=>s.on))throw new Error('Impor / aktifkan topografi dulu.');
 if(!PSH.blk&&!GT.file)throw new Error('Muat block model dulu (Impor → Block model) dan pilih atribut kadar.');const p=pshP(),out=$('pshres'),st=t=>{out.innerHTML='<span class="hint">'+esc(t)+'</span>';};
 st('menyiapkan grid…');await new Promise(r=>setTimeout(r,20));try{pshAngInfo();}catch(_){}const g=pshGrid(p),t0=performance.now();if(p.md==='ulang'){g.pitD=g.pit;g.pit=Float64Array.from(g.topo,t=>t>-1e29?t:NaN);}const R=await pshCompute(p,g,st);
 g.st=R.st;R.g=g;R.p=p;R.ms=Math.round(performance.now()-t0);for(const k of R.kand)k.A=pshNilaiA(R,k.cells);PSH.res=R;PSH.desBaru=null;PSH.sel=R.best;if(p.md==='ulang')R.pd=pshSisaFinal(R);pshTable();pshDraw();$('pshdr').innerHTML='';
 $('e7st').textContent=R.best>=0?'✓ lantai RL '+f1(R.kand[R.best].rl):'tidak ada shell';return pshSum();}
function pshSum(){const R=PSH.res;if(!R)return null;return {best:R.best,via:R.via,nodes:R.nodes,nKand:R.nKand,kand:R.kand.map(k=>({rf:k.rf,kosong:k.kosong,rl:k.rl,komp:k.komp,sel:k.sel,n:k.cells?k.cells.length:k.n,ton:k.ton,ore:k.ore,g:k.g,wv:k.wv,sr:k.sr,val:k.val}))};}
function pshTable(){const R=PSH.res,p=R.p,out=$('pshres');const fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d});
 let h='<table class="tb"><tr><th></th><th>Lantai RL</th><th>Total kt</th><th>Ore kt</th><th>Kadar g/t</th><th>Au koz</th><th>SR BCM/t</th><th>Nilai jt USD</th></tr>';
 R.kand.forEach((s,k)=>{if(s.rf!=null)return;const ok=s.sr<p.sr&&s.ore>0;h+='<tr'+(k===R.best?' style="font-weight:600"':'')+'><td><input type="radio" name="pshsel" value="'+k+'"'+(k===PSH.sel?' checked':'')+(s.cells?'':' disabled')+'></td><td>'+f1(s.rl)+(s.komp>1?' ('+s.komp+')':'')+'</td><td>'+fx(s.ton/1e3,0)+'</td><td>'+fx(s.ore/1e3,0)+'</td><td>'+fx(s.g,2)+'</td><td>'+fx(s.ore*s.g/31.1035/1e3,1)+'</td><td'+(!ok?' class="warn"':'')+'>'+(isFinite(s.sr)?fx(s.sr,2):'–')+'</td><td>'+fx(s.val/1e6,1)+'</td></tr>';});
 h+='</table><span class="hint">'+nf(R.nKand)+' kandidat lantai pada harga dasar (ditampilkan '+R.kand.filter(s=>s.rf==null).length+' bernilai terbesar). '+(p.md==='ulang'?'Kaji ulang: blok di dalam pit final yang belum tergali (di bawah topografi as-built) dinilai ulang, jadi shell boleh lebih kecil atau lebih besar dari pit final':'Hanya perluasan di luar pit eksisting (blok di dalamnya bernilai 0)')+'; lereng shell boleh keluar poligon. Tonase = blok '+nf(p.B)+' m × SG '+p.sgc+' (konvensi kajian). '+esc(R.via)+(R.ms!=null?' · '+(R.ms/1000).toFixed(1)+' dtk':'')+'. <b>Shell = batas ekonomi, bukan desain.</b></span>';
 const rk=pshRek();if(rk)h+='<br><span class="warn">⚠ '+rk+'</span>';h+=pshRfHtml(R)+'<div id="pshbd"></div>';out.innerHTML=h;pshBanding();
 out.querySelectorAll('[name=pshsel]').forEach(r=>r.onchange=()=>{PSH.sel=+r.value;pshDraw();pshBtn();pshBanding();});
 out.querySelectorAll('[data-pshk]').forEach(b=>b.onclick=()=>{const r=out.querySelector('[name=pshsel][value="'+b.dataset.pshk+'"]');if(r&&!r.disabled){r.checked=true;r.onchange();}});pshBtn();pshDraw2();}
function pshBtn(){const R=PSH.res,s=R&&PSH.sel>=0?R.kand[PSH.sel]:null;{const ku=!!(R&&R.p&&R.p.md==='ulang'),u=pshCaraDesain()==='bawah',b=$('pshds'),t=ku?'⇲ Jadikan desain baru (dari lantai shell)':u?'⇲ Jadikan desain pit final (dari lantai shell)':'⇲ Jadikan desain (pushback + pendalaman)',kk=(ku?'k':'')+u;if(b.dataset.ulang!==kk){b.dataset.ulang=kk;b.textContent=t;}}$('pshds').disabled=!(s&&s.cells&&R.vox);$('pshex').disabled=!(s&&s.cells);}
/* rekomendasi bila target tidak tercapai (pemilik: wajib memberi tahu + saran) */
function pshRek(){const R=PSH.res,p=R.p,K=R.kand.filter(k=>k.rf==null);if(R.best>=0)return '';
 if(!K.length)return 'Tidak ada perluasan yang untung di poligon ini: tidak ada lantai selebar '+nf(p.W)+' m dengan blok bernilai positif (biaya tambang '+nf(p.mine)+' & proses '+nf(p.proc)+' USD/t, harga '+nf(p.price)+' USD/oz). Coba: harga / recovery lebih tinggi, cut-off lebih rendah, lebar lantai lebih kecil, kedalaman maksimum lebih besar, atau poligon di area bijih lain. Tidak ada shell yang dibentuk.';
 if(K.every(k=>!(k.ore>0)||k.val<=0))return 'Tidak ada perluasan yang untung di poligon ini: semua kandidat lantai bernilai negatif pada harga '+nf(p.price)+' USD/oz. Coba harga / recovery lebih tinggi atau biaya lebih rendah. Tidak ada shell yang dibentuk.';
 const m=Math.min(...K.filter(k=>k.ore>0).map(k=>k.sr));return 'Semua kandidat lantai melebihi SR maksimum '+nf(p.sr)+' BCM/t (terkecil '+m.toFixed(2)+'). Naikkan SR maksimum ke > '+(Math.ceil(m*10)/10).toFixed(1)+' BCM/t, atau turunkan biaya / naikkan harga. Kandidat tetap bisa dipilih untuk dilihat.';}
$('pshgo').onclick=async()=>{const b=$('pshgo');b.disabled=true;try{await pshRun();}catch(e){if(!e.batal)console.error(e);$('pshres').innerHTML='<span class="bad">'+esc(e.message)+'</span>';}finally{b.disabled=false;}};

/* ---------- shell → desain: Push Back (dinding) lalu Perdalam (lantai) ---------- */
function pshCellsPoly(list,g,grow){if(!list.length)return [];const B=g.B,P=list.map(c=>{const x=g.x0+c[0]*B,y=g.y0+c[1]*B;return toC([[x,y],[x+B,y],[x+B,y+B],[x,y+B]]);});let U=cBool(P,[],ClipperLib.ClipType.ctUnion);if(grow)U=cOff(U,grow);return U;}
function pshEval(R,surf){/* tonase di antara permukaan pit eksisting dan permukaan desain, dari voxel calon */const g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny,v=R.vox,fv=pshValQ(R);let ton=0,ore=0,met=0,wv=0,val=0;
 const zs=new Float64Array(A);for(let j=0;j<ny;j++)for(let i=0;i<nx;i++)zs[j*nx+i]=surf(g.x0+(i+0.5)*B,g.y0+(j+0.5)*B);
 for(let k=0;k<nz;k++){const zc=g.zb+(k+0.5)*H;for(let c=0;c<A;c++){const q=k*A+c;if(g.st[q]!==1)continue;if(!(zc>zs[c]))continue;ton+=v.ton[q];ore+=v.ore[q];met+=v.met[q];wv+=v.wv[q];val+=fv(q);}}
 return {ton,ore,g:ore>0?met/ore:0,sr:ore>0?wv/ore:Infinity,val};}
function pshDesign(){const R=PSH.res;if(!R||PSH.sel<0)throw new Error('Hitung shell dan pilih satu shell dulu.');if(!R.vox)throw new Error('Shell dibuka dari project: tekan Hitung shell lagi untuk Jadikan desain.');if(!ED)throw new Error('Pit eksisting tidak ada.');if(pshCaraDesain()==='bawah')return pshDesainUlang(R,R.kand[PSH.sel]);const s=R.kand[PSH.sel],g=R.g,{nx,ny,nz,B,H}=g,A=nx*ny;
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
 const out=ED.out||ED.base,E=pshEval(R,surfZf(out)),SA=s.A,sv=SA.val||1;res.eval=E;
 const fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d});
 let h=msg.join('<br>')+'<div class="kpi"><div><b>'+fx(E.ore/1e3,0)+'</b><span>ore kt desain ('+(SA.ore>0?Math.round(E.ore/SA.ore*100):0)+'% shell)</span></div><div><b>'+(isFinite(E.sr)?fx(E.sr,2):'–')+'</b><span>SR BCM/t (shell '+(isFinite(SA.sr)?fx(SA.sr,2):'–')+')</span></div><div><b>'+fx(E.val/1e6,1)+'</b><span>jt USD ('+Math.round(E.val/sv*100)+'% shell)</span></div></div>';
 if(E.val>1.02*SA.val)h+='<span class="hint">Nilai desain &gt; shell: dinding desain (geoteknik aktif) lebih curam dari sudut lereng optimasi '+nf(R.p.ang)+'° sehingga waste lebih sedikit. Samakan sudut optimasi dengan sudut keseluruhan desain untuk perbandingan yang setara.</span><br>';if(E.val<0.7*SA.val)h+='<span class="warn">⚠ Nilai desain &lt; 70% nilai shell: bench, berm & jalan memakan banyak waste. Coba sudut lereng optimasi yang sama dengan geoteknik desain, atau lebar lantai minimum lebih besar agar shell lebih realistis.</span><br>';
 h+='<span class="hint">Hasil ada di langkah 4/5 (string bench, berm, jalan). Laporan lengkap: Laporan → Grade × Tonnage pada desain hasil edit.</span>';$('pshdr').innerHTML=h;$('e7st').textContent='✓ desain';return res;}

/* ---------- kaji ulang pit final: perbandingan & desain baru dari lantai shell ---------- */
/* sel voxel calon yang berada di dalam sisa pit final (di bawah topografi as-built, di atas permukaan desain) */
function pshDalamFinal(R){const g=R.g,{nx,ny,nz,H}=g,A=nx*ny,M=new Uint8Array(A*nz);if(!g.pitD)return M;
 for(let k=0;k<nz;k++){const zc=g.zb+(k+0.5)*H;for(let c=0;c<A;c++){const q=k*A+c;if(g.st[q]===1&&zc>g.pitD[c])M[q]=1;}}return M;}
function pshJumlah(R,M,pakai){const v=R.vox,fv=pshValQ(R);let ton=0,ore=0,met=0,wv=0,n=0,val=0;for(let q=0;q<M.length;q++){if(!pakai(q))continue;n++;ton+=v.ton[q];ore+=v.ore[q];met+=v.met[q];wv+=v.wv[q];val+=fv(q);}
 return {n,ton,ore,g:ore>0?met/ore:0,sr:ore>0?wv/ore:Infinity,val};}
function pshSisaFinal(R){const M=pshDalamFinal(R);return {M,st:pshJumlah(R,M,q=>M[q])};}
function pshBanding(){const el=$('pshbd'),R=PSH.res;if(!el)return null;if(!R||!R.pd||!R.vox){el.innerHTML='';return null;}
 const D=R.pd.M,S=new Uint8Array(D.length),s=PSH.sel>=0?R.kand[PSH.sel]:null;if(s&&s.cells)for(const c of s.cells)S[c]=1;
 const F=R.pd.st,SH=pshJumlah(R,S,q=>S[q]),PG=pshJumlah(R,D,q=>D[q]&&!S[q]),TB=pshJumlah(R,S,q=>S[q]&&!D[q]);R.bd={final:F,shell:SH,pangkas:PG,tambah:TB};
 const fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d}),sr=v=>isFinite(v)?fx(v,2):'–';
 const row=(nm,x,cl)=>'<tr'+(cl?' class="'+cl+'"':'')+'><td>'+nm+'</td><td>'+fx(x.ton/1e3,0)+'</td><td>'+fx(x.ore/1e3,0)+'</td><td>'+fx(x.g,2)+'</td><td>'+sr(x.sr)+'</td><td>'+fx(x.val/1e6,1)+'</td></tr>';
 let h='<div class="shcap" style="margin-top:8px">Pit final vs shell (sisa di bawah topografi as-built)</div><table class="tb"><tr><th>Bagian</th><th>Total kt</th><th>Ore kt</th><th>Kadar g/t</th><th>SR BCM/t</th><th>Nilai jt USD</th></tr>'+
  row('Sisa pit final',F)+row(s?'Shell terpilih':'Tanpa shell',SH)+row('Dipangkas (final − shell)',PG)+row('Ditambah (shell − final)',TB)+'</table>';
 const d=SH.val-F.val;
 h+='<span class="hint">'+(PG.ton>0?'Pengecilan membuang '+fx(PG.ton/1e3,0)+' kt (ore '+fx(PG.ore/1e3,0)+' kt) bernilai '+fx(PG.val/1e6,1)+' jt USD':'Tidak ada bagian pit final yang dipangkas')+
  (TB.ton>0?'; perluasan menambah '+fx(TB.ton/1e3,0)+' kt bernilai '+fx(TB.val/1e6,1)+' jt USD':'')+'. Selisih nilai shell − pit final: <b>'+(d>=0?'+':'')+fx(d/1e6,1)+' jt USD</b>. Garis merah di 3D = bagian pit final yang dipangkas.</span>';
 if(!s&&F.val<0)h+='<br><span class="warn">⚠ Seluruh sisa pit final rugi pada parameter ini ('+fx(F.val/1e6,1)+' jt USD): secara ekonomi pit berhenti di topografi as-built. Periksa ulang dengan harga / cut-off lain sebelum memutuskan.</span>';
 el.innerHTML=h;return R.bd;}
async function pshDesainUlang(R,s){if(!s||!s.cells||!s.cells.length)throw new Error('Tidak ada shell terpilih: tidak ada desain yang bisa dibangun.');const g=R.g,{nx,ny,H}=g,A=nx*ny;
 /* a100: lantai = kolom terdalam permukaan pit shell (pit eksisting ∪ shell), poligon dihaluskan — lalu bench demi bench ke atas */
 const LS=pshLantaiShell(R,s),P=LS.P;if(!P.length)throw new Error('Lantai shell tidak ditemukan.');
 const zf=LS.zf,ring=ringOf(P[0].r),ar=P[0].a,E0=pshEval(R,surfZf(ED.base));
 /* Desain baru dari lantai shell (geoteknik & jalan dari tab Desain baru), lalu kembali ke Edit pit */
 const tb=t=>{try{$('tabs').querySelector('[data-t="'+t+'"]').click();}catch(_){}};tb('design');await new Promise(r=>setTimeout(r,200));
 for(const id of ['pZmin','pZmax']){const e=$(id);if(e){e.value='';e.dispatchEvent(new Event('input',{bubbles:true}));}}
 try{dkSet('new');}catch(_){}try{document.querySelector('#dkind [data-v=new]').click();}catch(_){}
 window.__PS.setBase(ring,zf,'poly','bot');$('res').innerHTML='';const R0=RES;$('go').click();
 let ok=false;for(let i=0;i<480;i++){await new Promise(r=>setTimeout(r,250));if(RES&&RES!==R0&&/bench|agal/.test($('res').innerText)){ok=true;break;}}
 tb('edit');try{winShow($('tdw'),false);}catch(_){}try{edOpen(6);}catch(_){}if(!ok||!RES||!RES.tin)throw new Error('Desain baru dari lantai shell gagal dibangun (periksa geoteknik & jalan di tab Desain baru).');
 const E=pshEval(R,surfZf(RES)),SA=s.A||pshNilaiA(R,s.cells),fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d});
 const k3=(nm,x)=>'<div><b>'+fx(x.ore/1e3,0)+'</b><span>ore kt '+nm+'</span></div><div><b>'+(isFinite(x.sr)?fx(x.sr,2):'–')+'</b><span>SR '+nm+'</span></div><div><b>'+fx(x.val/1e6,1)+'</b><span>jt USD '+nm+'</span></div>';
 $('pshdr').innerHTML='<b>Desain pit final</b> dibangun dari lantai shell RL '+f1(zf)+' ('+nf(ar)+' m²) ke atas, bench demi bench dengan geoteknik &amp; jalan tab Desain baru'+(P.length>1?' (lantai terluas dari '+P.length+' bagian)':'')+'.'+
  '<div class="kpi">'+k3('desain baru',E)+'</div><div class="kpi">'+k3('pit final',E0)+'</div><div class="kpi">'+k3('shell',SA)+'</div>'+
  '<span class="hint">Garis hijau di 3D = desain baru. Nilai dihitung dari topografi as-built. Hasil ada di tab <b>Desain baru</b>; untuk diedit: Edit pit → <b>Pakai hasil Desain baru</b>. Pit final yang sedang diedit tidak diubah.</span>';
 PSH.desBaru=RES;pshDraw();$('e7st').textContent='✓ desain baru';return {ulang:true,zf,ar,eval:E,final:E0,shell:SA};}
/* ---------- tahap 2: permukaan shell → STR/DTM Surpac + outline crest / lantai + cek volume (logika surface_export pitshell) ---------- */
function pshPermukaan(R,s){const g=R.g,{nx,ny,nz,B}=g,A=nx*ny,Z=new Float64Array(A),tg=new Uint8Array(A),kmin=new Int32Array(A).fill(1e9);
 for(const c of s.cells){const k=Math.floor(c/A),c2=c-k*A;tg[c2]=1;if(k<kmin[c2])kmin[c2]=k;}
 for(let c2=0;c2<A;c2++){const p=isFinite(g.pit[c2])?g.pit[c2]:(g.topo[c2]>-1e29?g.topo[c2]:NaN);Z[c2]=tg[c2]?Math.min(p,g.zb+kmin[c2]*B):p;}return {Z,tg};}
/* kontur 0,5 (marching squares, sel bersinggungan diagonal dipisah) dari masker kolom; titik di tengah antar-pusat kolom */
function pshKontur(M,g){const {nx,ny,B}=g,X=i=>g.x0+(i+0.5)*B,Y=j=>g.y0+(j+0.5)*B,v=(i,j)=>i>=0&&j>=0&&i<nx&&j<ny&&M[j*nx+i]?1:0,seg=[];
 for(let j=-1;j<ny;j++)for(let i=-1;i<nx;i++){const a=v(i,j),b=v(i+1,j),c=v(i+1,j+1),d=v(i,j+1),code=a|b<<1|c<<2|d<<3;if(code===0||code===15)continue;
  const S=[X(i+0.5),Y(j)],E=[X(i+1),Y(j+0.5)],N=[X(i+0.5),Y(j+1)],Wt=[X(i),Y(j+0.5)],T={1:[[Wt,S]],2:[[S,E]],3:[[Wt,E]],4:[[E,N]],5:[[Wt,S],[E,N]],6:[[S,N]],7:[[Wt,N]],8:[[N,Wt]],9:[[N,S]],10:[[S,E],[N,Wt]],11:[[N,E]],12:[[E,Wt]],13:[[E,S]],14:[[S,Wt]]}[code];for(const t of T)seg.push(t);}
 const key=p=>p[0].toFixed(3)+','+p[1].toFixed(3),nxt=new Map();seg.forEach((t,k)=>{const a=key(t[0]);if(!nxt.has(a))nxt.set(a,[]);nxt.get(a).push(k);});const used=new Uint8Array(seg.length),out=[];
 for(let k=0;k<seg.length;k++){if(used[k])continue;used[k]=1;const L=[seg[k][0],seg[k][1]];for(let g2=0;g2<seg.length;g2++){const c=nxt.get(key(L[L.length-1]))||[],n=c.find(x=>!used[x]);if(n==null)break;used[n]=1;L.push(seg[n][1]);}if(L.length>=3)out.push(L);}
 return out;}
function pshEkspor(){const R=PSH.res,s=R&&PSH.sel>=0?R.kand[PSH.sel]:null;if(!s||!s.cells)throw new Error('Hitung shell dan pilih satu kandidat dulu.');const g=R.g,{nx,ny,B}=g,{Z,tg}=pshPermukaan(R,s);
 /* titik di pusat kolom (urut j lalu i), segitiga Delaunay, buang sisi > 1,44 B (sliver tepi hull) */const P=[],id=new Int32Array(nx*ny).fill(-1);
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i;if(isFinite(Z[c])){id[c]=P.length;P.push([g.x0+(i+0.5)*B,g.y0+(j+0.5)*B,Z[c]]);}}
 const DL=Delaunator.from(P,p=>p[0],p=>p[1]),T=[],mx=1.44*B;for(let t=0;t<DL.triangles.length;t+=3){const a=DL.triangles[t],b=DL.triangles[t+1],c=DL.triangles[t+2],e=(u,w)=>Math.hypot(P[u][0]-P[w][0],P[u][1]-P[w][1]);if(Math.max(e(a,b),e(b,c),e(c,a))<mx)T.push([a,b,c]);}
 for(const t of T)if(t.some(x=>x<0||x>=P.length))throw new Error('Indeks segitiga tidak sah.');
 /* cek volume: (pit − permukaan) × B² vs blok tergali × B³ */let vs=0;for(let c=0;c<nx*ny;c++)if(tg[c]){const p=isFinite(g.pit[c])?g.pit[c]:g.topo[c];vs+=(p-Z[c])*B*B;}const vb=s.cells.length*B*B*B,dv=Math.abs(vs-vb)/Math.max(vb,1e-9);
 const dt=new Date(),tgl=String(dt.getDate()).padStart(2,'0')+'-'+['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'][dt.getMonth()]+'-'+String(dt.getFullYear()).slice(2);
 const nm=pjName()+'_shell_RL'+Math.round(s.rl),f3=v=>(+v).toFixed(3),hd=(n,k)=>[n+','+tgl+',,'+k,'0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000'];
 const S=hd(nm,'hasil optimasi pit shell - bukan desain pit');for(const p of P)S.push('1, '+f3(p[1])+', '+f3(p[0])+', '+f3(p[2])+',');S.push('0, 0.000, 0.000, 0.000,','0, 0.000, 0.000, 0.000, END');
 const D=[nm+'.str,','0, 0.000, 0.000, 0.000, END','OBJECT, 1, ','TRISOLATION, 1, '];T.forEach((t,k)=>D.push((k+1)+', '+(t[0]+1)+', '+(t[1]+1)+', '+(t[2]+1)+', 0, 0, 0,'));D.push('END');
 /* outline: crest (string 1, Z dari permukaan) & lantai (string 2, Z = RL lantai) */const zm=(()=>{let a=0,n=0;for(const z of Z)if(isFinite(z)){a+=z;n++;}return n?a/n:0;})(),Zi=(x,y)=>{const fi=(x-g.x0)/B-0.5,fj=(y-g.y0)/B-0.5,i=Math.max(0,Math.min(nx-2,Math.floor(fi))),j=Math.max(0,Math.min(ny-2,Math.floor(fj))),u=fi-i,w=fj-j,z=(a,b)=>{const v=Z[b*nx+a];return isFinite(v)?v:zm;};return z(i,j)*(1-u)*(1-w)+z(i+1,j)*u*(1-w)+z(i,j+1)*(1-u)*w+z(i+1,j+1)*u*w;};
 const O=hd(nm+'_outline','crest = string 1, lantai = string 2');let nc=0,nf2=0;for(const L of pshKontur(tg,g)){for(const p of L)O.push('1, '+f3(p[1])+', '+f3(p[0])+', '+f3(Zi(p[0],p[1]))+', crest pushback,');O.push('0, 0.000, 0.000, 0.000,');nc++;}
 const FM=new Uint8Array(nx*ny);for(let c=0;c<nx*ny;c++)FM[c]=tg[c]&&Math.abs(Z[c]-s.rl)<0.1?1:0;for(const L of pshKontur(FM,g)){for(const p of L)O.push('2, '+f3(p[1])+', '+f3(p[0])+', '+f3(s.rl)+', lantai RL '+s.rl.toFixed(1)+',');O.push('0, 0.000, 0.000, 0.000,');nf2++;}O.push('0, 0.000, 0.000, 0.000, END');
 const out={nm,str:S.join('\r\n')+'\r\n',dtm:D.join('\r\n')+'\r\n',outline:O.join('\r\n')+'\r\n',nPt:P.length,nTri:T.length,dv,crest:nc,lantai:nf2};PSH.last=out;return out;}
function pshEksporUI(unduh){try{const o=pshEkspor();if(unduh){dl(o.str,o.nm+'.str','text/plain');setTimeout(()=>dl(o.dtm,o.nm+'.dtm','text/plain'),300);setTimeout(()=>dl(o.outline,o.nm+'_outline.str','text/plain'),600);}
 $('pshxr').innerHTML='<span class="'+(o.dv<0.01?'ok':'warn')+'">'+(o.dv<0.01?'✓':'⚠')+' '+esc(o.nm)+': '+nf(o.nPt)+' titik · '+nf(o.nTri)+' segitiga · outline '+o.crest+' crest + '+o.lantai+' lantai · selisih volume '+(o.dv*100).toFixed(2)+'%'+(o.dv<0.01?' (&lt; 1%)':' (≥ 1%: periksa permukaan pit / topografi)')+'</span>';}catch(e){console.error(e);$('pshxr').innerHTML='<span class="bad">'+esc(e.message)+'</span>';}}
$('pshex').onclick=()=>pshEksporUI(true);
/* ---------- simpan / buka di project (pj.pshell) ---------- */
const PSH_ID=['pshmd','pshhg','pshrc','pshco','pshpr','pshmn','pshsg','pshang','pshlv','pshw','pshsr','pshb','pshd','pshmo','pshmz','pshmr','pshas','pshrf','pshrf0','pshrf1','pshrfs','pshvw','pshdm'];
function pshSave(){if(!PSH.poly||!PSH.poly.length)return null;const R=PSH.res,o={poly:PSH.poly.map(ringOf),par:Object.fromEntries(PSH_ID.map(k=>[k,$(k).type==='checkbox'?$(k).checked:$(k).value]))};
 if(R){const g=R.g,s=PSH.sel>=0?R.kand[PSH.sel]:null;o.res={g:{x0:g.x0,y0:g.y0,zb:g.zb,nx:g.nx,ny:g.ny,nz:g.nz,B:g.B,zf:g.zf,zref:g.zref,pit:b64e(new Uint8Array(Float32Array.from(g.pit).buffer)),topo:b64e(new Uint8Array(Float32Array.from(g.topo).buffer))},
  kand:R.kand.map(k=>({rf:k.rf,kosong:k.kosong,rl:k.rl,komp:k.komp,sel:k.sel,ton:k.ton,ore:k.ore,g:k.g,wv:k.wv,sr:k.sr,val:k.val,n:k.cells?k.cells.length:k.n})),best:R.best,nKand:R.nKand,via:R.via,sel:PSH.sel,cells:s&&s.cells?b64e(new Uint8Array(Int32Array.from(s.cells).buffer)):null};}
 return o;}
function pshRestore(o){if(!o||!o.poly)return;for(const k in o.par||{}){const e=$(k);if(e){if(e.type==='checkbox')e.checked=!!o.par[k];else e.value=o.par[k];}}try{pshAngInfo();}catch(_){}PSH.poly=cBool(o.poly.map(r=>toC(r)),[],ClipperLib.ClipType.ctUnion);PSH.res=null;PSH.sel=-1;
 if(o.res){const q=o.res,g=Object.assign({},q.g,{H:q.g.B,pit:Float64Array.from(b64d(q.g.pit,Float32Array)),topo:Float64Array.from(b64d(q.g.topo,Float32Array))});let p;try{p=pshP();}catch(_){p={};}
  const kand=q.kand.map((k,i)=>Object.assign({},k,i===q.sel&&q.cells?{cells:b64d(q.cells,Int32Array)}:{}));PSH.res={g,p,kand,best:q.best,nKand:q.nKand,via:(q.via||'')+' · dibuka dari project (Hitung shell lagi untuk memilih kandidat lain / Jadikan desain)',vox:null,ms:null};PSH.sel=q.sel;}
 pshPolyInfo();if(PSH.res){pshTable();$('e7st').textContent=PSH.sel>=0?'✓ lantai RL '+f1(PSH.res.kand[PSH.sel].rl):'';}pshDraw();}
$('pshds').onclick=async()=>{const b=$('pshds');b.disabled=true;try{await pshDesign();}catch(e){console.error(e);$('pshdr').innerHTML='<span class="bad">'+esc(e.message)+'</span>';}finally{pshBtn();}};
try{window.__PS3.shell={poly:rings=>{PSH.poly=cBool(rings.map(r=>toC(r)),[],ClipperLib.ClipType.ctUnion);pshPolyInfo();pshDraw();},blocks:b=>{PSH.blk=b;},set:o=>{for(const k in o){const e=$(k);if(e)e.value=o[k];}},
 run:()=>pshRun(),sum:()=>pshSum(),pick:k=>{PSH.sel=k;pshDraw();pshBtn();},design:async()=>{const r=await pshDesign();if(r&&r.ulang)return r;return {push:r.push,deep:r.deep,eval:r.eval,zmin:ED.out?ED.out.zmin:null};},banding:()=>pshBanding(),merah:()=>{let n=0;try{G.psh.traverse(o=>{if(o.name==='pangkas')n++;});}catch(_){}return n;},floor:()=>pshFloorZ(),
 ekspor:()=>{const o=pshEkspor();return {nm:o.nm,nPt:o.nPt,nTri:o.nTri,dv:o.dv,crest:o.crest,lantai:o.lantai,str:o.str,dtm:o.dtm,outline:o.outline};},save:()=>pshSave(),restore:o=>pshRestore(o)};}catch(_){}
