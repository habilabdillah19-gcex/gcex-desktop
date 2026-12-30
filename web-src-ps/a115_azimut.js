/* ===== a115: lereng menurut azimut dinding + transisi antarzona (prioritas 3 hasil komparasi, 30 Des 2026) =====
   Azimut sektor = arah hadap dinding (arah turun lereng, 0° = utara, searah jarum jam). Arah dinding di satu titik diambil terhadap bentuk
   acuan yang tetap (lantai / batas desain; Edit pit: string yang dibentuk ulang), bukan terhadap bench sebelumnya, sehingga batas sektor
   tidak merayap antar-bench. Urutan nilai: umum → rentang RL → azimut → zona poligon → per bench (a62). Bila bertumpuk, baris paling bawah.
   Transisi (m sepanjang dinding) seluruhnya di sisi yang lebih curam: sisi yang lebih landai selalu memakai nilainya sendiri.
   SAZ kosong dan AZL = 0 → jalur lama (hasil identik). Pasangan native: ps-core/src/desain/azimut.rs. */
function azAktif(){return SAZ.length>0||(AZL>0&&SECT.length>0);}
/* null = NaN yang disimpan JSON (isian kosong); isFinite(null) bernilai true sehingga dulu terbaca 0 */
function azIsi(s){const o=Object.assign({},s);for(const k of ['A','B','N','_B','z0','z1','az0','az1','z','zTop','zBot'])if(o[k]===null)o[k]=NaN;return o;}
/* project yang dibuka: aturan RL / per bench, zona, dan RL tiap area (0.1.53; dulu berm kosong jadi 0 m, zona tanpa batas RL tidak berlaku, area kedua jatuh ke RL 0) */
function pjIsi(pj){const area=b=>{if(!b)return b;const o=azIsi(b);if(o.extra)o.extra=o.extra.map(azIsi);return o;};for(const k of ['ovr','sect','saz'])if(Array.isArray(pj[k]))pj[k]=pj[k].map(azIsi);for(const k of ['base','fbase'])if(pj[k])pj[k]=area(pj[k]);if(pj.stg&&pj.stg.base)pj.stg.base=area(pj.stg.base);return pj;}
function azCincin(P){return P.filter(r=>cArea(r)>0).map(ringOf);}
function azAcu(P){if(AZPIN)return AZPIN;let U=null;if(BASE)for(const a of areas()){const Q=areaP(a);U=U&&U.length?cUnion(U,Q):Q;}return azCincin(U&&U.length?U:P);}
/* operasi edit: acuan dipasang di dalamnya (AZPIN) dan dilepas setelah selesai */
{const pin=f=>function(){const o=AZPIN;try{return f.apply(this,arguments);}finally{AZPIN=o;}};runEdit=pin(runEdit);runDeepen=pin(runDeepen);runResize=pin(runResize);}
function azRuas(p,a,b){const dx=b[0]-a[0],dy=b[1]-a[1],l=dx*dx+dy*dy;let t=l>0?((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l:0;t=Math.max(0,Math.min(1,t));const q=[a[0]+dx*t,a[1]+dy*t];return [Math.hypot(q[0]-p[0],q[1]-p[1]),q];}
function azimut(v){const a=Math.atan2(v[0],v[1])*180/Math.PI;return a<0?a+360:a;}
function azMuat(s,d){if(!Number.isFinite(s.az0)||!Number.isFinite(s.az1))return false;const m=x=>((x%360)+360)%360,w=m(s.az1-s.az0);return w<1e-9||m(d-s.az0)<w;}
function azRL(s,z){return !(Number.isFinite(s.z0)&&z<s.z0-1e-6)&&!(Number.isFinite(s.z1)&&z>=s.z1-1e-6);}
/* azimut hadap dinding yang melewati titik q */
function azDi(acu,q){let d=1e18,k=null;for(const r of acu)for(let i=0;i<r.length;i++){const a=r[i],b=r[(i+1)%r.length],e=azRuas(q,a,b);if(e[0]<d){d=e[0];k=[r,a,b,e[1]];}}
 if(!k)return 0;const [r,a,b,t]=k;if(d>0.5){const s=inPoly(q,r)?-1:1;return azimut([(t[0]-q[0])*s,(t[1]-q[1])*s]);}return azimut([-(b[1]-a[1]),b[0]-a[0]]);}
/* sudut muka untuk dinding yang menghadap d, hanya dari aturan azimut (jalan lurus bebas) */
function azSudut(d,zz,df){let v=df;for(const s of SAZ)if(azRL(s,zz)&&azMuat(s,d)&&Number.isFinite(s.A)&&s.A>0)v=s.A;return v;}
function azProj(H,A){return H/Math.tan(Math.min(A,88.9)*Math.PI/180);}
/* jarak muka bench dan berm terbesar yang mungkin di RL zz */
function azMaks(zz,p){let a=p.a,B=p.B;if(azAktif())for(const s of SAZ.filter(q=>azRL(q,zz)).concat(secAt(zz))){if(s.A>0)a=Math.max(a,azProj(p.H,s.A));if(s.B>=0&&s.B!==null)B=Math.max(B,s.B);}return {a,B};}
function azNilai(acu,q,zz,w,H,df){let v=df;const pk=s=>{if(w==='a'&&Number.isFinite(s.A)&&s.A>0)v=azProj(H,s.A);else if(w!=='a'&&Number.isFinite(s.B)&&s.B>=0)v=s.B;};
 if(SAZ.length){const d=azDi(acu,q);for(const s of SAZ)if(azRL(s,zz)&&azMuat(s,d))pk(s);}for(const s of secAt(zz))if(inPoly(q,s.ring))pk(s);return v;}
/* nilai per ruas (melingkar): maksimum dalam ± L/2 lalu rata-rata dalam ± L/2; ruas yang jendelanya seragam mendapat nilai persis */
function azHalus(v,l){const n=v.length;if(AZL<=0||v.every(x=>x===v[0]))return v.slice();const r=AZL/2,J=i=>{const j=[i];for(const maju of [true,false]){let d=l[i]/2,k=i;for(let c=1;c<n;c++){k=maju?(k+1)%n:(k+n-1)%n;if(d+l[k]/2>r)break;d+=l[k];j.push(k);}}return j;};
 const m=v.map((x,i)=>{let a=x;for(const k of J(i))a=Math.max(a,v[k]);return a;});
 return m.map((x,i)=>{const j=J(i);if(!j.some(k=>m[k]!==x))return x;let s=0,w=0;for(const k of j){s+=m[k]*l[k];w+=l[k];}return s/w;});}
/* nilai per ruas cincin tertutup t (sudah dirapatkan); nilai per bench (a62) mengalahkan azimut dan zona */
function azRing(t,acu,zz,w,H,df){const n=t.length-1,o=gbRowAt(zz),g=w==='a'?azProj(H,gbRowA(o)):gbRowB(o);if(g===g)return new Array(n).fill(g);const v=[],l=[];
 for(let i=0;i<n;i++){const a=t[i],b=t[i+1];v.push(azNilai(acu,[(a[0]+b[0])/2,(a[1]+b[1])/2],zz,w,H,df));l.push(Math.hypot(b[0]-a[0],b[1]-a[1]));}return azHalus(v,l);}
/* tiap cincin P dirapatkan 2 m + jarak per ruas */
function azProfil(P,acu,zz,w,H,df){return P.filter(r=>r.length>2).map(r=>{const q=r.map(c=>[c.X/CS+O[0],c.Y/CS+O[1],0]);q.push(q[0]);const t=densify(q,2).map(c=>[c[0],c[1]]);return {t,v:azRing(t,acu,zz,w,H,df)};});}
function azNilaiDi(pf,q){let d=1e18,v=0;for(const p of pf)for(let i=0;i<p.v.length;i++){const e=azRuas(q,p.t[i],p.t[i+1])[0];if(e<d){d=e;v=p.v[i];}}return v;}
/* pita di kedua sisi garis, lebar per ruas: ruas bernilai tetap memakai sudut bench (tajam / bulat), ruas transisi bulat */
function azPita(pf,vmin){const U=[];for(const q of pf){const n=q.v.length;let s0=0;for(let i=0;i<n;i++)if(q.v[i]!==q.v[(i+n-1)%n]){s0=i;break;}
  let i=0;while(i<n){const v=q.v[(s0+i)%n];let j=i+1;while(j<n&&q.v[(s0+j)%n]===v)j++;
   if(v>vmin+1e-9&&v>0){const tetap=j-i>2;let a=i;while(a<j){/* polyline pendek yang saling tindih: garis yang menutup sendiri membuat offset terbalik */const b=Math.min(a+60,j),L=[];for(let k=a;k<=b;k++)L.push(q.t[(s0+k)%n]);
     const co=new ClipperLib.ClipperOffset(2.5,0.02*CS);co.AddPath(toC(L),tetap&&CORNER==='miter'?JT.jtMiter:JT.jtRound,tetap?ET.etOpenButt:ET.etOpenRound);const out=new ClipperLib.Paths();co.Execute(out,v*CS);for(const x of out)U.push(x);if(b===j)break;a=b-4;}}
   i=j;}}return orientAll(U);}
/* offset dengan jarak berbeda di sepanjang dinding */
function offVar(P,sg,zz,w,H,df){const pf=azProfil(P,azAcu(P),zz,w,H,df);let vm=1e18;for(const q of pf)for(const v of q.v)vm=Math.min(vm,v);if(vm>1e17)return P;const R=vm>0?cOff(P,sg*vm):P.slice(),U=azPita(pf,vm);if(!U.length)return R;return tidy(sg>0?cUnion(R,U):cDiff(R,U));}
/* batuan (proyeksi batas topo) digeser ke dalam pit dengan jarak per arah dinding */
function azBatu(P,acu,zz,w,H,df){const pf=azProfil(P,acu,zz,w,H,df),k0=CORNER;CORNER='round';let U;try{U=azPita(pf,0);}finally{CORNER=k0;}for(const q of P)U.push(q);const c=new ClipperLib.Clipper();c.AddPaths(U,ClipperLib.PolyType.ptSubject,true);const V=new ClipperLib.Paths();c.Execute(ClipperLib.ClipType.ctUnion,V,ClipperLib.PolyFillType.pftNonZero,ClipperLib.PolyFillType.pftNonZero);return V;}

/* ---------- isian (Geoteknik, di atas Zona geoteknik) ---------- */
{const w=$('secl').closest('.secw'),d=document.createElement('div');d.className='secw';d.id='azw';
 d.innerHTML='<div class="fl"><b style="flex:1">Lereng menurut azimut</b><button id="azadd" class="sm">&#10010; Sektor azimut</button></div><div id="azl"></div>'+
 '<div class="fl" title="Peralihan sudut dan berm di antara dua sektor / zona, diukur sepanjang dinding. Seluruhnya di sisi yang lebih curam. 0 = batas tegas.">Transisi antarsektor / antarzona <input id="aztr" type="number" step="any" min="0" style="width:60px"><span class="u">m</span></div>'+
 '<div class="hint">Azimut = arah hadap dinding, searah jarum jam dari utara: 0° = menghadap utara (dinding sisi selatan pit), 90° = menghadap timur (dinding sisi barat). 315 sampai 45 = melewati utara. Kolom kosong ikut nilai umum.</div>'+
 '<div class="hint"><b>Urutan nilai:</b> umum → rentang RL → azimut → zona geoteknik → per bench. Yang lebih kanan menang; dalam satu daftar, baris paling bawah menang.</div>'+
 '<div class="fl"><button id="azcsv" class="sm">&#8681; Tabel lereng per sektor (.csv)</button></div>';w.parentNode.insertBefore(d,w);}
function azBaru(){if(!SAZ.length&&!SECT.length&&!(AZL>0))AZL=20;}
/* sudut antar-ramp rencana (tanpa jalan): N bench + satu berm */
function azIRA(p){return Math.atan2(p.N*p.H,p.N*azProj(p.H,p.A)+p.B)*180/Math.PI;}
function azPakai(s,p){return {H:p.H,A:Number.isFinite(s.A)&&s.A>0?s.A:p.A,B:Number.isFinite(s.B)&&s.B>=0?s.B:p.B,N:Number.isFinite(s.N)&&s.N>=1?Math.round(Math.min(p.N,s.N)):p.N};}
function azUmum(z){return Number.isFinite(z)?prmAt(z+0.01):prmAt(-1e9);}
function azRender(){const el=$('azl'),K=[['az0','Azimut',46],['az1','–',46],['A','Muka °',46],['B','Berm',40],['z0','<i style="flex-basis:100%;height:0"></i>RL',60],['z1','–',60]];$('aztr').value=AZL||0;
 el.innerHTML=SAZ.map((s,i)=>'<div class="lrow" style="flex-wrap:wrap"><input data-ak="nm" data-ai="'+i+'" value="'+esc(s.nm||'')+'" style="width:100%;font-weight:600">'+K.map(([k,l,w])=>l+'<input data-ak="'+k+'" data-ai="'+i+'" type="number" step="any"'+(k==='z0'?' placeholder="semua"':'')+' value="'+(Number.isFinite(s[k])?s[k]:'')+'" style="width:'+w+'px">').join('')+
  '<button data-ad="'+i+'">&#10005;</button><span class="hint" title="Sudut antar-ramp rencana: tinggi / (muka + berm), tanpa jalan">antar-ramp '+azIRA(azPakai(s,azUmum(s.z0))).toFixed(1)+'°</span></div>').join('');
 el.querySelectorAll('[data-ak]').forEach(c=>c.onchange=()=>{const k=c.dataset.ak,s=SAZ[+c.dataset.ai];let v=k==='nm'?c.value:(c.value===''||!isFinite(+c.value)?NaN:+c.value);if((k==='A'||k==='B')&&v<0)v=NaN;s[k]=v;azRender();secChanged();});
 el.querySelectorAll('[data-ad]').forEach(b=>b.onclick=()=>{SAZ.splice(+b.dataset.ad,1);azRender();secChanged();});}
$('azadd').onclick=()=>{azBaru();const a=SAZ.length?SAZ[SAZ.length-1].az1:0,m=Number.isFinite(a)?a:0;SAZ.push({nm:'Sektor '+(SAZ.length+1),az0:m,az1:(m+90)%360,A:NaN,B:NaN,z0:NaN,z1:NaN});azRender();secChanged();};
$('aztr').onchange=()=>{AZL=Math.max(0,+$('aztr').value||0);azRender();secChanged();};
{const f=$('secadd').onclick;$('secadd').onclick=function(){azBaru();azRender();return f.apply(this,arguments);};}
{const _s=secRender;secRender=function(){const r=_s.apply(this,arguments);azRender();return r;};}
{const _p=pjReset;pjReset=function(){SAZ=[];AZL=0;const r=_p.apply(this,arguments);azRender();return r;};}

/* ---------- tabel lereng per sektor: rencana dan hasil ukur desain ---------- */
function azTabel(R){const u=azUmum(NaN),T=[],ada=v=>Number.isFinite(v)?v:'';let pts=[],acu=null;
 if(R){pts=slopePts(R);const o=AZPIN;/* arah dinding hasil: terhadap lantai desain */try{acu=R.floorS&&R.floorS.length&&(MODE==='edit'||!BASE)?azCincin(R.floorS.map(s=>toC(s.pts.map(p=>[p[0],p[1]])))):azAcu([]);}finally{AZPIN=o;}}
 const ukur=f=>{const a=pts.filter(f).map(p=>p[3]).sort((x,y)=>x-y);return a.length?[a.reduce((x,y)=>x+y,0)/a.length,a[Math.floor(a.length*0.95)],a.length]:null;};
 const baris=(jenis,nm,s,p,m)=>T.push({jenis,nm,az0:ada(s.az0),az1:ada(s.az1),z0:ada(s.z0),z1:ada(s.z1),H:p.H,A:p.A,B:p.B,N:p.N,ira:azIRA(p),m});
 baris('Umum','',{},u,ukur(()=>true));
 for(const o of OVR)if(!o.bench)baris('Rentang RL','',o,azPakai(o,u),null);
 for(const s of SAZ)baris('Azimut',s.nm,s,azPakai(s,azUmum(s.z0)),acu&&acu.length?ukur(p=>azMuat(s,azDi(acu,[p[0],p[1]]))):null);
 for(const s of SECT)baris('Zona',s.nm,s,azPakai(s,azUmum(s.z0)),ukur(p=>inPoly([p[0],p[1]],s.ring)));
 for(const o of OVR)if(o.bench&&(o.bt||o.zn||isFinite(o.A)&&o.A!==null)){const p=prmAt(o.z0+0.01),q=Object.assign({},p);const A=gbRowA(o),B=gbRowB(o);if(A===A)q.A=A;if(B===B){q.B=B;q.N=1;}baris('Per bench','',o,q,null);}
 return T;}
function azCSV(R){const f=(v,n)=>v===''?'':String(+(+v).toFixed(n)),q=s=>/[;"\n]/.test(s)?'"'+s.replace(/"/g,'""')+'"':s;
 const L=['Aturan;Nama;Azimut dari;Azimut sampai;RL dari;RL sampai;Tinggi bench m;Muka rencana °;Berm rencana m;Berm tiap N bench;Antar-ramp rencana °;Overall terukur rata-rata °;Overall terukur paling curam °;Titik ukur'];
 for(const r of azTabel(R))L.push([r.jenis,q(String(r.nm||'')),f(r.az0,2),f(r.az1,2),f(r.z0,2),f(r.z1,2),f(r.H,2),f(r.A,2),f(r.B,2),r.N,r.ira.toFixed(1),r.m?r.m[0].toFixed(1):'',r.m?r.m[1].toFixed(1):'',r.m?r.m[2]:''].join(';'));
 L.push('');L.push('Transisi;'+f(AZL,2)+' m');L.push('Urutan nilai;umum → rentang RL → azimut → zona → per bench');L.push('Azimut;arah hadap dinding, 0° = utara, searah jarum jam');L.push('Overall terukur;dari crest ke lantai terdekat, termasuk jalan');return L.join('\r\n');}
$('azcsv').onclick=()=>dl(azCSV(curR()),pjName()+'_lereng_sektor_'+today()+'.csv','text/csv');
window.__PS.az={set:(s,l)=>{SAZ=(s||[]).map(azIsi);if(l!=null)AZL=l;azRender();},get:()=>({saz:SAZ,sazl:AZL}),csv:()=>azCSV(curR()),tabel:()=>azTabel(curR())};
azRender();prmUpd();
