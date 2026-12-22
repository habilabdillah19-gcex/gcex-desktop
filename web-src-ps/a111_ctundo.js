/* ================= Pit Studio · Catchment: Urungkan (21 Des 2026) =================
   Setiap perubahan catchment (Hitung, Hapus hasil, hapus / geser titik batas, ganti nama, hapus titik keluaran) dicatat sebagai
   snapshot ctSave() (JSON, salinan dalam). Urungkan = pulihkan snapshot sebelumnya (ctRestore) atau kosongkan bila sebelumnya
   belum ada hasil. Maks 30 langkah. Perubahan beruntun < 0,6 dtk dari cpApply (seret titik) digabung jadi satu langkah.
   Ctrl+Z hanya diambil bila jendela Catchment aktif (fokus di dalamnya atau sedang edit titik batas). */
const CTU={st:[],cur:null,diam:false,t:0};
function ctuSnap(){try{const d=ctSave();return d?JSON.stringify(d):null;}catch(_){return null;}}
function ctuCatat(gabung){if(CTU.diam)return;const s=ctuSnap();if(s===CTU.cur)return;const now=performance.now();
 if(!(gabung&&now-CTU.t<600&&CTU.st.length)){CTU.st.push(CTU.cur);if(CTU.st.length>30)CTU.st.shift();}CTU.cur=s;CTU.t=gabung?now:0;ctuBtn();}
function ctuBtn(){const b=$('ctun');if(b)b.disabled=!CTU.st.length;}
function ctUndo(){if(!CTU.st.length)return false;const s=CTU.st.pop();CTU.diam=true;try{if(s)ctRestore(JSON.parse(s));else{CTM.pts=[];ctClear();}}finally{CTU.diam=false;}
 CTU.cur=s;CTU.t=0;ctuBtn();try{if(LY.v)lyDraw();}catch(_){}return true;}
{const _r=ctRun;ctRun=function(){const r=_r.apply(this,arguments);ctuCatat(false);return r;};
 const _c=ctClear;ctClear=function(){const r=_c.apply(this,arguments);ctuCatat(false);return r;};
 const _a=cpApply;cpApply=function(){const r=_a.apply(this,arguments);ctuCatat(true);return r;};
 const _s=ctRestore;ctRestore=function(){const r=_s.apply(this,arguments);if(!CTU.diam){CTU.st=[];CTU.cur=ctuSnap();ctuBtn();}return r;};
 const _w=ctWin;ctWin=function(){const w=_w.apply(this,arguments);try{if(!$('ctun')){const d=$('ctdel'),b=document.createElement('button');b.className='sm';b.id='ctun';b.title='Urungkan perubahan catchment terakhir (Ctrl+Z)';b.innerHTML='&#8630; Urungkan';b.onclick=()=>ctUndo();d.parentNode.insertBefore(b,d.nextSibling);}ctuBtn();}catch(_){}return w;};
 const _p=pjReset;pjReset=function(){const r=_p.apply(this,arguments);CTU.st=[];CTU.cur=null;ctuBtn();return r;};}
document.addEventListener('keydown',e=>{if(!(e.ctrlKey||e.metaKey)||e.shiftKey||e.key.toLowerCase()!=='z')return;const w=$('ctw');if(!w||w.style.display==='none'||!CTU.st.length)return;
 const a=document.activeElement;if(a&&/^(INPUT|TEXTAREA|SELECT)$/.test(a.tagName)&&!w.contains(a))return;if(!(w.contains(a)||CTM.ed))return;e.preventDefault();e.stopImmediatePropagation();ctUndo();},true);
try{Object.assign(window.__PS3.ct,{undo:ctUndo,nUndo:()=>CTU.st.length});}catch(_){}
