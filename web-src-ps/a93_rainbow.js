/* a93: RAINBOW CONTOUR (pemilik 30 Nov 2026) — menu Desain → Rainbow Contour.
   Raster 2D selisih elevasi dua permukaan (A − B), diwarnai pelangi per kelas rentang (biru = terendah … merah = tertinggi, seperti Surpac).
   Contoh: topografi sebelum vs sesudah (perubahan galian), topografi update vs desain pit (sisa galian / overcut).
   Nilai positif = A di atas B, negatif = A di bawah B; tombol Tukar membalik tandanya.
   Kelas: interval tetap, atau KELAS SENDIRI (diskret; pemilik 30 Nov 2026): batas kelas diketik bebas (mis. -10, -5, 0, 5, 10 →
   < -10, -10…-5, …, ≥ 10), warna tiap kelas bisa diganti dengan mengklik kotak warnanya di tabel.
   Hasil menjadi lapisan sendiri (panel Lapisan), bisa diekspor PNG, dan ikut tergambar di Layout peta (→ PDF).
   Tampil sebagai bidang datar di atas permukaan, atau (centang Drape) mengikuti relief permukaan yang lebih tinggi dari A dan B. Dihitung hanya di tempat kedua permukaan punya data;
   bagian desain yang berada di atas topografi tertinggi yang dimuat tidak dihitung. */
const RB={a:'',b:'',step:5,tol:0.1,cell:0,op:0.85,on:true,drape:false,mode:'int',br:'-10, -5, 0, 5, 10',cc:{},res:null,g:null};
function rbSurf(){const o=[];TP.forEach(s=>o.push({id:'tp:'+s.nm,nm:'Topografi · '+s.nm.replace(/^[0-9a-f]{8}-/,''),G:s.G,z:(x,y)=>gridZ(s.G,x,y)}));
 /* bagian TIN desain yang menjulang di atas tanah (dinding pit yang terbuka ke lereng) bukan permukaan galian:
    desain hanya dipakai di tempat ia tidak lebih tinggi dari topografi TERTINGGI yang dimuat (mis. topografi awal). */
 const zT=(x,y)=>{let m=NaN;for(const s of TP){const z=gridZ(s.G,x,y);if(z===z&&!(m>=z))m=z;}return m;};
 try{for(const d of schDes()){const f=schDesZ(d);o.push({id:'ds:'+d.id,nm:'Desain · '+d.nm,G:d.G,z:(x,y)=>{const z=f(x,y);return z<=zT(x,y)+0.05?z:NaN;}});}}catch(_){}return o;}
