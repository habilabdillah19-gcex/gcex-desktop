/* a97: CATCHMENT AREA — daerah tangkapan air (pemilik 1 Des 2026; acuan: Generate Watershed di Global Mapper,
   Hydrology di ArcGIS, r.watershed di GRASS, WhiteboxTools).
   Menu Desain → Catchment area. Dari permukaan (topografi, atau topografi + desain pit) dihitung:
   1. grid elevasi; 2. cekungan: priority-flood dari tepi data → elevasi "tumpah" tiap sel. Cekungan yang lebih dalam dari
   "kedalaman isi cekungan" dianggap cekungan NYATA (pit, sump): air berakhir di titik terendahnya. Yang lebih dangkal dianggap
   cacat data dan dilewati air; 3. arah aliran D8 (ke tetangga turun paling curam); 4. akumulasi aliran (jumlah sel di hulu);
   5. alur air = sel dengan akumulasi ≥ ambang; 6. catchment: tiap cekungan nyata, tiap alur yang keluar dari tepi data, dan tiap
   TITIK KELUARAN yang diklik di 3D (digeser ke alur terdekat).
   Keluaran: raster catchment (ditempel pada permukaan), garis alur air, tabel luas + volume limpasan (C × hujan × luas),
   lapisan sendiri, dan ikut tergambar di Layout peta. */
const CTM={src:'',cell:0,fill:2,thr:0,rain:100,c:0.8,op:0.55,on:true,pts:[],pick:false,res:null,g:null,lab:true};
function ctSurf(){const o=[];if(TP.some(s=>s.on))o.push({id:'tp',nm:'Topografi (yang dicentang)',z:(x,y)=>topoZ(x,y)});
 try{for(const d of schDes()){const f=schDesZ(d);o.push({id:'ds:'+d.id,nm:'Topografi + '+d.nm+' (permukaan setelah digali)',z:(x,y)=>{const t=topoZ(x,y),p=f(x,y);return p===p&&t===t?Math.min(t,p):t;}});}}catch(_){}return o;}
/* antrean prioritas (heap biner) berisi indeks sel, kunci = elevasi lalu urutan masuk */
function ctHeap(key){const h=[],sq=[];let n=0;const less=(a,b)=>key[h[a]]<key[h[b]]||(key[h[a]]===key[h[b]]&&sq[a]<sq[b]),sw=(a,b)=>{const t=h[a];h[a]=h[b];h[b]=t;const u=sq[a];sq[a]=sq[b];sq[b]=u;};
 return {size:()=>h.length,push:i=>{h.push(i);sq.push(n++);let c=h.length-1;while(c>0){const p=(c-1)>>1;if(less(c,p)){sw(c,p);c=p;}else break;}},
  pop:()=>{const r=h[0],l=h.pop(),ls=sq.pop();if(h.length){h[0]=l;sq[0]=ls;let c=0;for(;;){const a=c*2+1,b=a+1;let m=c;if(a<h.length&&less(a,m))m=a;if(b<h.length&&less(b,m))m=b;if(m===c)break;sw(c,m);c=m;}}return r;}};}
