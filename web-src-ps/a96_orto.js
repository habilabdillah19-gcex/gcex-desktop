/* a96: ORTOFOTO (pemilik 30 Nov 2026: "tambahkan kemampuan untuk import ortofoto. Code pembacaannya bisa ambil dari Ore Works.
   Tetap ada shading dan relief").
   - File → Ortofoto: gambar JPG / PNG / WebP + world file pasangannya (.jgw / .pgw / .wld …), atau GeoTIFF (.tif; georeferensi dari
     tag GeoTIFF atau .tfw). Pembaca GeoTIFF (orTiff) disalin dari Ore Works; pustaka geotiff.js ikut tertanam (offline).
   - Ditempel pada permukaan topografi: memakai segitiga mesh topografi yang sama (relief persis sama) dan dikalikan hillshade
     topografi (arah / tinggi matahari & kekuatan dari Tampilan → Warna topografi), jadi lereng dan teras tetap terbaca.
   - Tiap ortofoto: tampil / sembunyi, transparansi, shading hidup / mati, hapus. Juga muncul di panel Lapisan.
   - Seperti di Ore Works: ikut tergambar di Layout peta (ortoPeta) dan ikut tersimpan di file project (orSave / orRestore;
     gambar disimpan sebagai JPEG ≤ 4096 px, jadi file project membesar). Garis kontur topografi tetap tampil di atas foto. */
const ORT=[];
function orWorld(t){const v=String(t).split(/[\s,;]+/).filter(x=>x!=='').map(Number);if(v.length<6||v.slice(0,6).some(x=>!isFinite(x)))throw new Error('world file tidak sah (butuh 6 angka)');return v.slice(0,6);}
function orLoadImg(src){return new Promise((ok,no)=>{const im=new Image();im.onload=()=>ok(im);im.onerror=()=>no(new Error('gambar tidak bisa dibaca browser (pakai JPG / PNG / WebP)'));im.src=src;});}
/* disalin dari Ore Works (OW 0.13.1) */
async function orTiff(f,aff){if(!window.GeoTIFF)throw new Error('pembaca GeoTIFF tidak tertanam di build ini');const T=await GeoTIFF.fromBlob(f),I0=await T.getImage(),W0=I0.getWidth(),H0=I0.getHeight(),n=await T.getImageCount();
 const lim=4096,k=Math.min(1,lim/Math.max(W0,H0)),w=Math.max(1,Math.round(W0*k)),h=Math.max(1,Math.round(H0*k));let src=I0;
 for(let i=1;i<n;i++){const im=await T.getImage(i);if(im.getWidth()>=w&&im.getWidth()<src.getWidth())src=im;}
 let note='';if(!aff){let o,r;try{o=I0.getOrigin();r=I0.getResolution();}catch(e){throw new Error('GeoTIFF tanpa georeferensi. Sertakan file .tfw-nya, atau ekspor ulang dengan georeferensi.');}
  const px=r[0]*W0/w,py=r[1]*H0/h;aff=[px,0,0,py,o[0]+px/2,o[1]+py/2];const gk=I0.getGeoKeys&&I0.getGeoKeys();if(gk&&gk.ProjectedCSTypeGeoKey)note='EPSG '+gk.ProjectedCSTypeGeoKey;else if(gk&&gk.GeographicTypeGeoKey)note='koordinat geografis (derajat), bukan UTM — ekspor ulang ke sistem proyeksi data';}
 else aff=[aff[0]*W0/w,aff[1]*W0/w,aff[2]*H0/h,aff[3]*H0/h,aff[4]-aff[0]/2-aff[2]/2+aff[0]*W0/w/2+aff[2]*H0/h/2,aff[5]-aff[1]/2-aff[3]/2+aff[1]*W0/w/2+aff[3]*H0/h/2];
 let rgb;const SW=src.getWidth(),SH=src.getHeight(),big=SW*SH>4e7;
 const rd=async(o)=>{try{return await src.readRGB(Object.assign({interleave:true,enableAlpha:true,resampleMethod:'bilinear'},o));}catch(e){return null;}};
 if(big){/* GeoTIFF besar tanpa overview: dibaca per pita baris agar memori tetap kecil */const out=new Uint8ClampedArray(w*h*4);out.__rgba=true;const step=Math.max(1,Math.floor(2e7/(SW*3*(SH/h))));let okk=true;
  for(let y=0;y<h;y+=step){const hh=Math.min(step,h-y),y0=Math.floor(y*SH/h),y1=Math.min(SH,Math.ceil((y+hh)*SH/h));const part=await rd({window:[0,y0,SW,y1],width:w,height:hh});if(!part){okk=false;break;}const ch=part.length/(w*hh)>=4?4:3;for(let i=0;i<w*hh;i++){const o=(y*w+i)*4;out[o]=part[i*ch];out[o+1]=part[i*ch+1];out[o+2]=part[i*ch+2];out[o+3]=ch===4?part[i*ch+3]:255;}
   const m=document.getElementById('orw');if(m)m.textContent='Membaca GeoTIFF '+f.name+'… '+Math.round((y+hh)/h*100)+'%';await new Promise(r=>setTimeout(r,0));}
  if(okk)rgb=out;}
 if(!rgb)rgb=await rd({width:w,height:h});
 if(!rgb){const ras=await src.readRasters({width:w,height:h,interleave:false,resampleMethod:'bilinear'});const b0=ras[0],b1=ras[1]||b0,b2=ras[2]||b0;let lo=1e18,hi=-1e18;for(let i=0;i<b0.length;i+=7){const v=b0[i];if(isFinite(v)){if(v<lo)lo=v;if(v>hi)hi=v;}}const sc=v=>Math.max(0,Math.min(255,Math.round((v-lo)/((hi-lo)||1)*255)));rgb=new Uint8ClampedArray(w*h*4);for(let i=0;i<w*h;i++){rgb[i*4]=sc(b0[i]);rgb[i*4+1]=sc(b1[i]);rgb[i*4+2]=sc(b2[i]);rgb[i*4+3]=255;}rgb.__rgba=true;}
 const cn=document.createElement('canvas');cn.width=w;cn.height=h;const id=cn.getContext('2d').createImageData(w,h),ch=rgb.__rgba?4:(rgb.length/(w*h)>=4?4:3);
 for(let i=0,j=0;i<w*h;i++,j+=ch){id.data[i*4]=rgb[j];id.data[i*4+1]=rgb[j+1];id.data[i*4+2]=rgb[j+2];id.data[i*4+3]=ch===4?rgb[j+3]:255;}
 cn.getContext('2d').putImageData(id,0,0);return {nm:f.name,img:cn,w,h,aff,full:W0+'×'+H0+' px'+(src!==I0?' (overview '+src.getWidth()+'×'+src.getHeight()+')':''),note};}
