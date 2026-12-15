/* a102: Pit Schedule sebagai JENDELA POPUP + blok strip tidak hilang + PERMUKAAN JADWAL per periode (14 Des 2026, pemilik:
   "Panel ini terlalu ramai! buat saja jadi popup seperti di Surpac/Minex. … strip block di 3D hilang … surface schedulling yang berubah seperti pada demo")
   1) Popup: #schw mengambang di atas 3D (geser lewat kepala, ubah ukuran di sudut, ▁ perkecil); langkah 1–4 menjadi TAB, hanya satu
      langkah tampil. Properti tinggal ringkasan. Jadwal → "Pit Schedule sebagai popup" (centang) mengembalikan cara lama. Demo memakai tata letak lama.
   2) Blok strip tidak hilang: menutup popup tidak lagi menyembunyikan blok / rencana di 3D; ✕ lini waktu hanya menutup lini waktu;
      bila tampilan rencana dimatikan, blok tambang biasa tampil lagi; Jalankan menyalakan lagi lapisan blok yang tersimpan mati / hampir transparan.
      Jadwal → "Tampilkan jadwal di 3D" untuk menyembunyikan dengan sengaja.
   3) Tampilan 3D rencana (Klik blok / Otomatis): ▦ Blok | ◩ Permukaan. Permukaan = topografi yang diturunkan oleh blok yang selesai s/d
      periode terpilih; warna = kelas material (HG merah, LG hijau, waste cokelat, kelas dari Block model); periode terpilih terang, periode
      sebelumnya pudar, belum digali = warna topografi. Pilih periode di lini waktu (◀ ▶ / klik kartu) atau ▶ putar. */
const SPOP={on:true,pos:null,vis:true};
try{SPOP.on=localStorage.getItem('psSchPop')!=='0';SPOP.pos=JSON.parse(localStorage.getItem('psSchPopPos')||'null');}catch(_){}
PL.vw='blok';/* audit: tidak diingat antar-sesi — sesudah Jalankan blok selalu tampil dulu */
function spopDemo(){return typeof DMO!=='undefined'&&DMO.on;}
function spopAktif(){let sh=true;try{sh=SH.on;}catch(_){}return SPOP.on&&sh&&!spopDemo();}
(function(){const st=document.createElement('style');st.id='spopcss';st.textContent=
`#schw.schpop{position:fixed!important;right:auto!important;bottom:auto!important;z-index:60;width:560px;height:auto;min-width:430px;min-height:180px;max-width:calc(100vw - 16px);max-height:calc(100vh - 96px);resize:both;overflow:hidden;display:flex;flex-direction:column;background:#F7F5F0;border:1px solid #1C2733;border-radius:3px;box-shadow:0 10px 32px rgba(16,24,40,.35);margin:0!important;font:12px "Segoe UI",system-ui,Arial,sans-serif}
#schw.schpop>#schh{display:flex;align-items:center;gap:6px;background:#1C2733;color:#fff;cursor:move;user-select:none;padding:5px 8px;border-bottom:2px solid #2B5F9E;flex:none}
#schw.schpop>#schh *{color:#fff}#schw.schpop>#schh .dkb{display:none!important}
#schw.schpop>#schh button{background:transparent!important;border:0!important;border-radius:2px!important;padding:0 6px!important;height:20px;cursor:pointer;box-shadow:none!important}#schw.schpop>#schh button:hover{background:#2d3d4f!important}
#schw.schpop #schbd{flex:1 1 auto;overflow:auto;min-height:0;padding:6px 10px 10px;max-height:none!important}
#schw.schpop .uxs>.uxh{display:none!important}#schw.schpop .uxs:not(.open){display:none!important}#schw.schpop .uxs{border:0!important;margin:0!important;background:transparent!important;box-shadow:none!important}
#schtabs{display:none}#schw.schpop #schtabs{display:flex;flex:none;gap:0;background:#EDEBE6;border-bottom:1px solid #D3CDC1;padding:4px 6px 0}
#schtabs button{flex:1 1 0;min-width:0;display:flex;flex-direction:column;align-items:flex-start;gap:1px;padding:4px 8px 5px;margin:0 2px -1px 0;background:#E4E1DA;border:1px solid #D3CDC1;border-bottom:0;border-radius:3px 3px 0 0;cursor:pointer;color:#1C2733;text-align:left;font:12px "Segoe UI",system-ui,Arial,sans-serif}
#schtabs button b{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:100%}#schtabs button small{color:#6c757d;font-size:10.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:100%}
#schtabs button.on{background:#F7F5F0;box-shadow:inset 0 3px 0 #B5893E;position:relative;z-index:1}#schtabs button.done b::after{content:" ✓";color:#2f9e44}#schtabs i{font-style:normal;display:inline-block;min-width:16px;padding:0 4px;margin-right:4px;border-radius:2px;background:#2B5F9E;color:#fff;text-align:center;font-size:11px}
#schw.schpop.spmin{height:auto!important;min-height:0;resize:none}#schw.schpop.spmin>:not(#schh){display:none!important}
.plvw{display:inline-flex;border:1px solid #c5ccd8;border-radius:4px;overflow:hidden;vertical-align:middle}.plvw button{border:0!important;border-radius:0!important;background:#f6f7fa!important;color:#1C2733!important;padding:1px 8px!important;font-weight:600;cursor:pointer}.plvw button+button{border-left:1px solid #c5ccd8!important}.plvw button.on{background:#2B5F9E!important;color:#fff!important}
.plvl{display:inline-flex;gap:8px;align-items:center;color:#495057}.plvl i{display:inline-block;width:10px;height:10px;margin-right:3px;vertical-align:-1px;border:1px solid rgba(0,0,0,.15)}
#plvwr{display:flex;flex-wrap:wrap;gap:4px 8px;align-items:center;margin:2px 0 6px;padding:5px 6px;border:1px solid #D3CDC1;border-radius:3px;background:#fff}`;document.head.appendChild(st);})();

