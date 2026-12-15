/* a103 · Strategi gali BERPUSAT (14 Des 2026, pemilik: "mengapa pergerakan fleet belum dari tengah ke samping? … opsi titik central yang
   di-klik user … melebar secara radial, atau persegi, atau ikut membentuk pola seperti pit final … kasih strategi lagi Dari Tepi ke tengah")
   Strategi gali (sq.str):
     ore   = Kejar ore → melebar ke tepi (a101: jarak ke blok ore terdekat)
     pusat = Dari titik pusat → melebar : blok diurutkan menurut "cincin" dari titik pusat ke batas area
     tepi  = Dari tepi ke tengah         : kebalikannya, cincin terluar dulu
     lama  = Titik muat dinamis (a68)
   Titik pusat (sq.cx, sq.cy): klik di 3D; kosong = pusat massa ore (tertimbang ton), tanpa ore = pusat blok.
   Pola melebar (sq.pola): radial (lingkaran) · persegi (persegi panjang searah strip/blok, menyesuaikan batas area) ·
   pit (ikut bentuk pit final: cincin sebangun dengan garis luar blok tambang dilihat dari titik pusat).
   Cincin ρ = r / R(θ) (0 di pusat, 1 di batas); skor waste & ore = −3 × ρ × (R median / jarak antar-blok). Pada pusat / tepi,
   "Pola loading dari arah" diabaikan dan bonus waste di atas ore dikurangi separuh supaya pola cincin yang memimpin. */
const APX={pick:false,g:null};
const AP_STRN={ore:'Kejar ore → melebar ke tepi',pusat:'Dari titik pusat → melebar',tepi:'Dari tepi ke tengah',lama:'Titik muat dinamis'};
try{AP_STRH.lama='Titik muat dinamis: blok berikutnya dipilih dari semua blok yang boleh digali sesuai kebutuhan periode, tidak harus menyisir berurutan.';
 AP_STRH.pusat='Dari titik pusat: galian dibuka di titik pusat lalu melebar cincin demi cincin sampai batas area — bentuk cincin mengikuti pola melebar. Ore dan waste tetap diambil bergantian dalam potongan kecil menuju SR maks.';
 AP_STRH.tepi='Dari tepi ke tengah: cincin terluar digali dulu lalu menyempit ke titik pusat — bentuk cincin mengikuti pola melebar. Cocok bila waste penutup di tepi harus dikupas lebih awal.';}catch(_){}
apStrHint=function(v){return AP_STRH[v]||AP_STRH.lama;};
function apStrNm(v){return (AP_STRN[v]||AP_STRN.lama).toLowerCase();}
function apStrOpt(v){return Object.keys(AP_STRN).map(k=>'<option value="'+k+'"'+((v||'lama')===k?' selected':'')+'>'+AP_STRN[k]+'</option>').join('');}
function apRadial(v){return v==='pusat'||v==='tepi';}
/* posisi blok (koordinat dunia) & satuan jarak antar-blok */
function apXY(B,Gd){const xy=o=>{if(Gd&&Gd.cx){const c=Math.round((o.j0+o.j1)/2)*Gd.nx+Math.round((o.i0+o.i1)/2),x=Gd.cx[c],y=Gd.cy[c];if(x===x&&y===y)return [x,y];}return [(o.i0+o.i1)/2,(o.j0+o.j1)/2];};
 const P=new Map(B.map(o=>[o.key,xy(o)])),byK=new Map();for(const o of B)(byK.get(o.k)||byK.set(o.k,[]).get(o.k)).push(o);const nn=[];
 for(const o of B.slice(0,400)){const a=P.get(o.key);let m=Infinity;for(const q of byK.get(o.k)){if(q===o)continue;const b=P.get(q.key),d=Math.hypot(a[0]-b[0],a[1]-b[1]);if(d>1e-9&&d<m)m=d;}if(isFinite(m))nn.push(m);}
 nn.sort((x,y)=>x-y);return {P,u:nn.length?nn[nn.length>>1]:1};}