/* aff = [A,D,B,E,C,F] (world file): x = A·kol + B·brs + C, y = D·kol + E·brs + F; C,F = pusat piksel kiri-atas */
function orUV(o){const [A,D,B,E,C,F]=o.aff,det=A*E-B*D;return (x,y)=>{const dx=x-C,dy=y-F;return [((E*dx-B*dy)/det+0.5)/o.w,1-((-D*dx+A*dy)/det+0.5)/o.h];};}
function orDrop(o){for(const m of o.m||[]){try{if(m.parent)m.parent.remove(m);m.material.dispose();}catch(_){}}o.m=[];}
function orMesh(o,s){if(!s||!s.mesh||!s.g)return 0;const g0=s.mesh.geometry,P=g0.attributes.position;if(!P)return 0;const n=P.count,uv=new Float32Array(n*2),ins=new Uint8Array(n),col=new Float32Array(n*3),f=orUV(o);
 if(!g0.attributes.normal)g0.computeVertexNormals();const N=g0.attributes.normal,az=TPC.az*Math.PI/180,al=TPC.alt*Math.PI/180,sx=Math.cos(al)*Math.sin(az),sy=Math.sin(al),sz=-Math.cos(al)*Math.cos(az),k=Math.max(0.35,Math.min(1,TPC.k)),vx=(W&&W.scale&&W.scale.y)||1;
 for(let i=0;i<n;i++){const q=f(P.getX(i)+O[0],O[1]-P.getZ(i));uv[i*2]=q[0];uv[i*2+1]=q[1];ins[i]=q[0]>=0&&q[0]<=1&&q[1]>=0&&q[1]<=1?1:0;
  let m=1;if(o.shade){let nx=N.getX(i),ny=N.getY(i)/vx,nz=N.getZ(i);const L=Math.hypot(nx,ny,nz)||1;if(ny<0){nx=-nx;ny=-ny;nz=-nz;}const d=Math.max(0,(nx*sx+ny*sy+nz*sz)/L);m=Math.min(1,(1-k+k*(0.3+0.75*d))*1.12);}col[i*3]=col[i*3+1]=col[i*3+2]=m;}
 const src=g0.index?g0.index.array:null,nt=(src?src.length:n)/3,I=[];for(let t=0;t<nt;t++){const a=src?src[t*3]:t*3,b=src?src[t*3+1]:t*3+1,c=src?src[t*3+2]:t*3+2;if(ins[a]&&ins[b]&&ins[c])I.push(a,b,c);}if(!I.length)return 0;
 const g=new THREE.BufferGeometry();g.setAttribute('position',P);g.setAttribute('uv',new THREE.BufferAttribute(uv,2));g.setAttribute('color',new THREE.BufferAttribute(col,3));g.setIndex(I);
 const m=new THREE.Mesh(g,new THREE.MeshBasicMaterial({map:o.tex,vertexColors:true,transparent:true,opacity:o.op,side:THREE.DoubleSide,/* offset sama dengan mesh topografi → garis kontur tetap tampil di atas foto */polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1}));m.renderOrder=1;m.visible=o.on;s.g.add(m);o.m.push(m);return I.length/3;}