/* ---------- 1) popup ---------- */
function spopSave(){try{localStorage.setItem('psSchPop',SPOP.on?'1':'0');if(SPOP.pos)localStorage.setItem('psSchPopPos',JSON.stringify(SPOP.pos));}catch(_){}}
function spopPos(){const w=$('schw');if(!w)return;const r=w.getBoundingClientRect(),W0=r.width||600,H0=r.height||500;let x,y;
 if(SPOP.pos){x=SPOP.pos[0];y=SPOP.pos[1];}else{let c={left:250,top:70,right:innerWidth-10,width:innerWidth-260};try{const q=$('cv').getBoundingClientRect();if(q.width>0)c=q;}catch(_){}x=innerWidth-W0-8;y=c.top+6;/* di atas panel Properti (kini hanya ringkasan) → 3D tetap terlihat */}
 x=Math.max(4,Math.min(innerWidth-120,x));y=Math.max(4,Math.min(innerHeight-40,y));w.style.setProperty('left',x+'px','important');w.style.setProperty('top',y+'px','important');}
function spopHead(){const w=$('schw'),h=$('schh');if(!w||!h||h._sp)return;h._sp=1;
 const mk=(id,t,tt,f)=>{const b=document.createElement('button');b.id=id;b.innerHTML=t;b.title=tt;b.onclick=e=>{e.stopPropagation();f();};const x=$('schx');h.insertBefore(b,x||null);return b;};
 mk('spmn','&#9601;','Perkecil / buka (popup tinggal judul, 3D bebas diklik)',()=>spopMin());
 mk('spdk','&#8677;','Tempel ke panel Properti (cara lama)',()=>spopSet(false));
 h.addEventListener('mousedown',e=>{if(!w.classList.contains('schpop')||e.button!==0||e.target.closest('button,select,input,label,a'))return;const r=w.getBoundingClientRect(),d=[e.clientX-r.left,e.clientY-r.top];e.preventDefault();
  const mv=u=>{const x=Math.max(0,Math.min(innerWidth-80,u.clientX-d[0])),y=Math.max(0,Math.min(innerHeight-30,u.clientY-d[1]));w.style.setProperty('left',x+'px','important');w.style.setProperty('top',y+'px','important');};
  const up=()=>{removeEventListener('mousemove',mv,true);removeEventListener('mouseup',up,true);const q=w.getBoundingClientRect();SPOP.pos=[Math.round(q.left),Math.round(q.top)];spopSave();};
  addEventListener('mousemove',mv,true);addEventListener('mouseup',up,true);},true);
 h.addEventListener('dblclick',e=>{if(w.classList.contains('schpop')&&!e.target.closest('button,select,input,label')){e.stopPropagation();spopMin();}},true);}