function apPusat(B,P,sq){if(isFinite(+sq.cx)&&isFinite(+sq.cy)&&sq.cx!==''&&sq.cy!==''&&sq.cx!=null&&sq.cy!=null)return {C:[+sq.cx,+sq.cy],auto:false};
 let w=0,x=0,y=0;for(const o of B){const t=o.ore||0;if(t>0){const p=P.get(o.key);w+=t;x+=t*p[0];y+=t*p[1];}}
 if(!(w>0)){for(const o of B){const p=P.get(o.key);w++;x+=p[0];y+=p[1];}}return {C:w>0?[x/w,y/w]:[0,0],auto:true};}
/* jari-jari batas R(θ) menurut pola melebar */
function apRadFn(B,P,C,pola,Gd,u){const NB=72,TW=2*Math.PI;let Rm=0;const pts=[];for(const o of B){const p=P.get(o.key),dx=p[0]-C[0],dy=p[1]-C[1],r=Math.hypot(dx,dy);pts.push([dx,dy,r]);if(r>Rm)Rm=r;}
 const pad=u*0.5;Rm=Math.max(Rm+pad,u);
 if(pola==='persegi'&&Gd&&isFinite(Gd.ux)){let up=0,um=0,vp=0,vm=0;for(const [dx,dy] of pts){const a=dx*Gd.ux+dy*Gd.uy,b=dx*Gd.vx+dy*Gd.vy;if(a>up)up=a;if(-a>um)um=-a;if(b>vp)vp=b;if(-b>vm)vm=-b;}
  up+=pad;um+=pad;vp+=pad;vm+=pad;return th=>{const cx=Math.cos(th),cy=Math.sin(th),a=cx*Gd.ux+cy*Gd.uy,b=cx*Gd.vx+cy*Gd.vy;let t=Infinity;if(a>1e-9)t=Math.min(t,up/a);else if(a<-1e-9)t=Math.min(t,um/-a);if(b>1e-9)t=Math.min(t,vp/b);else if(b<-1e-9)t=Math.min(t,vm/-b);return isFinite(t)?t:Rm;};}
 if(pola==='pit'){const R=new Float64Array(NB);for(const [dx,dy,r] of pts){let i=Math.floor(((Math.atan2(dy,dx)+TW)%TW)/TW*NB);if(i>=NB)i=0;if(r>R[i])R[i]=r;}
  /* sektor kosong (pusat di dekat tepi / bentuk cekung) diisi dari tetangga terdekat yang berisi */const R2=Float64Array.from(R);for(let i=0;i<NB;i++){if(R[i]>0)continue;let a=null,b=null;for(let k=1;k<NB&&(a==null||b==null);k++){if(a==null&&R[(i-k+NB)%NB]>0)a=[k,R[(i-k+NB)%NB]];if(b==null&&R[(i+k)%NB]>0)b=[k,R[(i+k)%NB]];}R2[i]=a&&b?(a[1]*b[0]+b[1]*a[0])/(a[0]+b[0]):a?a[1]:b?b[1]:Rm;}
  const R3=R2.map((v,i)=>Math.max(v,0.5*(R2[(i+NB-1)%NB]+R2[(i+1)%NB]))+pad);
  return th=>{const f=((th+TW)%TW)/TW*NB-0.5,i=Math.floor(f),t=f-i,a=R3[(i+NB)%NB],b=R3[(i+1+NB)%NB];return Math.max(u,a+(b-a)*t);};}
 return ()=>Rm;}
/* cincin tiap blok untuk strategi pusat / tepi (skor = −dZ) */
function apDzStr(B,Gd,sq){if(!apRadial(sq.str))return apDzOre(B,Gd);const {P,u}=apXY(B,Gd),{C}=apPusat(B,P,sq),rad=apRadFn(B,P,C,sq.pola||'radial',Gd,u);
 const rs=[];for(let i=0;i<36;i++)rs.push(rad(i/36*2*Math.PI));rs.sort((a,b)=>a-b);const Rs=3*rs[rs.length>>1]/Math.max(1e-9,u),D=new Map();
 for(const o of B){const p=P.get(o.key),dx=p[0]-C[0],dy=p[1]-C[1],rho=Math.min(1.2,Math.hypot(dx,dy)/rad(Math.atan2(dy,dx)));D.set(o.key,(sq.str==='tepi'?Math.max(0,1-rho):rho)*Rs);}
 return D;}