function orSync(){for(const o of ORT){orDrop(o);o.tri=0;for(const s of TP)try{o.tri+=orMesh(o,s);}catch(e){console.warn('ortofoto',e);}}}
/* disalin dari Ore Works */
function orSrc(im){const lim=4096,k=Math.min(1,lim/Math.max(im.width,im.height)),cn=document.createElement('canvas');cn.width=Math.round(im.width*k);cn.height=Math.round(im.height*k);cn.getContext('2d').drawImage(im,0,0,cn.width,cn.height);return cn.toDataURL('image/jpeg',0.85);}
/* peta (Layout): ortofoto sebagai latar — disalin dari Ore Works */
function ortoPeta(x,X,Y){for(const o of ORT){if(!o.on||!o.img)continue;const [A,D2,B,E2,C2,F]=o.aff,sx=X(1)-X(0),sy=Y(1)-Y(0);x.save();x.globalAlpha=o.op;x.transform(sx*A,sy*D2,sx*B,sy*E2,X(C2-A/2-B/2),Y(F-D2/2-E2/2));x.drawImage(o.img,0,0,o.w,o.h);x.restore();}}
function orSave(){return ORT.map(o=>{if(!o.src)try{o.src=orSrc(o.img);}catch(_){}return {nm:o.nm,src:o.src,w:o.w,h:o.h,aff:o.aff,op:o.op,on:o.on,shade:o.shade,full:o.full};}).filter(q=>q.src);}
async function orRestore(list){while(ORT.length)orDel(ORT[0]);for(const q of list||[]){try{const im=await orLoadImg(q.src);orAdd(Object.assign({},q,{img:im,m:[]}));}catch(e){}}orList();try{legend();}catch(_){}}
function orAdd(o){o=Object.assign({on:true,op:1,shade:true,m:[]},o);o.tex=o.img instanceof HTMLCanvasElement?new THREE.CanvasTexture(o.img):new THREE.Texture(o.img);o.tex.needsUpdate=true;o.tex.minFilter=THREE.LinearFilter;o.tex.generateMipmaps=false;ORT.push(o);orSync();return o;}
function orDel(o){orDrop(o);try{o.tex.dispose();}catch(_){}const i=ORT.indexOf(o);if(i>=0)ORT.splice(i,1);}
async function orFiles(fs){const msg=[],ext=f=>(f.name.split('.').pop()||'').toLowerCase(),base=f=>f.name.replace(/\.[^.]+$/,'').toLowerCase();
 const wfs=fs.filter(f=>['jgw','pgw','tfw','wld','jpgw','pngw','gfw','bpw','wgw'].includes(ext(f))),ims=fs.filter(f=>['jpg','jpeg','png','webp','gif','bmp'].includes(ext(f))),tfs=fs.filter(f=>['tif','tiff'].includes(ext(f)));
 const wf=async f=>{const w=wfs.find(x=>base(x)===base(f))||(wfs.length===1&&ims.length+tfs.length===1?wfs[0]:null);return w?orWorld(await w.text()):null;};
 for(const f of ims){try{const a=await wf(f);if(!a)throw new Error('pilih juga world file-nya (.jgw / .pgw / .wld) — tanpa itu posisi gambar tidak diketahui');const im=await orLoadImg(URL.createObjectURL(f)),W0=im.naturalWidth,H0=im.naturalHeight,k=Math.min(1,4096/Math.max(W0,H0));let img=im,w=W0,h=H0,aff=a;
   if(k<1){w=Math.round(W0*k);h=Math.round(H0*k);img=document.createElement('canvas');img.width=w;img.height=h;img.getContext('2d').drawImage(im,0,0,w,h);aff=[a[0]*W0/w,a[1]*W0/w,a[2]*H0/h,a[3]*H0/h,a[4]-a[0]/2-a[2]/2+a[0]*W0/w/2+a[2]*H0/h/2,a[5]-a[1]/2-a[3]/2+a[1]*W0/w/2+a[3]*H0/h/2];}
   const o=orAdd({nm:f.name,img,w,h,aff,full:W0+'×'+H0+' px'});msg.push(o.tri?'✓ '+f.name:'⚠ '+f.name+': tidak menimpa topografi yang dimuat (periksa sistem koordinat / world file)');}catch(e){msg.push('✗ '+f.name+': '+e.message);}}
 for(const f of tfs){try{const a=await wf(f),r=await orTiff(f,a),o=orAdd(r);msg.push((o.tri?'✓ ':'⚠ ')+f.name+(r.note?' · '+r.note:'')+(o.tri?'':': tidak menimpa topografi yang dimuat'));}catch(e){msg.push('✗ '+f.name+': '+e.message);}}
 if(!ims.length&&!tfs.length)msg.push('Pilih gambar (JPG / PNG) bersama world file-nya, atau GeoTIFF (.tif).');return msg;}
