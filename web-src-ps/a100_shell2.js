/* a100 · Optimasi pit shell v2 (14 Des 2026, pemilik: "kerjakan 1 sampai 5"):
   1) SHELL BERSARANG (revenue factor): pencarian lantai diulang pada harga × RF; shell kumulatif (gabungan shell RF ≤ r) sehingga
      selalu bersarang; tonase & nilai dihitung pada harga dasar. Grafik nilai + tonase dan tabel; tiap shell bisa dipilih → Ekspor /
      Jadikan desain (alur lama, tanpa perubahan).
   2) SUDUT LERENG DARI GEOTEKNIK DESAIN per RL: sudut antar-jalan = atan(N·H / (N·H/tan muka + berm)) dari prmAt(z) → pola lereng per
      level k (PSCF busur). Zona sektor (SECT) belum dipakai; jalan tidak dihitung.
   3) BIAYA TAMBANG: tambahan USD/t ore + kenaikan USD/t per 10 m di bawah RL acuan — di mesin (nilai) dan di semua tabel nilai.
   4) HITUNG DI WEB WORKER (pabrik PSCF) dengan progres & tombol Batal; bila Worker tidak tersedia → thread utama (seperti dulu).
   5) 3D: permukaan shell berwarna nilai kolom (USD/m², divergen merah–abu–biru), garis crest shell bersarang (oranye muda → tua), legenda.
   Fitur 1–3 BELUM ada di backend desktop (paket pitshell): bila salah satunya aktif, hitungan memakai mesin di aplikasi. */
function pshSudutRL(z){const p=prmAt(z),n=Math.max(1,p.N||1),a=Math.atan2(n*p.H,n*p.a+(p.B||0))*180/Math.PI;return Math.max(10,Math.min(80,a));}
function pshAngGeo(z0,z1){let mn=90,mx=0;const st=Math.max(0.5,(z1-z0)/400);for(let z=z0;z<=z1+1e-9;z+=st){const a=pshSudutRL(z);mn=Math.min(mn,a);mx=Math.max(mx,a);}if(mn>mx){mn=mx=pshSudutRL(z0);}return {min:mn,max:mx};}
function pshFiturBaru(p){return !!(p.rfOn||p.as==='geo'||p.mo>0||p.mz>0);}
function pshPRf(p){if(!p.rfOn)return;if(!(p.rf0>0&&p.rf1>=p.rf0&&p.rfs>0))throw new Error('Revenue factor: "dari" > 0, "sampai" ≥ "dari", langkah > 0.');
 const L=[];for(let i=0;;i++){const r=Math.round((p.rf0+i*p.rfs)*1000)/1000;if(r>p.rf1+1e-9)break;L.push(r);if(L.length>15)throw new Error('Maksimum 15 shell bersarang — perbesar langkah RF atau persempit rentangnya.');}p.rfL=L;}
/* biaya tambang USD/t per level k (rumus sama dengan mesin); null = rata */
function pshMineK(p,g){if(!(p.mz>0))return null;const zr=isFinite(p.zref)?p.zref:(isFinite(g.zref)?g.zref:NaN);if(!isFinite(zr))return null;const K=new Float64Array(g.nz);for(let k=0;k<g.nz;k++){const zc=g.zb+(k+0.5)*g.B;K[k]=p.mine+p.mz*Math.max(0,(zr-zc)/10);}return K;}
function pshEc(p,g){const ec={cut:p.cut,rec:p.rec,price:p.price,proc:p.proc,mine:p.mine,sgc:p.sgc};if(p.mo>0)ec.dOre=p.mo;const K=pshMineK(p,g);if(K)ec.mineK=K;return ec;}
function pshMK(R){if(R._mk&&R._mk.length===R.g.nz)return R._mk;const K=pshMineK(R.p,R.g)||new Float64Array(R.g.nz).fill(R.p.mine);R._mk=K;return K;}
/* nilai satu voxel q (larik Pit Studio) pada harga dasar */
function pshValQ(R){const v=R.vox,rv=R.p.rec*R.p.price/31.1035,po=R.p.proc+(R.p.mo||0),K=pshMK(R),A=R.g.nx*R.g.ny;return q=>v.met[q]*rv-v.ore[q]*po-v.ton[q]*K[Math.floor(q/A)];}

