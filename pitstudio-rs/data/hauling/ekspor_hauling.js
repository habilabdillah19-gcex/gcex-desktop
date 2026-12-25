// Kunci jawaban Hauling Road (a15 xrBuild) Pit Studio HTML 0.1.45 pada pit demo K.
// Pakai: node ekspor_hauling.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
// [nama, jalan pit?, mode, pola, awal, tujuan, belok, isian]; koordinat relatif terhadap pusat pit
const SK=[['pit_kelok_oto',1,'pit','kelok',null,null,[],{}],['pit_kelok_tujuan',1,'pit','kelok',null,[520,-330],[],{xrgh:4,xrgr:8,xrwd:16}],['pit_lurus',1,'pit','lurus',null,[-450,300],[],{}],
 ['pit_zigzag',1,'pit','sb',null,[-420,380],[],{xram:220}],['tanpa_jalan_oto',0,'pit','kelok',null,null,[],{xrac:60,xraf:33}],
 ['bebas_kelok_pit',1,'free','kelok',[-480,60],[500,40],[],{}],['bebas_lurus_belok',1,'free','lurus',[-480,-330],[480,-300],[[-150,-380],[180,-300]],{xrwx:3}],['bebas_lurus_jari',0,'free','lurus',[-480,300],[300,420],[[0,330]],{xrrr:60}],
 ['bebas_zigzag',1,'free','sb',[-480,-420],[-420,-230],[],{xrzs:300,xrze:330,xrgr:6,xrrr:12}],['zigzag_sejajar',1,'free','sb',[-480,-330],[-380,-325],[],{xrzs:300,xrze:330,xrgh:5,xrwd:8}],['bebas_spiral',1,'free','sp',[-480,-380],[-330,-380],[],{xrzs:300,xrze:335}],['bebas_spiral_datar',0,'free','sp',[430,-400],[300,-330],[],{}],
 ['tak_terkejar',1,'free','lurus',[-480,-330],[-300,-330],[],{xrze:420}],['rl_isian',1,'free','kelok',[-480,-330],[480,-300],[],{xrzs:350,xrze:330,xrgh:3}],
 ['potong_pit',1,'free','lurus',[-480,60],[500,40],[],{}],['potong_pit_boleh',1,'free','lurus',[-480,60],[500,40],[],{xrav:false}],['awal_di_pit',1,'free','kelok',[0,0],[500,40],[],{}],['tujuan_di_pit',1,'pit','kelok',null,[0,0],[],{}],['luar_topo',1,'free','kelok',[-480,60],[5000,40],[],{}]];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const J=3,R=new Array(SK.length);
 await Promise.all([...Array(J).keys()].map(async w=>{const p=await b.newPage({viewport:{width:1600,height:900}});p.on('pageerror',e=>console.log('GALAT',e.message));p.on('dialog',d=>d.accept());
  await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(2000);const T=s=>p.evaluate(s=>window.__T(s),s);let on=null;
  await T(`window._bw={};for(const k of ['xrzs','xrze','xrgr','xrwd','xrgh','xrwx','xrrr','xram','xrac','xraf'])window._bw[k]=$(k).value;1`);
  for(let i=w;i<SK.length;i+=J){const [nm,jl,md,al,aw,tj,bl,is]=SK[i];if(on!==jl){await T(`$('rOn').checked=${!!jl};runNew();1`);on=jl;}const t0=Date.now();
   R[i]=await T(`(()=>{for(const k in _bw)$(k).value=_bw[k];$('xrav').checked=true;const is=${JSON.stringify(is)};for(const k in is)if(k==='xrav')$(k).checked=is[k];else $(k).value=is[k];
    let x=0,y=0,n=0;for(const p of BASE.src){x+=p[0];y+=p[1];n++;}x/=n;y/=n;const rel=p=>p?[x+p[0],y+p[1]]:null;
    XR.mode='${md}';XR.align='${al}';XR.start=rel(${JSON.stringify(aw)});XR.target=rel(${JSON.stringify(tj)});XR.via=${JSON.stringify(bl)}.map(rel);XR.vars=null;let g=null;try{xrBuild();}catch(e){g=e.message;}
    const u={bebas:XR.mode==='free',awal:XR.start,tujuan:XR.target,belok:XR.via,pola:'${al}'};for(const k in _bw)u[k]=$(k).value;u.xrav=$('xrav').checked;
    return {nm:'${nm}',jalan:${jl},u,galat:g,best:g?0:XR.best,v:g?[]:XR.vars.map(v=>({lab:v.lab,L:v.L,gmax:v.gmax,Vc:v.Vc,Vf:v.Vf,dcM:v.dcM,dfM:v.dfM,brM:v.brM,ze:v.ze,zs:v.zs,tie:v.tie,need:v.need,Lf:v.Lf,eMax:v.eMax,sb:v.sb,rr:v.rr,st:v.st.p,src:v.st.src,tg:v.tg,
      Q:v.Q.map(q=>[q[0],q[1],q[3]?1:0]),zz:v.zz,S:v.strs.map(s=>[s.t,s.z,s.pts]),nt:v.surf.T.length,sT:v.surf.T.reduce((a,b)=>(a*31+b)%1000000007,7),K:v.surf.K.reduce((a,b)=>(a*3+b)%1000000007,7),xs:v.surf.X.reduce((a,b)=>a+b,0),zss:v.surf.Z.reduce((a,b)=>a+b,0),dxf:g?0:0})),dxf:g?null:(()=>{const t=xrDxf().join('');let h=7;for(let i=0;i<t.length;i++)h=(h*31+t.charCodeAt(i))%1000000007;return [t.length,h];})()};})()`);
   const r=R[i];console.log(i,nm,(Date.now()-t0)+' ms',r.galat||r.v.map(v=>v.lab+' '+Math.round(v.L)+' m Vc '+Math.round(v.Vc)+' Vf '+Math.round(v.Vf)+(v.tie?'':' !')).join(' | '),'best',r.best);}
 }));const s=JSON.stringify(R);fs.writeFileSync(out,zlib.gzipSync(s,{level:9}));console.log('byte',s.length);await b.close();})();