const CTD=[[1,0],[1,1],[0,1],[-1,1],[-1,0],[-1,-1],[0,-1],[1,-1]];
function ctCalc(){const S=ctSurf().find(s=>s.id===CTM.src);if(!S)throw new Error('Pilih permukaan (impor topografi dulu).');
 let x0=1e18,y0=1e18,x1=-1e18,y1=-1e18;for(const s of TP){if(!s.on)continue;const G=s.G;x0=Math.min(x0,G.x0);y0=Math.min(y0,G.y0);x1=Math.max(x1,G.x0+G.cell*(G.nx-1));y1=Math.max(y1,G.y0+G.cell*(G.ny-1));}
 if(!(x1>x0))throw new Error('Tidak ada topografi yang dicentang.');
 const cell=CTM.cell>0?+CTM.cell:Math.max(2,Math.ceil(Math.max(x1-x0,y1-y0)/360)),nx=Math.max(3,Math.floor((x1-x0)/cell)),ny=Math.max(3,Math.floor((y1-y0)/cell)),N=nx*ny;if(N>700000)throw new Error('Grid terlalu besar ('+nx+' × '+ny+'): besarkan ukuran sel.');
 const Z=new Float32Array(N);let nv=0;for(let j=0;j<ny;j++){const y=y1-(j+0.5)*cell;for(let i=0;i<nx;i++){const z=S.z(x0+(i+0.5)*cell,y);Z[j*nx+i]=z;if(z===z)nv++;}}if(nv<9)throw new Error('Permukaan kosong di area ini.');
 /* 2. priority-flood dari tepi data: F = elevasi tumpah, PA = sel tujuan menuju jalan keluar, OR = urutan */
 const F=new Float32Array(N).fill(NaN),PA=new Int32Array(N).fill(-1),ST=new Uint8Array(N),OR=new Int32Array(N),H=ctHeap(F);let on=0;
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const q=j*nx+i;if(!(Z[q]===Z[q]))continue;let edge=i===0||j===0||i===nx-1||j===ny-1;if(!edge)for(const d of CTD){const z=Z[(j+d[1])*nx+i+d[0]];if(!(z===z)){edge=true;break;}}if(edge){F[q]=Z[q];ST[q]=1;H.push(q);}}
 while(H.size()){const q=H.pop();OR[q]=on++;const i=q%nx,j=(q-i)/nx;for(const d of CTD){const a=i+d[0],b=j+d[1];if(a<0||b<0||a>=nx||b>=ny)continue;const p=b*nx+a;if(ST[p]||!(Z[p]===Z[p]))continue;ST[p]=1;F[p]=Math.max(Z[p],F[q]);PA[p]=q;H.push(p);}}
 /* cekungan: sel tergenang (F > Z) dikelompokkan; yang kedalamannya > batas = cekungan nyata */
 const fill=Math.max(0,+CTM.fill||0),DP=new Int32Array(N).fill(-1),deps=[];
 for(let s=0;s<N;s++){if(!(F[s]-Z[s]>1e-4)||DP[s]>=0)continue;const id=deps.length,st=[s],cells=[];let dmax=0,lo=s;DP[s]=id;while(st.length){const q=st.pop();cells.push(q);const dd=F[q]-Z[q];if(dd>dmax)dmax=dd;if(Z[q]<Z[lo])lo=q;const i=q%nx,j=(q-i)/nx;for(const d of CTD){const a=i+d[0],b=j+d[1];if(a<0||b<0||a>=nx||b>=ny)continue;const p=b*nx+a;if(DP[p]<0&&F[p]-Z[p]>1e-4){DP[p]=id;st.push(p);}}}deps.push({id,cells,dmax,lo,real:dmax>fill});}
 /* 3. arah aliran: D8 pada F; sel datar / tergenang dangkal mengikuti jalan keluar (PA); cekungan nyata mengalir ke titik terendahnya */
 const TO=new Int32Array(N).fill(-1),SINK=new Int32Array(N).fill(-1);
 for(let q=0;q<N;q++){if(!(Z[q]===Z[q]))continue;const i=q%nx,j=(q-i)/nx;let best=-1,bs=0;for(const d of CTD){const a=i+d[0],b=j+d[1];if(a<0||b<0||a>=nx||b>=ny)continue;const p=b*nx+a;if(!(F[p]===F[p]))continue;const sl=(F[q]-F[p])/(d[0]&&d[1]?1.41421356:1);if(sl>bs){bs=sl;best=p;}}TO[q]=best>=0?best:PA[q];}
 for(const D of deps){if(!D.real)continue;const h=ctHeap(Z),mark=new Map();D.cells.forEach((c,k)=>mark.set(c,k));const done=new Uint8Array(D.cells.length);
  h.push(D.lo);done[mark.get(D.lo)]=1;TO[D.lo]=-1;SINK[D.lo]=D.id;while(h.size()){const q=h.pop(),i=q%nx,j=(q-i)/nx;for(const d of CTD){const a=i+d[0],b=j+d[1];if(a<0||b<0||a>=nx||b>=ny)continue;const p=b*nx+a,k=mark.get(p);if(k===undefined||done[k])continue;done[k]=1;TO[p]=q;h.push(p);}}}
 /* 4. akumulasi aliran (urutan topologis) */
 const IN=new Int32Array(N),AC=new Float32Array(N);for(let q=0;q<N;q++){if(Z[q]===Z[q]){AC[q]=1;if(TO[q]>=0)IN[TO[q]]++;}}
 const Q=[];for(let q=0;q<N;q++)if(Z[q]===Z[q]&&!IN[q])Q.push(q);const TOPO=[];for(let k=0;k<Q.length;k++){const q=Q[k];TOPO.push(q);const t=TO[q];if(t>=0){AC[t]+=AC[q];if(--IN[t]===0)Q.push(t);}}
 if(TOPO.length<nv)console.warn('catchment: '+(nv-TOPO.length)+' sel dalam putaran aliran');
 /* 5. alur air */
 const thr=CTM.thr>0?Math.round(CTM.thr):Math.max(30,Math.round(nv/400)),xy=q=>{const i=q%nx,j=(q-i)/nx;return [x0+(i+0.5)*cell,y1-(j+0.5)*cell,Z[q]];};
 const up=new Int32Array(N);for(let q=0;q<N;q++)if(AC[q]>=thr&&TO[q]>=0&&AC[TO[q]]>=thr)up[TO[q]]++;const lines=[];
 for(let q=0;q<N;q++){if(!(AC[q]>=thr)||up[q]===1)continue;if(up[q]===0||up[q]>1){let c=q;const L=[xy(c)];let a=AC[c];while(TO[c]>=0&&AC[TO[c]]>=thr){c=TO[c];L.push(xy(c));a=AC[c];if(up[c]!==1)break;}if(L.length>1)lines.push({p:L,a});}}
 /* 6. catchment: label = tujuan akhir. Titik keluaran pilihan (digeser ke alur terdekat) → cekungan nyata → alur yang keluar di tepi data */
 const LB=new Int32Array(N).fill(-1),C=[],snap=Math.max(1,Math.round(20/cell));
 for(const p of CTM.pts){let i=Math.floor((p[0]-x0)/cell),j=Math.floor((y1-p[1])/cell);if(i<0||j<0||i>=nx||j>=ny)continue;let best=j*nx+i;for(let b=-snap;b<=snap;b++)for(let a=-snap;a<=snap;a++){const ii=i+a,jj=j+b;if(ii<0||jj<0||ii>=nx||jj>=ny)continue;const q=jj*nx+ii;if(AC[q]>AC[best])best=q;}if(!(Z[best]===Z[best])||LB[best]>=0)continue;LB[best]=C.length;C.push({k:'titik',nm:'Titik keluaran '+(C.filter(c=>c.k==='titik').length+1),q:best});}
 for(const D of deps)if(D.real&&LB[D.lo]<0){LB[D.lo]=C.length;C.push({k:'cekung',nm:'Cekungan '+(C.filter(c=>c.k==='cekung').length+1)+' (dalam '+D.dmax.toFixed(1)+' m)',q:D.lo,dep:D.dmax});}
 for(let q=0;q<N;q++)if(Z[q]===Z[q]&&TO[q]<0&&LB[q]<0&&AC[q]>=thr){LB[q]=C.length;C.push({k:'keluar',nm:'Alur keluar '+(C.filter(c=>c.k==='keluar').length+1),q});}
 for(let k=TOPO.length-1;k>=0;k--){const q=TOPO[k];if(LB[q]<0&&TO[q]>=0)LB[q]=LB[TO[q]];}
 const a2=cell*cell;for(const c of C){c.n=0;c.zlo=Z[c.q];c.xy=xy(c.q);}for(let q=0;q<N;q++){const l=LB[q];if(l>=0)C[l].n++;}
 const keep=C.map((c,i)=>i).filter(i=>C[i].n>0).sort((a,b)=>C[b].n-C[a].n),PAL=['#2f7ed8','#e8590c','#2f9e44','#ae3ec9','#f08c00','#0c8599','#d6336c','#5f3dc4','#74b816','#c92a2a','#1098ad','#e67700'];
 keep.forEach((i,r)=>{const c=C[i];c.area=c.n*a2;c.col=PAL[r%PAL.length];c.vol=c.area*(+CTM.rain||0)/1000*(+CTM.c||0);});
 const cn=document.createElement('canvas');cn.width=nx;cn.height=ny;const cx=cn.getContext('2d'),im=cx.createImageData(nx,ny),RGB=C.map(c=>{if(!c.col)return null;const t=new THREE.Color(c.col);return [Math.round(t.r*255),Math.round(t.g*255),Math.round(t.b*255)];});
 for(let q=0;q<N;q++){const l=LB[q];if(l<0||!RGB[l])continue;const i=q%nx,j=(q-i)/nx;let bd=false;for(const d of [[1,0],[0,1]]){const a=i+d[0],b=j+d[1];if(a<nx&&b<ny&&LB[b*nx+a]!==l&&LB[b*nx+a]>=0)bd=true;}const c=RGB[l];im.data[q*4]=bd?c[0]*0.45:c[0];im.data[q*4+1]=bd?c[1]*0.45:c[1];im.data[q*4+2]=bd?c[2]*0.45:c[2];im.data[q*4+3]=bd?255:200;}cx.putImageData(im,0,0);
 const MP=new Int32Array(C.length).fill(-1),LK=new Int32Array(N);keep.forEach((i,r)=>{MP[i]=r;});for(let q=0;q<N;q++)LK[q]=LB[q]>=0?MP[LB[q]]:-1;
  CTM.res={lb:LK,src:S.nm,x0,y0:y1-ny*cell,x1:x0+nx*cell,y1,cell,nx,ny,nv,thr,fill,C:keep.map(i=>C[i]),lines,cn,fz:S.z,area:nv*a2,un:(nv-keep.reduce((s,i)=>s+C[i].n,0))*a2,ndep:deps.filter(d=>d.real).length,nshal:deps.filter(d=>!d.real).length};return CTM.res;}