/* ---------- 4. Web Worker ---------- */
let PSHW=null;
function pshJalan(g,b,ec,o,st){const lap=(f,t)=>st('menghitung shell '+Math.round(f*100)+'% · '+t+' …');
 const inline=()=>{const V=PSC.agg(g,b,ec),R=PSC.run(V,g,ec,o);return {V,R,ww:false};};
 let w=null;try{const src='const PSC=('+PSCF.toString()+')();onmessage=e=>{const d=e.data;try{const V=PSC.agg(d.g,d.b,d.ec),o=Object.assign({},d.o,{prog:(f,t)=>postMessage({t:"p",f,x:t})}),R=PSC.run(V,d.g,d.ec,o);postMessage({t:"ok",V:{ton:V.ton,ore:V.ore,met:V.met,wv:V.wv,st:V.st},R});}catch(x){postMessage({t:"err",m:String(x&&x.message||x)});}};';
  w=new Worker(URL.createObjectURL(new Blob([src],{type:'text/javascript'})));}catch(_){w=null;}
 if(!w)return new Promise(r=>setTimeout(r,20)).then(inline);
 return new Promise((res,rej)=>{PSHW={w,rej};
  w.onmessage=e=>{const d=e.data;if(d.t==='p'){lap(d.f,d.x);return;}w.terminate();PSHW=null;if(d.t==='ok')res({V:d.V,R:d.R,ww:true});else rej(new Error(d.m));};
  w.onerror=e=>{try{e.preventDefault();}catch(_){}w.terminate();PSHW=null;/* Worker ditolak (kebijakan berkas): hitung di thread utama */setTimeout(()=>{try{res(inline());}catch(x){rej(x);}},20);};
  w.postMessage({g:{x0:g.x0,y0:g.y0,zb:g.zb,nx:g.nx,ny:g.ny,nz:g.nz,B:g.B,topo:g.topo,pit:g.pit,wil:g.wil},b:{n:b.n,x:b.x,y:b.y,z:b.z,vol:b.vol,sg:b.sg,gr:b.gr},ec,o});});}
function pshBatal(){if(!PSHW)return false;PSHW.w.terminate();const r=PSHW.rej;PSHW=null;r(Object.assign(new Error('Hitungan dibatalkan.'),{batal:true}));return true;}
{const o=$('pshgo').onclick;$('pshgo').onclick=async()=>{const bt=$('pshbt');bt.style.display='';try{await o();}finally{bt.style.display='none';}};}
$('pshbt').onclick=()=>pshBatal();

/* ---------- 2. info sudut geoteknik ---------- */
function pshAngInfo(){const geo=$('pshas').value==='geo',el=$('pshai');$('pshang').disabled=geo;if(!geo){el.innerHTML='';return;}
 const zf=ED?pshFloorZ():NaN,z0=isFinite(zf)?zf-(+$('pshd').value||0):NaN,a=isFinite(z0)?pshAngGeo(z0,z0+400):{min:pshSudutRL(-1e9),max:pshSudutRL(-1e9)},p=prmAt(isFinite(z0)?z0:-1e9),f=v=>v.toLocaleString('id-ID',{maximumFractionDigits:1});
 el.innerHTML='Sudut keseluruhan dari geoteknik: <b>'+f(a.min)+(a.max-a.min>0.05?'–'+f(a.max):'')+'°</b> (bench '+f(p.H)+' m · muka '+f(p.A)+'° · berm '+f(p.B)+' m tiap '+p.N+' bench'+(OVR.length?' · '+OVR.length+' aturan per RL':'')+'). Jalan tidak dihitung'+(SAZ.length||(window.SECT&&SECT.length)?'; sektor azimut dan zona belum dipakai':'')+'.';}
$('pshas').onchange=pshAngInfo;

