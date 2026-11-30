/* a95: WARNA GARIS BISA DIGANTI (pemilik 30 Nov 2026: "warna garis di sayatan gimana cara menggantinya? warna string pit di display 3D?
   apakah dengan menekan layer di panel kiri bisa mengganti warnanya" → ya).
   - Panel Lapisan: klik kotak warna sebuah lapisan → pemilih warna. String desain / pit impor: crest, toe, tepi jalan, lantai, pit lama;
     Batas pit final; Bentuk awal; Topografi (warna garisnya di sayatan).
   - Sayatan: klik kotak warna di legenda sayatan (di samping centang) → warna garis permukaan itu.
   - Tombol "Bawaan" mengembalikan warna asal. Diingat di komputer ini (localStorage psWarna) dan ikut tersimpan di file project (.pit.json). */
const UW0=Object.assign({},COL),UW={};
try{Object.assign(UW,JSON.parse(localStorage.getItem('psWarna')||'{}'));}catch(_){}
const UWSTR={crest:'Crest (puncak lereng)',toe:'Toe (kaki lereng)',road:'Tepi jalan',floor:'Lantai pit',old:'Pit impor / pit lama',fin:'Batas pit final',ref:'Bentuk awal / acuan'};
function uwApply(){for(const k in UWSTR)COL[k]=UW['str:'+k]||UW0[k];}
function uwRedraw(k){try{pitRedraw();}catch(_){}try{finDraw();}catch(_){}try{if(G.finx){G.finx.userData.sig='';finxDraw();}}catch(_){}if(k==='str:ref')try{baseApply();}catch(_){}try{legend();}catch(_){}/* profil sayatan disimpan sementara (SY2.D) tanpa memperhitungkan warna → dibuang dulu */try{SY2.D=null;}catch(_){}try{sayDraw();}catch(_){}}
function uwSet(k,v){if(v)UW[k]=v;else delete UW[k];try{localStorage.setItem('psWarna',JSON.stringify(UW));}catch(_){}uwApply();uwRedraw(k);}
function uwGet(){return Object.assign({},UW);}
function uwLoad(o){for(const k in UW)delete UW[k];if(o&&typeof o==='object')for(const k in o)if(/^#[0-9a-f]{6}$/i.test(o[k]))UW[k]=o[k];try{localStorage.setItem('psWarna',JSON.stringify(UW));}catch(_){}uwApply();}
uwApply();
/* warna garis permukaan di sayatan */
const uwSay0=saySurf;saySurf=function(){const o=uwSay0.apply(this,arguments);for(const s of o){const c=UW['say:'+s.id];if(c)s.col=c;}return o;};
function uwSayDef(id){try{const s=uwSay0().find(q=>q.id===id);return s?s.col:'#868e96';}catch(_){return '#868e96';}}
/* pemilih warna kecil di dekat kotak yang diklik: items = [[kunci, label, warna bawaan]] */
function uwPick(anchor,items,title){let p=$('uwpop');if(p)p.remove();p=document.createElement('div');p.id='uwpop';
 p.style.cssText='position:fixed;z-index:99999;background:#fff;border:1px solid #b9c2cf;border-radius:4px;box-shadow:0 8px 22px #0f172a2e;padding:8px 10px;font:12px "Segoe UI",system-ui,Arial;color:#14203a;min-width:190px';
 p.innerHTML='<div style="font-weight:600;margin-bottom:5px">'+esc(title||'Warna')+'</div>'+items.map((it,i)=>'<label style="display:flex;align-items:center;gap:7px;margin:3px 0;cursor:pointer"><input type="color" data-i="'+i+'" value="'+esc(UW[it[0]]||it[2])+'" style="width:30px;height:20px;padding:0;border:0;background:none">'+esc(it[1])+'</label>').join('')+
  '<div style="display:flex;gap:6px;margin-top:7px"><button class="sm" data-a="def">&#8634; Bawaan</button><span style="flex:1"></span><button class="sm" data-a="ok">Tutup</button></div>';
 document.body.appendChild(p);const r=anchor.getBoundingClientRect();p.style.left=Math.max(6,Math.min(innerWidth-p.offsetWidth-6,r.left))+'px';p.style.top=Math.max(6,Math.min(innerHeight-p.offsetHeight-6,r.bottom+4))+'px';
 p.querySelectorAll('input[type=color]').forEach(e=>{e.onchange=()=>uwSet(items[+e.dataset.i][0],e.value);});
 p.querySelector('[data-a=def]').onclick=()=>{for(const it of items){delete UW[it[0]];}uwSet(items[0][0],'');p.querySelectorAll('input[type=color]').forEach(e=>{e.value=items[+e.dataset.i][2];});};
 const close=()=>{p.remove();removeEventListener('pointerdown',out,true);},out=e=>{if(!p.contains(e.target))close();};p.querySelector('[data-a=ok]').onclick=close;setTimeout(()=>addEventListener('pointerdown',out,true),0);return p;}
function uwStrItems(ks){return ks.map(k=>['str:'+k,UWSTR[k],UW0[k]]);}
/* panel Lapisan: kotak warna jadi tombol */
{const _l=window.layRender;window.layRender=function(){const r=_l.apply(this,arguments);try{const el=$('layb');if(el)for(const d of el.querySelectorAll('.lrow')){const i=d.querySelector('i'),t=(d.querySelector('.t')||{}).textContent||'';if(!i||i._uw)continue;let items=null,ttl='';
  if(/^(String (pit|desain)|Pit impor)/.test(t)){items=uwStrItems(['crest','toe','road','floor','old']);ttl='Warna string pit';i.style.background='linear-gradient(90deg,'+COL.crest+' 50%,'+COL.toe+' 50%)';}
  else if(/^Batas pit final/.test(t)){items=uwStrItems(['fin']);ttl='Warna batas pit final';}
  else if(/^Pit final impor/.test(t)){items=uwStrItems(['fin']).concat([['say:fin','Garis di sayatan',uwSayDef('fin')]]);ttl='Warna pit final impor';}
  else if(/^Bentuk awal/.test(t)){items=uwStrItems(['ref']);ttl='Warna bentuk awal';}
  else if(/^Topografi · /.test(t)){const s=TP.find(q=>'Topografi · '+q.nm.replace(/^[0-9a-f]{8}-/,'')===t);if(s){const k='say:tp:'+s.nm;items=[[k,'Garis topografi ini di sayatan',uwSayDef('tp:'+s.nm)]];ttl='Warna topografi (sayatan)';if(UW[k])i.style.background=UW[k];}}
  if(!items)continue;i._uw=1;i.style.cursor='pointer';i.style.outline='1px solid #0003';i.title='Klik untuk mengganti warna';i.onclick=e=>{e.stopPropagation();e.preventDefault();uwPick(i,items,ttl);};}}catch(e){console.warn('warna lapisan',e);}return r;};}
/* legenda sayatan: kotak warna di samping centang */
{const _s=sayDraw;sayDraw=function(){const r=_s.apply(this,arguments);try{const lg=$('saylg');if(lg)for(const c of lg.querySelectorAll('input[data-sy]')){const id=c.dataset.sy,i=c.nextElementSibling;if(id==='__x'||!i||i.tagName!=='I'||i._uw)continue;i._uw=1;i.style.cursor='pointer';i.title='Klik untuk mengganti warna garis';
  i.onclick=e=>{e.stopPropagation();e.preventDefault();uwPick(i,[['say:'+id,'Garis di sayatan',uwSayDef(id)]],'Warna garis sayatan');};}}catch(e){console.warn('warna sayatan',e);}return r;};}
try{window.__PS3.warna={set:uwSet,get:uwGet,load:uwLoad,col:()=>Object.assign({},COL),say:()=>saySurf().map(s=>[s.id,s.col])};}catch(_){}