function spopTabs(){const w=$('schw');if(!w||SPOP._tb)return;SPOP._tb=1;try{spopTabs0(w);}finally{SPOP._tb=0;}}
function spopTabs0(w){let t=$('schtabs');if(!t){t=document.createElement('div');t.id='schtabs';const bd=$('schbd');w.insertBefore(t,bd||null);
  t.addEventListener('click',e=>{const b=e.target.closest('[data-st]');if(!b)return;const i=+b.dataset.st;try{UX.all=false;const a=$('uxall')||document.querySelector('#uxtop input[type=checkbox]');if(a&&a.checked){a.checked=false;}}catch(_){}UX.sel=i;try{uxSync(true);}catch(_){}spopTabs();try{$('schbd').scrollTop=0;}catch(_){}});}
 if(!w.classList.contains('schpop'))return;let h='';for(let i=1;i<=4;i++){const s=$('uxs'+i);if(!s)continue;const nm=(s.querySelector('.uxt')||{}).textContent||('Langkah '+i),inf=((s.querySelector('.uxi')||{}).textContent||'').replace(/^\s*[✓✔]\s*/,'');
  h+='<button data-st="'+i+'" class="'+(s.classList.contains('open')?'on ':'')+(s.classList.contains('done')?'done':'')+'" title="'+esc(nm+(inf?' — '+inf:''))+'"><b><i>'+i+'</i>'+esc(nm)+'</b><small>'+esc(inf||' ')+'</small></button>';}
 if(t._h!==h){t._h=h;t.innerHTML=h;}
 /* tidak ada langkah terbuka → buka langkah terpilih */if(![1,2,3,4].some(i=>{const s=$('uxs'+i);return s&&s.classList.contains('open');})){try{UX.sel=UX.sel||1;uxSync(true);}catch(_){}}}
function spopMin(on){const w=$('schw');if(!w)return;const m=on===undefined?!w.classList.contains('spmin'):!!on;w.classList.toggle('spmin',m&&w.classList.contains('schpop'));const b=$('spmn');if(b)b.innerHTML=m?'&#9633;':'&#9601;';}
function spopApply(){const w=$('schw');if(!w)return;spopHead();const on=spopAktif(),open=w.style.display==='flex';
 if(on){if(w.parentElement!==document.body||w.classList.contains('dkd')){w.classList.remove('dkd','dkm');w._dkp=null;document.body.appendChild(w);try{DKP.st.schw={side:''};dkpSave();}catch(_){}try{shEmpty();dkpGeom();shLayout();}catch(_){}}
  if(!w.classList.contains('schpop')){w.classList.add('schpop');w.style.removeProperty('width');if(open)spopPos();}}
 else if(w.classList.contains('schpop')){w.classList.remove('schpop','spmin');for(const k of ['left','top','width','height'])w.style.removeProperty(k);let sh=false;try{sh=SH.on;}catch(_){}if(open&&sh){try{dkpSet('schw','R');}catch(_){}}}
 spopTabs();}
