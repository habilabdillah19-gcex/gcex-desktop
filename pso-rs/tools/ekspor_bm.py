"""Kunci jawaban pembangun block model (bangunBM: IDW per solid, KBM, vein) dari mesin HTML.
Data SINTETIS (elipsoid + sampel acak berbenih). Keluaran: pso-rs/data/mesin/bm_k.json.gz"""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const R=mulberry32(11), U=(a,b)=>a+(b-a)*R();
 const elips=(cx,cy,cz,rx,ry,rz,nama)=>{const S=12,Rg=8,v=[],t=[];
   v.push(cx,cy,cz+rz); for(let r=1;r<Rg;r++){const th=Math.PI*r/Rg;for(let s=0;s<S;s++){const ph=2*Math.PI*s/S;v.push(cx+rx*Math.sin(th)*Math.cos(ph),cy+ry*Math.sin(th)*Math.sin(ph),cz+rz*Math.cos(th));}} v.push(cx,cy,cz-rz);
   const bawah=v.length/3-1, id=(r,s)=>1+(r-1)*S+(s%S);
   for(let s=0;s<S;s++){t.push(0,id(1,s),id(1,s+1));}
   for(let r=1;r<Rg-1;r++)for(let s=0;s<S;s++){t.push(id(r,s),id(r+1,s),id(r+1,s+1),id(r,s),id(r+1,s+1),id(r,s+1));}
   for(let s=0;s<S;s++){t.push(bawah,id(Rg-1,s+1),id(Rg-1,s));}
   return {nama,v,t};};
 const samp=(n,cx,cy,cz,sp,g0)=>{const a=[];for(let i=0;i<n;i++){a.push(cx+U(-sp,sp),cy+U(-sp*.8,sp*.8),cz+U(-sp*.5,sp*.5),Math.exp(U(-1.5,1.2))*g0);}return a;};
 const G={nx:24,ny:20,nz:12,dx:10,dy:10,dz:10,x0:0,y0:0,z0:0};
 const e={nsub:2,pangkat:2,k:12,radius:30,minS:3,capPct:98};
 const dom=[{nama:'GC',solids:[elips(110,100,60,70,50,35,'A'),elips(190,140,50,30,25,25,'B')],sampel:samp(500,130,110,60,110,1.4)},
   {nama:'EXP',solids:[elips(70,60,70,40,30,25,'C')],sampel:samp(200,70,60,70,60,1.0)},
   {nama:'KBM',solids:[],sampel:samp(350,120,100,60,90,1.2),konsep:{cutoff:0.5,radius:25,minS:3,k:16,pangkat:2}}];
 const ic=[];for(let i=0;i<80;i++){const s=U(0,1);ic.push(20+200*s+U(-8,8),30+140*s+U(-8,8),U(10,110),Math.exp(U(-1.2,1.5)),U(0.5,4),U(-1,1),U(-1,1));}
 const ev={garis:[[20,30],[120,100],[220,170]],lebar:12,cutoff:0.5,luarWf:true,mmw:2.5,top:20,tmin:0.2,tmaks:6,bin:20,radius:30,k:12,minS:2,pangkat:2,intercept:ic,
   semuaSolid:dom[0].solids.concat(dom[1].solids).map(s=>({v:s.v,t:s.t}))};
 const A=a=>Array.from(a);
 const kerja=(msg)=>new Promise((ok,gagal)=>{const w=new Worker(URL.createObjectURL(new Blob(['('+mesin.toString()+')()'],{type:'text/javascript'})));
   w.onmessage=x=>{if(x.data.jenis==='progres')return;w.terminate();x.data.jenis==='galat'?gagal(new Error(x.data.pesan)):ok(x.data.h);};w.postMessage(msg);});
 const keluar=h=>h.map(d=>({nama:d.nama,frac:A(d.frac),grade:A(d.grade),lap:d.lap,info:d.info??null}));
 const dm=d=>({nama:d.nama,solids:d.solids.map(s=>({nama:s.nama,v:Float64Array.from(s.v),t:Uint32Array.from(s.t)})),sampel:Float64Array.from(d.sampel),konsep:d.konsep});
 const tulis=(d)=>({nama:d.nama,solids:d.solids,sampel:A(d.sampel),konsep:d.konsep??null});
 const K=[];
 const sem=(nama,doms,ee)=>({nama,G,dom:doms.map(tulis),e:{...ee,vein:ee.vein?{...ee.vein,intercept:A(ee.vein.intercept)}:null}});
 const mk=async(nama,doms,ee)=>{const e2={...ee};const kirim={tugas:'bm',G,dom:doms.map(dm),e:{...e2,vein:e2.vein?{...e2.vein,intercept:Float64Array.from(e2.vein.intercept),semuaSolid:e2.vein.semuaSolid.map(s=>({v:Float64Array.from(s.v),t:Uint32Array.from(s.t)}))}:undefined}};
   const h=await kerja(kirim); K.push({...sem(nama,doms,ee),H:keluar(h)});};
 await mk('solid_idw',dom.slice(0,2),e);
 await mk('kbm',[dom[2]],e);
 await mk('vein',dom.slice(0,2),{...e,vein:ev});
 await mk('vein_dalam_wf_mati',[dom[0]],{...e,nsub:1,vein:{...ev,luarWf:false}});
 return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        K=pg.evaluate(JS); assert not gal,gal
    for k in K: print(k['nama'],[(d['nama'],sum(1 for x in d['frac'] if x>0),d['info']) for d in k['H']])
    (AKAR/'pso-rs'/'data'/'mesin'/'bm_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