/* ---------- 1. grafik & tabel shell bersarang ---------- */
(function(){const st=document.createElement('style');st.textContent=`
.pshc{display:block;width:100%;height:auto;margin:4px 0 2px;font-family:inherit}
.pshc text{font-size:9.5px;fill:#5C6672}.pshc text.t1{fill:#1C2733;font-weight:600}
.pshc rect.hit{fill:transparent;cursor:pointer}.pshc rect.hit:hover{fill:#1C27330d}
.pshc rect.hit[data-on="1"]{fill:#1C273312;stroke:#1C2733;stroke-width:1}`;document.head.appendChild(st);})();
function pshRfSvg(S,p){const W=300,L=44,Rr=4,n=S.length,bw=(W-L-Rr)/n,fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d});
 const nice=m=>{if(!(m>0))return 1;const e=10**Math.floor(Math.log10(m)),f=m/e;return ([1,1.2,1.5,2,2.5,3,4,5,6,8,10].find(x=>x>=f-1e-9))*e;};
 const val=S.map(([s])=>s.kosong?0:s.val/1e6),vmx=Math.max(0,...val),vmn=Math.min(0,...val),hi=vmx>0?nice(vmx):0,lo=vmn<0?-nice(-vmn):0,sp=(hi-lo)||1;
 const iMx=val.indexOf(Math.max(...S.map(([s],i)=>s.kosong?-Infinity:val[i]))),Y1=v=>84-(v-lo)/sp*62,ton=S.map(([s])=>s.kosong?0:s.ton/1e3),tmx=nice(Math.max(1,...ton)),Y2=v=>200-v/tmx*76;
 let h='<svg class="pshc" viewBox="0 0 '+W+' 218" role="img" aria-label="Grafik shell bersarang: nilai dan tonase per revenue factor">';
 h+='<text class="t1" x="0" y="9">Nilai (jt USD, harga dasar)</text>';
 for(const v of [...new Set([lo,0,hi])]){const y=Y1(v);h+='<line x1="'+L+'" x2="'+(W-Rr)+'" y1="'+y+'" y2="'+y+'" stroke="'+(v===0?'#8a939c':'#D3CDC1')+'" stroke-width="'+(v===0?1:0.6)+'"/><text x="'+(L-4)+'" y="'+(y+3)+'" text-anchor="end">'+fx(v,0)+'</text>';}
 h+='<text class="t1" x="0" y="104">Tonase (kt)</text><rect x="'+(W-112)+'" y="96" width="9" height="9" rx="1.5" fill="#f47230"/><text x="'+(W-99)+'" y="104">Ore</text><rect x="'+(W-66)+'" y="96" width="9" height="9" rx="1.5" fill="#257de0"/><text x="'+(W-53)+'" y="104">Waste</text>';
 for(const v of [0,tmx]){const y=Y2(v);h+='<line x1="'+L+'" x2="'+(W-Rr)+'" y1="'+y+'" y2="'+y+'" stroke="'+(v===0?'#8a939c':'#D3CDC1')+'" stroke-width="'+(v===0?1:0.6)+'"/><text x="'+(L-4)+'" y="'+(y+3)+'" text-anchor="end">'+fx(v,0)+'</text>';}
 S.forEach(([s,k],i)=>{const x=L+i*bw,w=Math.max(2,bw*0.62),xb=x+(bw-w)/2,cx=x+bw/2;h+='<text x="'+cx+'" y="214" text-anchor="middle">'+fx(s.rf,2)+'</text>';if(s.kosong)return;
  const y0=Y1(0),y1=Y1(val[i]);h+='<rect x="'+xb+'" y="'+Math.min(y0,y1)+'" width="'+w+'" height="'+Math.max(1,Math.abs(y1-y0))+'" rx="2" fill="#5C6672"/>';if(i===iMx)h+='<text class="t1" x="'+cx+'" y="'+(Math.min(y0,y1)-3)+'" text-anchor="middle">'+fx(val[i],1)+'</text>';
  const ot=s.ore/1e3,wt=Math.max(0,s.ton/1e3-ot),yo=Y2(ot),yw=Y2(ot+wt);h+='<rect x="'+xb+'" y="'+yo+'" width="'+w+'" height="'+Math.max(0.5,200-yo)+'" rx="1.5" fill="#f47230"/>';if(wt>0)h+='<rect x="'+xb+'" y="'+yw+'" width="'+w+'" height="'+Math.max(0.5,yo-yw-2)+'" rx="1.5" fill="#257de0"/>';
  h+='<rect class="hit" data-pshk="'+k+'" x="'+x+'" y="12" width="'+bw+'" height="206"><title>RF '+fx(s.rf,2)+' · lantai RL '+f1(s.rl)+' · nilai '+fx(s.val/1e6,1)+' jt USD · ore '+fx(ot,0)+' kt · waste '+fx(wt,0)+' kt · SR '+(isFinite(s.sr)?fx(s.sr,2):'–')+'</title></rect>';});
 return h+'<text x="'+(L+(W-L-Rr)/2)+'" y="226" text-anchor="middle"></text></svg><div class="hint" style="text-align:center;margin-top:-2px">Revenue factor (× harga)</div>';}