function spopSet(on){SPOP.on=!!on;spopSave();spopApply();try{schMsg(on?'Pit Schedule tampil sebagai popup. Geser lewat kepala jendela; ▁ = perkecil.':'Pit Schedule kembali ke panel Properti.');}catch(_){}}
/* tempel otomatis ke Properti diganti popup selama mode popup aktif */
{const _s=dkpSet;dkpSet=function(id,side){if(id==='schw'&&(side==='L'||side==='R')&&spopAktif()){spopApply();return;}return _s.apply(this,arguments);};}
{const _u=uxSync;uxSync=function(){const r=_u.apply(this,arguments);try{spopTabs();}catch(_){}return r;};}

/* ---------- 2) blok strip tidak hilang ---------- */
function spopTetap(){/* popup ditutup: hasil tetap tampil di 3D (sembunyikan lewat Jadwal → Tampilkan jadwal di 3D) */
 if(!SPOP.on||spopDemo()||!SPOP.vis)return;let R=null;try{R=MB.R;}catch(_){}if(!R||!SCH.g)return;SCH.g.visible=true;
 if(caraPlan()&&(PL.res||(PL.q&&PL.q.length))){PL.on=true;PL.pick=false;try{$('cv').style.cursor='';}catch(_){}plDraw3d();plTL();}
 else{try{if(MB.g&&MB.g.children.length)MB.g.visible=true;else mbDraw();}catch(_){}}}
function spopVis(v){SPOP.vis=v===undefined?!SPOP.vis:!!v;if(!SCH.g)return;if(SPOP.vis){if(caraSchOn()){SCH.g.visible=true;if(caraPlan()){PL.on=true;plDraw3d();plTL();}else{try{mbDraw();}catch(_){}}}else spopTetap();}
 else{PL.pick=false;try{plStop();}catch(_){}PL.on=false;plDraw3d();plTL();SCH.g.visible=false;}
 try{schMsg(SPOP.vis?'Jadwal ditampilkan di 3D.':'Jadwal disembunyikan dari 3D (Jadwal → Tampilkan jadwal di 3D untuk menampilkan lagi).');}catch(_){}}
{const _o=schOpen;schOpen=function(on){if(on){SPOP.vis=true;PL.tlOff=false;}const r=_o.apply(this,arguments);try{if(on){spopApply();spopMin(false);if($('schw').classList.contains('schpop'))spopPos();}else spopTetap();}catch(e){console.warn('spop',e);}return r;};}
/* rencana dimatikan → blok tambang biasa tampil lagi (dulu: layar kosong) */
{const _d=plDraw3d;plDraw3d=function(){const r=_d.apply(this,arguments);try{plSurfSync();}catch(e){console.warn('plsurf',e);}try{if(!PL.on&&MB.g&&MB.R&&SCH.g&&SCH.g.visible){if(!MB.g.children.length)mbDraw();MB.g.visible=true;}}catch(_){}return r;};}
/* Jalankan: lapisan blok yang tersimpan mati / hampir transparan dinyalakan lagi */
{const _r=plRun;plRun=function(){try{PL.tlOff=false;SPOP.vis=true;if(LYX.fill===false||LYX.op<20||LYX.solo){LYX.fill=true;if(LYX.op<20)LYX.op=100;LYX.solo=false;lyxSave();lyxApply();try{layRender();}catch(_){}setTimeout(()=>{try{schMsg('Lapisan "Blok tambang · warna" dinyalakan lagi agar hasil terlihat (atur di panel Lapisan).');}catch(_){}},50);}}catch(_){}return _r.apply(this,arguments);};}

