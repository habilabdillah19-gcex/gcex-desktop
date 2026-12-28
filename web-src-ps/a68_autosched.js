/* a68: PENJADWALAN OTOMATIS — logika teknik tambang (pilihan pemilik 24 Nov, butir 1·2·3·4 + SR 90%):
   1) TARGET SEBAGAI RENTANG per periode: ore min–maks (kapasitas pabrik), kadar min–maks (blending), SR maks yang wajib
      tercapai di ≥ N % periode (bawaan 90 %), SR diratakan antar-periode (opsional), BCM maks.
   2) PENGUPASAN LEBIH DULU: stok ore terbuka (ore pada blok yang sudah boleh digali) dijaga ≥ n periode kebutuhan ore;
      bila kurang, waste yang menutup ore didahulukan.
   3) BEBERAPA FLEET: tiap fleet punya peran (semua / ore / waste) dan kapasitas sendiri; dua fleet tidak bekerja berdekatan
      dalam periode yang sama (jarak aman dalam jumlah blok).
   4) URUTAN FISIK: blok baru boleh digali bila blok di atasnya habis; beda bench antar kolom tetangga ≤ n (lereng kerja).
   Titik muat DINAMIS: blok berikutnya dipilih dari semua blok yang boleh digali menurut kebutuhan periode (bukan menyisir
   berurutan); perpindahan jauh diberi penalti kecil. Bila SR maks tidak lagi bisa dicapai (melebihi jatah meleset), sistem
   BERHENTI dan memberi tahu: periode berapa, SR sisa cadangan, dan sarannya.
   KUNCIAN (pemilik 3 Des 2026 — pilih SATU, tg.lock): 'sr' = SR maks · 'grade' = kadar feed dalam rentang min–maks ·
   'oks' = porsi ore sulfida (kolom sulfur block model ≥ batas) di sekitar sasaran ± toleransi. Kuncian wajib terpenuhi di
   ≥ N % periode; lewat jatah meleset → berhenti dan memberi tahu. Sasaran lain tetap diarahkan tetapi tidak menghentikan.
   POLA LOADING DARI ARAH (sq.dir = azimut °, '' = bebas): front gali mulai dari sisi itu dan maju menjauhinya.
   Mode manual (Klik blok) tidak berubah. */
