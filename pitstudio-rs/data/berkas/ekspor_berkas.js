// Ekspor hasil pembaca berkas HTML 0.1.39 (strRead, strReadRinci, readFileL, MDLSA.readMDL) sebagai ringkasan paritas
const {chromium}=require('playwright'),fs=require('fs'),path=require('path');
const [html,dir,out]=process.argv.slice(2);
(async()=>{const b=await chromium.launch(),pg=await b.newPage();await pg.goto('file://'+html);await pg.waitForFunction(()=>window.__T&&window.__PS3);
 const R={};
 for(const nm of fs.readdirSync(dir).sort()){if(!/\.(str|dxf|mdl)$/i.test(nm))continue;const bytes=[...fs.readFileSync(path.join(dir,nm))];
  R[nm]=await pg.evaluate(async([bs,nm])=>{const T=window.__T,u=Uint8Array.from(bs),buf=u.buffer;
   const w=j=>j%97+1,G=L=>L.map(l=>{let a=0,b=0,c=0,wa=0;l.forEach((p,j)=>{a+=p[0];b+=p[1];c+=p[2];wa+=(p[0]+p[1]+p[2])*w(j);});return{n:l.length,s:[a,b,c,wa],p0:l[0]||null,p1:l[l.length-1]||null};});
   const o={};
   if(!/\.mdl$/i.test(nm)){
    try{o.str=G(T('strRead')(buf,nm));}catch(e){o.str={err:e.message};}
    try{o.rinci=T('strReadRinci')(buf,nm).map(s=>({sn:s.sn,d:s.d,g:G([s.p])[0]}));}catch(e){o.rinci={err:e.message};}
    try{o.garis=G(await T('readFileL')(new File([u],nm)));}catch(e){o.garis={err:e.message};}
    return o;}
   try{const m=await T('MDLSA').readMDL(new File([u],nm),null,{});const S=(a)=>{let s=0,ws=0;for(let j=0;j<a.length;j++){s+=a[j];ws+=a[j]*w(j);}return[s,ws];};
    o.n=m.n;o.nRead=m.mdl.nRead;o.maxL=m.mdl.maxL;o.rot=m.mdl.rot;o.warn=m.warn||null;o.notes=m.mdl.notes;o.attrs=m.mdl.attrs;o.st=m.mdl.st.map(a=>[a.name,a.type]);
    o.xyz=[S(m.x),S(m.y),S(m.z),S(m.sx),S(m.sy),S(m.sz)];o.b20=[];for(let j=0;j<Math.min(20,m.n);j++)o.b20.push([m.x[j],m.y[j],m.z[j],m.sx[j]]);
    o.num={};for(const k in m.num)o.num[k]=S(m.num[k]).concat([...m.num[k].slice(0,5)]);
    o.cat={};for(const k in m.cat){const c=m.cat[k];let cs=0;for(let j=0;j<c.codes.length;j++)cs+=(c.codes[j]+1)*w(j);o.cat[k]={dict:c.dict,cnt:c.cnt,cs};}
   }catch(e){o.err=e.message;}
   return o;},[bytes,nm]);
  console.error(nm,JSON.stringify(R[nm]).slice(0,160));}
 fs.writeFileSync(out,out.endsWith(".gz")?require("zlib").gzipSync(JSON.stringify(R,null,1),{level:9}):JSON.stringify(R,null,1));await b.close();})();
