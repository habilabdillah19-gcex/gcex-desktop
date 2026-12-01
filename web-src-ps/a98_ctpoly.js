/* ================= Pit Studio · Catchment → poligon =================
   Batas catchment (raster) dijadikan poligon dengan BATAS BERSAMA: tiap ruas batas (arc) dipakai dua catchment
   yang bersebelahan, jadi menggeser satu titik menggeser kedua poligon — tidak ada celah / tumpang-tindih.
   CTM.pg = {V:[[E,N]], A:[{v:[idx…],L,R}]}  (L / R = indeks catchment di kiri / kanan arah arc, -1 = luar) */
function cpDP(P,tol){if(P.length<3)return P.slice();const keep=new Uint8Array(P.length);keep[0]=keep[P.length-1]=1;const st=[[0,P.length-1]];
 while(st.length){const [a,b]=st.pop();let m=-1,dm=tol;const ax=P[a][0],ay=P[a][1],dx=P[b][0]-ax,dy=P[b][1]-ay,l2=dx*dx+dy*dy;
  for(let k=a+1;k<b;k++){let t=l2?((P[k][0]-ax)*dx+(P[k][1]-ay)*dy)/l2:0;t=t<0?0:t>1?1:t;const d=Math.hypot(P[k][0]-ax-t*dx,P[k][1]-ay-t*dy);if(d>dm){dm=d;m=k;}}
  if(m>=0){keep[m]=1;st.push([a,m],[m,b]);}}return P.filter((_,k)=>keep[k]);}
function cpBuild(){const r=CTM.res;if(!r||!r.lb)throw new Error('Hitung catchment dulu.');const nx=r.nx,ny=r.ny,LB=r.lb,cell=r.cell,W1=nx+1,lab=(i,j)=>i<0||j<0||i>=nx||j>=ny?-1:LB[j*nx+i];
 const adj=new Map(),add=(a,b)=>{let x=adj.get(a);if(!x)adj.set(a,x=[]);x.push(b);x=adj.get(b);if(!x)adj.set(b,x=[]);x.push(a);};
 for(let j=0;j<=ny;j++)for(let i=0;i<nx;i++)if(lab(i,j-1)!==lab(i,j))add(j*W1+i,j*W1+i+1);
 for(let j=0;j<ny;j++)for(let i=0;i<=nx;i++)if(lab(i-1,j)!==lab(i,j))add(j*W1+i,(j+1)*W1+i);
 const ek=(a,b)=>Math.min(a,b)*2+(Math.abs(a-b)===1?0:1),used=new Set(),CH=[];
 const walk=(a,b)=>{const ch=[a,b];used.add(ek(a,b));let p=a,c=b;while(c!==a&&adj.get(c).length===2){const n=adj.get(c),nn=n[0]===p?n[1]:n[0];if(used.has(ek(c,nn)))break;used.add(ek(c,nn));ch.push(nn);p=c;c=nn;}return ch;};
 for(const [a,n] of adj)if(n.length!==2)for(const b of n)if(!used.has(ek(a,b)))CH.push(walk(a,b));
 for(const [a,n] of adj)if(n.length===2)for(const b of n)if(!used.has(ek(a,b)))CH.push(walk(a,b));
 const V=[],A=[],JN=new Map(),xy=c=>{const i=c%W1,j=(c-i)/W1;return [r.x0+i*cell,r.y1-j*cell];},jv=c=>{let k=JN.get(c);if(k===undefined){k=V.length;V.push(xy(c));JN.set(c,k);}return k;},tol=cell*0.9;
 for(const ch of CH){const a=ch[0],b=ch[1],ai=a%W1,aj=(a-ai)/W1,bi=b%W1,bj=(b-bi)/W1;let L,Rr;
  if(bi>ai){L=lab(ai,aj-1);Rr=lab(ai,aj);}else if(bi<ai){L=lab(bi,aj);Rr=lab(bi,aj-1);}else if(bj>aj){L=lab(ai,aj);Rr=lab(ai-1,aj);}else{L=lab(ai-1,bj);Rr=lab(ai,bj);}
  let P=ch.map(xy);const closed=ch[ch.length-1]===ch[0];
  if(closed&&P.length>4){let m=1,dm=0;for(let k=1;k<P.length-1;k++){const d=Math.hypot(P[k][0]-P[0][0],P[k][1]-P[0][1]);if(d>dm){dm=d;m=k;}}P=cpDP(P.slice(0,m+1),tol).concat(cpDP(P.slice(m),tol).slice(1));}else P=cpDP(P,tol);
  const v=[jv(ch[0])];for(let k=1;k<P.length-1;k++){v.push(V.length);V.push(P[k]);}v.push(jv(ch[ch.length-1]));A.push({v,L,R:Rr});}
 CTM.pg={V,A};return CTM.pg;}