/* ---------- 3) permukaan jadwal per periode ---------- */
function plSurfCls(o){/* warna kelas material blok: waste dominan → cokelat, selain itu kelas kadar Block model */
 const W=(typeof GTR!=='undefined'&&GTR.W)||'#a1887f';if(!(o.ore>0))return W;const fo=o.wv!=null&&o.vol>0?(o.vol-o.wv)/o.vol:1;if(fo<0.35)return W;
 let c=null;try{for(const r of GT.rules){const lo=+r.lo||0,hi=r.hi===''||r.hi==null?Infinity:+r.hi;if(o.g>=lo&&o.g<hi)c=r.c;}}catch(_){}return c||'#f4c430';}
function plSurfZ(cur){const R=MB.R,Gd=SCH.grid,CM=plCells(),r=PL.res;if(!R||!Gd||!CM)return null;const n=Gd.nx*Gd.ny,Z=Float32Array.from(Gd.z0),K=new Array(n).fill(null),P=new Int32Array(n).fill(-1);
 if(r&&cur>=0)for(const o of R.L){const p=r.done.get(o.key);if(p==null||p>cur)continue;const cells=CM.get(o.s+'|'+o.b);if(!cells)continue;const bt=o.k*R.bhE,tt=(o.k+1)*R.bhE;
  for(const c of cells){const z0=Gd.z0[c];if(!isFinite(z0))continue;const bot=Math.max(R.fl[c],bt);if(Math.min(z0,tt)<=bot+1e-3||!(bot<Z[c]-1e-3))continue;Z[c]=bot;K[c]=o;P[c]=p;}}
 return {Z,K,P};}
function plSurfMesh(cur){const S=plSurfZ(cur);if(!S)return null;const Gd=SCH.grid,{nx,ny,z0}=Gd,{Z,K,P}=S,pos=[],col=[],TC=new THREE.Color('#d9d5b4'),GR=new THREE.Color('#c9c4b8'),cc=new Map();
 const colOf=c=>{if(!K[c])return TC;const k=plSurfCls(K[c])+(P[c]===cur?'':'~');let v=cc.get(k);if(!v){v=new THREE.Color(plSurfCls(K[c]));if(P[c]!==cur)v.lerp(GR,0.4);cc.set(k,v);}return v;};
 /* tinggi simpul untuk topografi yang belum digali (mulus, tanpa anak tangga) */
 const NX=nx+1,H=new Float32Array(NX*(ny+1)),Hn=new Uint8Array(NX*(ny+1));for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i;if(K[c]||!isFinite(z0[c]))continue;for(const [di,dj] of [[0,0],[1,0],[1,1],[0,1]]){const q=(j+dj)*NX+i+di;H[q]+=z0[c];Hn[q]++;}}
 const hz=(i,j,c)=>{const q=j*NX+i;return Hn[q]?H[q]/Hn[q]:z0[c];};
 const Ld=new THREE.Vector3(0.35,0.85,0.4).normalize(),e1=new THREE.Vector3(),e2=new THREE.Vector3();
 const tri=(a,b,c2,rgb,k)=>{e1.subVectors(b,a);e2.subVectors(c2,a);e1.cross(e2).normalize();const sh=(0.58+0.42*Math.abs(e1.dot(Ld)))*(k||1);for(const q of [a,b,c2]){pos.push(q.x,q.y,q.z);col.push(rgb.r*sh,rgb.g*sh,rgb.b*sh);}};
 const CI=[[0,0],[1,0],[1,1],[0,1]];
 for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const c=j*nx+i;if(!isFinite(z0[c]))continue;const dug=!!K[c],z=Z[c],rgb=colOf(c),Kc=CI.map(u=>schCorner(Gd,i+u[0],j+u[1])),zc=CI.map(u=>dug?z:hz(i+u[0],j+u[1],c)),T=Kc.map((w,t)=>V(w[0],w[1],zc[t]));
  tri(T[0],T[1],T[2],rgb);tri(T[0],T[2],T[3],rgb);if(!dug)continue;
  for(const [cn,a,b,ok] of [[c-nx,0,1,j>0],[c+1,1,2,i<nx-1],[c+nx,2,3,j<ny-1],[c-1,3,0,i>0]]){if(!ok||!isFinite(z0[cn]))continue;let za,zb;if(K[cn]){za=zb=Z[cn];}else{za=hz(i+CI[a][0],j+CI[a][1],cn);zb=hz(i+CI[b][0],j+CI[b][1],cn);}
   if(!(Math.max(za,zb)>z+0.01))continue;const A=V(Kc[a][0],Kc[a][1],z),B2=V(Kc[b][0],Kc[b][1],z),C2=V(Kc[b][0],Kc[b][1],Math.max(z,zb)),D2=V(Kc[a][0],Kc[a][1],Math.max(z,za));tri(A,B2,C2,rgb,0.8);tri(A,C2,D2,rgb,0.8);}}
 if(!pos.length)return null;const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute(pos,3));g.setAttribute('color',new THREE.Float32BufferAttribute(col,3));
 const m=new THREE.Mesh(g,new THREE.MeshBasicMaterial({vertexColors:true,side:THREE.DoubleSide,polygonOffset:true,polygonOffsetFactor:-1,polygonOffsetUnits:-2}));m.renderOrder=3;m.userData.lk='fill';m.userData.plsurf=1;return m;}
