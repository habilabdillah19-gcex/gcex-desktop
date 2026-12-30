// node periksa_mdl.js <folder repo GC-Ex> : uji_c.mdl (mdl_tulis.py) harus identik byte demi byte dengan penulis .mdl GC-Ex Drill Hole
const fs=require('fs'),R=process.argv[2]+'/web-src-dh/';
const h=fs.readFileSync(R+'gcex_dh_base.html','utf8'),n=fs.readFileSync(R+'nyata_dh.js','utf8');
const a=h.indexOf('function bxMdlAttrDef'),b=h.indexOf('function bxMdlExport()'),c=n.indexOf('NY.mdlSynth = '),d=n.indexOf('NY.mdlExport = ');
const NY={},W=new Function('NY',h.slice(a,b)+'\n'+n.slice(c,d)+'\nreturn bxMdlBytes;')(NY);
const S=NY.mdlSynth(JSON.parse(fs.readFileSync(__dirname+'/model_c.json')));if(S.err)throw S.err;
const g=Buffer.concat(W(S.mm,'uji_c.mdl').parts.map(p=>Buffer.from(p))),p=fs.readFileSync(__dirname+'/uji_c.mdl');
if(g.equals(p))console.log('LULUS: identik,',g.length,'byte');else{let i=0;while(g[i]===p[i])i++;console.log('GAGAL: beda di byte',i,'panjang',g.length,p.length);process.exit(1);}