/* cincin (ring) sebuah catchment: arc dirangkai dengan catchment itu selalu di kiri → luar berlawanan jarum jam, lubang searah */
function cpRings(l){const g=CTM.pg,S=[];if(!g)return S;for(const a of g.A){if(a.L===l)S.push(a.v);else if(a.R===l)S.push(a.v.slice().reverse());}
 const by=new Map();S.forEach((v,k)=>{let x=by.get(v[0]);if(!x)by.set(v[0],x=[]);x.push(k);});const done=new Uint8Array(S.length),out=[];
 for(let k=0;k<S.length;k++){if(done[k])continue;const ring=[];let c=k;for(;;){done[c]=1;const v=S[c];for(let q=0;q<v.length-1;q++)ring.push(v[q]);const e=v[v.length-1];if(e===S[k][0])break;const nx=(by.get(e)||[]).find(q=>!done[q]);if(nx===undefined)break;c=nx;}if(ring.length>2)out.push(ring);}return out;}
function cpArea(l){const g=CTM.pg;let s=0;for(const a of g.A){const sg=a.L===l?1:a.R===l?-1:0;if(!sg)continue;let t=0;for(let k=0;k<a.v.length-1;k++){const p=g.V[a.v[k]],q=g.V[a.v[k+1]];t+=p[0]*q[1]-q[0]*p[1];}s+=sg*t/2;}return s;}
/* titik di tepi data tidak punya elevasi: ambil dari sel terdekat di dalam */
function cpZ(p){const r=CTM.res;let z=r.fz(p[0],p[1]);if(z===z)return z;for(const m of [0.6,1.2,2.5,5])for(const d of CTD){z=r.fz(p[0]+d[0]*r.cell*m,p[1]+d[1]*r.cell*m);if(z===z)return z;}return r.C[0]?r.C[0].zlo:0;}
/* raster isian digambar ulang dari poligon, supaya 3D dan Layout peta selalu mengikuti poligon (termasuk hasil edit) */
function cpRaster(){const r=CTM.res,g=CTM.pg,s=Math.max(1,Math.min(6,Math.floor(2048/Math.max(r.nx,r.ny)))),cn=r.cn;cn.width=r.nx*s;cn.height=r.ny*s;const x=cn.getContext('2d'),PX=p=>[(p[0]-r.x0)/r.cell*s,(r.y1-p[1])/r.cell*s];
 r.C.forEach((c,l)=>{const R=cpRings(l);if(!R.length)return;x.beginPath();for(const ring of R){ring.forEach((vi,k)=>{const q=PX(g.V[vi]);k?x.lineTo(q[0],q[1]):x.moveTo(q[0],q[1]);});x.closePath();}x.globalAlpha=0.78;x.fillStyle=c.col;x.fill('evenodd');});
 x.globalAlpha=1;x.strokeStyle='#1b2a4e';x.lineWidth=Math.max(1,s*0.55);x.lineJoin='round';for(const a of g.A){if(a.L<0&&a.R<0)continue;x.beginPath();a.v.forEach((vi,k)=>{const q=PX(g.V[vi]);k?x.lineTo(q[0],q[1]):x.moveTo(q[0],q[1]);});x.stroke();}}