function ctDrop(){if(CTM.g){W.remove(CTM.g);CTM.g.traverse(o=>{try{if(o.material){if(o.material.map)o.material.map.dispose();o.material.dispose();}}catch(_){}});CTM.g=null;}}
function ctMesh(){ctDrop();const r=CTM.res;if(!r)return;const g=new THREE.Group(),st=Math.max(1,Math.ceil(Math.sqrt(r.nx*r.ny/60000))),nx=Math.ceil(r.nx/st),ny=Math.ceil(r.ny/st),P=[],U=[],I=[],ok=[];
 for(let j=0;j<=ny;j++)for(let i=0;i<=nx;i++){const ci=Math.min(i*st,r.nx),cj=Math.min(j*st,r.ny),x=r.x0+ci*r.cell,y=r.y1-cj*r.cell,z=r.fz(x,y);ok.push(z===z?1:0);const v=V(x,y,(z===z?z:0)+0.5);P.push(v.x,v.y,v.z);U.push(ci/r.nx,1-cj/r.ny);}
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const a=j*(nx+1)+i,b=a+1,c=a+nx+2,d=a+nx+1;if(ok[a]&&ok[b]&&ok[c]&&ok[d])I.push(a,d,c,a,c,b);}
 const bg=new THREE.BufferGeometry();bg.setAttribute('position',new THREE.Float32BufferAttribute(P,3));bg.setAttribute('uv',new THREE.Float32BufferAttribute(U,2));bg.setIndex(I);const t=new THREE.CanvasTexture(r.cn);t.magFilter=THREE.NearestFilter;t.minFilter=THREE.LinearFilter;
 const m=new THREE.Mesh(bg,new THREE.MeshBasicMaterial({map:t,transparent:true,opacity:CTM.op,depthWrite:false,side:THREE.DoubleSide,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2}));m.renderOrder=5;g.add(m);CTM.gm=m;
 /* alur air: makin besar akumulasi makin tebal (3 kelas) */
 const amax=Math.max(1,...r.lines.map(l=>l.a));for(const [lo,hi,col] of [[0,0.08,0x4dabf7],[0.08,0.35,0x1c7ed6],[0.35,2,0x0b3d91]]){const pts=[];for(const l of r.lines){const f=l.a/amax;if(f<lo||f>=hi)continue;for(let k=0;k<l.p.length-1;k++){const a=l.p[k],b=l.p[k+1],va=V(a[0],a[1],a[2]+0.9),vb=V(b[0],b[1],b[2]+0.9);pts.push(va.x,va.y,va.z,vb.x,vb.y,vb.z);}}if(!pts.length)continue;const lg=new THREE.BufferGeometry();lg.setAttribute('position',new THREE.Float32BufferAttribute(pts,3));const ln=new THREE.LineSegments(lg,new THREE.LineBasicMaterial({color:col,depthTest:false,transparent:true}));ln.renderOrder=7;g.add(ln);}
 /* titik terendah / keluaran tiap catchment */
 for(const c of r.C){const v=V(c.xy[0],c.xy[1],c.xy[2]+1.2),s=new THREE.Mesh(new THREE.SphereGeometry(Math.max(2,r.cell*0.9),12,8),new THREE.MeshBasicMaterial({color:c.k==='titik'?0xe03131:0x0b3d91,depthTest:false}));s.position.copy(v);s.renderOrder=8;g.add(s);}
 g.visible=CTM.on;W.add(g);CTM.g=g;}
