"""Kunci jawaban pembaca STR / DTM (ASCII & biner) dari HTML. Berkas sintetis dibangkitkan di halaman; keluaran memuat byte (base64) + hasil baca."""
import os, json, gzip
from pathlib import Path
from playwright.sync_api import sync_playwright
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
AKAR=Path(__file__).resolve().parents[2]
HTML=Path(os.environ.get('PSO_HTML') or AKAR/'prototipe-pso'/'Pit_Shell_Optimization.html').resolve().as_uri()
JS="""async()=>{
 const R=mulberry32(3),U=(a,b)=>a+(b-a)*R();
 // 3 string (baris titik), 6 titik per string
 const S=[0,1,2].map(r=>Array.from({length:6},(_,i)=>[1000+i*12.5+U(-2,2),2000+r*15+U(-2,2),300+U(-5,5)]));
 const b64=u=>{let s='';for(const b of u)s+=String.fromCharCode(b);return btoa(s);};
 const enc=s=>new TextEncoder().encode(s);
 const cat=(...a)=>{const n=a.reduce((t,x)=>t+x.length,0),o=new Uint8Array(n);let k=0;for(const x of a){o.set(x,k);k+=x.length;}return o;};
 const strAscii=(fmt)=>{let t='demo, 01-Jan-26\\n0, 0, 0, 0,\\n';S.forEach((s,r)=>{s.forEach(p=>{t+=fmt===0?`${r+1}, ${p[1].toFixed(3)}, ${p[0].toFixed(3)}, ${p[2].toFixed(3)}\\n`:fmt===1?`${r+1} ${p[1].toFixed(3)} ${p[0].toFixed(3)} ${p[2].toFixed(3)}\\n`:`${p[1].toFixed(3)},${p[0].toFixed(3)},${p[2].toFixed(3)}\\n`;});t+='0, 0.000, 0.000, 0.000,\\n';});return enc(t+'0, 0, 0, 0,\\n');};
 const rec=(no,y,x,z,extra)=>{const b=new Uint8Array(29),dv=new DataView(b.buffer);dv.setInt32(1,no,false);dv.setFloat64(5,y,false);dv.setFloat64(13,x,false);dv.setFloat64(21,z,false);return extra?cat(b,extra):b;};
 const strBin=(desc,ekstra)=>{const parts=[enc('demo,01-Jan-26\\n0,0,0,0,\\n')];S.forEach((s,r)=>{s.forEach(p=>parts.push(rec(r+1,p[1],p[0],p[2],desc?enc(','+(r+1)):ekstra?new Uint8Array(ekstra):null)));parts.push(rec(0,0,0,0,desc?enc(','):ekstra?new Uint8Array(ekstra):null));});parts.push(enc('END'));return cat(...parts);};
 const dtmAscii=(ref,tri)=>{let t=ref+',1\\n';tri.forEach((a,i)=>{t+=`${i+1},${a[0]},${a[1]},${a[2]}\\n`;});return enc(t);};
 const dtmBin=(ref,tri,ptsN)=>{const parts=[enc(ref+',1\\n'),new Uint8Array([0,0,0]),enc('END'),new Uint8Array([0,0])];
   const o1=new Uint8Array(9);o1[0]=1;parts.push(o1);const t2=enc('xxxx'+'neighbours=no');const r2=new Uint8Array(5+t2.length-4+1);r2[0]=2;r2.set(t2.subarray(4),5);parts.push(r2);
   tri.forEach((a,i)=>{const b=new Uint8Array(21),dv=new DataView(b.buffer);b[0]=3;dv.setInt32(1,i+1,false);dv.setInt32(5,a[0],false);dv.setInt32(9,a[1],false);dv.setInt32(13,a[2],false);parts.push(b);});parts.push(new Uint8Array([255]));return cat(...parts);};
 // segitiga antar string 0 dan 1 (indeks 1-based; P: tanpa pemisah, PS: dengan pemisah)
 const triIdx=(ps)=>{const T=[];const off=r=>ps?r*7:r*6;for(let r=0;r<2;r++)for(let i=0;i<5;i++){const a=off(r)+i+1,b=off(r)+i+2,c=off(r+1)+i+1,d=off(r+1)+i+2;T.push([a,b,c],[b,d,c]);}return T;};
 const F=(u,n)=>new File([u],n);
 const K={str:[],dtm:[]};
 const hasilStr=async(nama,u,yx)=>{const g=await readStr(F(u,nama),yx);K.str.push({nama,yx,b64:b64(u),segs:g.map(s=>({sn:s.sn??null,pts:s}))});};
 for(const yx of [true,false]){await hasilStr('a0.str',strAscii(0),yx);await hasilStr('a1.str',strAscii(1),yx);await hasilStr('a2.str',strAscii(2),yx);
   await hasilStr('b_desc.str',strBin(true),yx);await hasilStr('b_tetap.str',strBin(false),yx);await hasilStr('b_ekstra.str',strBin(false,8),yx);}
 const dt=async(nama,ref,u,strName,strU,yx)=>{const solid=await readDtm(F(u,nama),[F(strU,strName)],{},yx); K.dtm.push({nama,ref,strName,yx,dtm:b64(u),str:b64(strU),v:Array.from(solid.v),t:Array.from(solid.t),nv:solid.nv,nt:solid.nt,bin:solid.bin,drop:solid.drop,name:solid.name});};
 // readDtm memakai E('strOrd') (default yx): atur kontrol bila ada
 if(E('strOrd')) E('strOrd').value='yx';
 await dt('pit1.dtm','pit1.str',dtmAscii('pit1.str',triIdx(false)),'pit1.str',strBin(true),true);
 await dt('pit2.dtm','pit2.str',dtmAscii('pit2.str',triIdx(true)),'pit2.str',strBin(true),true);
 await dt('pit3.dtm','pit3',dtmBin('pit3',triIdx(false)),'x_pit3.str',strBin(false),true);
 await dt('pit4.dtm','pit4.str',dtmAscii('pit4.str',Array.from({length:25},()=>triIdx(false)).flat().concat([[1,2,500]])),'pit4.str',strAscii(0),true);
 return K;}"""
if __name__=='__main__':
    with sync_playwright() as p:
        b=p.chromium.launch(**KROM); pg=b.new_page(); gal=[]
        pg.on('pageerror',lambda e:gal.append(str(e)))
        pg.goto(HTML); pg.wait_for_timeout(500)
        K=pg.evaluate(JS); assert not gal,gal
    print([(s['nama'],s['yx'],len(s['segs']),[len(g['pts']) for g in s['segs']][:3]) for s in K['str']][:6]); print([(d['nama'],d['nv'],d['nt'],d['bin'],d['drop']) for d in K['dtm']])
    (AKAR/'pso-rs'/'data'/'mesin'/'strdtm_k.json.gz').write_bytes(gzip.compress(json.dumps(K,separators=(',',':')).encode(),9))