function rbCol(t){const h=(1-t)*240,c=new THREE.Color('hsl('+Math.round(h)+',90%,50%)');return [Math.round(c.r*255),Math.round(c.g*255),Math.round(c.b*255)];}
function rbNum(v,d){return v.toLocaleString('id-ID',{minimumFractionDigits:d||0,maximumFractionDigits:d||0});}
function rbCalc(){const L=rbSurf(),A=L.find(s=>s.id===RB.a),B=L.find(s=>s.id===RB.b);if(!A||!B)throw new Error('Pilih permukaan A dan B.');if(A===B)throw new Error('Permukaan A dan B sama.');
 const bx=G=>[G.x0,G.y0,G.x0+G.cell*(G.nx-1),G.y0+G.cell*(G.ny-1)],a=bx(A.G),b=bx(B.G),x0=Math.max(a[0],b[0]),y0=Math.max(a[1],b[1]),x1=Math.min(a[2],b[2]),y1=Math.min(a[3],b[3]);
 if(!(x1>x0&&y1>y0))throw new Error('Kedua permukaan tidak bertumpang-tindih.');
 const step=Math.max(0.01,+RB.step||5),tol=Math.max(0,+RB.tol||0),cell=RB.cell>0?+RB.cell:Math.max(1,Math.ceil(Math.max(x1-x0,y1-y0)/600)),nx=Math.max(1,Math.floor((x1-x0)/cell)),ny=Math.max(1,Math.floor((y1-y0)/cell)),D=new Float32Array(nx*ny);
 let lo=1e18,hi=-1e18,zt=-1e18,n=0,i0=1e9,i1=-1,j0=1e9,j1=-1;const K=new Map();
 /* kelas sendiri: BR = batas menaik; indeks kelas = banyaknya batas ≤ selisih (0 = di bawah batas pertama) */let BR=null;if(RB.mode==='cus'){BR=[...new Set(String(RB.br).split(/[\s,;]+/).filter(t=>t!=='').map(t=>+t.replace(',','.')).filter(v=>isFinite(v)))].sort((p,q)=>p-q);if(!BR.length)throw new Error('Isi batas kelas, mis. -10, -5, 0, 5, 10.');}
 const kOf=BR?d=>{let k=0;while(k<BR.length&&d>=BR[k])k++;return k;}:d=>Math.floor(d/step);
 for(let j=0;j<ny;j++){const y=y1-(j+0.5)*cell;for(let i=0;i<nx;i++){const x=x0+(i+0.5)*cell,za=A.z(x,y),zb=B.z(x,y);let d=NaN;if(za===za&&zb===zb){d=za-zb;if(Math.abs(d)<tol)d=NaN;else{n++;if(i<i0)i0=i;if(i>i1)i1=i;if(j<j0)j0=j;if(j>j1)j1=j;if(d<lo)lo=d;if(d>hi)hi=d;const m=Math.max(za,zb);if(m>zt)zt=m;const k=kOf(d);let c=K.get(k);if(!c)K.set(k,c={k,n:0,v:0});c.n++;c.v+=d;}}D[j*nx+i]=d;}}
 if(!n)throw new Error('Tidak ada selisih ≥ '+tol+' m di area tumpang-tindih kedua permukaan.');
 const k0=BR?0:Math.floor(lo/step),k1=BR?BR.length:Math.floor(hi/step),a2=cell*cell;if(BR)for(let k=k0;k<=k1;k++)if(!K.has(k))K.set(k,{k,n:0,v:0});const C=[...K.values()].sort((p,q)=>q.k-p.k);
 const eLo=c=>BR?(c<=0?-Infinity:c>BR.length?Infinity:BR[c-1]):(k0+c)*step,colK=k=>{const u=BR&&RB.cc[k];if(u){const t=new THREE.Color(u);return [Math.round(t.r*255),Math.round(t.g*255),Math.round(t.b*255)];}return rbCol(k1>k0?(k-k0)/(k1-k0):0.5);};
 for(const c of C){c.lo=eLo(c.k-k0);c.hi=eLo(c.k-k0+1);c.rgb=colK(c.k);c.area=c.n*a2;c.vol=c.v*a2;}
 const cn=document.createElement('canvas');cn.width=nx;cn.height=ny;const cx=cn.getContext('2d'),im=cx.createImageData(nx,ny),by=new Map(C.map(c=>[c.k,c.rgb]));
 for(let q=0;q<nx*ny;q++){const d=D[q];if(d!==d)continue;const c=by.get(kOf(d));im.data[q*4]=c[0];im.data[q*4+1]=c[1];im.data[q*4+2]=c[2];im.data[q*4+3]=255;}cx.putImageData(im,0,0);
 let vp=0,vn=0,ap=0,an=0;for(let q=0;q<nx*ny;q++){const d=D[q];if(d!==d)continue;if(d>0){vp+=d*a2;ap+=a2;}else{vn+=d*a2;an+=a2;}}
 RB.res={A:A.nm,B:B.nm,x0,y0:y1-ny*cell,x1:x0+nx*cell,y1,cell,nx,ny,step,tol,lo,hi,zt,C,cn,vp,vn,ap,an,bb:[i0,j0,i1,j1],fa:A.z,fb:B.z,k0,k1,cus:!!BR,eLo,colK};return RB.res;}