function pshRfHtml(R){const S=[];R.kand.forEach((s,k)=>{if(s.rf!=null)S.push([s,k]);});if(!S.length)return '';
 const fx=(v,d)=>v.toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d}),p=R.p;
 let h='<div class="shcap" style="margin-top:8px">Shell bersarang (revenue factor) — nilai pada harga dasar '+nf(p.price)+' USD/oz</div>';
 if(!S.some(([s])=>!s.kosong))return h+'<span class="warn">⚠ Tidak ada shell pada RF '+fx(S[0][0].rf,2)+'–'+fx(S[S.length-1][0].rf,2)+': tidak ada lantai yang untung dengan SR &lt; '+nf(p.sr)+' BCM/t. Naikkan RF maksimum atau SR maksimum.</span>';
 h+=pshRfSvg(S,p)+'<table class="tb"><tr><th></th><th>RF</th><th>Lantai RL</th><th>Total kt</th><th>Ore kt</th><th>Kadar g/t</th><th>SR BCM/t</th><th>Nilai jt USD</th></tr>';
 for(const [s,k] of S){if(s.kosong){h+='<tr><td></td><td>'+fx(s.rf,2)+'</td><td colspan="6" class="hint">tidak ada shell (tidak ada lantai untung dengan SR &lt; batas)</td></tr>';continue;}
  h+='<tr><td><input type="radio" name="pshsel" value="'+k+'"'+(k===PSH.sel?' checked':'')+(s.cells?'':' disabled')+'></td><td>'+fx(s.rf,2)+'</td><td>'+f1(s.rl)+'</td><td>'+fx(s.ton/1e3,0)+'</td><td>'+fx(s.ore/1e3,0)+'</td><td>'+fx(s.g,2)+'</td><td'+(s.sr<p.sr?'':' class="warn"')+'>'+(isFinite(s.sr)?fx(s.sr,2):'–')+'</td><td>'+fx(s.val/1e6,1)+'</td></tr>';}
 return h+'</table><span class="hint">Tiap shell = lantai terbaik pada harga × RF (SR &lt; '+nf(p.sr)+'), digabung dengan shell RF yang lebih kecil sehingga bersarang. Shell RF kecil = kandidat pushback awal (nilai per ton tinggi); kenaikan nilai yang mulai mendatar menandai batas pit ekonomis. Klik batang grafik atau baris tabel untuk memilih → Ekspor / Jadikan desain.</span>';}