function plSurfOn(){try{return !!(PL.on&&PL.vw==='surf'&&!PL.pick&&MB.R&&SCH.grid&&PL.res);}catch(_){return false;}}
function plSurfSync(){const g=PL.g;if(plSurfOn()&&g){for(const c of [...g.children]){if((PL.fb&&c===PL.fb.me)||(c.isLineSegments&&c.material&&c.material.vertexColors)){g.remove(c);clr(c);}}PL.fb=null;
  const m=plSurfMesh(PL.cur);if(m)g.add(m);try{schFade(true);/* berkunci grid: murah bila sama */if(!PL._sf)schRef(true);}catch(_){}PL._sf=true;try{lyxApply();}catch(_){}}
 else if(PL._sf){PL._sf=false;try{schFade(false);schRef(false);}catch(_){}}}
function plVw(v){PL.vw=v==='surf'?'surf':'blok';if(PL.vw==='surf'){if(PL.pick){PL.pick=false;try{$('cv').style.cursor='';}catch(_){}}if(PL.res&&PL.cur<0)PL.cur=0;PL.on=true;}
 plDraw3d();plTL();try{plUi();}catch(_){}
 try{schMsg(PL.vw==='surf'?'Permukaan jadwal: pilih periode di lini waktu (◀ ▶ atau klik kartu periode) — permukaan berubah mengikuti galian s/d periode itu.':'Tampilan blok tambang.');}catch(_){}}
function plVwHtml(){const L='<span class="plvl"><span><i style="background:#ff1a1a"></i>HG</span><span><i style="background:#7ee04a"></i>LG</span><span><i style="background:'+((typeof GTR!=='undefined'&&GTR.W)||'#a1887f')+'"></i>Waste</span><span><i style="background:#c9c4b8"></i>pudar = periode sebelumnya</span></span>';
 try{const R=GT.rules;if(R&&R.length)return '<span class="plvl">'+R.map(r=>'<span><i style="background:'+r.c+'"></i>'+esc(r.m)+'</span>').join('')+'<span><i style="background:'+((typeof GTR!=='undefined'&&GTR.W)||'#a1887f')+'"></i>Waste</span><span><i style="background:#c9c4b8"></i>pudar = periode sebelumnya</span></span>';}catch(_){}return L;}