function rbClear(){RB.res=null;rbMesh();}
function rbMesh(){const r=RB.res;if(RB.g){W.remove(RB.g);try{RB.g.material.map.dispose();RB.g.material.dispose();RB.g.geometry.dispose();}catch(_){}RB.g=null;}if(!r)return;const g=new THREE.BufferGeometry(),t=new THREE.CanvasTexture(r.cn);t.magFilter=THREE.NearestFilter;t.minFilter=THREE.LinearFilter;
 if(RB.drape){/* jala di kotak data, tiap simpul di permukaan yang lebih tinggi dari A dan B (+0,4 m) supaya tidak tertutup keduanya */const a0=r.bb[0],b0=r.bb[1],sw=r.bb[2]+1-a0,sh=r.bb[3]+1-b0,st=Math.max(1,Math.ceil(Math.sqrt(sw*sh/60000))),nx=Math.ceil(sw/st),ny=Math.ceil(sh/st),P=[],U=[],I=[];
  for(let j=0;j<=ny;j++)for(let i=0;i<=nx;i++){const ci=Math.min(a0+i*st,a0+sw),cj=Math.min(b0+j*st,b0+sh),x=r.x0+ci*r.cell,y=r.y1-cj*r.cell,za=r.fa(x,y),zb=r.fb(x,y);let z=za===za&&zb===zb?Math.max(za,zb):za===za?za:zb===zb?zb:NaN;if(!(z===z)){z=topoZ(x,y);if(!(z===z))z=r.zt;}const v=V(x,y,z+0.4);P.push(v.x,v.y,v.z);U.push(ci/r.nx,1-cj/r.ny);}
  for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const a=j*(nx+1)+i,b=a+1,c=a+nx+2,d=a+nx+1;I.push(a,d,c,a,c,b);}
  g.setAttribute('position',new THREE.Float32BufferAttribute(P,3));g.setAttribute('uv',new THREE.Float32BufferAttribute(U,2));g.setIndex(I);
  RB.g=new THREE.Mesh(g,new THREE.MeshBasicMaterial({map:t,transparent:true,opacity:RB.op,alphaTest:0.05,depthWrite:false,side:THREE.DoubleSide,polygonOffset:true,polygonOffsetFactor:-2,polygonOffsetUnits:-2}));}
 else{const z=r.zt+1,P=[[r.x0,r.y0],[r.x1,r.y0],[r.x1,r.y1],[r.x0,r.y1]].map(p=>V(p[0],p[1],z));
  g.setAttribute('position',new THREE.Float32BufferAttribute(P.flatMap(v=>[v.x,v.y,v.z]),3));g.setAttribute('uv',new THREE.Float32BufferAttribute([0,0,1,0,1,1,0,1],2));g.setIndex([0,1,2,0,2,3]);
  RB.g=new THREE.Mesh(g,new THREE.MeshBasicMaterial({map:t,transparent:true,opacity:RB.op,depthTest:false,depthWrite:false,side:THREE.DoubleSide}));}
 RB.g.renderOrder=6;RB.g.visible=RB.on;W.add(RB.g);}
function rbRange(c){const dg=Number.isInteger(c.lo===-Infinity?c.hi:c.lo)&&Number.isInteger(c.hi===Infinity?c.lo:c.hi)?0:2,f=v=>(v>0?'+':'')+rbNum(v,dg);return c.lo===-Infinity?'< '+f(c.hi)+' m':c.hi===Infinity?'≥ '+f(c.lo)+' m':f(c.lo)+' … '+f(c.hi)+' m';}
function rbLegendHtml(){const r=RB.res;if(!r)return '';let h='<div class="hint" style="margin:6px 0 4px"><b>A − B</b>: '+esc(r.A)+' − '+esc(r.B)+'<br>positif = A di atas B · negatif = A di bawah B · sel '+rbNum(r.cell,r.cell<1?2:0)+' m · selisih '+rbNum(r.lo,2)+' … '+rbNum(r.hi,2)+' m</div>'+
 '<table style="width:100%;border-collapse:collapse;font-size:11.5px"><tr style="color:#667085;text-align:right"><td></td><td style="text-align:left">Rentang (m)</td><td>Luas (ha)</td><td>Volume (m³)</td></tr>';
 for(const c of r.C)h+='<tr style="text-align:right;border-top:1px solid #eef1f5"><td style="width:18px"><i'+(r.cus?' data-k="'+c.k+'" title="Klik untuk mengganti warna kelas ini"':'')+' style="display:inline-block;width:14px;height:11px;border:1px solid #0002;'+(r.cus?'cursor:pointer;':'')+'background:rgb('+c.rgb.join(',')+')"></i></td><td style="text-align:left">'+rbRange(c)+'</td><td>'+rbNum(c.area/1e4,2)+'</td><td>'+rbNum(c.vol,0)+'</td></tr>';
 return h+'<tr style="text-align:right;border-top:2px solid #cfd6e0;font-weight:600"><td></td><td style="text-align:left">Positif (A di atas B)</td><td>'+rbNum(r.ap/1e4,2)+'</td><td>'+rbNum(r.vp,0)+'</td></tr><tr style="text-align:right;font-weight:600"><td></td><td style="text-align:left">Negatif (A di bawah B)</td><td>'+rbNum(r.an/1e4,2)+'</td><td>'+rbNum(r.vn,0)+'</td></tr></table>';}
