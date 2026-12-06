/* ================= Pit Studio · log galat (pemilik 6 Des 2026) =================
   Modul PERTAMA supaya galat saat modul lain dimuat pun tertangkap. Galat tak tertangani (error / unhandledrejection) dan
   console.error disimpan di localStorage 'psGalat' (200 terakhir) dan diteruskan ke console.error dengan awalan
   '[Pit Studio galat]' — di aplikasi desktop baris itu ditulis Electron ke berkas %APPDATA%\…\logs\gcex-<tanggal>.log.
   Nomor baris index.html diterjemahkan ke berkas sumber web-src-ps/*.js memakai window.PS_SRCMAP (ditulis bangun_ps.py
   di AKHIR HTML supaya tidak menggeser nomor baris). Jendela: Bantuan → Log galat (a99_galat.js). */
const GLG={key:'psGalat',max:200,L:[],dalam:false};
try{GLG.L=JSON.parse(localStorage.getItem(GLG.key)||'[]');if(!Array.isArray(GLG.L))GLG.L=[];}catch(_){GLG.L=[];}
/* 'file:///…/index.html:17637:72' → 'a97_catchment.js:123:72' */
function glMap(t){const M=window.PS_SRCMAP;if(!Array.isArray(M)||!M.length)return String(t||'');
 return String(t||'').replace(/[^\s()@]*\.html?:(\d+):(\d+)/g,(m,l,c)=>{l=+l;let k=-1;for(let i=0;i<M.length&&M[i][0]<=l;i++)k=i;return k<0?m:M[k][1]+':'+(l-M[k][0]+1)+':'+c;});}
function glTxt(e){return e.t+'  v'+e.v+'  '+e.k+': '+e.m+(e.s?'\n    '+glMap(e.s).split('\n').map(x=>x.trim()).filter(x=>x&&x!==('Error: '+e.m)).slice(0,12).join('\n    '):'');}
function glAdd(k,m,s){if(GLG.dalam)return;GLG.dalam=true;try{const e={t:new Date().toISOString(),v:window.GCEX_VER||'',k,m:String(m==null?'':m).slice(0,600),s:String(s||'').slice(0,4000)};
  GLG.L.push(e);if(GLG.L.length>GLG.max)GLG.L.splice(0,GLG.L.length-GLG.max);try{localStorage.setItem(GLG.key,JSON.stringify(GLG.L));}catch(_){}
  /* teks berterjemah ditulis sesudah PS_SRCMAP termuat (galat saat memuat modul terjadi sebelum peta di akhir HTML) */
  setTimeout(()=>{GLG.dalam=true;try{GLG.ce('[Pit Studio galat] '+glTxt(e));}catch(_){}finally{GLG.dalam=false;}try{if(typeof glTanda==='function'&&k!=='konsol')glTanda();}catch(_){}},0);}finally{GLG.dalam=false;}}
GLG.ce=console.error.bind(console);
console.error=function(...a){try{if(!GLG.dalam){const er=a.find(x=>x instanceof Error);glAdd('konsol',a.map(x=>x instanceof Error?x.message:typeof x==='string'?x:(()=>{try{return JSON.stringify(x);}catch(_){return String(x);}})()).join(' '),er&&er.stack||'');}}catch(_){}return GLG.ce(...a);};
addEventListener('error',ev=>{if(!ev||!ev.message&&!ev.error)return;const er=ev.error;glAdd('galat',er&&er.message||ev.message,(er&&er.stack)||((ev.filename||'')+':'+(ev.lineno||0)+':'+(ev.colno||0)));});
addEventListener('unhandledrejection',ev=>{const r=ev&&ev.reason;glAdd('janji',r&&r.message||String(r),r&&r.stack||'');});