function cpLines(){const r=CTM.res,g=CTM.pg;if(CTM.pgG){if(CTM.pgG.parent)CTM.pgG.parent.remove(CTM.pgG);CTM.pgG.traverse(o=>{try{LBLS.delete(o);}catch(_){}try{if(o.geometry)o.geometry.dispose();if(o.material)o.material.dispose();}catch(_){}});CTM.pgG=null;}if(!r||!g||!CTM.g)return;
 const G=new THREE.Group(),P=[],Z=g.V.map(cpZ);for(const a of g.A){if(a.L<0&&a.R<0)continue;for(let k=0;k<a.v.length-1;k++){const p=g.V[a.v[k]],q=g.V[a.v[k+1]],va=V(p[0],p[1],Z[a.v[k]]+1.1),vb=V(q[0],q[1],Z[a.v[k+1]]+1.1);P.push(va.x,va.y,va.z,vb.x,vb.y,vb.z);}}
 const lg=new THREE.BufferGeometry();lg.setAttribute('position',new THREE.Float32BufferAttribute(P,3));const ln=new THREE.LineSegments(lg,new THREE.LineBasicMaterial({color:0x1b2a4e,depthTest:false,transparent:true}));ln.renderOrder=9;G.add(ln);
 if(CTM.ed){const Q=[],used=new Uint8Array(g.V.length);for(const a of g.A)if(a.L>=0||a.R>=0)for(const vi of a.v)used[vi]=1;g.V.forEach((p,i)=>{if(!used[i])return;const v=V(p[0],p[1],Z[i]+1.3);Q.push(v.x,v.y,v.z);});
  const pg=new THREE.BufferGeometry();pg.setAttribute('position',new THREE.Float32BufferAttribute(Q,3));const pt=new THREE.Points(pg,new THREE.PointsMaterial({color:0xffd43b,size:7,sizeAttenuation:false,depthTest:false,transparent:true}));pt.renderOrder=10;G.add(pt);}
 CTM.g.add(G);CTM.pgG=G;}