function ctNum(v,d){return v.toLocaleString('id-ID',{minimumFractionDigits:d||0,maximumFractionDigits:d||0});}
function ctHtml(){const r=CTM.res;if(!r)return '';let h='<div class="hint" style="margin:6px 0 4px">'+esc(r.src)+' · sel '+ctNum(r.cell,r.cell<1?2:0)+' m ('+r.nx+' × '+r.ny+') · ambang alur '+ctNum(r.thr)+' sel = '+ctNum(r.thr*r.cell*r.cell/1e4,2)+' ha<br>cekungan nyata (lebih dalam dari '+ctNum(r.fill,1)+' m): <b>'+r.ndep+'</b> · cekungan dangkal yang dilewati air: '+r.nshal+'</div>'+
 '<table style="width:100%;border-collapse:collapse;font-size:11.5px"><tr style="color:#667085;text-align:right"><td></td><td style="text-align:left">Catchment</td><td>Luas (ha)</td><td>RL terendah</td><td title="koefisien limpasan × hujan × luas">Limpasan (m³)</td></tr>';
 for(const c of r.C)h+='<tr style="text-align:right;border-top:1px solid #eef1f5"><td style="width:18px"><i style="display:inline-block;width:14px;height:11px;border:1px solid #0002;background:'+c.col+'"></i></td><td style="text-align:left" class="ctnm" data-l="'+r.C.indexOf(c)+'" title="Klik untuk mengganti nama">'+esc(c.nm)+'</td><td>'+ctNum(c.area/1e4,2)+'</td><td>'+ctNum(c.zlo,1)+'</td><td>'+ctNum(c.vol,0)+'</td></tr>';
 const ta=r.C.reduce((s,c)=>s+c.area,0),tv=r.C.reduce((s,c)=>s+c.vol,0);h+='<tr style="text-align:right;border-top:2px solid #cfd6e0;font-weight:600"><td></td><td style="text-align:left">Jumlah</td><td>'+ctNum(ta/1e4,2)+'</td><td></td><td>'+ctNum(tv,0)+'</td></tr></table>';
 if(r.un>0)h+='<div class="hint">'+ctNum(r.un/1e4,2)+' ha lainnya mengalir keluar tepi data lewat lereng tanpa alur (di bawah ambang) dan tidak diberi warna.</div>';
 return h+'<div class="hint">Limpasan = koefisien '+ctNum(+CTM.c,2)+' × hujan '+ctNum(+CTM.rain)+' mm × luas. Angka perkiraan untuk ukuran pompa / sump, bukan pengganti kajian hidrologi.</div>';}
