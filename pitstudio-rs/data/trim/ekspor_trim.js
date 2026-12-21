// Kunci a22 Trim Topografi (Pit Studio HTML 0.1.39): demo K, poligon batas → buang luar / dalam → garis (ttSplitL) + segitiga TIN.
// Pakai: node ekspor_trim.js <ps_T.html> <k.pit.json> <out.json.gz>
const {chromium}=require('playwright'),fs=require('fs'),zlib=require('zlib');
const KS=[
 ['kotak_luar',[[500800,9100500],[501000,9100500],[501000,9100700],[500800,9100700]],'luar'],
 ['kotak_dalam',[[500800,9100500],[501000,9100500],[501000,9100700],[500800,9100700]],'dalam'],
 ['segi5_luar',[[500650,9100450],[501050,9100420],[501150,9100650],[500900,9100800],[500600,9100700]],'luar'],
 ['L_dalam',[[500700,9100500],[500950,9100500],[500950,9100560],[500760,9100560],[500760,9100750],[500700,9100750]],'dalam'],
];
(async()=>{const [html,pj,out]=process.argv.slice(2);const b=await chromium.launch();const p=await b.newPage({viewport:{width:1600,height:900}});
 p.on('dialog',d=>d.accept());await p.goto('file://'+html);await p.waitForTimeout(1500);await p.setInputFiles('#pjo',pj);await p.waitForTimeout(3000);const R={};
 for(const [nm,ring,mode] of KS){R[nm]=await p.evaluate(([ring,mode])=>window.__T(`(()=>{__PS3.tt.open();__PS3.tt.set(${JSON.stringify(ring)});__PS3.tt.mode('${mode}');__PS3.tt.apply();
   const s=TP.find(q=>q.ttOf);const r={L:s.L,T:Array.from(s.tin.T),nm:s.nm,z0:s.tin.z0,z1:s.tin.z1,O};__PS3.tt.undo();return r;})()`),[ring,mode]);
  console.log(nm,R[nm].L.length,R[nm].T.length/3);}
 fs.writeFileSync(out,zlib.gzipSync(JSON.stringify(R),{level:9}));await b.close();})();