function orList(){const el=$('orl');if(!el)return;el.innerHTML=ORT.length?'':'<div class="hint">Belum ada ortofoto.</div>';ORT.forEach(o=>{const d=document.createElement('div');d.style.cssText='border-top:1px solid #e3e7ee;padding:6px 0';
  d.innerHTML='<div class="fl" style="margin:0"><label style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" title="'+esc(o.nm)+'"><input type="checkbox" data-k="on"'+(o.on?' checked':'')+'> '+esc(o.nm)+'</label><button class="sm" data-k="del" title="Hapus">&#10005;</button></div>'+
   '<div class="fl" style="margin:2px 0 0"><span class="hint" style="margin:0">'+esc(o.full||'')+(o.tri?'':' · di luar topografi')+'</span><span style="flex:1"></span><label title="Dikalikan hillshade topografi supaya lereng dan teras tetap terbaca"><input type="checkbox" data-k="shade"'+(o.shade?' checked':'')+'> shading</label><input type="range" data-k="op" min="0.2" max="1" step="0.05" value="'+o.op+'" style="width:80px" title="Transparansi"></div>';
  d.querySelector('[data-k=on]').onchange=e=>{o.on=e.target.checked;for(const m of o.m)m.visible=o.on;legend();};d.querySelector('[data-k=del]').onclick=()=>{orDel(o);orList();legend();};
  d.querySelector('[data-k=shade]').onchange=e=>{o.shade=e.target.checked;orSync();};d.querySelector('[data-k=op]').oninput=e=>{o.op=+e.target.value;for(const m of o.m)m.material.opacity=o.op;};el.appendChild(d);});}