function ctBtn(){for(const id of ['ctdel','ctly']){const e=$(id);if(e)e.disabled=!CTM.res;}const p=$('ctpk');if(p){p.classList.toggle('on',CTM.pick);p.innerHTML=CTM.pick?'&#10003; Selesai memilih titik':'&#9678; Pilih titik keluaran di 3D';}const n=$('ctpn');if(n)n.textContent=CTM.pts.length?CTM.pts.length+' titik keluaran':'';}
function ctRun(){const e=$('ctres');CTM.src=$('ctsrc').value;CTM.cell=+$('ctcl').value||0;CTM.fill=+$('ctfl').value||0;CTM.thr=+$('ctth').value||0;CTM.rain=+$('ctrn').value||0;CTM.c=+$('ctc').value||0;try{ctCalc();ctMesh();CTM.on=true;e.innerHTML=ctHtml();}catch(err){CTM.res=null;ctDrop();e.innerHTML='<div class="warn">&#9888; '+esc(err.message)+'</div>';}ctBtn();legend();}
function ctClear(){CTM.res=null;ctDrop();const e=$('ctres');if(e)e.innerHTML='';ctBtn();try{legend();}catch(_){}}
function ctPick(on){CTM.pick=on===undefined?!CTM.pick:!!on;cv.style.cursor=CTM.pick?'crosshair':'';ctBtn();}
{let dn=null;cv.addEventListener('pointerdown',e=>{if(CTM.pick&&e.button===0)dn=[e.clientX,e.clientY];},true);cv.addEventListener('pointerup',e=>{if(!CTM.pick||!dn||e.button!==0)return;const mv=Math.hypot(e.clientX-dn[0],e.clientY-dn[1]);dn=null;if(mv>4||e.target!==cv&&e.target.tagName!=='CANVAS')return;let p=null;try{p=hitTopo(e);}catch(_){}if(!p)return;CTM.pts.push([p[0],p[1]]);if($('ctsrc'))ctRun();},true);
 addEventListener('keydown',e=>{if(CTM.pick&&e.key==='Escape')ctPick(false);});}
function ctWin(){let w=$('ctw');if(w)return w;w=document.createElement('div');w.id='ctw';w.className='flw win';w.style.width='400px';
 w.innerHTML='<div class="flh"><b><span class="cr">Desain &#8250; </span>Catchment area</b><span class="sp"></span><button class="x">&#10005;</button></div><div class="flb">'+
 '<div class="hint">Daerah tangkapan air: ke mana air hujan mengalir dan seberapa luas area yang bermuara ke pit, sump, atau titik yang Anda pilih.</div>'+
 '<div class="fl"><label>Permukaan</label><select id="ctsrc" style="flex:1;min-width:0"></select></div>'+
 '<div class="fl"><label title="Cekungan yang lebih dalam dari nilai ini dianggap cekungan nyata (pit, sump): air berakhir di sana. Yang lebih dangkal dianggap cacat data dan dilewati air.">Isi cekungan s/d</label><input type="number" id="ctfl" step="any" min="0" style="width:64px"><span>m</span><label style="margin-left:10px" title="Jumlah sel di hulu agar sebuah sel disebut alur air. Kosong = otomatis.">Ambang alur</label><input type="number" id="ctth" step="1" min="1" placeholder="otomatis" style="width:76px"><span>sel</span></div>'+
 '<div class="fl"><label>Ukuran sel</label><input type="number" id="ctcl" step="any" min="0" placeholder="otomatis" style="width:76px"><span>m</span><label style="margin-left:10px">Transparansi</label><input type="range" id="ctop" min="0.15" max="1" step="0.05" style="flex:1;min-width:60px"></div>'+
 '<div class="fl"><label title="Hujan rencana untuk perkiraan volume limpasan">Hujan</label><input type="number" id="ctrn" step="any" min="0" style="width:64px"><span>mm</span><label style="margin-left:10px" title="Koefisien limpasan: bagian hujan yang menjadi aliran permukaan (0–1)">Koef. limpasan</label><input type="number" id="ctc" step="0.05" min="0" max="1" style="width:60px"></div>'+
 '<div class="fl"><button class="pri" id="ctgo">&#9654; Hitung catchment</button><button class="sm" id="ctly" disabled title="Catchment dan alur air ikut tergambar di Layout peta">Layout peta</button><button class="sm" id="ctdel" disabled>Hapus</button></div>'+
 '<div class="fl"><button class="sm" id="ctpk"></button><span class="hint" id="ctpn" style="margin:0"></span><span style="flex:1"></span><button class="sm" id="ctpx" title="Buang semua titik keluaran pilihan">Buang titik</button></div>'+
 '<div id="ctres"></div></div>';
 const iw=$('iw');(iw&&iw.parentNode?iw.parentNode:document.body).insertBefore(w,iw||null);w.querySelector('.x').onclick=()=>{ctPick(false);winShow(w,false);};try{flDrag(w);}catch(_){}try{dockInit();}catch(_){}
 $('ctgo').onclick=ctRun;$('ctdel').onclick=ctClear;$('ctop').oninput=e=>{CTM.op=+e.target.value;if(CTM.gm)CTM.gm.material.opacity=CTM.op;};$('ctpk').onclick=()=>ctPick();$('ctpx').onclick=()=>{CTM.pts=[];if(CTM.res)ctRun();else ctBtn();};$('ctly').onclick=()=>{try{$('lytg').click();}catch(_){}};return w;}