/* ---------- 3D: titik pusat + pratinjau cincin ---------- */
function apCtrClr(){if(APX.g){try{APX.g.parent&&APX.g.parent.remove(APX.g);}catch(_){}while(APX.g.children.length){const c=APX.g.children[0];APX.g.remove(c);clr(c);}}}
function apCtrDraw(){apCtrClr();let c,X;try{c=plCfg();X=plBlocks();}catch(_){return;}const on=X&&caraPlan()&&CARA.v==='auto'&&apRadial(c.sq.str)&&caraSchOn();if(!on)return;
 let Gd=null;try{Gd=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}const {P,u}=apXY(X.B,Gd),{C}=apPusat(X.B,P,c.sq),rad=apRadFn(X.B,P,C,c.sq.pola||'radial',Gd,u);
 let z=-1e9;try{for(const v of Gd.z0)if(v===v&&v>z)z=v;}catch(_){}if(!(z>-1e9))z=0;z+=3;
 if(!APX.g)APX.g=new THREE.Group();schGrp().add(APX.g);const col=c.sq.str==='tepi'?'#e8590c':'#1c7ed6';
 for(const f of [0.25,0.5,0.75,1]){const L=[];for(let i=0;i<=96;i++){const th=i/96*2*Math.PI,r=f*rad(th);L.push([C[0]+r*Math.cos(th),C[1]+r*Math.sin(th),z]);}try{const o=lineObj(L,f===1?'#495057':col,false,{depthTest:false});o.renderOrder=8;APX.g.add(o);}catch(_){}}
 try{const o=lineObj([[C[0],C[1],z-40],[C[0],C[1],z+25]],col,false,{depthTest:false});o.renderOrder=8;APX.g.add(o);const sp=sprite('pusat','#1C2733',0.014,V(C[0],C[1],z+28));sp.renderOrder=9;if(sp.material)sp.material.depthTest=false;APX.g.add(sp);}catch(_){}}
/* klik titik pusat di 3D */
function apPick(on){APX.pick=!!on;try{$('cv').style.cursor=APX.pick?'crosshair':'';}catch(_){}if(APX.pick){PL.pick=false;try{mbPick(false);}catch(_){}schMsg('Klik titik pusat galian di 3D (Esc = batal).');}try{apCtrUi();}catch(_){}}
(function(){let dn=null;const el=R.domElement;el.addEventListener('pointerdown',e=>{dn=APX.pick&&e.button===0?[e.clientX,e.clientY]:null;},true);
 el.addEventListener('pointerup',e=>{if(!APX.pick||!dn)return;const d=Math.hypot(e.clientX-dn[0],e.clientY-dn[1]);dn=null;if(d>5)return;let p=null;try{p=schHit(e);}catch(_){}if(!p){schMsg('Titik tidak mengenai topografi — klik di atas area tambang.',1);return;}
  e.stopPropagation();const c=plCfg();c.sq.cx=Math.round(p[0]*100)/100;c.sq.cy=Math.round(p[1]*100)/100;plSave();apPick(false);schMsg('Titik pusat: E '+c.sq.cx.toFixed(1)+' · N '+c.sq.cy.toFixed(1)+' — tekan <b>▶ Jalankan otomatis</b>.');try{plUi();}catch(_){}},true);
 addEventListener('keydown',e=>{if(e.key==='Escape'&&APX.pick){apPick(false);schMsg('Pilih titik pusat dibatalkan.');}});})();