function apDef(c){const t=c.tg,s=c.sq;if(t.oremax===undefined)t.oremax=0;if(t.gmax===undefined)t.gmax=0;if(t.srpct===undefined)t.srpct=90;if(t.lvl===undefined)t.lvl=true;if(t.lock===undefined)t.lock='sr';if(t.sulf===undefined)t.sulf=30;if(t.sulftol===undefined)t.sulftol=10;if(t.scut===undefined)t.scut=1;if(t.sattr===undefined)t.sattr='';if(s.dir===undefined)s.dir='';
 if(s.maxd===undefined)s.maxd=2;if(s.expo===undefined)s.expo=2;if(s.sep===undefined)s.sep=2;if(s.str===undefined)s.str=s.smart===undefined?'ore':'lama';/* a101: konfigurasi baru → kejar ore; yang tersimpan tetap lama */if(s.smart===undefined)s.smart=true;return c;}
{const _c=plCfg;plCfg=function(){return apDef(_c.apply(this,arguments));};}
const AP_DIR=[['','bebas (titik muat dinamis)'],['0','Utara'],['45','Timur laut'],['90','Timur'],['135','Tenggara'],['180','Selatan'],['225','Barat daya'],['270','Barat'],['315','Barat laut']];
function apDirNm(v){const q=AP_DIR.find(a=>a[0]===String(v));return q?q[1]:String(v)+'°';}
/* kolom sulfur: pilihan pengguna, atau kolom angka block model yang namanya sulfur */
function apSattr(R,tg){const xn=(R&&R.xn)||[];if(tg.sattr&&xn.includes(tg.sattr))return tg.sattr;return xn.find(n=>/^(s|sxs|scis|stot|ss|s_?tot(al)?|s_?(cis|xs)|sul(f|ph)(ur|ide?|ida)?(_?pct)?)$/i.test(n))||'';}
function apLockTxt(r){const t=r.tg;return r.lock==='grade'?'kadar '+(t.gmin>0?t.gmin:'0')+'–'+(t.gmax>0?t.gmax:'∞')+' g/t':r.lock==='oks'?'sulfida '+t.sulf+'% ± '+t.sulftol+' (kolom '+r.sattr+' ≥ '+t.scut+')':'SR ≤ '+t.srmax;}
function apRun(){const X=plBlocks();if(!X)throw new Error('Belum ada blok tambang — buka Pit Schedule, gambar Batas fase, lalu hitung Blok tambang.');
 const c=plCfg(),sq=c.sq,tg=c.tg,F=plFleets(),cal=plCal(c.cal.t==='shift'?5000:c.cal.t==='hari'?3000:c.cal.t==='minggu'?600:150);
 const caps=F.map(plFcap);if(!caps.some(v=>v>0))throw new Error('Kapasitas fleet 0 — atur unit di Pengaturan unit.');
 const B=X.B,M=X.byKey,done=new Map(),rem=new Map(),part=new Map(),fleetOf=new Map();
 /* kuncian terpilih */const lock=tg.lock==='grade'||tg.lock==='oks'?tg.lock:'sr',sa=lock==='oks'?apSattr(X.R,tg):'';
 if(lock==='grade'&&!(tg.gmin>0)&&!(tg.gmax>0))throw new Error('Kuncian Grade: isi kadar min dan / atau maks dulu.');
 if(lock==='oks'&&!sa)throw new Error('Kuncian oksida / sulfida perlu kolom sulfur di block model (mis. S, SXS, STOT). Kolom angka yang ada: '+((X.R.xn||[]).join(', ')||'tidak ada')+'.');
 const isSu=o=>{const v=o.xa?o.xa[sa]:NaN;return v===v&&v>=tg.scut;},sT=Math.max(0,Math.min(100,+tg.sulf||0))/100,sTol=Math.max(0,+tg.sulftol||0)/100;
if(lock==='oks'){let nS=0,nO=0;for(const o of B){if(!((o.ore||0)>0))continue;if(isSu(o))nS++;else nO++;}if(!nS||!nO)throw new Error('Kuncian oksida / sulfida: semua blok ore tergolong '+(nS?'sulfida':'oksida')+' pada batas '+sa+' ≥ '+tg.scut+' — ubah batas atau kolomnya.');}
 /* pola loading dari arah: jarak tiap blok dari sisi asal, dalam satuan blok */const dOf=new Map();let dirOn=false;
 if(sq.dir!==''&&sq.dir!=null&&isFinite(+sq.dir)){let Gd=null;try{Gd=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}
  if(Gd&&Gd.cx){const a=(+sq.dir)*Math.PI/180,sx=Math.sin(a),cy=Math.cos(a);let hi=-1e18,lo=1e18;const pr=new Map(),cols=new Set();
   for(const o of B){const c=Math.round((o.j0+o.j1)/2)*Gd.nx+Math.round((o.i0+o.i1)/2),v=Gd.cx[c]*sx+Gd.cy[c]*cy;if(!(v===v))continue;pr.set(o.key,v);cols.add(o.s+'|'+o.b);if(v>hi)hi=v;if(v<lo)lo=v;}
   const u=(hi-lo)/Math.max(1,Math.sqrt(cols.size));if(u>0){for(const [k,v] of pr)dOf.set(k,(hi-v)/u);dirOn=true;}}}
 /* kolom (s|b) → daftar blok urut bench atas → bawah */
 const COL=new Map();for(const o of B){const k=o.s+'|'+o.b;(COL.get(k)||COL.set(k,[]).get(k)).push(o);}for(const a of COL.values())a.sort((p,q)=>q.k-p.k);
 const top=new Map();/* indeks blok teratas yang belum habis per kolom */for(const k of COL.keys())top.set(k,0);
 const topK=k=>{const a=COL.get(k);if(!a)return null;const i=top.get(k);return i<a.length?a[i].k:-1e9;};
 const maxd=Math.max(1,sq.maxd|0),sep=Math.max(0,sq.sep|0);/* a103: aturan Detail & aturan juga berlaku di Otomatis */const PREC=!!sq.prec,CN=PREC?apCone(B,sq):null,ACC=!!sq.acc,stA=new Set(),stB=new Set();let relax=false;PL._nRelax=0;PL._buka=[];/* 0.1.42 aturan tambang: bench baru dibuka dari jalan (drop cut) · bench bawah dibuka setelah bench atasnya ≥ n blok tergali */const RAMP=!!sq.ramp,RA=RAMP?apRampAkses(B):null,LEAD=Math.max(0,sq.lead2|0),nBk=new Map(),leftBk=new Map();for(const o of B)leftBk.set(o.k,(leftBk.get(o.k)||0)+1);
 /* a101: strategi kejar ore → melebar ke tepi */const ORE=sq.str==='ore'||apRadial(sq.str),RAD=apRadial(sq.str);/* a103: pusat / tepi memakai mesin a101 dengan cincin dari titik pusat */let dZ=null;if(ORE){let Gz=null;try{Gz=SCH.sim&&SCH.grid?SCH.grid:schGridFit();}catch(_){}dZ=apDzStr(B,Gz,sq);}
 /* boleh digali: blok teratas kolomnya + sesudah digali beda bench dengan kolom tetangga ≤ maxd */
 const avail=o=>{const ck=o.s+'|'+o.b,a=COL.get(ck),i=top.get(ck);if(!a||a[i]!==o)return false;for(const [ds,db] of [[1,0],[-1,0],[0,1],[0,-1]]){const t=topK((o.s+ds)+'|'+(o.b+db));if(t===null)continue;if(t-(o.k-1)>maxd)return false;}/* a104: kerucut lereng kerja ke segala arah, jarak nyata */if(PREC&&!apConeOK(CN,o,topK))return false;/* a103: akses — bench yang sudah dibuka hanya melebar ke blok yang bersebelahan dengan bukaan di bench yang sama (tanpa pulau galian) */if(ACC&&!relax&&stB.has(o.k)&&!stA.has(o.key)){let ok=false;for(const [ds,db] of [[1,0],[-1,0],[0,1],[0,-1]]){const q=M.get(mbKey(o.k,o.s+ds,o.b+db));if(q&&stA.has(q.key)){ok=true;break;}}if(!ok)return false;}if(!relax&&!stB.has(o.k)){if(RA&&!RA(o))return false;if(LEAD>0&&leftBk.has(o.k+1)&&(nBk.get(o.k+1)||0)<Math.min(LEAD,leftBk.get(o.k+1)))return false;}return true;};
 /* ore jenis tertentu (sulfida / oksida) pada D blok di bawah o — untuk membuka jenis yang belum tersedia */const typeBelow=(o,D,su)=>{const a=COL.get(o.s+'|'+o.b),i=a.indexOf(o);let t=0;for(let j=i+1;j<a.length&&j<=i+D;j++)if((a[j].ore||0)>0&&isSu(a[j])===su)t+=a[j].ore;return t;};
 const richBelow=(o,D,gm)=>{const a=COL.get(o.s+'|'+o.b),i=a.indexOf(o);let t=0;for(let j=i+1;j<a.length&&j<=i+D;j++)if((a[j].ore||0)>0&&(a[j].g||0)>=gm)t+=a[j].ore;return t;};const oreBelow=(o,D)=>{const a=COL.get(o.s+'|'+o.b),i=a.indexOf(o);let t=0;for(let j=i+1;j<a.length&&j<=i+D;j++)t+=a[j].ore||0;return t;};
 const P=cal.map((q,p)=>({p,lab:q.lab,shifts:q.shifts,d0:q.d0,d1:q.d1,cap:caps.reduce((a,v)=>a+v,0)*q.shifts,fc:caps.map(v=>v*q.shifts),fu:caps.map(()=>0),blocks:[],vol:0,ore:0,met:0,su:0,wv:0,wt:0,viol:0,pos:caps.map(()=>[])}));
 let totV=0,totO=0,totW=0;for(const o of B){totV+=o.vol;totO+=o.ore||0;totW+=(o.wv!=null?o.wv:o.vol);}
 const perCap=P.length?P[0].cap||1:1,estN=Math.max(1,Math.ceil(totV/Math.max(1,perCap))),pct=Math.max(0,Math.min(100,tg.srpct||0)),lockOn=lock==='sr'?tg.srmax>0:true,allow=lockOn?Math.floor(estN*(100-pct)/100+1e-9):1e9;
 const role=i=>F[i].role||'any',last=caps.map(()=>null);
 const fleetFor=(o,P0,isOre)=>{let bi=-1,bs=-1e18;for(let i=0;i<caps.length;i++){const room=P0.fc[i]-P0.fu[i];if(room<=1e-3)continue;const r=role(i);if(r==='ore'&&!isOre)continue;if(r==='waste'&&isOre)continue;
   /* jarak aman: fleet lain yang bekerja periode ini */let near=false;if(sep>0)for(let g=0;g<caps.length&&!near;g++){if(g===i)continue;for(const q of P0.pos[g])if(Math.abs(q.s-o.s)<sep&&Math.abs(q.b-o.b)<sep){near=true;break;}}if(near)continue;
   const L=last[i],d=L?Math.abs(L.s-o.s)+Math.abs(L.b-o.b)+Math.abs(L.k-o.k):0,sc=room/Math.max(1,P0.fc[i])-0.03*d+(r!=='any'?0.5:0);if(sc>bs){bs=sc;bi=i;}}return bi;};
 const take=(o,P0,f,fi)=>{const key=o.key;let r=rem.has(key)?rem.get(key).r:1;f=Math.min(f,r);if(!(f>1e-6))return 0;if(!stB.has(o.k))PL._buka.push({k:o.k,ramp:RA?RA(o):null,atas:nBk.get(o.k+1)||0,adaAtas:leftBk.get(o.k+1)||0,relax});if(!stA.has(key)){nBk.set(o.k,(nBk.get(o.k)||0)+1);}stA.add(key);stB.add(o.k);r-=f;rem.set(key,{r,fi});
  if(!P0.blocks.includes(key))P0.blocks.push(key);P0.vol+=o.vol*f;P0.ore+=(o.ore||0)*f;P0.met+=(o.met||0)*f;if(isOreB(o))P0.oreL=(P0.oreL||0)+(o.ore||0)*f;if(sa&&isSu(o))P0.su+=(o.ore||0)*f;P0.wv+=(o.wv!=null?o.wv:o.vol)*f;P0.wt+=(o.waste||0)*f;P0.fu[fi]+=o.vol*f;P0.pos[fi].push(o);last[fi]=o;
  if(!fleetOf.has(key))fleetOf.set(key,fi);(part.get(key)||part.set(key,[]).get(key)).push({p:P0.p,f,fi});
  if(r<=1e-6){done.set(key,P0.p);rem.delete(key);const ck=o.s+'|'+o.b,a=COL.get(ck);/* 0.1.48: blok terkunci bisa selesai sebelum blok di atasnya — penunjuk maju hanya melewati blok yang sudah habis */let i=top.get(ck);while(i<a.length&&done.has(a[i].key))i++;top.set(ck,i);}return f;};
 const isOreB=o=>(o.ore||0)>0&&(!(tg.gmin>0)||!(o.g<tg.gmin*0.5));
 /* kuncian kadar (12 Des 2026, blending): fraksi blok ore terbesar yang masih menjaga kadar periode <= maks. Ore berkadar tinggi
    diambil sebagian dan sisanya dicampur di periode berikut; tanpa ini jadwal mengambil ore berkadar tinggi utuh, kadar periode
    meleset, lalu jadwal berhenti lebih awal (uji kasus 7 gagal pada tanggal mulai tertentu). */
 const gHi=lock==='grade'&&tg.gmax>0?tg.gmax:Infinity,fMaxG=(q,P0)=>{if(!isFinite(gHi)||!((q.ore||0)>0))return 1;const ex=(q.met||0)-gHi*q.ore;if(ex<=0)return 1;return Math.max(0,(gHi*P0.ore-P0.met)/ex);};
 let miss=0,stop=null,idle=0,oreAda=false;
 for(const P0 of P){if(done.size>=B.length&&!rem.size)break;const lim=tg.bcm>0?Math.min(P0.cap,tg.bcm):P0.cap;let forced=false;
  /* kebutuhan ore per periode untuk hitung stok terbuka */const oreNeed=tg.ore>0?tg.ore:(totO/estN);
  /* SR sasaran: diratakan = SR sisa cadangan, dibatasi SR maks */let rO=0,rW=0,rM=0;for(const o of B){if(done.has(o.key))continue;const f=rem.has(o.key)?rem.get(o.key).r:1;rO+=(o.ore||0)*f;rW+=(o.wv!=null?o.wv:o.vol)*f;rM+=(o.met||0)*f;}
  const srRem=rO>0?rW/rO:Infinity,srT=ORE?(tg.srmax>0?tg.srmax:Infinity):tg.srmax>0?(tg.lvl?Math.min(tg.srmax,srRem):tg.srmax):(tg.lvl&&isFinite(srRem)?srRem:Infinity);P0.tail=ORE&&!(rO>1e-6);
  /* 0.1.38: sasaran kuncian Grade = kadar rata-rata ore SISA, dijepit ke dalam rentang (blending) — dulu tengah rentang: periode awal mengambil ore
     kadar rendah, ore kaya menumpuk di akhir dan periode akhir melewati kadar maks (Kejar ore berhenti dengan sisa blok) */
  const gLo=tg.gmin>0?tg.gmin:0,gHi2=tg.gmax>0?tg.gmax:Infinity,gPad=isFinite(gHi2)?0.15*(gHi2-gLo):0,gTg=Math.min(gHi2-gPad/3,Math.max(gLo+gPad,rO>0?rM/rO:(gLo+gHi2)/2));/* batas atas sempit: sisa cadangan kaya diencerkan sedini mungkin, tidak menumpuk di periode akhir */
  for(let guard=0;guard<20000&&lim-P0.vol>1e-3;guard++){
   /* blok sebagian dilanjutkan oleh fleet yang sama */let o=null,fi=-1,fbG=null,forceG=false;const oreFull0=tg.oremax>0&&P0.ore>=tg.oremax*0.999;if(!ORE)for(const [key,v] of rem){if(P0.fc[v.fi]-P0.fu[v.fi]>1e-3){const q=M.get(key);if(oreFull0&&(q.ore||0)>0)continue;if(fMaxG(q,P0)<0.02){if(!fbG)fbG=q;continue;}o=q;fi=v.fi;break;}}
   if(!o){const E=[];const fillE=()=>{for(const [ck,a] of COL){const i=top.get(ck);if(i>=a.length)continue;const q=a[i];if((ORE||!rem.has(q.key))&&!PL.lock.has(q.key)&&avail(q))E.push(q);}};fillE();/* a103: buntu karena akses → satu bukaan baru diizinkan (dicatat) */if(!E.length&&(ACC||RAMP||LEAD>0)){relax=true;fillE();relax=false;if(E.length)PL._nRelax++;}if(!E.length&&fbG){E.push(fbG);forceG=true;}if(!E.length)break;
    const EO=E.filter(isOreB),EW=E.filter(q=>!isOreB(q)),sr=P0.ore>0?P0.wv/P0.ore:Infinity,g=P0.ore>0?P0.met/P0.ore:null;
    let expo=0;for(const q of EO)expo+=q.ore;const needStrip=sq.expo>0&&expo<sq.expo*oreNeed&&EW.length>0;
    const oreFull=tg.oremax>0&&P0.ore>=tg.oremax*0.999;
    /* kuncian oks: jenis yang sedang dibutuhkan; bila belum ada yang terbuka, periode ini dimaklumi dan penggalian diarahkan untuk membukanya */
    const wantSu=lock==='oks'&&(P0.ore>0?P0.su/P0.ore<sT:sT>=0.5),lackX=lock==='oks'&&EO.length>0&&!EO.some(q=>isSu(q)===wantSu);if(lock==='oks')P0.lack=lackX||!EO.length;/* keadaan pada pengambilan terakhir periode ini */
    /* keputusan: ore atau waste? */let wantOre;if(oreFull||!EO.length)wantOre=false;else if(!EW.length)wantOre=true;else if(needStrip&&sr<=srT)wantOre=false;else if(sr>(ORE?srT*0.97:srT))wantOre=true;else wantOre=!isFinite(srT);
    /* kuncian oks: jenis yang dibutuhkan belum terbuka dan porsi sudah di luar toleransi → setelah separuh kebutuhan ore periode terpenuhi, tahan ore jenis lain dan kupas waste menuju jenis yang dibutuhkan */if(lackX&&EW.length&&!oreFull&&P0.ore>=0.5*oreNeed&&Math.abs(P0.su/P0.ore-sT)>sTol)wantOre=false;
    /* 0.1.42 kuncian Grade: semua ore terbuka di bawah kadar min (mis. awal bench baru di kaki ramp) → kupas waste menuju ore berkadar cukup, bukan menggali ore miskin */const lackG=lock==='grade'&&tg.gmin>0&&EO.length>0&&!EO.some(q=>(q.g||0)>=tg.gmin)&&(P0.ore<=0||P0.met/P0.ore<tg.gmin);if(lackG&&EW.length&&!oreFull)wantOre=false;const EOg=isFinite(gHi)?EO.filter(q=>fMaxG(q,P0)>=0.02):EO;if(isFinite(gHi)&&wantOre&&!EOg.length&&EW.length)wantOre=false;
    oreAda=EO.length>0&&!oreFull;let C=wantOre?EOg:EW;if(!C.length)C=wantOre?EW:(oreFull?[]:EO);/* tak ada lagi ore yang bisa dicampur: tetap digali (periode dihitung meleset), bukan ditinggal */if(isFinite(gHi)&&!C.length&&!oreFull&&EO.length){C=EO;forceG=true;}if(!C.length)break;if(wantOre&&!EO.length)forced=true;
    /* nilai tiap calon (titik muat dinamis) */let best=null,bs=-1e18,bf=-1;for(const q of C){const f2=fleetFor(q,P0,isOreB(q));if(f2<0)continue;let sc=0;
     if(isOreB(q)){const bsr=(q.wv!=null?q.wv:q.vol)/Math.max(1,q.ore);sc-=Math.min(bsr,30)*(sr>srT?1.2:0.4);
      if(g!=null&&tg.gmin>0&&g<tg.gmin)sc+=(q.g-tg.gmin)*4;else if(g!=null&&tg.gmax>0&&g>tg.gmax)sc-=(q.g-tg.gmax)*4;else if(tg.gmin>0&&q.g<tg.gmin)sc-=(tg.gmin-q.g)*3;else if(tg.gmax>0&&q.g>tg.gmax)sc-=(q.g-tg.gmax)*2;
      if(lock==='grade'){/* kuncian kadar: kadar periode sesudah blok ini harus mendekati tengah rentang */const lo=tg.gmin>0?tg.gmin:0,hi=tg.gmax>0?tg.gmax:Infinity,g2=(P0.met+(q.met||0))/Math.max(1e-9,P0.ore+q.ore);sc+=g2<lo?-(lo-g2)*14:g2>hi?-(g2-hi)*14:3-(isFinite(hi)?Math.abs(g2-gTg)/Math.max(0.05,hi-lo)*5:0);}
      if(lock==='oks'){/* kuncian oksida / sulfida: porsi sulfida periode sesudah blok ini mendekati sasaran */const sh2=(P0.su+(isSu(q)?q.ore:0))/Math.max(1e-9,P0.ore+q.ore),sh1=P0.ore>0?P0.su/P0.ore:(isSu(q)?0:1);sc+=(Math.abs(sh1-sT)-Math.abs(sh2-sT))*30+(Math.abs(sh2-sT)<=sTol?2:0);}}
     else{sc+=Math.min(6,oreBelow(q,3)/Math.max(1,oreNeed)*6)*(needStrip?2:1)*(RAD?0.5:1);}
     if(lackG)sc+=Math.min(6,richBelow(q,4,tg.gmin)/Math.max(1,oreNeed)*6)*1.5;if(lackX||(lock==='oks'&&!EO.length))sc+=Math.min(6,typeBelow(q,4,wantSu)/Math.max(1,oreNeed)*6)*1.5;
     sc+=ORE?apSkorOre(q,dZ,rem):q.k*0.15;/* bench atas sedikit didahulukan (lama) · a101: jarak ke zona ore */const L=last[f2];if(L)sc-=0.25*(Math.abs(L.s-q.s)+Math.abs(L.b-q.b))+0.4*Math.abs(L.k-q.k);
     sc-=1e-4*((sq.ds>0?q.s:-q.s)+(sq.db>0?q.b:-q.b));if(dirOn&&!RAD)sc-=0.45*(dOf.get(q.key)||0);if(sc>bs){bs=sc;best=q;bf=f2;}}
    if(!best){/* jarak aman / peran menutup semua calon: coba jenis lain */const C2=(C===EO?EW:EO);for(const q of C2){const f2=fleetFor(q,P0,isOreB(q));if(f2>=0){best=q;bf=f2;break;}}}
    if(!best)break;o=best;fi=bf;}
   const r0=rem.has(o.key)?rem.get(o.key).r:1;let room=Math.min(lim-P0.vol,P0.fc[fi]-P0.fu[fi]);
   /* jangan lewati ore maks: ambil sebagian */if(tg.oremax>0&&(o.ore||0)>0){const or=tg.oremax-P0.ore;if(or<=1e-6)break;room=Math.min(room,or/Math.max(1e-9,o.ore)*o.vol);}
   if(isFinite(gHi)&&!forceG&&(o.ore||0)>0){const fm=fMaxG(o,P0);if(fm<1)room=Math.min(room,Math.max(fm,0.02)*o.vol);}
   if(ORE){room=Math.min(room,Math.max(0.25*o.vol,1));/* waste hanya sebanyak yang masih muat di bawah SR sasaran: selama ore masih tersedia, atau bila ore maks periode sudah tercapai (maka periode selesai, kapasitas sisa tidak dipakai untuk melanggar SR) */const oFull=tg.oremax>0&&P0.ore>=tg.oremax*0.999;if((oreAda||oFull)&&isFinite(srT)&&!isOreB(o)){const wpv=(o.wv!=null?o.wv:o.vol)/Math.max(1e-9,o.vol),rw=(srT*P0.ore-P0.wv)/Math.max(1e-9,wpv);if(oFull&&rw<=0.01*o.vol)break;room=Math.min(room,Math.max(0.02*o.vol,rw));}}/* a101: potongan ≤ 25 % blok → ore & waste seimbang dalam periode */const f=Math.min(r0,room/Math.max(1e-9,o.vol));if(take(o,P0,f,fi)<=1e-6)break;}
  /* blok terkunci ke periode ini */for(const [key,pp] of PL.lock)if(pp===P0.p&&!done.has(key)&&M.has(key)){const o=M.get(key);P0.viol++;take(o,P0,1,0);}
  if(!P0.blocks.length){if(++idle>3)break;continue;}idle=0;
  const sr=P0.ore>0?P0.wv/P0.ore:(P0.wv>0?Infinity:0);P0.sr=sr;P0.missS=tg.srmax>0&&sr>tg.srmax*1.02;P0.forced=forced;
  const gP=P0.ore>0?P0.met/P0.ore:null,shP=sa&&P0.ore>0?P0.su/P0.ore:null;P0.gP=gP;P0.sh=shP;
  P0.missG=gP!=null&&((tg.gmin>0&&gP<tg.gmin*0.98)||(tg.gmax>0&&gP>tg.gmax*1.02));P0.missX=shP!=null&&Math.abs(shP-sT)>sTol+0.005&&!P0.lack;P0.excX=shP!=null&&Math.abs(shP-sT)>sTol+0.005&&!!P0.lack;
  P0.missL=lock==='grade'?P0.missG:lock==='oks'?P0.missX:P0.missS;if(P0.tail)P0.missL=false;/* a101: kupas akhir */if(lock==='grade'&&!(P0.oreL>0))P0.missL=false;/* 0.1.38: periode kupas — ore yang terbawa hanya serpihan kadar rendah (blok diperlakukan waste, kadar < ½ kadar min), bukan umpan ore: tidak dihitung meleset kuncian Grade (dulu strategi Kejar ore berhenti di periode ke-2) */
  if(lockOn&&P0.missL){miss++;if(miss>allow){let lo=0,lw=0,ln=0;for(const o of B){if(done.has(o.key))continue;const f=rem.has(o.key)?rem.get(o.key).r:1;lo+=(o.ore||0)*f;lw+=(o.wv!=null?o.wv:o.vol)*f;ln++;}
    stop={lock,g:gP,sh:shP,p:P0.p,lab:P0.lab,sr,miss,allow,n:P.indexOf(P0)+1,left:ln,lo,lw,srLeft:lo>0?lw/lo:Infinity,srAll:totO>0?totW/totO:Infinity};break;}}}
 while(P.length&&!P[P.length-1].blocks.length)P.pop();if(stop){const i=P.findIndex(q=>q.p===stop.p);if(i>=0)P.length=i+1;}
 const rem2=new Map();for(const [k,v] of rem)rem2.set(k,v.r);
 const left=B.filter(o=>!done.has(o.key)),nMiss=P.filter(q=>q.missL).length,okPct=P.length?Math.round(100*(P.length-nMiss)/P.length):100;
 PL.res={P,done,rem:rem2,part,fleetOf,left,F:F.map(f=>Object.assign({},f)),tg:Object.assign({},tg),man:false,at:Date.now(),stop,okPct,smart:true,nExc:P.filter(q=>q.excX).length,lock,lockOn,sattr:sa,dir:dirOn?+sq.dir:null};if(PL.cur>=P.length||PL.cur<-1)PL.cur=P.length?0:-1;/* audit: hasil tanpa periode → -1 (dulu galat di lini waktu) */plDraw3d();plTL();plUi();
 if(stop&&lock!=='sr'){schMsg('&#9888; <b>Jadwal otomatis dihentikan di '+esc(stop.lab)+'</b>: '+apLockTxt(PL.res)+' meleset di '+stop.miss+' periode (jatah '+stop.allow+' = '+(100-pct)+'% dari ±'+estN+' periode). Sisa '+stop.left+' blok. Saran: '+(lock==='grade'?'lebarkan rentang kadar':'lebarkan toleransi atau ubah sasaran sulfida')+', turunkan % wajib, atau perkecil area.',1);}
 else if(stop){const fS=v=>isFinite(v)?v.toFixed(2):'∞';schMsg('&#9888; <b>Jadwal otomatis dihentikan di '+esc(stop.lab)+'</b>: SR maks '+tg.srmax+' meleset di '+stop.miss+' periode (jatah '+stop.allow+' = '+(100-pct)+'% dari ±'+estN+' periode). Sisa '+stop.left+' blok: ore '+gtShort(stop.lo)+' t, waste '+gtShort(stop.lw)+' BCM → SR sisa <b>'+fS(stop.srLeft)+'</b> (SR seluruh area '+fS(stop.srAll)+'). '+apSaranSR(stop,tg),1);}
 else schMsg('Rencana tambang (otomatis): '+done.size+' blok selesai, '+left.length+' belum'+(lockOn?' · '+apLockTxt(PL.res)+' tercapai di '+okPct+'% periode':'')+(dirOn?' · loading dari '+apDirNm(sq.dir):'')+'.');return PL.res;}
{const _r=plRun;plRun=function(){const c=plCfg();if(c.mode==='auto'&&c.sq.smart!==false)return apRun();return _r.apply(this,arguments);};}
/* laporan: kepatuhan rentang */
{const _p=plRep;plRep=function(){const X=_p.apply(this,arguments);try{if(X&&PL.res&&PL.res.smart){const tg=PL.res.tg;for(const q of X.rows){q.okO=(!(tg.ore>0)||q.ore>=tg.ore*0.98)&&(!(tg.oremax>0)||q.ore<=tg.oremax*1.02);q.okG=q.g==null||((!(tg.gmin>0)||q.g>=tg.gmin)&&(!(tg.gmax>0)||q.g<=tg.gmax));}}}catch(_){}return X;};}
/* ---------- UI: sisipkan pengaturan otomatis ke panel ---------- */
{const _u=plUi;plUi=function(){const r=_u.apply(this,arguments);try{const b=$('plwb'),c=plCfg();if(!b||c.mode!=='auto')return r;const tg=c.tg,sq=c.sq,F=plFleets();
  const n=(k,v,w,ph)=>'<input data-ak="'+k+'" type="number" step="any" value="'+(v||'')+'" placeholder="'+(ph||'')+'" style="width:'+(w||56)+'px">';
  /* target lama → rentang */const det=[...b.querySelectorAll('details')].find(d=>/Target per periode/.test(d.querySelector('summary')?d.querySelector('summary').textContent:''));
  if(det){const open=det.open||!!(tg.ore||tg.oremax||tg.gmin||tg.gmax||tg.srmax||tg.bcm)||tg.lock!=='sr';det.open=open;det.innerHTML='<summary style="cursor:pointer"><b>Target per periode</b> <span style="color:#6c757d;font-size:11px">(opsional — rentang; kosong = tanpa batas)</span></summary>'+
   '<div class="r">ore min '+n('tg.ore',tg.ore,70)+' maks '+n('tg.oremax',tg.oremax,70)+' t</div><div class="r">kadar min '+n('tg.gmin',tg.gmin,48)+' maks '+n('tg.gmax',tg.gmax,48)+' g/t</div>'+
   '<div class="r">SR maks '+n('tg.srmax',tg.srmax,48)+' BCM/t</div>'+
   '<div class="r" style="margin-top:4px;border-top:1px solid #e3d5bd;padding-top:4px"><b>Kuncian</b> <select data-as="tg.lock" title="Pilih satu sasaran yang WAJIB dipenuhi. Sasaran lain tetap diarahkan, tetapi tidak menghentikan jadwal."><option value="sr"'+(tg.lock==='sr'?' selected':'')+'>SR maks</option><option value="grade"'+(tg.lock==='grade'?' selected':'')+'>Grade (kadar min–maks)</option><option value="oks"'+(tg.lock==='oks'?' selected':'')+'>Oksida / sulfida</option></select> wajib di '+n('tg.srpct',tg.srpct,44)+' % periode</div>'+
   (tg.lock==='oks'?'<div class="r">sulfida '+n('tg.sulf',tg.sulf,44)+' % ± '+n('tg.sulftol',tg.sulftol,40)+' dari ton ore</div><div class="r">sulfida bila <select data-as="tg.sattr"><option value="">(otomatis)</option>'+((MB.R&&MB.R.xn)||[]).map(x=>'<option'+(x===tg.sattr?' selected':'')+'>'+esc(x)+'</option>').join('')+'</select> ≥ '+n('tg.scut',tg.scut,44)+'</div><div class="hint">Blok tambang digolongkan sulfida bila rata-rata kolom sulfur-nya (tertimbang ton) ≥ batas; di bawahnya oksida.</div>':'')+
   (tg.lock==='grade'?'<div class="hint">Kadar rata-rata ore tiap periode wajib di dalam rentang kadar min–maks di atas.</div>':'')+'<div class="r" style="display:none"></div><div class="r"><label><input type="checkbox" data-ab="tg.lvl"'+(tg.lvl?' checked':'')+'> ratakan SR antar-periode</label> &nbsp;BCM maks '+n('tg.bcm',tg.bcm,70)+'</div>'+
   '<div class="hint"><b>Periode</b> = satu satuan waktu jadwal menurut "tampilkan per" (shift / hari / minggu / bulan). Daftar periode tampil sebagai kartu di <b>lini waktu di bawah 3D</b> setelah ▶ Jalankan. Bila SR maks tidak lagi bisa dicapai (meleset lebih dari jatah), jadwal berhenti dan memberi tahu.</div>';}
  /* aturan otomatis */const run=b.querySelector('[data-pa=run]');if(run&&!b.querySelector('#apbox')){const d=document.createElement('details');d.id='apbox';d.open=!!PL._apOpen;d.style.cssText='margin-top:5px';
   d.innerHTML='<summary style="cursor:pointer"><b>Aturan penggalian</b> <span style="color:#6c757d;font-size:11px">urutan fisik · pengupasan · fleet</span></summary>'+
    '<div class="r" title="Kejar ore: front ore dibuka di zona ore lalu melebar ke tepi. Dari titik pusat: cincin dari titik pusat (klik di 3D) ke batas. Dari tepi ke tengah: cincin terluar dulu. Titik muat dinamis: SR diratakan, bench atas didahulukan.">Strategi gali <select data-as="sq.str">'+apStrOpt(sq.str)+'</select></div><div id="apctr"></div>'+
    '<div class="r">Blok di atas harus habis dulu; beda bench antar blok tetangga maks '+n('sq.maxd',sq.maxd,40)+' <span class="hint" id="apslope">'+apLereng(sq.maxd)+'</span></div>'+
    '<div class="r">Stok ore terbuka min '+n('sq.expo',sq.expo,40)+' periode <span class="hint">(kurang dari itu → kupas waste penutup ore lebih dulu; 0 = mati)</span></div>'+
    '<div class="r">Jarak aman antar fleet '+n('sq.sep',sq.sep,40)+' blok</div>'+
    '<div class="r">Pola loading dari arah <select data-as="sq.dir" title="Front gali mulai dari sisi ini lalu maju menjauhinya (seperti memilih arah pembentukan jalan). Urutan fisik dan kuncian tetap berlaku.">'+AP_DIR.map(a=>'<option value="'+a[0]+'"'+(String(sq.dir)===a[0]?' selected':'')+'>'+a[1]+'</option>').join('')+'</select></div>'+
    F.map((f,i)=>'<div class="r">'+esc(f.nm)+' menggali <select data-ar="'+i+'"><option value="any"'+((f.role||'any')==='any'?' selected':'')+'>ore & waste</option><option value="ore"'+(f.role==='ore'?' selected':'')+'>ore saja</option><option value="waste"'+(f.role==='waste'?' selected':'')+'>waste saja</option></select></div>').join('')+
    '<div class="hint" id="apstrh">'+apStrHint(sq.str)+'</div>';
   run.parentElement.parentElement.insertBefore(d,run.parentElement);d.addEventListener('toggle',()=>{PL._apOpen=d.open;});}
  const re=()=>{plSave();if(PL.res){try{plRun();}catch(e){schMsg(esc(e.message),1);}}};
  b.querySelectorAll('[data-ak]').forEach(x=>x.onchange=()=>{const [a,k]=x.dataset.ak.split('.');c[a][k]=+x.value||0;re();});
  b.querySelectorAll('[data-as]').forEach(x=>x.onchange=()=>{const [a,k]=x.dataset.as.split('.');c[a][k]=x.value;plSave();if(PL.res){try{plRun();}catch(e){schMsg(esc(e.message),1);plUi();}}else plUi();});
  b.querySelectorAll('[data-ab]').forEach(x=>x.onchange=()=>{const [a,k]=x.dataset.ab.split('.');c[a][k]=x.checked;re();});
  b.querySelectorAll('[data-ar]').forEach(x=>x.onchange=()=>{F[+x.dataset.ar].role=x.value;re();});
  /* hasil: ringkasan berhenti */const rr=$('plwr');if(rr&&PL.res&&PL.res.smart&&!rr.querySelector('#apsum')){const R0=PL.res,S=R0.stop,el=document.createElement('div');el.id='apsum';el.className=S?'warn':'info';el.style.cssText='margin:4px 0;padding:5px 7px;border-radius:5px';
   el.innerHTML=(S?'&#9888; <b>Berhenti di '+esc(S.lab)+'</b>: '+apLockTxt(R0)+' meleset '+S.miss+'× (jatah '+S.allow+'). Sisa '+S.left+' blok'+(R0.lock==='sr'?' ber-SR '+(isFinite(S.srLeft)?S.srLeft.toFixed(2):'∞'):'')+'.':(R0.lockOn?'Kuncian '+apLockTxt(R0)+' tercapai di <b>'+R0.okPct+'%</b> periode (wajib '+(R0.tg.srpct||0)+'%).':'Semua blok terjadwal menurut aturan fisik.'))+(R0.nExc?' '+R0.nExc+' periode dimaklumi: jenis ore yang dibutuhkan belum terbuka.':'')+(R0.dir!=null?' Loading dari <b>'+apDirNm(R0.dir)+'</b>.':'');
   const d0=rr.querySelector('details.plsec>div');if(d0)d0.insertBefore(el,d0.firstChild);}}catch(e){console.warn('apUi',e);}return r;};}