function ctOpen(){const w=ctWin(),L=ctSurf(),e=$('ctsrc');e.innerHTML=L.map(s=>'<option value="'+esc(s.id)+'">'+esc(s.nm)+'</option>').join('');e.value=L.some(s=>s.id===CTM.src)?CTM.src:(L.length>1?L[1].id:(L[0]?L[0].id:''));
 $('ctfl').value=CTM.fill;$('ctth').value=CTM.thr||'';$('ctcl').value=CTM.cell||'';$('ctop').value=CTM.op;$('ctrn').value=CTM.rain;$('ctc').value=CTM.c;if(!L.length)$('ctres').innerHTML='<div class="warn">Impor topografi dulu.</div>';ctBtn();winShow(w,true);}
/* panel Lapisan */
{const _l=window.layRender;window.layRender=function(){const r=_l.apply(this,arguments);try{const el=$('layb');if(el&&CTM.res){const d=document.createElement('div');d.className='lrow';
 d.innerHTML='<input type="checkbox"'+(CTM.on?' checked':'')+'><i style="background:linear-gradient(90deg,#2f7ed8 33%,#e8590c 33% 66%,#2f9e44 66%)"></i><span class="t">Catchment area &amp; alur air</span><button class="x" title="Hapus">&#10005;</button>';
 d.querySelector('input').onchange=e=>{CTM.on=e.target.checked;if(CTM.g)CTM.g.visible=CTM.on;};d.querySelector('button').onclick=ctClear;el.appendChild(d);}}catch(_){}return r;};}
/* Layout peta: raster catchment + alur air di dalam bingkai, butir legenda di blok judul */
function ctPeta(x,X,Y,f,fr){const r=CTM.res;if(!r||!CTM.on)return;const k=X(1)-X(0);x.save();x.beginPath();x.rect(fr.x,fr.y,fr.w,fr.h);x.clip();x.globalAlpha=Math.min(0.6,CTM.op);x.imageSmoothingEnabled=false;x.drawImage(r.cn,X(r.x0),Y(r.y1),(r.x1-r.x0)*k,(r.y1-r.y0)*k);x.globalAlpha=1;
 const amax=Math.max(1,...r.lines.map(l=>l.a));for(const l of r.lines){const q=l.a/amax;x.strokeStyle=q>=0.35?'#0b3d91':q>=0.08?'#1c7ed6':'#4dabf7';x.lineWidth=(q>=0.35?2.6:q>=0.08?1.8:1.1)*f;x.beginPath();l.p.forEach((p,i)=>i?x.lineTo(X(p[0]),Y(p[1])):x.moveTo(X(p[0]),Y(p[1])));x.stroke();}
 for(const c of r.C){x.fillStyle=c.k==='titik'?'#e03131':'#0b3d91';x.beginPath();x.arc(X(c.xy[0]),Y(c.xy[1]),4*f,0,Math.PI*2);x.fill();x.strokeStyle='#fff';x.lineWidth=1*f;x.stroke();}x.restore();}