/* baris titik pusat & pola di Aturan penggalian */
function apCtrUi(){const el=$('apctr');if(!el)return;let c;try{c=plCfg();}catch(_){return;}const s=c.sq,on=apRadial(s.str);el.style.display=on?'':'none';if(!on){apCtrDraw();return;}
 const man=s.cx!=null&&s.cx!==''&&isFinite(+s.cx);
 el.innerHTML='<div class="r">Titik pusat <button data-ac="pick" class="'+(APX.pick?'sch-on':'')+'" title="Klik satu titik di 3D sebagai pusat galian">&#8982; '+(APX.pick?'klik di 3D…':'Klik di 3D')+'</button> <button data-ac="auto" title="Pakai pusat massa ore (tertimbang ton)"'+(man?'':' disabled')+'>&#8635; otomatis</button> <span class="hint">'+(man?'E '+(+s.cx).toFixed(1)+' · N '+(+s.cy).toFixed(1):'otomatis: pusat massa ore')+'</span></div>'+
  '<div class="r">Pola melebar <select data-ac="pola"><option value="radial"'+((s.pola||'radial')==='radial'?' selected':'')+'>Radial (lingkaran)</option><option value="persegi"'+(s.pola==='persegi'?' selected':'')+'>Persegi (searah strip × blok)</option><option value="pit"'+(s.pola==='pit'?' selected':'')+'>Ikut bentuk pit final</option></select></div>'+
  '<div class="hint">Cincin biru (oranye untuk tepi → tengah) di 3D = urutan melebar.</div>';
 el.querySelectorAll('[data-ac]').forEach(x=>{const a=x.dataset.ac;if(a==='pola')x.onchange=()=>{c.sq.pola=x.value;plSave();apCtrUi();};else x.onclick=e=>{e.preventDefault();if(a==='pick')apPick(!APX.pick);else{c.sq.cx='';c.sq.cy='';plSave();apCtrUi();schMsg('Titik pusat kembali otomatis (pusat massa ore).');}};});
 apCtrDraw();}
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{apCtrUi();}catch(e){console.warn('a103',e);}return r;};}
{const _o=schOpen;schOpen=function(on){const r=_o.apply(this,arguments);try{if(!on){if(APX.pick)apPick(false);apCtrClr();}else apCtrDraw();}catch(_){}return r;};}
{const _c=caraSet;caraSet=function(){const r=_c.apply(this,arguments);try{if(APX.pick&&CARA.v!=='auto')apPick(false);apCtrDraw();}catch(_){}return r;};}
try{window.__PS3.ctr={dz:(sq)=>{const X=plBlocks();let Gd=null;try{Gd=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}return apDzStr(X.B,Gd,Object.assign({},plCfg().sq,sq||{}));},pusat:()=>{const X=plBlocks();let Gd=null;try{Gd=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}const {P}=apXY(X.B,Gd);return apPusat(X.B,P,plCfg().sq);},pick:v=>apPick(v)};}catch(_){}
/* a103b · aturan Detail & aturan diperkuat (pemilik: "perkuat lagi aturan ini")
   - bench atas unggul N blok: dicek ke semua arah (strip ±, blok ±, diagonal) — dulu hanya searah strip; kini juga di Otomatis.
   - akses (Otomatis): bench baru dibuka satu bukaan (drop cut), lalu hanya melebar ke blok yang bersebelahan dengan bukaan di
     bench itu → tidak ada pulau galian; bila jadwal buntu, satu bukaan baru diizinkan dan dicatat di ringkasan.
   - Klik blok: urutan klik pengguna tetap; pelanggaran dihitung (kartu periode bergaris merah). */
function apAturHint(c){const s=c.sq,a=[];if(s.prec)a.push('lereng kerja: bench atas harus habis '+Math.max(0,s.lead|0)+' blok ke segala arah');if(s.acc)a.push('akses: satu bukaan per bench lalu melebar ke blok tetangga');
 return a.length?'Berlaku di Klik blok & Otomatis — '+a.join(' · ')+'.':'Aturan mati: Otomatis hanya memakai "beda bench maks" di Aturan penggalian.';}
{const _r=apRun;apRun=function(){const r=_r.apply(this,arguments);try{r.nRelax=PL._nRelax|0;}catch(_){}return r;};}
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{const sm=$('apsum'),R0=PL.res;if(sm&&R0&&R0.nRelax&&!sm.dataset.a103){sm.dataset.a103='1';sm.insertAdjacentHTML('beforeend',' <span class="warn">Akses: '+R0.nRelax+'× bukaan baru terpaksa dibuka karena tidak ada blok tetangga yang boleh digali.</span>');}}catch(_){}return r;};}