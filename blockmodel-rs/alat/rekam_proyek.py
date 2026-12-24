"""Rekam folder proyek, .prj, dan .dh3d yang ditulis HTML acuan → data/proyek/.

HTML dijalankan dengan folder virtual peramban (OPFS) sebagai folder proyek, jadi yang menulis adalah FP.save / SA.prjSave asli.
Data spasial dan bor dipangkas supaya berkas kecil; jam dan sesi dikunci supaya rekaman ulang identik per bita.
"""
import base64

from bm_html import ACUAN, buka, tulis

AWAL = r"""()=>{var t0=Date.UTC(2026,11,1,3,4,5),n=0,D0=Date;
 function D(){if(!(this instanceof D))return new D0(t0).toString();return arguments.length?new (Function.prototype.bind.apply(D0,[null].concat([].slice.call(arguments))))():new D0(t0);}
 D.prototype=D0.prototype;D.UTC=D0.UTC;D.parse=D0.parse;D.now=function(){return t0;};window.Date=D;window.__maju=function(ms){t0+=ms;};
 FP.sess='sesiuji00001';FP.dev='dperangkatuji';window.confirm=function(q){return !/^Salin file/.test(q);};window.prompt=function(){return 'Uji Sátu 測';};window.alert=function(){};
 clearInterval(FP.hb);}"""

REKAM = r"""async()=>{
 function b64(u){var s='';for(var i=0;i<u.length;i+=32768)s+=String.fromCharCode.apply(null,u.subarray(i,i+32768));return btoa(s);}
 var F={},sel=async function(ok){for(var i=0;i<200&&!ok();i++)await new Promise(function(r){setTimeout(r,50);});if(!ok())throw new Error('waktu habis: '+FP.err);};
 async function isi(h,p){for await(var e of h.values()){if(e.kind==='directory')await isi(e,p+e.name+'/');else F[p+e.name]=b64(new Uint8Array(await (await e.getFile()).arrayBuffer()));}}
 var k=SA.D,h={};k.collars.slice(0,4).forEach(function(c){h[c[0]]=1;});
 ['collars','surveys','assays','geoRows'].forEach(function(n){k[n]=k[n].filter(function(r){return h[r[0]];}).slice(0,40);});
 k.topoData=k.topoData.slice(0,300);k.date='2026-12-01T00:00:00.000Z';
 await _fpH.idbPut('proj:'+SA.pname,{name:SA.pname,date:k.date,data:k});
 var m=SA.srcFiles[BX.m.src.name],kecil=new File([(await m.text()).split('\n').slice(0,60).join('\n')+'\n'],BX.m.src.name,{lastModified:1764558245000});
 await SA.buildBM(await SA.readBMcsv(kecil),BX.m.src.cfg);var M=await (async function(){var R=await SA.readBMcsv(kecil);return SA.buildBM(R,BX.m.src.cfg);})();
 BX.m=M;BX.ver++;MD.models=MD.models.slice(0,1);MD.ver++;
 dbAuto();DG.S=DG.S||[];SA.setSite('Site Uji é "A"\\ 😀');
 var root=await navigator.storage.getDirectory(),d=await root.getDirectoryHandle('ProyekUji',{create:true});
 await FP.use(d);await sel(function(){return FP.base>=1&&!FP.busy;});clearInterval(FP.hb);
 __maju(700000);BX.ui.op=0.55;SA.dirty();if(!(await FP.save(true,'simpan manual')))throw new Error('simpan gagal '+FP.err);
 await isi(d,'');
 var G={};window.gxSimpan=async function(b,n){G[n]=b64(new Uint8Array(await b.arrayBuffer()));return n;};
 await SA.prjSave();await SA.downloadProj();await sel(function(){return Object.keys(G).length>1;});
 var H=['','a','Uji é 測 😀','{"a":[1,2.5,-3e-7]}','x'.repeat(5000)].map(function(s){return [s,FP.hash(s),FP.slug(s)];});
 return {folder:F,berkas:G,hash:H,rev:FP.base};}"""

ANGKA = r"""()=>{var A=[0,-0,1,-1,0.1,1e21,1.5e21,123456789012345680000,1e-6,1e-7,1.5e-7,-2.5e-10,5e-324,1.7976931348623157e308,0.30000000000000004,4503599627370497.5,9007199254740993,100,1e20,12345.678];
 var s=12345;for(var i=0;i<4000;i++){s=(s*1103515245+12345)%2147483648;var t=s;s=(s*1103515245+12345)%2147483648;A.push((t/2147483648-0.5)*Math.pow(10,(s%60)-30));}
 return A.map(function(x){var b=new DataView(new ArrayBuffer(8));b.setFloat64(0,x);return [b.getUint32(0)+'',b.getUint32(4)+'',JSON.stringify(x)];});}"""

if __name__ == '__main__':
    with buka() as pg:
        angka = pg.evaluate(ANGKA)
        pg.evaluate(AWAL)
        r = pg.evaluate(REKAM)
    # urutan berkas tidak dijamin peramban
    r['folder'] = dict(sorted(r['folder'].items()))
    r['berkas'] = dict(sorted(r['berkas'].items()))
    tulis('proyek/folder_k.json', {'versi': ACUAN, 'angka': angka, **r})
    print({k: len(base64.b64decode(v)) for k, v in {**r['folder'], **r['berkas']}.items()})