function ctLegPeta(x,X0,y,f,w){const r=CTM.res;if(!r||!CTM.on)return y;const T=(t,xx,yy,sz,c,b)=>{x.font=(b?'bold ':'')+(sz*f)+'px Arial';x.fillStyle=c||'#2b3445';x.fillText(t,xx,yy);};
 x.strokeStyle='#1c7ed6';x.lineWidth=2*f;x.beginPath();x.moveTo(X0,y+6*f);x.lineTo(X0+34*f,y+6*f);x.stroke();T('Alur air',X0+44*f,y+10*f,10.5);y+=19*f;T('Catchment area',X0,y+8*f,10,'#1b2a4e',true);T('ha',X0+w,y+8*f,8.5,'#5b6478');x.textAlign='left';y+=14*f;
 for(const c of r.C.slice(0,8)){x.fillStyle=c.col;x.globalAlpha=0.75;x.fillRect(X0,y,22*f,11*f);x.globalAlpha=1;x.strokeStyle='#8a94a3';x.lineWidth=0.6*f;x.strokeRect(X0,y,22*f,11*f);let nm=c.nm;x.font=(9.5*f)+'px Arial';while(x.measureText(nm).width>w-80*f&&nm.length>6)nm=nm.slice(0,-2);T(nm,X0+30*f,y+9*f,9.5);x.textAlign='right';T(ctNum(c.area/1e4,2),X0+w,y+9*f,9.5,'#1b2a4e',true);x.textAlign='left';y+=15*f;}
 if(r.C.length>8){T('+ '+(r.C.length-8)+' catchment lain',X0+30*f,y+9*f,9,'#5b6478');y+=15*f;}return y+4*f;}
{const _d=lyDraw;lyDraw=function(){const r0=_d.apply(this,arguments);try{if(CTM.res&&CTM.on&&LY.v){const cn=$('lycv'),P=PAP[$('lyp').value],x=cn.getContext('2d'),fr=lyFrame(P),S=+$('lyk').value>0?+$('lyk').value:LY.v.S,k=1000*(P[0]/P[2])/S,X=E=>fr.x+fr.w/2+(E-LY.v.cx)*k,Y=N=>fr.y+fr.h/2-(N-LY.v.cy)*k,f=P[0]/1754;ctPeta(x,X,Y,f,fr);x.strokeStyle='#1b2a4e';x.lineWidth=2.2*f;x.strokeRect(fr.x,fr.y,fr.w,fr.h);}}catch(e){console.warn('catchment layout',e);}return r0;};}
{const _p=pjReset;pjReset=function(){try{CTM.pts=[];ctPick(false);ctClear();}catch(_){}return _p.apply(this,arguments);};}
try{window.__PS3.ct={open:ctOpen,surf:()=>ctSurf().map(s=>[s.id,s.nm]),run:(src,o)=>{Object.assign(CTM,o||{});CTM.src=src;ctCalc();ctMesh();legend();const r=CTM.res;return {nx:r.nx,ny:r.ny,cell:r.cell,thr:r.thr,ndep:r.ndep,nshal:r.nshal,area:r.area,un:r.un,lines:r.lines.length,C:r.C.map(c=>({k:c.k,nm:c.nm,area:c.area,zlo:c.zlo,vol:c.vol,xy:c.xy}))};},clear:ctClear,pts:p=>{CTM.pts=p||[];}};}catch(_){}
/* legenda Layout peta: disambung setelah legenda Rainbow */
{const _le=lyLegExtra;lyLegExtra=function(x,X,Y,f,w){let y=Y;try{y=_le.apply(this,arguments);}catch(_){}try{y=ctLegPeta(x,X,y,f,w);}catch(_){}return y;};}
/* demo bab T: catchment area di atas pit final bab B — langkah riil untuk video per fitur (8 Des 2026) */
async function dmSeret(sx,sy,stepFn,n){/* tekan di (sx,sy), geser n langkah; stepFn(k01) memindahkan objek & mengembalikan [x,y] layar baru */
 await dmMove(sx,sy);await dW(200);const c=$('dmoCur');c.classList.add('dn');dmRip();await dW(160);
 for(let i=1;i<=n;i++){const q=stepFn(i/n);if(q)dmoCurAt(q[0],q[1]);await dW(45);}c.classList.remove('dn');await dW(250);}