/* luas & limpasan tabel diambil dari poligon */
function cpApply(){const r=CTM.res;if(!r||!CTM.pg)return;r.C.forEach((c,l)=>{c.area=Math.max(0,cpArea(l));c.vol=c.area*(+CTM.rain||0)/1000*(+CTM.c||0);});cpRaster();ctMesh();cpLines();const e=$('ctres');if(e)e.innerHTML=ctHtml();ctBtn();try{legend();}catch(_){}try{if(LY.v)lyDraw();}catch(_){}}
function cpMake(){const e=$('ctres');try{cpBuild();CTM.ed=false;cpApply();}catch(err){CTM.pg=null;if(e)e.insertAdjacentHTML('afterbegin','<div class="warn">&#9888; '+esc(err.message)+'</div>');}}
function cpEdit(on){CTM.ed=on===undefined?!CTM.ed:!!on;if(CTM.ed)ctPick(false);cv.style.cursor=CTM.ed?'default':'';cpLines();ctBtn();}
/* ekspor */
function cpLayer(c){return ('CATCH_'+c.nm.replace(/\(.*$/,'').trim()).toUpperCase().replace(/[^A-Z0-9]+/g,'_').replace(/_+$/,'');}
function cpDxf(){const r=CTM.res,g=CTM.pg;let d=dxfHead();const pl=(ly,P,cl)=>{d+='0\nPOLYLINE\n8\n'+ly+'\n66\n1\n70\n'+(cl?9:8)+'\n10\n0\n20\n0\n30\n0\n';for(const p of P)d+='0\nVERTEX\n8\n'+ly+'\n10\n'+p[0].toFixed(3)+'\n20\n'+p[1].toFixed(3)+'\n30\n'+p[2].toFixed(3)+'\n70\n32\n';d+='0\nSEQEND\n8\n'+ly+'\n';};
 r.C.forEach((c,l)=>{for(const ring of cpRings(l))pl(cpLayer(c),ring.map(vi=>[g.V[vi][0],g.V[vi][1],cpZ(g.V[vi])]),true);});for(const ln of r.lines)pl('ALUR_AIR',ln.p,false);
 for(const c of r.C)d+='0\nPOINT\n8\nTITIK_KELUARAN\n10\n'+c.xy[0].toFixed(3)+'\n20\n'+c.xy[1].toFixed(3)+'\n30\n'+c.xy[2].toFixed(3)+'\n';return d+'0\nENDSEC\n0\nEOF\n';}
function cpStr(){const r=CTM.res,g=CTM.pg,L=[pjName()+','+new Date().toLocaleDateString('en-GB')+',catchment area,ssi_styles:survey.ssi','0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000'];
 r.C.forEach((c,l)=>{for(const ring of cpRings(l)){for(const vi of ring.concat([ring[0]])){const p=g.V[vi];L.push((l+1)+', '+p[1].toFixed(3)+', '+p[0].toFixed(3)+', '+cpZ(p).toFixed(3)+', '+c.nm.replace(/,/g,' ')+', '+(c.area/1e4).toFixed(2)+' ha');}L.push('0, 0.000, 0.000, 0.000,');}});
 for(const ln of r.lines){for(const p of ln.p)L.push('900, '+p[1].toFixed(3)+', '+p[0].toFixed(3)+', '+p[2].toFixed(3)+', alur air');L.push('0, 0.000, 0.000, 0.000,');}L.push('0, 0.000, 0.000, 0.000, END');return L.join('\r\n')+'\r\n';}
/* edit di 3D: seret titik = geser, klik dua kali pada garis = tambah titik, Shift+klik titik = hapus */
function cpScr(p,z){const v=W.localToWorld(V(p[0],p[1],z)).project(C),b=R.domElement.getBoundingClientRect();return v.z>1?null:[(v.x+1)/2*b.width+b.left,(1-v.y)/2*b.height+b.top];}
function cpNear(e,tolPx){const g=CTM.pg;let best=-1,bd=tolPx;const seen=new Uint8Array(g.V.length);for(const a of g.A){if(a.L<0&&a.R<0)continue;for(const vi of a.v){if(seen[vi])continue;seen[vi]=1;const s=cpScr(g.V[vi],cpZ(g.V[vi]));if(!s)continue;const d=Math.hypot(s[0]-e.clientX,s[1]-e.clientY);if(d<bd){bd=d;best=vi;}}}return best;}
function cpDel(vi){const g=CTM.pg;for(const a of g.A){const k=a.v.indexOf(vi);if(k<=0||k>=a.v.length-1)continue;if(a.v.length<=(a.v[0]===a.v[a.v.length-1]?4:2))return false;a.v.splice(k,1);return true;}return false;}
function cpIns(e){const g=CTM.pg;let best=null,bd=9;for(const a of g.A){if(a.L<0&&a.R<0)continue;let s0=cpScr(g.V[a.v[0]],cpZ(g.V[a.v[0]]));for(let k=0;k<a.v.length-1;k++){const s1=cpScr(g.V[a.v[k+1]],cpZ(g.V[a.v[k+1]]));if(s0&&s1){const dx=s1[0]-s0[0],dy=s1[1]-s0[1],l2=dx*dx+dy*dy;let t=l2?((e.clientX-s0[0])*dx+(e.clientY-s0[1])*dy)/l2:0;t=t<0.05?0.05:t>0.95?0.95:t;const d=Math.hypot(e.clientX-s0[0]-t*dx,e.clientY-s0[1]-t*dy);if(d<bd){bd=d;best={a,k,t};}}s0=s1;}}
 if(!best)return false;const p=g.V[best.a.v[best.k]],q=g.V[best.a.v[best.k+1]];g.V.push([p[0]+(q[0]-p[0])*best.t,p[1]+(q[1]-p[1])*best.t]);best.a.v.splice(best.k+1,0,g.V.length-1);return true;}
{let drag=-1,moved=false;const stop=e=>{e.stopPropagation();e.preventDefault();};
 cv.addEventListener('pointerdown',e=>{if(!CTM.ed||!CTM.pg||e.button!==0)return;const vi=cpNear(e,11);if(vi<0)return;stop(e);if(e.shiftKey){if(cpDel(vi))cpApply();return;}drag=vi;moved=false;CT.enabled=false;try{cv.setPointerCapture(e.pointerId);}catch(_){}},true);
 cv.addEventListener('pointermove',e=>{if(drag<0)return;stop(e);let p=null;try{p=hitTopo(e);}catch(_){}if(!p)return;CTM.pg.V[drag]=[p[0],p[1]];moved=true;cpLines();},true);
 const end=e=>{if(drag<0)return;stop(e);drag=-1;CT.enabled=true;try{cv.releasePointerCapture(e.pointerId);}catch(_){}if(moved)cpApply();};cv.addEventListener('pointerup',end,true);cv.addEventListener('pointercancel',end,true);
 cv.addEventListener('dblclick',e=>{if(!CTM.ed||!CTM.pg)return;if(cpIns(e)){stop(e);cpApply();}},true);addEventListener('keydown',e=>{if(CTM.ed&&e.key==='Escape')cpEdit(false);});}
/* tombol di jendela Catchment area */
{const _w=ctWin;ctWin=function(){const had=!!$('ctw'),w=_w.apply(this,arguments);if(!had){const d=document.createElement('div');d.innerHTML='<div class="fl"><button class="sm" id="cpmk" title="Batas catchment dijadikan poligon; tepi bergerigi dihaluskan. Batas dua catchment yang bersebelahan memakai titik yang sama.">&#11042; Jadikan poligon</button><button class="sm" id="cped"></button><span style="flex:1"></span><button class="sm" id="cpdx" title="Poligon catchment (polyline 3D tertutup, satu layer per catchment) + alur air + titik keluaran">DXF</button><button class="sm" id="cpst" title="String Surpac: satu nomor string per catchment, alur air = string 900">STR</button></div><div class="hint" id="cphn" style="display:none">Edit: <b>seret</b> titik kuning untuk menggeser batas (catchment tetangga ikut) · <b>klik dua kali</b> pada garis = tambah titik · <b>Shift+klik</b> titik = hapus · Esc selesai. "Jadikan poligon" lagi = kembali ke batas hasil hitungan.</div>';
  const res=$('ctres');while(d.firstChild)res.parentNode.insertBefore(d.firstChild,res);$('cpmk').onclick=cpMake;$('cped').onclick=()=>cpEdit();$('cpdx').onclick=()=>dl(cpDxf(),pjName()+'_catchment_'+today()+'.dxf');$('cpst').onclick=()=>dl(cpStr(),pjName()+'_catchment_'+today()+'.str');}return w;};}
{const _b=ctBtn;ctBtn=function(){const r=_b.apply(this,arguments);const mk=$('cpmk');if(mk){mk.disabled=!CTM.res;for(const id of ['cped','cpdx','cpst'])$(id).disabled=!(CTM.res&&CTM.pg);const b=$('cped');b.classList.toggle('on',!!CTM.ed);b.innerHTML=CTM.ed?'&#10003; Selesai edit':'&#9998; Edit poligon';$('cphn').style.display=CTM.ed?'':'none';}return r;};}
{const _h=ctHtml;ctHtml=function(){let h=_h.apply(this,arguments);if(h&&CTM.pg&&CTM.res){const n=CTM.res.C.reduce((s,c,l)=>s+cpRings(l).length,0);h+='<div class="hint">&#11042; Luas dan limpasan dihitung dari <b>poligon</b> ('+n+' poligon; tepi dihaluskan'+(CTM.ed?', sedang diedit':'')+').</div>';}return h;};}
{const _c=ctCalc;ctCalc=function(){CTM.pg=null;CTM.ed=false;CTM.pgG=null;return _c.apply(this,arguments);};}
{const _x=ctClear;ctClear=function(){CTM.pg=null;CTM.ed=false;CTM.pgG=null;cv.style.cursor='';return _x.apply(this,arguments);};}
try{Object.assign(window.__PS3.ct,{poly:()=>{cpBuild();const a0=CTM.res.C.map(c=>c.area);cpApply();return {nv:CTM.pg.V.length,na:CTM.pg.A.length,C:CTM.res.C.map((c,l)=>({nm:c.nm,grid:a0[l],poly:c.area,rings:cpRings(l).length}))};},dxf:cpDxf,str:cpStr,edit:cpEdit,move:(vi,p)=>{CTM.pg.V[vi]=p;cpApply();return CTM.res.C.map(c=>c.area);},arcs:()=>CTM.pg.A.map(a=>({v:a.v,L:a.L,R:a.R})),vx:i=>CTM.pg.V[i],scr:i=>cpScr(CTM.pg.V[i],cpZ(CTM.pg.V[i]))});}catch(_){}

/* ================= label nama & luas, hapus titik, simpan ke project ================= */
function cpIn(l,p){const g=CTM.pg;let c=false;for(const ring of cpRings(l))for(let k=0,j=ring.length-1;k<ring.length;j=k++){const a=g.V[ring[k]],b=g.V[ring[j]];if((a[1]>p[1])!==(b[1]>p[1])&&p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0])c=!c;}return c;}
/* titik label: titik berat poligon; kalau jatuh di luar (poligon melengkung) pakai titik keluarannya */
function cpLabPos(l){const g=CTM.pg,R=cpRings(l);let A=0,cx=0,cy=0;
 for(const ring of R){let a=0,x=0,y=0;for(let k=0;k<ring.length;k++){const p=g.V[ring[k]],q=g.V[ring[(k+1)%ring.length]],f=p[0]*q[1]-q[0]*p[1];a+=f;x+=(p[0]+q[0])*f;y+=(p[1]+q[1])*f;}if(Math.abs(a)<1e-9)continue;A+=a/2;cx+=x/6;cy+=y/6;}
 const c=CTM.res.C[l];if(Math.abs(A)<1e-9)return [c.xy[0],c.xy[1]];const p=[cx/A,cy/A];return cpIn(l,p)?p:[c.xy[0],c.xy[1]];}