function plVwSeg(){return '<span class="plvw" title="Tampilan 3D hasil rencana"><button data-vw="blok" class="'+(PL.vw!=='surf'?'on':'')+'">Blok</button><button data-vw="surf" class="'+(PL.vw==='surf'?'on':'')+'">Permukaan</button></span>';}
/* lini waktu: pilihan tampilan + legenda; ✕ hanya menutup lini waktu */
{const _t=plTL;plTL=function(){const r=_t.apply(this,arguments);try{const b=$('pltl');if(!b)return r;
  if(!b._vw){b._vw=1;b.addEventListener('click',e=>{const v=e.target.closest('[data-vw]');if(v){e.stopPropagation();plVw(v.dataset.vw);return;}const x=e.target.closest('[data-tk="x"]');if(x&&PL.res){e.stopPropagation();PL.tlOff=true;b.style.display='none';try{schMsg('Lini waktu ditutup — blok tetap tampil. Buka lagi lewat Hasil & laporan → ▶ / pilih periode.');}catch(_){}}},true);}
  if(PL.tlOff){b.style.display='none';return r;}if(b.style.display==='none')return r;
  const row=b.firstElementChild;if(row&&!row.querySelector('.plvw')){row.style.flexWrap='wrap';const sp=[...row.children].find(x=>x.tagName==='SPAN'&&x.style.flexGrow==='1');const d=document.createElement('span');d.style.cssText='display:inline-flex;gap:8px;align-items:center';d.innerHTML=plVwSeg()+(PL.vw==='surf'?plVwHtml():'');if(sp)row.insertBefore(d,sp);else row.appendChild(d);
   try{const c=$('cv').getBoundingClientRect();b.style.top=(c.bottom-b.offsetHeight-8)+'px';}catch(_){}}}catch(e){console.warn('pltl vw',e);}return r;};}
/* langkah 4: pilihan tampilan 3D di atas hasil */
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{const w=$('plwr');if(w&&PL.res){let d=$('plvwr');if(!d||d.parentElement!==w){d=document.createElement('div');d.id='plvwr';w.insertBefore(d,w.firstChild);
   d.addEventListener('click',e=>{const v=e.target.closest('[data-vw]');if(v)plVw(v.dataset.vw);const t=e.target.closest('[data-tlo]');if(t){PL.tlOff=false;PL.on=true;plDraw3d();plTL();}});}
  d.innerHTML='<b>Tampilan 3D</b> '+plVwSeg()+' <button data-tlo="1" title="Tampilkan lagi lini waktu periode di bawah 3D">lini waktu</button><span class="hint" style="flex-basis:100%">'+(PL.vw==='surf'?'Permukaan = topografi diturunkan oleh blok yang selesai sampai periode terpilih. Pilih periode di lini waktu di bawah 3D atau tekan ▶ untuk memutar.':'Permukaan: lihat bentuk galian di akhir tiap periode, berwarna kelas material.')+'</span>';}
  else{const d=$('plvwr');if(d)d.remove();}}catch(e){console.warn('plvwr',e);}return r;};}
/* menu Jadwal: popup · tampilkan di 3D · permukaan per periode */
function spopMenu(){const a=$('mbsch');const p=a&&a.closest('.shmp');if(!p||$('spmi1'))return;const mk=(id,t,f)=>{const b=document.createElement('button');b.className='shi';b.id=id;b.textContent=t;b.onclick=()=>{try{shClose();}catch(_){}f();};return b;};
 const b3=mk('spmi3','◩ Permukaan jadwal per periode',()=>{if(!caraSchOn())caraOpen();if(!PL.res){try{UX.sel=3;uxSync(true);}catch(_){}schMsg('Jalankan jadwal dulu (langkah 3 → ▶ Jalankan), lalu pilih ◩ Permukaan di lini waktu.',1);return;}try{UX.sel=4;uxSync(true);}catch(_){}PL.tlOff=false;plVw('surf');});
 const b1=mk('spmi1','Pit Schedule sebagai popup',()=>spopSet(!SPOP.on)),b2=mk('spmi2','Tampilkan jadwal di 3D',()=>spopVis());
 a.after(b3);b3.after(b2);b2.after(b1);}