try{DMCH.push({id:'T',nm:'Catchment area: ke mana air hujan mengalir dan berapa luas yang masuk ke pit',run:async()=>{
 if(!dmPfOk()){await dmCap('Catchment area','Menyiapkan pit final','Memakai topografi & pit final fiktif dari bab B — dibangun cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const S='T · Catchment area';const p0=CTM.pts;try{CTM.pts=[];dmWin();await dmCam([...DP(0,-40),300,1500,0.3],1300);
 await dmCap(S,'Desain → Catchment area','Menghitung arah aliran air hujan di permukaan (metode D8), alur airnya, dan daerah tangkapan (catchment) tiap muara.');
 await dmMenuAtas('Desain',/Catchment area/);await dW(500);
 await dmCap(S,'Permukaan: topografi + pit final','Pilih permukaan yang dihitung. "Topografi + Pit final" = keadaan setelah pit selesai digali, sehingga pit menjadi cekungan yang menampung air.');
 {const ss=ctSurf().find(q=>q.id!=='tp');if(ss)await dmIsi('ctsrc',ss.id,{paksa:true});}
 await dmCap(S,'Isi cekungan, hujan, koefisien','Cekungan lebih dangkal dari 2 m dianggap terisi; hujan 100 mm dengan koefisien limpasan 0,8.');
 await dmIsi('ctfl','2',{paksa:true});await dmIsi('ctrn','100',{paksa:true});await dmIsi('ctc','0.8',{paksa:true});
 await dmClick('#ctgo');await dW(1800);
 await dmShotL('Y01_catchment',S,'Catchment area pit final','Tiap warna = satu daerah tangkapan. Garis biru = alur air (makin tebal makin besar alirannya). Tabel memberi luas (ha), RL terendah, dan volume limpasan untuk hujan yang diisi.');
 await dmCap(S,'Overview hasil','Tiap warna satu catchment; garis biru = alur air.');await dmOrbit(60,5200,0.15);
 await dmCap(S,'Pit sebagai cekungan','Baris "Cekungan" adalah pit: luasnya = area yang airnya berkumpul di lantai pit, dan volume limpasannya = air yang harus dipompa dari sump untuk hujan tersebut.');
 await dmCam([...DP(0,-20),300,820,0.75],1700);await dmOrbit(-45,4200,0.1);await dmShotL('Y02_pit',S,'Air yang masuk ke pit','Catchment pit dilihat miring: alur air turun mengikuti lereng dan jalan menuju lantai pit. Cekungan dangkal (di bawah batas "Isi cekungan s/d") dianggap terisi dan dilewati air.');
 await dmCap(S,'Titik keluaran pilihan','Tombol "Pilih titik keluaran di 3D", lalu klik lokasi sump / gorong-gorong di peta; catchment ke titik itu dihitung tersendiri.');
 await dmCam([...DP(0,-40),300,1500,0.3],1500);await dmClick('#ctpk');
 {const L=(CTM.res.lines||[]).slice().sort((a,b)=>b.a-a.a)[0];if(L){const q=L.p[L.p.length>>1],sp=dmScr(q[0],q[1],q[2]);await dmMove(sp[0],sp[1]);await dW(300);dmRip();await dW(200);CTM.pts=[[q[0],q[1]]];ctRun();ctPick(false);}}
 await dW(1500);await dmShotL('Y03_titik',S,'Catchment ke titik pilihan','Titik keluaran ditempel ke alur terdekat; luas dan limpasan ke titik itu muncul sebagai baris "Titik keluaran" di tabel. Tombol "Layout peta" membawa hasilnya ke peta siap cetak.');
 if($('cpmk')){
  await dmCap(S,'Jadikan poligon','Batas catchment menjadi poligon dengan batas bersama; nama dan luas tiap poligon tampil sebagai label.');await dmClick('#cpmk');await dW(1500);await dmOrbit(40,4000,0.12);
  await dmCap(S,'Edit poligon: seret titik','Titik kuning diseret; catchment tetangga ikut bergeser dan luas dihitung ulang.');await dmClick('#cped');await dW(600);
  {const g=CTM.pg,a=g&&g.A.find(x=>x.L>=0&&x.R>=0&&x.v.length>2&&cpScr(g.V[x.v[x.v.length>>1]],cpZ(g.V[x.v[x.v.length>>1]])));
   if(a){const vi=a.v[a.v.length>>1],p0=g.V[vi].slice(),s0=cpScr(p0,cpZ(p0));await dmSeret(s0[0],s0[1],k=>{g.V[vi]=[p0[0]+28*k,p0[1]+18*k];cpLines();return cpScr(g.V[vi],cpZ(g.V[vi]));},22);cpApply();await dW(900);}}
  await dmShotL('Y04_poligon',S,'Poligon catchment: edit dan ekspor','"Jadikan poligon" lalu "Edit poligon": seret titik kuning untuk membetulkan batas (catchment tetangga ikut bergeser), luas dihitung ulang. Tombol DXF / STR mengekspor poligon dan alur air.');
  await dmClick('#cped');await dW(500);
  await dmCap(S,'Ganti nama poligon','Klik nama di tabel hasil, ketik nama baru, Enter: label, legenda, dan layer DXF ikut berubah.');
  {const td=document.querySelector('#ctres .ctnm');if(td){await dmClick(td,{after:350});const inp=td.querySelector('input');if(inp){await dmIsi(inp,'Sump pit utama',{paksa:true});inp.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));await dW(900);}}}
  await dmCap(S,'Ekspor DXF / STR','Poligon tertutup per layer catchment, alur air, dan titik keluaran.');await dmClick('#cpdx',{noFire:true});await dW(500);
 }
 await dmCap(S,'Layout peta','Catchment, label, dan legenda luas ikut di peta siap cetak.');await dmClick('#ctly',{after:2600});try{lyShow(false);}catch(_){}
 await dmCam([...DP(0,-30),300,1250,0.45],1500);await dmOrbit(90,6500,0.15);
 await dmCap('Selesai','Catchment area','Hasilnya menjadi lapisan sendiri (tampil / sembunyi), ikut tergambar di Layout peta lengkap dengan legenda luasnya.');await dW(2500);}
 finally{try{CTM.pts=p0;ctClear();}catch(_){}dmWin();}}});}catch(e){console.warn('demo T',e);}