function cpLabCv(c){const cn=document.createElement('canvas'),x=cn.getContext('2d'),t2=ctNum(c.area/1e4,2)+' ha';
 x.font='600 26px Inter,Arial';const w=Math.ceil(Math.max(x.measureText(c.nm).width,x.measureText(t2).width))+18;cn.width=w;cn.height=62;
 const q=cn.getContext('2d');q.textAlign='center';q.lineJoin='round';q.lineWidth=6;
 q.font='600 26px Inter,Arial';q.strokeStyle='rgba(255,255,255,.85)';q.strokeText(c.nm,w/2,26);q.fillStyle='#1b2a4e';q.fillText(c.nm,w/2,26);
 q.font='600 24px Inter,Arial';q.strokeStyle='rgba(255,255,255,.85)';q.strokeText(t2,w/2,55);q.fillStyle=c.col;q.fillText(t2,w/2,55);return cn;}
function cpLabs(G){const r=CTM.res;if(!CTM.lab)return;r.C.forEach((c,l)=>{const p=cpLabPos(l),cn=cpLabCv(c),
  s=new THREE.Sprite(new THREE.SpriteMaterial({map:new THREE.CanvasTexture(cn),sizeAttenuation:false,depthTest:false,transparent:true}));
  const sz=0.055,w=sz*cn.width/cn.height;s.scale.set(w,sz,1);s.userData.lb=[w,sz];s.center.set(0,0);s.position.copy(V(p[0],p[1],cpZ(p)+2));s.renderOrder=Math.max(9,24-l);G.add(s);try{LBLS.add(s);}catch(_){}});}