function orWin(){let w=$('ortw');if(w)return w;w=document.createElement('div');w.id='ortw';w.className='flw win';w.style.width='360px';
 w.innerHTML='<div class="flh"><b><span class="cr">File &#8250; </span>Ortofoto</b><span class="sp"></span><button class="x">&#10005;</button></div><div class="flb">'+
 '<div class="hint">Foto udara / citra yang ditempel pada permukaan topografi, tetap dengan shading dan relief. Pilih <b>gambar + world file</b> (mis. foto.jpg + foto.jgw) sekaligus, atau <b>GeoTIFF</b> (.tif). Koordinatnya harus sama dengan topografi.</div>'+
 '<div class="fl"><button class="pri" id="orgo">&#8679; Impor ortofoto…</button><input type="file" id="orf" multiple accept=".jpg,.jpeg,.png,.webp,.gif,.bmp,.tif,.tiff,.jgw,.pgw,.tfw,.wld,.jpgw,.pngw,.gfw,.bpw,.wgw" style="display:none"></div>'+
 '<div id="orw" class="hint" style="white-space:pre-line"></div><div id="orl"></div></div>';
 const iw=$('iw');(iw&&iw.parentNode?iw.parentNode:document.body).insertBefore(w,iw||null);w.querySelector('.x').onclick=()=>winShow(w,false);try{flDrag(w);}catch(_){}try{dockInit();}catch(_){}
 $('orgo').onclick=()=>$('orf').click();$('orf').onchange=async e=>{const fs=[...(e.target.files||[])];if(!fs.length)return;const m=$('orw');if(!TP.length){m.textContent='Impor topografi dulu: ortofoto ditempel pada permukaan topografi.';e.target.value='';return;}m.textContent='Membaca…';const r=await orFiles(fs);m.textContent=r.join('\n');e.target.value='';orList();legend();};return w;}
function orOpen(){const w=orWin();orList();winShow(w,true);}
/* topografi dibangun ulang / diwarnai ulang → ortofoto ditempel ulang */
{const _b=tpBuild;tpBuild=function(s){const r=_b.apply(this,arguments);try{if(ORT.length)setTimeout(orSync,0);}catch(_){}return r;};}
{const _p=tpcPaint;tpcPaint=function(s){const r=_p.apply(this,arguments);try{if(ORT.length)setTimeout(orSync,0);}catch(_){}return r;};}
{const _l=window.layRender;window.layRender=function(){const r=_l.apply(this,arguments);try{const el=$('layb');if(el)for(const o of ORT){const d=document.createElement('div');d.className='lrow';
 d.innerHTML='<input type="checkbox"'+(o.on?' checked':'')+'><i style="background:linear-gradient(135deg,#5b7a3a,#b79a6a 60%,#8aa0ad)"></i><span class="t" title="'+esc(o.nm)+'">Ortofoto · '+esc(o.nm)+'</span><button class="x" title="Hapus">&#10005;</button>';
 d.querySelector('input').onchange=e=>{o.on=e.target.checked;for(const m of o.m)m.visible=o.on;orList();};d.querySelector('button').onclick=()=>{orDel(o);orList();legend();};el.appendChild(d);}}catch(_){}return r;};}
{const _p=pjReset;pjReset=function(){try{while(ORT.length)orDel(ORT[0]);orList();}catch(_){}return _p.apply(this,arguments);};}
try{window.__PS3.orto={open:orOpen,files:orFiles,save:()=>orSave().map(q=>[q.nm,q.src.length]),list:()=>ORT.map(o=>({nm:o.nm,w:o.w,h:o.h,tri:o.tri,on:o.on,aff:o.aff}))};}catch(_){}
/* ---------- Demo bab S ---------- */
/* ortofoto fiktif untuk demo: dibuat dari topografi latihan (warna lahan + tekstur + jalan), bukan foto nyata */
function orDemoImg(){/* */const w=900,h=700,px=1.4,c0=DP(0,-60),E0=c0[0]-w*px/2,N1=c0[1]+h*px/2,cn=document.createElement('canvas');cn.width=w;cn.height=h;const cx=cn.getContext('2d'),im=cx.createImageData(w,h);let sd=7;const rnd=()=>{sd=(sd*16807)%2147483647;return sd/2147483647;},nz=new Float32Array(w*h);for(let i=0;i<w*h;i++)nz[i]=rnd();
 for(let j=0;j<h;j++)for(let i=0;i<w;i++){const z=topoZ(E0+(i+0.5)*px,N1-(j+0.5)*px),t=isFinite(z)?Math.max(0,Math.min(1,(z-250)/130)):0.5,n=(nz[j*w+i]+nz[(j>>2<<2)*w+(i>>2<<2)]*2+nz[(j>>4<<4)*w+(i>>4<<4)]*3)/6,q=(j*w+i)*4;im.data[q]=70+t*95+n*42;im.data[q+1]=104+t*40+n*42;im.data[q+2]=52+t*45+n*30;im.data[q+3]=255;}
 cx.putImageData(im,0,0);cx.strokeStyle='rgba(214,196,160,.95)';cx.lineWidth=5;cx.beginPath();cx.moveTo(0,h*0.16);cx.bezierCurveTo(w*0.3,h*0.05,w*0.55,h*0.3,w,h*0.22);cx.stroke();cx.lineWidth=3.5;cx.beginPath();cx.moveTo(w*0.12,h);cx.bezierCurveTo(w*0.2,h*0.7,w*0.1,h*0.4,w*0.3,h*0.12);cx.stroke();
 return {nm:'ortofoto_fiktif.png',img:cn,w,h,aff:[px,0,0,-px,E0+px/2,N1-px/2],full:w+'×'+h+' px · fiktif'};}