/* legenda pada kanvas 2D (PNG & Layout peta): kartu ringkas dengan bilah warna bertingkat dan beberapa angka batas saja,
   tingginya tetap berapa pun jumlah kelas (dulu satu baris per kelas: 48 baris untuk interval 1 m). f = skala huruf */
const RBLG=[158,236];
/* Layout peta: legenda Rainbow masuk ke kotak LEGENDA di blok judul (dipanggil lyDraw) */
function lyLegExtra(x,X,Y,f,w){if(!RB.res||!RB.on)return Y;rbLegendCv(x,X-14*f,Y-6*f,f*0.92,true);return Y+(RBLG[1]-14)*f*0.92;}
function rbLegendCv(x,X,Y,f,plain){const r=RB.res,w=RBLG[0]*f,h=RBLG[1]*f,n=r.k1-r.k0+1,bx=X+14*f,by=Y+50*f,bw=16*f,bh=128*f,ch=bh/n,cut=(t,m)=>t.length>m?t.slice(0,m-1)+'…':t;
 x.save();if(!plain){x.globalAlpha=0.94;x.fillStyle='#fff';x.beginPath();if(x.roundRect)x.roundRect(X,Y,w,h,5*f);else x.rect(X,Y,w,h);x.fill();x.globalAlpha=1;x.strokeStyle='#c5ccd6';x.lineWidth=0.8*f;x.stroke();}
 x.textBaseline='alphabetic';x.fillStyle='#14203a';x.font='600 '+(11.5*f)+'px "Segoe UI",Arial';x.fillText('Rainbow Contour',X+14*f,Y+21*f);x.fillStyle='#6b7480';x.font=(8.6*f)+'px "Segoe UI",Arial';x.fillText('selisih elevasi A − B (m)',X+14*f,Y+35*f);
 for(let q=0;q<n;q++){x.fillStyle='rgb('+r.colK(r.k1-q).join(',')+')';x.fillRect(bx,by+q*ch,bw,ch+0.6);}x.strokeStyle='#8a94a3';x.lineWidth=0.6*f;x.strokeRect(bx,by,bw,bh);
 /* angka di batas kelas: paling banyak ±7, selalu termasuk ujung atas & bawah (dan nol bila ada) */const sp=Math.max(1,Math.ceil(n/(r.cus?12:6))),T=new Set([0,n]);for(let q=0;q<=n;q+=sp)if(n-q>=sp*0.6||q===n)T.add(q);if(!r.cus&&r.k0<0&&r.k1>=0)T.add(r.k1+1);
 x.fillStyle='#14203a';x.font=(9*f)+'px "Segoe UI",Arial';x.textBaseline='middle';const dg=r.cus?([...T].every(q=>{const v=r.eLo(n-q);return !isFinite(v)||Number.isInteger(v);})?0:2):(r.step<1?2:0);for(const q of T){const v=r.eLo(n-q),yy=by+q*ch;if(!isFinite(v))continue;x.beginPath();x.moveTo(bx+bw,yy);x.lineTo(bx+bw+4*f,yy);x.strokeStyle='#8a94a3';x.stroke();x.fillText((v>0?'+':'')+rbNum(v,dg),bx+bw+8*f,yy);}
 x.textBaseline='alphabetic';x.fillStyle='#6b7480';x.font=(8*f)+'px "Segoe UI",Arial';x.fillText('A  '+cut(r.A.replace(/^(Topografi|Desain) · /,''),30),X+14*f,by+bh+20*f);x.fillText('B  '+cut(r.B.replace(/^(Topografi|Desain) · /,''),30),X+14*f,by+bh+32*f);
 x.fillStyle='#9aa3af';x.font=(7.4*f)+'px "Segoe UI",Arial';x.fillText('+ A di atas B   − A di bawah B',X+14*f,by+bh+46*f);x.restore();return [w,h];}