function cpPetaLab(x,X,Y,f){const r=CTM.res;if(!r||!CTM.pg||!CTM.lab)return;x.textAlign='center';x.lineJoin='round';const B=[];
 r.C.forEach((c,l)=>{const p=cpLabPos(l),px=X(p[0]),py=Y(p[1]);x.font='bold '+(10*f)+'px Arial';const hw=Math.max(x.measureText(c.nm).width,34*f)/2+2*f,bx=[px-hw,py-10*f,px+hw,py+14*f];if(B.some(q=>bx[0]<q[2]&&bx[2]>q[0]&&bx[1]<q[3]&&bx[3]>q[1]))return;B.push(bx);x.lineWidth=3.2*f;x.strokeStyle='rgba(255,255,255,.88)';x.strokeText(c.nm,px,py);x.fillStyle='#1b2a4e';x.fillText(c.nm,px,py);
  const t=ctNum(c.area/1e4,2)+' ha';x.font='bold '+(9.5*f)+'px Arial';x.strokeText(t,px,py+11*f);x.fillStyle=c.col;x.fillText(t,px,py+11*f);});x.textAlign='left';}
{const _p=ctPeta;ctPeta=function(x,X,Y,f,fr){const r=_p.apply(this,arguments);try{if(CTM.res&&CTM.on&&CTM.pg){x.save();x.beginPath();x.rect(fr.x,fr.y,fr.w,fr.h);x.clip();cpPetaLab(x,X,Y,f);x.restore();}}catch(e){console.warn('label catchment',e);}return r;};}
{const _l=cpLines;cpLines=function(){const r=_l.apply(this,arguments);try{if(CTM.pgG&&CTM.pg)cpLabs(CTM.pgG);}catch(e){console.warn('label catchment',e);}return r;};}
/* ganti nama poligon lewat tabel hasil */
function cpRename(l,nm){const c=CTM.res&&CTM.res.C[l];if(!c)return;nm=String(nm||'').trim();if(!nm||nm===c.nm)return;c.nm=nm;cpApply();}
{const res=()=>$('ctres');document.addEventListener('click',e=>{const td=e.target.closest&&e.target.closest('.ctnm');if(!td||!res()||!res().contains(td)||td.querySelector('input'))return;
  const l=+td.dataset.l,old=td.textContent;td.innerHTML='<input type="text" style="width:100%;font:inherit" value="'+esc(old)+'">';const i=td.querySelector('input');i.focus();i.select();
  const ok=()=>{const v=i.value;i.onblur=null;if(v.trim()&&v!==old)cpRename(l,v);else{td.textContent=old;}};
  i.onblur=ok;i.onkeydown=ev=>{if(ev.key==='Enter'){ev.preventDefault();i.blur();}else if(ev.key==='Escape'){i.onblur=null;td.textContent=old;}ev.stopPropagation();};},true);}
