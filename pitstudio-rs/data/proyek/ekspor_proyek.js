// Kunci jawaban berkas project .pit.json dari Pit Studio HTML 0.1.39:
//  k.pit.json      = isi tombol Simpan (bkSnap) untuk project demo K (topografi, pit final, parameter, jadwal)
//  kosong.pit.json = project baru (File -> Project baru) lalu Simpan
//  cek.json        = teks-teks project (rusak / aneh) + hasil pjCek / pjParse HTML
// Pakai: node ekspor_proyek.js <ps_html_dengan___T> <folder_keluaran>
const {siap}=require('../laporan_bm/sch.js'),fs=require('fs'),path=require('path');
(async()=>{const [html,out]=process.argv.slice(2);const {b,p,errs}=await siap(html);
 const T=s=>p.evaluate(s=>window.__T(s),s);
 const k=await T('bkSnap()');fs.writeFileSync(path.join(out,'k.pit.json'),k);
 const ok=JSON.parse(k);
 const V=[['k',k],['kosong_teks',''],['bukan_json','{"app":"pit-studio",'],['array','[1,2]'],['null','null'],['angka','42'],
  ['app_lain','{"app":"ore-works","v":1}'],['app_panjang',JSON.stringify({app:'x'.repeat(50)})],['tanpa_app','{"v":1}'],
  ['O_hilang',JSON.stringify({app:'pit-studio'})],['O_pendek',JSON.stringify({app:'pit-studio',O:[1,2]})],['O_teks',JSON.stringify({app:'pit-studio',O:[1,'2',3]})],
  ['topo_bukan',JSON.stringify({app:'pit-studio',O:[1,2,3],topo:{}})],
  ['topo_rusak',JSON.stringify({app:'pit-studio',O:[1,2,3],topo:[null,5,{nm:'a',L:[[[1,2,'x'],[null,5,6],[1,2],[1e9,0,0],[0,0,2e6]],'s',[[1,2,3]]]},{L:{}},{nm:'n'.repeat(60),L:[[[0,0,0]]]},{nm:'',L:[[[1,1,1,'extra']]]}]})],
  ['fin_rusak',JSON.stringify({app:'pit-studio',O:[1,2,3],fin:5,edit:{L:[[['a',0,0]]]}})],['fin_null',JSON.stringify({app:'pit-studio',O:[1,2,3],fin:null,edit:null})],
  ['prm_array',JSON.stringify({app:'pit-studio',O:[1,2,3],prm:[1]})],['prm_teks',JSON.stringify({app:'pit-studio',O:[1,2,3],prm:'a'})],
  ['catch_rusak',JSON.stringify({app:'pit-studio',O:[1,2,3],catch:{V:[],A:[]}})],['orto_rusak',JSON.stringify({app:'pit-studio',O:[1,2,3],orto:{}})],
  ['banyak',JSON.stringify({app:'pit-studio',O:null,topo:[1,2,3,4,5,6],fin:'x',prm:[],catch:1,orto:2})]];
 // (1e999 sengaja tidak diuji: JSON.parse JS menerimanya sebagai Infinity, serde_json menolak; JSON.stringify tidak pernah menulisnya)
 const R=[];for(const [nm,txt] of V){R.push(await T(`(()=>{const txt=${JSON.stringify(txt)};let E=null,err=null,pj;try{pj=JSON.parse(txt);E=pjCek(pj);}catch(e){}try{pjParse(txt);}catch(e){err=e.message;}return {nm:${JSON.stringify(nm)},txt:${JSON.stringify(nm==='k'?'':txt)},E,err};})()`));}
 fs.writeFileSync(path.join(out,'cek.json'),JSON.stringify(R,null,1));
 await T(`(()=>{const c=window.confirm;window.confirm=()=>true;try{$('pjnew').onclick();}finally{window.confirm=c;}})()`);
 fs.writeFileSync(path.join(out,'kosong.pit.json'),await T('bkSnap()'));
 console.log('k',k.length,'byte, kunci',Object.keys(ok).join(','),'| varian',R.length,'| galat halaman',errs.length);await b.close();})();