function rbPng(){const r=RB.res;if(!r)return;/* dipotong ke kotak data + tepi 8 % */const mg=Math.ceil(Math.max(r.bb[2]-r.bb[0],r.bb[3]-r.bb[1])*0.08)+2,a0=Math.max(0,r.bb[0]-mg),b0=Math.max(0,r.bb[1]-mg),a1=Math.min(r.nx,r.bb[2]+1+mg),b1=Math.min(r.ny,r.bb[3]+1+mg),sw=a1-a0,sh=b1-b0;
 const k=Math.max(1,Math.ceil(1400/sw)),m=44,lf=1.7,lw=RBLG[0]*lf+30,cn=document.createElement('canvas');cn.width=sw*k+2*m+lw;cn.height=Math.max(sh*k,RBLG[1]*lf)+2*m+34;const x=cn.getContext('2d');
 x.fillStyle='#fff';x.fillRect(0,0,cn.width,cn.height);x.fillStyle='#14203a';x.font='bold 22px Arial';x.fillText('Rainbow Contour — '+r.A+' − '+r.B,m,32);
 x.imageSmoothingEnabled=false;x.drawImage(r.cn,a0,b0,sw,sh,m,m+10,sw*k,sh*k);x.strokeStyle='#1b2a4e';x.strokeRect(m,m+10,sw*k,sh*k);
 x.font='14px Arial';x.fillText('E '+rbNum(r.x0+a0*r.cell,0)+' – '+rbNum(r.x0+a1*r.cell,0)+' · N '+rbNum(r.y1-b1*r.cell,0)+' – '+rbNum(r.y1-b0*r.cell,0)+' · sel '+r.cell+' m · positif = A di atas B · volume +'+rbNum(r.vp,0)+' / '+rbNum(r.vn,0)+' m³',m,m+10+sh*k+24);
 rbLegendCv(x,m+sw*k+20,m+10,lf);cn.toBlob(b=>dl(b,'rainbow_contour.png','image/png'));}