/* hapus titik: titik tengah arc dibuang; titik sambungan dua arc dibuang dengan menyatukan kedua arc */
{const _d=cpDel;cpDel=function(vi){const g=CTM.pg;if(_d.call(this,vi))return true;
 const E=[];g.A.forEach((a,i)=>{if(a.v[0]===vi)E.push([i,0]);if(a.v[a.v.length-1]===vi)E.push([i,1]);});
 if(E.length===2&&E[0][0]===E[1][0]){const a=g.A[E[0][0]];if(a.v.length<5)return false;a.v=a.v.slice(1).concat([a.v[1]]);return true;}
 if(E.length!==2)return false;const a=g.A[E[0][0]],b=g.A[E[1][0]];
 if(E[0][1]===0){a.v.reverse();const t=a.L;a.L=a.R;a.R=t;}
 if(E[1][1]===1){b.v.reverse();const t=b.L;b.L=b.R;b.R=t;}
 if(a.L!==b.L||a.R!==b.R)return false;a.v=a.v.concat(b.v.slice(1));g.A.splice(g.A.indexOf(b),1);return true;};}
{let hov=null;cv.addEventListener('pointermove',e=>{if(CTM.ed)hov=e;},true);
 addEventListener('keydown',e=>{if(!CTM.ed||!CTM.pg||(e.key!=='Delete'&&e.key!=='Backspace'))return;const t=e.target;if(t&&(t.tagName==='INPUT'||t.tagName==='TEXTAREA'||t.isContentEditable))return;
  if(!hov)return;const vi=cpNear(hov,14);if(vi<0)return;e.preventDefault();if(cpDel(vi))cpApply();});}