try{window.__PS3.ap={/* uji: kunci blok ke periode (sama dengan klik 'Kunci blok ke periode') + bagian tiap blok yang tergali */kunci:L=>{PL.lock.clear();for(const [k,p] of L||[])PL.lock.set(k,p);},blok:()=>{const r=PL.res;return plBlocks().B.map(o=>({key:o.key,s:o.s,b:o.b,k:o.k,p:r&&r.done.has(o.key)?r.done.get(o.key):null,f:r?(r.part.get(o.key)||[]).reduce((a,q)=>a+q.f,0):0}));},buka:()=>PL._buka||[],relax:()=>PL._nRelax||0,set:o=>{const c=plCfg();Object.assign(c.tg,o.tg||{});Object.assign(c.sq,o.sq||{});Object.assign(c.cal,o.cal||{});return true;},seq:()=>{const r=PL.res,X=plBlocks();if(!r)return null;return [...r.done].map(([k,p])=>{const o=X.byKey.get(k);return [p,o.s,o.b,o.k,+(o.ore||0).toFixed(0),+(o.g||0).toFixed(2)];});},per:()=>PL.res.P.map(q=>({ore:Math.round(q.ore),g:q.gP==null?null:+q.gP.toFixed(2),sh:q.sh==null?null:+(q.sh*100).toFixed(1),sr:q.ore>0?+(q.wv/q.ore).toFixed(2):null,miss:!!q.missL,exc:!!q.excX})),xn:()=>(MB.R&&MB.R.xn)||[],run:()=>apRun(),res:()=>{const r=PL.res;return r?{n:r.P.length,done:r.done.size,left:r.left.length,stop:r.stop&&{lab:r.stop.lab,miss:r.stop.miss,allow:r.stop.allow,srLeft:r.stop.srLeft},okPct:r.okPct,sr:r.P.map(q=>q.ore>0?+(q.wv/q.ore).toFixed(2):null),ore:r.P.map(q=>Math.round(q.ore)),fu:r.P.slice(0,3).map(q=>q.fu.map(Math.round))}:null;}};}catch(_){}