/* ---------- 5. tampilan 3D: permukaan nilai + garis shell bersarang + legenda ---------- */
function pshSurf(R,s){const g=R.g,{nx,ny,B}=g,A=nx*ny,{Z,tg}=pshPermukaan(R,s),VC=new Float64Array(A),ada=!!R.vox;
 if(ada){const f=pshValQ(R);for(const q of s.cells)VC[q%A]+=f(q);}
 const a=[];for(let c=0;c<A;c++)if(tg[c])a.push(Math.abs(VC[c]/(B*B)));a.sort((x,y)=>x-y);const sk=a.length?Math.max(a[Math.min(a.length-1,Math.floor(a.length*0.95))],1e-9):1;R.sk={sk,ada};
 const pos=[],col=[],idx=[],vid=new Int32Array(A).fill(-1),C0=[0xef,0xef,0xef],CP=[0x25,0x7d,0xe0],CN=[0xec,0x46,0x47];
 const vtx=c=>{if(vid[c]>=0)return vid[c];const i=c%nx,j=(c-i)/nx,P=V(g.x0+(i+0.5)*B,g.y0+(j+0.5)*B,Z[c]+0.3);vid[c]=pos.length/3;pos.push(P.x,P.y,P.z);
  let t=ada&&tg[c]?VC[c]/(B*B)/sk:0;t=Math.max(-1,Math.min(1,t));const E=t>=0?CP:CN,u=Math.abs(t);for(let d=0;d<3;d++)col.push((C0[d]+(E[d]-C0[d])*u)/255);return vid[c];};
 /* permukaan PIT SHELL utuh: kolom shell + kolom yang sudah tergali (pit eksisting) — bukan hanya garis */const ex=new Uint8Array(A);for(let c=0;c<A;c++)ex[c]=tg[c]||(isFinite(Z[c])&&g.topo[c]>-1e29&&Z[c]<g.topo[c]-0.1)?1:0;
 for(let j=0;j<ny-1;j++)for(let i=0;i<nx-1;i++){const a1=j*nx+i,b1=a1+1,c1=a1+nx,d1=c1+1;if(!(ex[a1]||ex[b1]||ex[c1]||ex[d1]))continue;if(!(isFinite(Z[a1])&&isFinite(Z[b1])&&isFinite(Z[c1])&&isFinite(Z[d1])))continue;
  const A1=vtx(a1),B1=vtx(b1),C1=vtx(c1),D1=vtx(d1);idx.push(A1,B1,D1,A1,D1,C1);}
 if(!idx.length)return;const geo=new THREE.BufferGeometry();geo.setAttribute('position',new THREE.Float32BufferAttribute(pos,3));geo.setAttribute('color',new THREE.Float32BufferAttribute(col,3));geo.setIndex(idx);geo.computeVertexNormals();
 G.psh.add(Object.assign(new THREE.Mesh(geo,new THREE.MeshLambertMaterial({vertexColors:true,transparent:true,opacity:0.78,side:THREE.DoubleSide,depthWrite:false,polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1})),{renderOrder:6,name:'pshsurf'}));}
const pshRamp=t=>{const a=[0xf8,0xb9,0x8f],b=[0xa6,0x40,0x0c];return '#'+a.map((x,d)=>Math.round(x+(b[d]-x)*t).toString(16).padStart(2,'0')).join('');};
function pshRfList(R){return R?R.kand.filter(k=>k.rf!=null&&!k.kosong&&k.cells):[];}
function pshGarisRf(R){const S=pshRfList(R);if(S.length<1)return;const g=R.g,{nx,ny}=g,A=nx*ny;
 S.forEach((s,i)=>{const M=new Uint8Array(A);for(const q of s.cells)M[q%A]=1;const c=pshRamp(S.length>1?i/(S.length-1):1);s._col=c;
  for(const L of pshKontur(M,g)){const P=L.map(q=>{const t=topoZ(q[0],q[1]);return [q[0],q[1],(isFinite(t)?t:g.zf)+0.6];});G.psh.add(Object.assign(lineObj(P,c,false,{depthTest:false}),{renderOrder:9,name:'pshrfl'}));}});}