/* simpan / buka lewat file project */
function ctSave(){if(!CTM.res)return null;if(!CTM.pg){try{cpBuild();}catch(_){return null;}}
 const r=CTM.res,g=CTM.pg,F=v=>+v.toFixed(3);
 return {o:{src:CTM.src,cell:CTM.cell,fill:CTM.fill,thr:CTM.thr,rain:CTM.rain,c:CTM.c,op:CTM.op,on:CTM.on,lab:CTM.lab,pts:CTM.pts},
  grid:[r.x0,r.y0,r.x1,r.y1,r.cell,r.nx,r.ny],inf:[r.src,r.nv,r.thr,r.fill,r.ndep,r.nshal,r.area,r.un],
  C:r.C.map(c=>({k:c.k,nm:c.nm,col:c.col,area:c.area,zlo:c.zlo,xy:c.xy.map(F),dep:c.dep})),
  L:r.lines.map(l=>({a:l.a,p:l.p.map(q=>q.map(F))})),V:g.V.map(q=>[F(q[0]),F(q[1])]),A:g.A.map(a=>[a.L,a.R,a.v])};}
function ctRestore(d){if(!d||!d.V)return;Object.assign(CTM,d.o||{});
 const S=ctSurf().find(q=>q.id===CTM.src),fz=S?S.z:((x,y)=>topoZ(x,y)),G=d.grid,I=d.inf;
 CTM.res={src:I[0],x0:G[0],y0:G[1],x1:G[2],y1:G[3],cell:G[4],nx:G[5],ny:G[6],nv:I[1],thr:I[2],fill:I[3],ndep:I[4],nshal:I[5],area:I[6],un:I[7],
  C:d.C,lines:d.L,cn:document.createElement('canvas'),fz,lb:null};

 CTM.res.C.forEach(c=>{c.vol=c.area*(+CTM.rain||0)/1000*(+CTM.c||0);}); CTM.pg={V:d.V,A:d.A.map(a=>({L:a[0],R:a[1],v:a[2]}))};CTM.ed=false;CTM.pgG=null;
 cpRaster();ctMesh();cpLines();const had=!!$('ctw'),w=ctWin();if(!had){try{winShow(w,false);}catch(_){}}const e=$('ctres');if(e)e.innerHTML=ctHtml();ctBtn();try{legend();}catch(_){}}
/* tombol label */
{const _w=ctWin;ctWin=function(){const had=!!$('ctw'),w=_w.apply(this,arguments);if(!had){const h=$('cphn');
  h.insertAdjacentHTML('beforebegin','<div class="fl" id="cplr"><label title="Nama poligon dan luasnya ditampilkan di 3D dan di Layout peta. Klik nama di tabel untuk menggantinya."><input type="checkbox" id="cplb" checked> Label nama &amp; luas poligon</label></div>');
  $('cplb').onchange=ev=>{CTM.lab=ev.target.checked;cpLines();try{if(LY.v)lyDraw();}catch(_){}};}return w;};}
{const _b=ctBtn;ctBtn=function(){const r=_b.apply(this,arguments);const l=$('cplr');if(l){l.style.display=CTM.pg?'':'none';const c=$('cplb');if(c)c.checked=!!CTM.lab;}return r;};}
try{Object.assign(window.__PS3.ct,{save:ctSave,restore:ctRestore,rename:cpRename,del:vi=>{const ok=cpDel(vi);if(ok)cpApply();return ok;},lab:v=>{CTM.lab=v;cpLines();},labpos:l=>cpLabPos(l)});}catch(_){}