function rbWin(){let w=$('rbw');if(w)return w;w=document.createElement('div');w.id='rbw';w.className='flw win';w.style.width='380px';
 w.innerHTML='<div class="flh"><b><span class="cr">Desain &#8250; </span>Rainbow Contour</b><span class="sp"></span><button class="x">&#10005;</button></div><div class="flb">'+
 '<div class="hint">Peta warna selisih elevasi dua permukaan (<b>A − B</b>), dikelompokkan per rentang. Contoh: topografi sebelum − sesudah, atau topografi update − desain pit.</div>'+
 '<div class="fl"><label>Permukaan A</label><select id="rba" style="flex:1;min-width:0"></select></div>'+
 '<div class="fl"><label>Permukaan B</label><select id="rbb" style="flex:1;min-width:0"></select><button class="sm" id="rbsw" title="Tukar A dan B (tanda positif / negatif terbalik)">&#8645; Tukar</button></div>'+
 '<div class="fl"><label>Kelas</label><select id="rbmd" style="flex:1;min-width:0"><option value="int">Interval tetap</option><option value="cus">Kelas sendiri (diskret)</option></select></div>'+
 '<div class="fl" id="rbbrr" style="display:none"><label title="Batas antar kelas dalam meter, dipisah koma. Contoh -10, -5, 0, 5, 10 memberi 6 kelas: di bawah -10, -10…-5, -5…0, 0…5, 5…10, 10 ke atas.">Batas kelas (m)</label><input type="text" id="rbbr" placeholder="-10, -5, 0, 5, 10" style="flex:1;min-width:0"></div>'+
 '<div class="fl"><label>Interval kelas</label><input type="number" id="rbst" step="any" min="0.01" style="width:70px"><span>m</span><label style="margin-left:10px" title="Selisih yang lebih kecil dari nilai ini tidak diwarnai (dianggap tidak berubah)">abaikan &lt;</label><input type="number" id="rbtl" step="any" min="0" style="width:60px"><span>m</span></div>'+
 '<div class="fl"><label>Ukuran sel</label><input type="number" id="rbcl" step="any" min="0" placeholder="otomatis" style="width:80px"><span>m</span><label style="margin-left:10px">Transparansi</label><input type="range" id="rbop" min="0.2" max="1" step="0.05" style="flex:1;min-width:60px"></div>'+
 '<div class="fl" title="Raster mengikuti relief permukaan (yang lebih tinggi dari A dan B), bukan bidang datar"><label><input type="checkbox" id="rbdr"> Drape ke permukaan 3D (ikut relief)</label></div>'+
 '<div class="fl"><button class="pri" id="rbgo">&#9654; Hitung &amp; tampilkan</button><button class="sm" id="rbpng" disabled>&#8681; PNG</button><button class="sm" id="rbly" disabled title="Raster dan legendanya ikut tergambar di Layout peta (cetak / PDF)">Layout peta</button><button class="sm" id="rbdel" disabled>Hapus</button></div>'+
 '<div id="rbres"></div></div>';
 const iw=$('iw');(iw&&iw.parentNode?iw.parentNode:document.body).insertBefore(w,iw||null);
 w.querySelector('.x').onclick=()=>winShow(w,false);/* jendela dibuat belakangan: pasang geser / lepas-tambat seperti jendela lain */try{flDrag(w);}catch(_){}try{dockInit();}catch(_){}
 const md=()=>{const c=$('rbmd').value==='cus';$('rbbrr').style.display=c?'flex':'none';$('rbst').disabled=c;};$('rbmd').onchange=md;w._md=md;
 const run=()=>{RB.a=$('rba').value;RB.b=$('rbb').value;RB.mode=$('rbmd').value;RB.br=$('rbbr').value;RB.step=+$('rbst').value||5;RB.tol=+$('rbtl').value||0;RB.cell=+$('rbcl').value||0;const e=$('rbres');try{rbCalc();rbMesh();RB.on=true;if(RB.g)RB.g.visible=true;e.innerHTML=rbLegendHtml();/* kelas sendiri: klik kotak warna = ganti warna kelas itu */e.querySelectorAll('i[data-k]').forEach(i=>{i.onclick=()=>{const k=+i.dataset.k,c=RB.res.colK(k),inp=document.createElement('input');inp.type='color';inp.value='#'+c.map(v=>v.toString(16).padStart(2,'0')).join('');inp.style.cssText='position:fixed;left:-99px;top:0;opacity:0';document.body.appendChild(inp);inp.onchange=()=>{RB.cc[k]=inp.value;inp.remove();run();};inp.click();};});}catch(err){rbClear();e.innerHTML='<div class="warn">&#9888; '+esc(err.message)+'</div>';}rbBtn();legend();};
 $('rbgo').onclick=run;$('rbsw').onclick=()=>{const a=$('rba').value;$('rba').value=$('rbb').value;$('rbb').value=a;if(RB.res)run();};
 $('rbop').oninput=e=>{RB.op=+e.target.value;if(RB.g)RB.g.material.opacity=RB.op;};$('rbdr').onchange=e=>{RB.drape=e.target.checked;rbMesh();};$('rbpng').onclick=rbPng;$('rbdel').onclick=()=>{rbClear();$('rbres').innerHTML='';rbBtn();legend();};
 $('rbly').onclick=()=>{try{$('lytg').click();}catch(_){}};return w;}
function rbBtn(){for(const id of ['rbpng','rbly','rbdel']){const e=$(id);if(e)e.disabled=!RB.res;}}
function rbOpen(){const w=rbWin(),L=rbSurf(),opt=L.map(s=>'<option value="'+esc(s.id)+'">'+esc(s.nm)+'</option>').join('');
 const pick=(id,cur,def)=>{const e=$(id);e.innerHTML=opt;e.value=L.some(s=>s.id===cur)?cur:(def?def.id:'');};
 pick('rba',RB.a,L[0]);pick('rbb',RB.b,L.find(s=>s!==L[0]&&/^ds:/.test(s.id))||L[1]);$('rbmd').value=RB.mode;$('rbbr').value=RB.br;w._md();$('rbst').value=RB.step;$('rbtl').value=RB.tol;$('rbcl').value=RB.cell||'';$('rbop').value=RB.op;$('rbdr').checked=RB.drape;
 if(L.length<2)$('rbres').innerHTML='<div class="warn">Perlu dua permukaan: impor dua topografi, atau satu topografi dan satu desain pit.</div>';rbBtn();winShow(w,true);}
/* panel Lapisan */
{const _l=window.layRender;window.layRender=function(){const r=_l.apply(this,arguments);try{const el=$('layb');if(el&&RB.res){const d=document.createElement('div');d.className='lrow';const nm='Rainbow Contour · A − B';
 d.innerHTML='<input type="checkbox"'+(RB.on?' checked':'')+'><i style="background:linear-gradient(90deg,#1c4dff,#19d3c5,#3fd619,#f2e30c,#f21c0c)"></i><span class="t" title="'+esc(RB.res.A+' − '+RB.res.B)+'">'+nm+'</span><button class="x" title="Hapus">&#10005;</button>';
 d.querySelector('input').onchange=e=>{RB.on=e.target.checked;if(RB.g)RB.g.visible=RB.on;};d.querySelector('button').onclick=()=>{rbClear();const e=$('rbres');if(e)e.innerHTML='';rbBtn();legend();};el.appendChild(d);}}catch(_){}return r;};}