setInterval(()=>{try{spopMenu();const w=$('schw');if(!w)return;const want=spopAktif();if(want!==w.classList.contains('schpop')&&(w.style.display==='flex'||!want))spopApply();
  const m1=$('spmi1'),m2=$('spmi2');if(m1)m1.classList.toggle('ck',SPOP.on);if(m2)m2.classList.toggle('ck',!!(SCH.g&&SCH.g.visible&&SPOP.vis));
  if(w.classList.contains('schpop'))spopTabs();}catch(_){}},600);
/* audit: urutan jendela — jendela yang dibuka / diklik terakhir selalu di depan (dulu popup z 1290 menutupi Laporan GT, Block model, Kalender …) */
const SPW='#schw,#gtrw,#bmw,#sayw,#tdw,#cv .flw.win.shfl,body>.flw.win';
function spopZmax(ex){let m=40;for(const e of document.querySelectorAll(SPW)){if(e===ex)continue;const st=getComputedStyle(e);if(st.display==='none'||st.position==='static')continue;const z=+st.zIndex;if(z>m&&z<1150)m=z;}return m;}
function spopRaise(e){if(!e||getComputedStyle(e).position==='static')return;e.style.zIndex=Math.min(1149,spopZmax(e)+1);}
addEventListener('mousedown',e=>{try{const w=e.target.closest&&e.target.closest(SPW);if(w)spopRaise(w);}catch(_){}});
/* popup menutupi kolom Properti → halaman Properti yang baru dibuka (Pengaturan unit, Kalender, Hasil …) terhalang: popup digeser ke kiri kolom */
function spopHindar(){const w=$('schw'),sd=$('side');if(!w||!sd||!w.classList.contains('schpop')||w.style.display!=='flex'||w.classList.contains('spmin'))return;const a=w.getBoundingClientRect(),b=sd.getBoundingClientRect();if(!b.width||a.right<=b.left+4||a.left>=b.right)return;
 const x=Math.max(4,b.left-a.width-6);w.style.setProperty('left',x+'px','important');}
{let vis=new Set(),dk='';setInterval(()=>{try{
  /* jendela yang baru tampil → ke depan */const now=new Set();for(const e of document.querySelectorAll(SPW)){const st=getComputedStyle(e);if(st.display!=='none')now.add(e);}for(const e of now)if(!vis.has(e)&&e.id!=='schw')spopRaise(e);vis=now;
  /* z dari kode lama (≥1150) diturunkan agar menu tarik tetap di atas */const s=$('schw');if(s&&s.classList.contains('schpop')&&(+getComputedStyle(s).zIndex||0)>=1150)s.style.zIndex=spopZmax(s)+1;
  const D=$('dock'),ids=D?[...D.children].filter(c=>c.style.display==='block'||c.style.display==='flex').map(c=>c.id).join(','):'';if(ids!==dk){const baru=ids&&ids.split(',').some(i=>!dk.split(',').includes(i));dk=ids;if(baru)spopHindar();}
  /* tampilan permukaan: setelah mode pilih blok dimatikan, gambar ulang */if(PL.vw==='surf'&&PL.on&&!PL.pick&&PL.res&&!PL._sf)plDraw3d();}catch(_){}},400);}
addEventListener('resize',()=>{try{const w=$('schw');if(!w||!w.classList.contains('schpop'))return;const a=w.getBoundingClientRect();const x=Math.max(4,Math.min(innerWidth-120,a.left)),y=Math.max(4,Math.min(innerHeight-40,a.top));w.style.setProperty('left',x+'px','important');w.style.setProperty('top',y+'px','important');}catch(_){}});
try{spopMenu();spopApply();}catch(e){console.warn('spop init',e);}
try{window.__PS3.pop={set:v=>spopSet(v),min:v=>spopMin(v),vis:v=>spopVis(v),vw:v=>plVw(v),st:()=>({on:SPOP.on,vis:SPOP.vis,vw:PL.vw,pop:!!($('schw')&&$('schw').classList.contains('schpop'))}),surfZ:c=>plSurfZ(c)};}catch(_){}