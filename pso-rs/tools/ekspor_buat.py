"""Kunci jawaban pembentukan model (sintetis, dari CSV + Lengkapi grid, dari data proyek, topografi, pit) lewat bangunModel() HTML. Data SINTETIS."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const A=a=>a?Array.from(a):null, NN=a=>a&&Array.from(a).map(v=>Number.isNaN(v)?null:v);
 const dump=(M)=>({nx:M.nx,ny:M.ny,nz:M.nz,dx:M.dx,dy:M.dy,dz:M.dz,x0:M.x0,y0:M.y0,z0:M.z0,topo:NN(M.topo),pit:NN(M.pit),grade:A(M.grade),frac:A(M.frac),dens:A(M.dens),pusatPit:M.pusatPit||null,
   dom:M.dom?M.dom.map(d=>({nama:d.nama,frac:A(d.frac),grade:A(d.grade)})):null,nLubang:M.lubang?M.lubang.length:0,nSampel:M.sampel?M.sampel.length:0});
 const awal=JSON.parse(JSON.stringify(nilai)); const reset=()=>{for(const k of Object.keys(nilai)) delete nilai[k]; Object.assign(nilai,JSON.parse(JSON.stringify(awal)));};
 const K={sintetis:[],csv:[],proyek:[]};
 // --- sintetis ---
 for(const o of [{nx:20,ny:16,nz:10},{nx:20,ny:16,nz:10,modeTopo:'datar',jmlLensa:3,benih:21,modePit:'sintetis',rlLantaiPit:50,jariLantaiPit:30},{nx:18,ny:14,nz:8,jmlLensa:1,benih:3,modePit:'sintetis',strikeLensa:80,dipLensa:40}]){
   reset(); Object.assign(nilai,{sumber:'sintetis',...o}); const M=await bangunModel(); K.sintetis.push({p:JSON.parse(JSON.stringify(nilai)),M:dump(M)});}
 // --- csv ---
 reset(); Object.assign(nilai,{sumber:'sintetis',nx:14,ny:12,nz:8,dx:10,dy:10,dz:5,x0:5000,y0:7000,z0:100}); const Ms=await bangunModel();
 const R=mulberry32(9); let rows=[]; for(let k=0;k<Ms.nz;k++)for(let j=0;j<Ms.ny;j++)for(let i=0;i<Ms.nx;i++){ if(j<Ms.ny-3&&k>1&&R()<0.15) continue; if(k>Ms.nz-3&&i>8) continue;
   const q=i+Ms.nx*(j+Ms.ny*k); rows.push([Ms.x0+(i+.5)*Ms.dx,Ms.y0+(j+.5)*Ms.dy,Ms.z0+(k+.5)*Ms.dz,Ms.grade[q].toFixed(3),R()<0.1?'':(2.2+R()*0.8).toFixed(2),R().toFixed(2)]);}
 const csvT='X;Y;Z;Au;Dens;Frac\\n'.replaceAll(';',',')+rows.map(r=>r.join(',')).join('\\n')+'\\nbad,1,2,3,4,5\\n';
 const kasusCsv=[{peta:{x:'0',y:'1',z:'2',kadar:'3',dens:'',frac:''},par:{modeTopo:'datar',rlTopo:300},wil:null},
   {peta:{x:'0',y:'1',z:'2',kadar:'3',dens:'4',frac:'5'},par:{modeTopo:'puncak'},wil:null},
   {peta:{x:'0',y:'1',z:'2',kadar:'3',dens:'4',frac:''},par:{modeTopo:'puncak',lengkapi:'ya',lengkapiBuffer:23,lengkapiBawah:2,lengkapiAtas:3},wil:{x1:4960,x2:5220,y1:6900,y2:7210}},
   {peta:{x:'0',y:'1',z:'2',kadar:'3',dens:'',frac:''},par:{modeTopo:'puncak',lengkapi:'ya',lengkapiBuffer:0,lengkapiBawah:0,lengkapiAtas:0},wil:null}];
 for(const c of kasusCsv){reset(); Object.assign(nilai,{sumber:'csv',...c.par,peta:c.peta}); berkas.csvBM={teks:csvT}; csvBM=bacaCSV(csvT); __pso.wilayah=c.wil; const M=await bangunModel(); K.csv.push({p:JSON.parse(JSON.stringify(nilai)),csv:csvT,wil:c.wil,M:dump(M)});}
 __pso.wilayah=null; csvBM=null; delete berkas.csvBM;
 // --- proyek ---
 const R2=mulberry32(77),U=(a,b)=>a+(b-a)*R2();
 const elips=(cx,cy,cz,rx,ry,rz)=>{const S=12,Rg=8,v=[],t=[];v.push([cx,cy,cz+rz]);for(let r=1;r<Rg;r++){const th=Math.PI*r/Rg;for(let s=0;s<S;s++){const ph=2*Math.PI*s/S;v.push([cx+rx*Math.sin(th)*Math.cos(ph),cy+ry*Math.sin(th)*Math.sin(ph),cz+rz*Math.cos(th)]);}}v.push([cx,cy,cz-rz]);
   const bw=v.length,id=(r,s)=>1+(r-1)*S+(s%S)+1;for(let s=0;s<S;s++)t.push([1,id(1,s),id(1,s+1)]);for(let r=1;r<Rg-1;r++)for(let s=0;s<S;s++){t.push([id(r,s),id(r+1,s),id(r+1,s+1)],[id(r,s),id(r+1,s+1),id(r,s+1)]);}for(let s=0;s<S;s++)t.push([bw,id(Rg-1,s+1),id(Rg-1,s)]);return {v,t};};
 const strTeks=(v)=>'solid,01-Jan-26\\n0, 0, 0, 0,\\n'+v.map(p=>`1, ${p[1].toFixed(3)}, ${p[0].toFixed(3)}, ${p[2].toFixed(3)}`).join('\\n')+'\\n0, 0, 0, 0,\\n';
 const dtmTeks=(nm,t)=>nm+',1\\n'+t.map((a,i)=>`${i+1},${a[0]},${a[1]},${a[2]}`).join('\\n')+'\\n';
 const berkasWf=(nm,e)=>({files:[new File([strTeks(e.v)],nm+'.str'),new File([dtmTeks(nm+'.str',e.t)],nm+'.dtm')],teks:'',_str:strTeks(e.v),_dtm:dtmTeks(nm+'.str',e.t),_nm:nm});
 const borTeks=(cx,cy,n,pref)=>{const col=['HOLEID,EAST,NORTH,RL,AZ,DIP'],as=['HOLEID,FROM,TO,Au'];for(let h=0;h<n;h++){const id=pref+h;col.push([id,(cx+U(-60,60)).toFixed(2),(cy+U(-45,45)).toFixed(2),(300+U(0,5)).toFixed(2),U(0,360).toFixed(1),'-90'].join(','));let d=0;while(d<60){const L=U(1,3);as.push([id,d.toFixed(2),(d+L).toFixed(2),(Math.exp(U(-1.5,1.3))).toFixed(3)].join(','));d+=L;}}return {collar:col.join('\\n'),assay:as.join('\\n')};};
 const bGC=borTeks(1100,2100,22,'G'),bEXP=borTeks(1060,2060,14,'E');
 const eGC=elips(1100,2100,270,70,50,35),eGC2=elips(1180,2150,262,30,25,20),eEXP=elips(1050,2050,285,35,30,18);
 const topoV=[],topoT=[];{const n=10;for(let j=0;j<=n;j++)for(let i=0;i<=n;i++)topoV.push([900+i*40,1900+j*40,330+6*Math.sin(i*.6)+5*Math.cos(j*.5)]);for(let j=0;j<n;j++)for(let i=0;i<n;i++){const a=i+(n+1)*j+1;topoT.push([a,a+1,a+n+1],[a+1,a+n+2,a+n+1]);}}
 const kor=[[1000,2000],[1100,2100],[1200,2200]]; const korTeks='kor,01-Jan-26\\n0, 0, 0, 0,\\n'+kor.map(p=>`1, ${p[1]}, ${p[0]}, 300`).join('\\n')+'\\n0, 0, 0, 0,\\n';
 const kasusProy=[
  {par:{modeTopo:'datar',rlTopo:340,modePit:'sintetis',rlLantaiPit:230,jariLantaiPit:25,komposit:'panjang',panjangKomposit:3,sisaKomposit:50},gc:true,exp:false,topo:false,kor:false},
  {par:{modeTopo:'dtm',kbmAktif:'ya',kbmCutoff:0.4,veinAktif:'ya',cutoffVein:0.4,lebarKoridor:40,luarWf:'ya',bufferGrid:30,nsub:1},gc:true,exp:true,topo:true,kor:true},
  {par:{modeTopo:'datar',rlTopo:340,modeGrid:'manual',nx:24,ny:20,nz:12,dx:10,dy:10,dz:10,x0:960,y0:2000,z0:220,sampelGC:'gc',sampelEXP:'exp'},gc:true,exp:true,topo:false,kor:false}];
 for(const c of kasusProy){reset(); Object.assign(nilai,{sumber:'proyek',modeGrid:'otomatis',bufferGrid:40,dx:10,dy:10,dz:10,nsub:2,...c.par});
   for(const k of Object.keys(berkas)) delete berkas[k];
   const wf={};
   berkas.collarGC={teks:bGC.collar};berkas.assayGC={teks:bGC.assay};
   if(c.gc){berkas.wfGC={files:[...berkasWf('gcA',eGC).files,...berkasWf('gcB',eGC2).files]};wf.GC=[['gcA',eGC],['gcB',eGC2]];}
   if(c.exp){berkas.collarEXP={teks:bEXP.collar};berkas.assayEXP={teks:bEXP.assay};berkas.wfEXP={files:berkasWf('ex1',eEXP).files};wf.EXP=[['ex1',eEXP]];}
   if(c.topo) berkas.dtmTopo={files:[new File([strTeks(topoV)],'topo.str'),new File([dtmTeks('topo.str',topoT)],'topo.dtm')]};
   if(c.kor) berkas.strKoridor={files:[new File([korTeks],'kor.str')]};
   if(c.gc===false) delete berkas.wfGC;
   const M=await bangunModel();
   K.proyek.push({p:JSON.parse(JSON.stringify(nilai)),bor:{GC:bGC,EXP:c.exp?bEXP:null},wf:{GC:c.gc?[['gcA',strTeks(eGC.v),dtmTeks('gcA.str',eGC.t)],['gcB',strTeks(eGC2.v),dtmTeks('gcB.str',eGC2.t)]]:[],EXP:c.exp?[['ex1',strTeks(eEXP.v),dtmTeks('ex1.str',eEXP.t)]]:[]},
     topo:c.topo?[strTeks(topoV),dtmTeks('topo.str',topoT)]:null,koridor:c.kor?korTeks:null,M:dump(M)});}
 reset(); for(const k of Object.keys(berkas)) delete berkas[k];
 return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        K=pg.evaluate(JS); assert not gal,gal
    for k in K:
        for o in K[k]: m=o['M']; print(k,m['nx'],m['ny'],m['nz'],sum(1 for g in m['grade'] if g>0),(m['dom'] and [d['nama'] for d in m['dom']]),m['nLubang'],m['nSampel'])
    (AKAR/'pso-rs'/'data'/'mesin'/'buat_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