function pshDraw2(){const R=PSH.res,s=R&&PSH.sel>=0?R.kand[PSH.sel]:null;
 document.querySelectorAll('#pshres [data-pshk]').forEach(e=>e.setAttribute('data-on',+e.dataset.pshk===PSH.sel?'1':'0'));
 if(R&&G.psh){pshGarisRf(R);if(s&&s.cells&&$('pshvw').checked){pshSurf(R,s);
  /* permukaan menggantikan garis tangga hitam (a99c) supaya bentuk shell terbaca sebagai surface */for(const o of G.psh.children.slice())if(o.isLineSegments&&!o.name&&o.material&&o.material.color&&o.material.color.getHex()===0x111111){G.psh.remove(o);o.geometry.dispose();o.material.dispose();}}}try{legend();}catch(_){}}
{const _d=pshDraw;pshDraw=function(){const r=_d.apply(this,arguments);try{pshDraw2();}catch(e){console.warn('pshDraw2',e);}return r;};}
$('pshvw').onchange=()=>pshDraw();
function pshLegHtml(){if(!G.psh||!PSH.res)return '';const has=n=>G.psh.children.some(o=>o.name===n),f=v=>v.toLocaleString('id-ID',{maximumFractionDigits:0});let h='';
 if(has('pshsurf')&&PSH.res.sk){const k=PSH.res.sk.sk;h+='<div class="lr" style="margin-top:5px;font-weight:600">Permukaan pit shell · nilai kolom (USD/m²)</div>'+(PSH.res.sk.ada?'<div style="height:9px;margin:3px 0 1px;border:1px solid #0002;background:linear-gradient(90deg,#ec4647,#efefef,#257de0)"></div><div style="display:flex;justify-content:space-between;font-size:10.5px"><span>−'+f(k)+' rugi</span><span>0</span><span>+'+f(k)+' untung</span></div>':'<div class="lr">Hitung shell lagi untuk warna nilai</div>');}
 if(has('pshrfl')){const S=pshRfList(PSH.res),v=x=>x.toLocaleString('id-ID',{minimumFractionDigits:2,maximumFractionDigits:2});h+='<div class="lr" style="margin-top:5px;font-weight:600">Crest shell bersarang</div>';for(const s of S)h+='<div class="lr"><i style="height:3px;background:'+s._col+'"></i>RF '+v(s.rf)+'</div>';}
 return h;}
{const _l=legend;legend=function(){const r=_l.apply(this,arguments);try{const b=$('lgb'),x=pshLegHtml();if(b&&x){if(b.querySelector('.hint'))b.innerHTML='';b.insertAdjacentHTML('beforeend',x);}}catch(e){console.warn(e);}return r;};}
try{const S=window.__PS3.shell,_set=S.set;S.set=o=>{for(const k in o){const e=$(k);if(e&&e.type==='checkbox'){e.checked=!!o[k];delete o[k];}}_set(o);pshAngInfo();};S.batal=()=>pshBatal();S.surf=()=>{let n=0,m=0;try{G.psh.traverse(o=>{if(o.name==='pshsurf')n++;if(o.name==='pshrfl')m++;});}catch(_){}return {surf:n,garis:m,sk:PSH.res&&PSH.res.sk};};S.angGeo=(a,b)=>pshAngGeo(a,b);}catch(_){}

/* ---------- tambahan pemilik 14 Des: "Jadikan desain" = membangun pit final dari lantai shell (bench demi bench + jalan bawaan) ----------
   Lantai = kolom terdalam permukaan pit shell (pit eksisting ∪ shell, pshPermukaan) → poligon ditutup (closing ±B/2) & dihaluskan
   (Lighten) supaya tidak bertangga → Desain baru dengan geoteknik & jalan tab Desain baru (pshDesainUlang). Cara lama tetap: pilihan
   "Pushback + pendalaman pit eksisting". */
function pshLantaiShell(R,s){const g=R.g,{nx,ny,B}=g,A=nx*ny,{Z,tg}=pshPermukaan(R,s);let zm=Infinity;
 for(let c=0;c<A;c++){if(!isFinite(Z[c]))continue;const ex=tg[c]||(g.topo[c]>-1e29&&Z[c]<g.topo[c]-0.1);if(ex&&Z[c]<zm)zm=Z[c];}if(!isFinite(zm))return {P:[],zf:NaN};
 const foot=[];for(let c=0;c<A;c++)if(isFinite(Z[c])&&Z[c]<=zm+0.01)foot.push([c%nx,Math.floor(c/nx)]);
 let U=pshCellsPoly(foot,g,0.01);U=cOff(cOff(U,B*0.5),-B*0.5);U=ClipperLib.JS.Lighten(U,B*0.3*CS);
 const P=U.filter(r=>Math.abs(cArea(r))>B*B).map(r=>({r,a:Math.abs(cArea(r))})).sort((a,b)=>b.a-a.a);return {P,zf:zm,n:foot.length};}
function pshCaraDesain(){const R=PSH.res;return (R&&R.p&&R.p.md==='ulang')||$('pshdm').value!=='push'?'bawah':'push';}
$('pshdm').onchange=()=>{try{pshBtn();}catch(_){}};