try{DMCH.push({id:'S',nm:'Ortofoto: foto udara di atas topografi, tetap dengan shading & relief',run:async()=>{
 if(!dmPfOk()){await dmCap('Ortofoto','Menyiapkan pit final','Memakai topografi & pit final fiktif dari bab B — dibangun cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 const S='S · Ortofoto';let o=null;try{dmWin();await dmCam([...DP(0,-60),300,900,0.6],1300);
 await dmCap(S,'File → Ortofoto','Impor foto udara: gambar JPG / PNG bersama world file-nya (.jgw / .pgw), atau GeoTIFF. Di demo ini dipakai ortofoto fiktif yang dibuat dari topografi latihan.');
 {const mb=[...document.querySelectorAll('.shmt')].find(b=>b.textContent==='File');if(mb){await dmClick(mb,{noFire:true});mb.click();await dW(700);try{mb.click();}catch(_){}}}orOpen();dmWin('ortw');await dW(500);await dmPoint('#orgo');await dW(900);
 o=orAdd(orDemoImg());orList();legend();$('orw').textContent='✓ ortofoto_fiktif.png';await dW(1800);
 await dmShotL('X01_ortofoto',S,'Ortofoto di atas topografi','File → Ortofoto → Impor: pilih gambar + world file (atau GeoTIFF). Foto ditempel pada permukaan topografi; desain pit tetap tampil di atasnya.');
 await dmCap(S,'Shading dan relief tetap ada','Foto mengikuti relief topografi dan dikalikan hillshade (arah matahari dari Tampilan → Warna topografi), jadi lereng tetap terbaca dari sudut miring.');
 await dmCam([...DP(60,-40),300,560,1.0],1700);await dW(1800);await dmShotL('X02_relief',S,'Shading dan relief','Dari sudut miring foto mengikuti bentuk lahan. Centang "shading" mematikan / menghidupkan hillshade; penggeser mengatur transparansi.');
 await dmCap(S,'Shading mati / hidup','Tanpa shading foto tampak datar; dengan shading lereng dan punggungan kembali jelas.');{const c=document.querySelector('#orl [data-k=shade]');if(c){await dmClick(c);await dW(1700);const c2=document.querySelector('#orl [data-k=shade]');if(c2){await dmClick(c2);await dW(1500);}}}
 await dmCap('Selesai','Ortofoto','Ortofoto menjadi lapisan sendiri (tampil / sembunyi / hapus), ikut tergambar di Layout peta, dan ikut tersimpan di file project.');await dW(2500);}
 finally{try{if(o)orDel(o);orList();legend();}catch(_){}dmWin();}}});}catch(e){console.warn('demo S',e);}
