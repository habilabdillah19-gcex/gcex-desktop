"""Kunci jawaban impor data (CSV/tabel, bor: desurvey+komposit+intercept, raster permukaan, permukaan dari titik).
Data SINTETIS berbenih. Keluaran: pso-rs/data/mesin/data_k.json.gz"""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""()=>{
 const R=mulberry32(5),U=(a,b)=>a+(b-a)*R(); const K={};
 // tabel
 const tabs=['x,y,z\\n1,2,3\\n"4",5.5,abc\\n\\n7;8,9\\r\\n','a;b;c\\n1;2;3\\n4;;6\\n','p\\tq\\n1e3\\t-2.5e-1\\n  7  \\tInfinity\\n'];
 K.tabel=tabs.map(t=>({t,csv:bacaCSV(t),tab:bacaTabel(t)})); K.tabel.forEach(o=>{o.csv.baris=o.csv.baris.map(r=>r.map(v=>Number.isNaN(v)?'NaN':v===Infinity?'Inf':v));});
 // bor
 const idsSet=['10','2','H_A','1','H_B','007'], col=['HOLEID,EAST,NORTH,RL,AZ,DIP'], sv=['HOLEID,DEPTH,AZIMUTH,DIP'], as=['HOLEID,FROM,TO,Au,Cu'];
 idsSet.forEach((id,h)=>{const x=1000+U(0,200),y=2000+U(0,200),z=300+U(0,20),az=U(0,360),dp=-U(45,80);
   col.push([id,x.toFixed(2),y.toFixed(2),z.toFixed(2),az.toFixed(1),dp.toFixed(1)].join(','));
   if(h%2===0){for(let d=0;d<=80;d+=20) sv.push([id,d,(az+d*0.1).toFixed(1),(dp+d*0.02).toFixed(1)].join(','));}
   let d=0; while(d<80){const L=U(0.5,3); const g=R()<0.12?'':(R()<0.4?Math.exp(U(-1,2)).toFixed(3):U(0,0.4).toFixed(3)); as.push([id,d.toFixed(2),(d+L).toFixed(2),g,U(0,1).toFixed(2)].join(',')); d+=L+(R()<0.1?U(0.1,1):0);}});
 as.push('ZZZ,0,5,1,1'); as.push('10,5,3,1,1');
 const ct=col.join('\\n'),st=sv.join('\\n'),at=as.join('\\n');
 K.bor=[]; 
 for(const par of [{komposit:'tidak',veinAktif:'tidak',konvensiDip:'negBawah'},{komposit:'panjang',panjangKomposit:2,sisaKomposit:50,veinAktif:'ya',cutoffVein:0.5,konvensiDip:'negBawah'},{komposit:'panjang',panjangKomposit:3,sisaKomposit:80,veinAktif:'ya',cutoffVein:0.3,konvensiDip:'posBawah'}]){
   for(const adaSv of [true,false]){
     const p={kolomKadar:'Au',...par,panjangKomposit:par.panjangKomposit??2,sisaKomposit:par.sisaKomposit??50,cutoffVein:par.cutoffVein??0.5};
     berkas.collarT={teks:ct}; berkas.assayT={teks:at}; if(adaSv) berkas.surveyT={teks:st}; else delete berkas.surveyT;
     const h=muatBor('T',p); K.bor.push({p,survey:adaSv,lubang:h.lubang,sampel:Array.from(h.sampel),intercept:Array.from(h.intercept)});}}
 delete berkas.collarT;delete berkas.assayT;delete berkas.surveyT;
 K.borTeks={collar:ct,survey:st,assay:at};
 // raster permukaan: TIN dari medan bergelombang
 const M={nx:20,ny:16,x0:0,y0:0,dx:10,dy:10},n=14,V=[],T=[];
 for(let j=0;j<=n;j++)for(let i=0;i<=n;i++)V.push(i*15-5,j*12-5,100+10*Math.sin(i*.5)+8*Math.cos(j*.4));
 for(let j=0;j<n;j++)for(let i=0;i<n;i++){const a=i+(n+1)*j;T.push(a,a+1,a+n+1,a+1,a+n+2,a+n+1);}
 const rast=rasterPermukaan(M,[{v:Float64Array.from(V),t:Uint32Array.from(T)}]);
 K.raster={M,v:V,t:T,z:Array.from(rast).map(v=>Number.isNaN(v)?null:v)};
 let csv='x,y,z\\n'; for(let i=0;i<150;i++) csv+=`${U(-20,150).toFixed(2)},${U(-20,120).toFixed(2)},${U(90,120).toFixed(3)}\\n`; csv+='abc,1,2\\n';
 const pt=permukaanDariTitik({nx:12,ny:10,x0:10,y0:10,dx:10,dy:10},csv);
 K.titik={M:{nx:12,ny:10,x0:10,y0:10,dx:10,dy:10},csv,z:Array.from(pt)};
 return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        K=pg.evaluate(JS); assert not gal,gal
    print([ (len(o['sampel'])//4,len(o['intercept'])//7,len(o['lubang'])) for o in K['bor']], sum(1 for z in K['raster']['z'] if z is not None))
    (AKAR/'pso-rs'/'data'/'mesin'/'data_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