/* Layout peta: raster + legenda di dalam bingkai peta */
{const _d=lyDraw;lyDraw=function(){const r0=_d.apply(this,arguments);try{const r=RB.res;if(r&&RB.on&&LY.v){const cn=$('lycv'),P=PAP[$('lyp').value],x=cn.getContext('2d'),fr=lyFrame(P),S=+$('lyk').value>0?+$('lyk').value:LY.v.S,k=1000*(P[0]/P[2])/S,X=E=>fr.x+fr.w/2+(E-LY.v.cx)*k,Y=N=>fr.y+fr.h/2-(N-LY.v.cy)*k,f=P[0]/1754;
 x.save();x.beginPath();x.rect(fr.x,fr.y,fr.w,fr.h);x.clip();x.globalAlpha=Math.min(0.75,RB.op);x.imageSmoothingEnabled=false;x.drawImage(r.cn,X(r.x0),Y(r.y1),(r.x1-r.x0)*k,(r.y1-r.y0)*k);x.restore();/* garis bingkai tertimpa raster → gambar ulang */x.strokeStyle='#1b2a4e';x.lineWidth=2.2*f;x.strokeRect(fr.x,fr.y,fr.w,fr.h);}}catch(e){console.warn('rainbow layout',e);}return r0;};}
/* project baru / reset: hasil lama dibuang */
{const _p=pjReset;pjReset=function(){try{rbClear();const e=$('rbres');if(e)e.innerHTML='';rbBtn();}catch(_){}return _p.apply(this,arguments);};}
try{window.__PS3.rb={open:rbOpen,run:(a,b,o)=>{Object.assign(RB,o||{});RB.a=a;RB.b=b;rbCalc();rbMesh();legend();const r=RB.res;return {lo:r.lo,hi:r.hi,nx:r.nx,ny:r.ny,cell:r.cell,vp:r.vp,vn:r.vn,ap:r.ap,an:r.an,C:r.C.map(c=>[c.lo,c.hi,c.area,c.vol,c.rgb])};},surf:()=>rbSurf().map(s=>[s.id,s.nm]),png:rbPng,clear:rbClear};}catch(_){}
/* ---------- Demo bab Q ---------- */
try{DMCH.push({id:'Q',nm:'Rainbow Contour: peta warna selisih dua permukaan',run:async()=>{
 if(!dmPfOk()){await dmCap('Rainbow Contour','Menyiapkan pit final','Memakai topografi & pit final fiktif dari bab B — dibangun cepat lebih dulu.');const sp=DMO.spd,cp0=dmCap,sh=dmShot;DMO.spd=60;dmCap=async()=>{};dmShot=async()=>{};try{await dmPitFinal();}finally{DMO.spd=sp;dmCap=cp0;dmShot=sh;}}
 if(!TP.some(t=>/topo_aktual/.test(t.nm)))await dmLoad('tpf','topo_aktual_latihan.str',await dmGun('aktual'));await dW(600);
 const id=re=>{const q=rbSurf().find(s=>re.test(s.nm));return q?q.id:'';},T0=id(/topo_latihan/),T1=id(/topo_aktual/),DS=id(/Pit final/),S='Q · Rainbow Contour';
 const set=async(e,v)=>{e=$(e);await dmClick(e,{noFire:true});e.value=v;e.dispatchEvent(new Event('change'));await dW(500);},hit=async()=>{await dmClick('#rbgo');await dW(900);},pos=()=>{const w=$('rbw');w.style.left='12px';w.style.right='auto';w.style.top='78px';};
 const PL=[DX0+790,DY0+500,300,560,0];
 dmWin();await dmCam(PL,1300);await dmCap(S,'Menu Desain → Rainbow Contour','Peta warna selisih elevasi dua permukaan (A − B), dikelompokkan per rentang seperti di Surpac: biru = terendah, merah = tertinggi.');
 {const mb=[...document.querySelectorAll('.shmt')].find(b=>b.textContent==='Desain');if(mb){await dmClick(mb,{noFire:true});mb.click();await dW(700);const it=document.querySelector('.shmp [data-a=rbw]');if(it)await dmClick(it,{noFire:true});try{mb.click();}catch(_){}}}rbOpen();dmWin('rbw');pos();await dW(500);
 await dmCap(S,'1 · Topografi sebelum − sesudah','A = topografi awal, B = topografi aktual (sesudah digali). Interval kelas 5 m; selisih di bawah 0,1 m tidak diwarnai.');
 await set('rba',T0);await set('rbb',T1);await dmType('#rbst',5);await hit();pos();await dmPoint('#rbres');await dW(1800);await dmShotL('V01_sebelum_sesudah',S,'Topografi sebelum − sesudah','Pilih Permukaan A (topografi awal) dan B (topografi aktual), isi interval kelas, klik Hitung & tampilkan. Warna menunjukkan kedalaman galian; tabel memberi luas dan volume tiap rentang.');
 await dmCap(S,'2 · Tukar A dan B','Tombol Tukar membalik urutan: nilai positif menjadi negatif (A di bawah B). Warna ikut terbalik karena biru selalu nilai terendah.');
 await dmClick('#rbsw');await dW(1500);pos();await dmShotL('V02_tukar',S,'Tukar A dan B','Positif = A di atas B, negatif = A di bawah B. Tukar membalik tanda tanpa mengisi ulang.');
 await dmCap(S,'3 · Topografi aktual − desain pit','A = topografi aktual, B = pit final, interval 10 m: positif = material yang masih harus digali; negatif = galian yang sudah melewati desain (overcut).');
 await set('rba',T1);await set('rbb',DS);await dmType('#rbst',10);await hit();pos();await dmCam([DCX,DCY-40,300,760,0],1400);await dW(1500);await dmShotL('V03_topo_vs_desain',S,'Topografi aktual − desain pit','Sisa galian sampai desain pit final tampil per rentang 10 m beserta volumenya. Bagian desain yang menjulang di atas tanah tidak dihitung.');
 await dmCap(S,'Kelas sendiri (diskret)','Ganti "Interval tetap" menjadi "Kelas sendiri" dan ketik batas kelasnya, mis. 10, 25, 50, 75. Tiap kelas satu warna; klik kotak warna di tabel untuk menggantinya.');
 await set('rbmd','cus');await dmType('#rbbr','10, 25, 50, 75');await hit();pos();await dW(1500);await dmShotL('V03b_kelas_sendiri',S,'Kelas sendiri (diskret)','Batas kelas diketik bebas; peta, tabel luas / volume, dan legenda mengikuti kelas itu. Warna tiap kelas bisa diganti dari kotak warnanya.');await set('rbmd','int');await hit();pos();
 await dmCap(S,'4 · Drape ke permukaan 3D','Centang Drape: raster mengikuti relief permukaan, tidak lagi bidang datar. Transparansi diatur dengan penggeser.');
 await dmClick('#rbdr');await dW(600);await dmCam([DCX,DCY-40,300,700,0.85],1600);await dW(1800);await dmShotL('V04_drape',S,'Drape ke permukaan 3D','Raster ditempelkan pada permukaan yang lebih tinggi dari A dan B sehingga terbaca dari sudut miring.');
 await dmCap(S,'5 · Lapisan, PNG dan Layout peta','Hasil menjadi lapisan "Rainbow Contour" di panel Lapisan (centang / hapus). Tombol PNG mengekspor gambar berlegenda; di Layout peta rasternya ikut tercetak ke PDF.');
 await dmPoint('#rbpng');await dW(700);await dmClick('#rbly');await dW(2200);await dmShotL('V05_layout',S,'Lapisan, PNG dan Layout peta','Raster dan legendanya ikut tergambar di Layout peta; cetak ke PDF dari sana.');try{$('lytg').click();}catch(_){}await dW(500);
 if($('rbdr').checked)$('rbdr').click();dmWin();await dmCam([DCX,DCY-40,300,760,0.5],1300);
 await dmCap('Selesai','Rainbow Contour','Selisih dua permukaan apa pun — topografi dengan topografi, atau topografi dengan desain — menjadi peta warna per rentang, lengkap dengan luas dan volume.');await dW(2500);}});}catch(e){console.warn('demo Q',e);}
