// Ekspor uji paritas TIN presisi (pxTopoFn / pxDesFn) dari demo K Pit Studio HTML 0.1.39
const {siap}=require('./sch.js');const fs=require('fs');
(async()=>{const {b,p,errs}=await siap(process.argv[2]);
const d=await p.evaluate(()=>window.__T(`(()=>{const tp=TP.find(q=>q.on&&q.G)||TP.find(q=>q.G),D=schDes(),dd=schRefDes(D);
 const fT=pxTopoFn(tp),fD=pxDesFn(dd);const L=tp.L;let x0=1e18,x1=-1e18,y0=1e18,y1=-1e18;for(const l of L)for(const q of l){if(q[0]<x0)x0=q[0];if(q[0]>x1)x1=q[0];if(q[1]<y0)y0=q[1];if(q[1]>y1)y1=q[1];}
 const P=[];let s=12345;const r=()=>{s=(s*1103515245+12345)%2147483648;return s/2147483648;};for(let i=0;i<4000;i++){const x=x0+(x1-x0)*r(),y=y0+(y1-y0)*r();P.push([x,y]);}
 const n=v=>v===v?v:null;
 return {topoL:L,des:dd.L?{L:dd.L}:{tin:{X:[...dd.tin.X],Y:[...dd.tin.Y],Z:[...dd.tin.Z],T:[...dd.tin.T]}},desNm:dd.nm,P,zt:P.map(q=>n(fT(q[0],q[1]))),zd:P.map(q=>n(fD(q[0],q[1]))),
  info:pxInfo(tp,dd)};})()`));
fs.writeFileSync(process.argv[3],JSON.stringify(d));console.log(d.info,'| desain',d.desNm,Object.keys(d.des),'| titik',d.P.length,'zt ok',d.zt.filter(v=>v!=null).length,'zd ok',d.zd.filter(v=>v!=null).length);console.log(errs.join('\n')||'tanpa error');await b.close();})();
