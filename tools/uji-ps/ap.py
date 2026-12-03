import asyncio,json
from playwright.async_api import async_playwright
JS=r"""(()=>{const A=__PS3.ap,out={xn:A.xn()};
 const run=(nm,o)=>{A.set({tg:{lock:'sr',srmax:0,gmin:0,gmax:0,ore:0,oremax:0,sulf:30,sulftol:10,scut:0.8,sattr:'sxs'},sq:{dir:''}});A.set(o);let e=null;try{A.run();}catch(x){e=x.message;}
  const r=A.res(),P=e?[]:A.per(),S=e?[]:A.seq();const wo=P.filter(q=>q.ore>0);
  /* korelasi urutan periode dgn posisi blok (s,b) */const cor=(f)=>{if(!S.length)return null;let n=S.length,mx=0,my=0;S.forEach(q=>{mx+=q[0];my+=f(q);});mx/=n;my/=n;let a=0,b=0,c=0;S.forEach(q=>{a+=(q[0]-mx)*(f(q)-my);b+=(q[0]-mx)**2;c+=(f(q)-my)**2;});return b&&c?+(a/Math.sqrt(b*c)).toFixed(2):0;};
  out[nm]={err:e,n:P.length,done:r&&r.done,left:r&&r.left,stop:r&&r.stop,okPct:r&&r.okPct,g:wo.map(q=>q.g).slice(0,26),sh:wo.map(q=>q.sh).filter((v,i)=>i<26),sr:wo.map(q=>q.sr).slice(0,10),miss:P.filter(q=>q.miss).length,exc:P.filter(q=>q.exc).length,corS:cor(q=>q[1]),corB:cor(q=>q[2])};};
 A.set({cal:{t:'bulan'},tg:{lock:'sr',srmax:0,gmin:1.2,gmax:1.8,scut:0.8,sattr:''},sq:{dir:''}});
 const sel=k=>document.querySelector('#plwb [data-as="'+k+'"]');const ch=(k,v)=>{const e=sel(k);e.value=v;e.onchange();};
 out.adaKunci=!!sel('tg.lock');out.adaArah=!!sel('sq.dir');
 ch('tg.lock','grade');out.ui_grade=(document.getElementById('apsum')||{}).textContent;
 ch('sq.dir','180');out.ui_arah=(document.getElementById('apsum')||{}).textContent;
 ch('tg.lock','oks');out.ui_oks=(document.getElementById('apsum')||{}).textContent;out.baris_sulf=!!sel('tg.sattr');
 document.querySelectorAll('#plwb details').forEach(d=>d.open=true);const e=sel('tg.lock');if(e)e.scrollIntoView({block:'center'});
 return out;})()"""
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('dialog',lambda d:asyncio.ensure_future(d.accept()))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.spd(8);void __PS3.demo.play(14,15)")
    for i in range(900):
      await pg.wait_for_timeout(400)
      if await pg.evaluate("!!document.getElementById('apsum')"):break
    else:print('apsum tidak muncul');
    r=await pg.evaluate(JS)
    await pg.screenshot(path='/tmp/tut/ap_ui.png')
    for k,v in r.items():
      print(k,str(v)[:300]);continue
      print('%-20s n=%3d done=%3s left=%3s ok%%=%3s miss=%2d exc=%s corS=%s corB=%s %s'%(k,v['n'],v['done'],v['left'],v['okPct'],v['miss'],v.get('exc'),v['corS'],v['corB'],(v['err'] or '')[:90]))
      if 'oks' in k:print('    sh',v['sh'],'sr',v['sr'][:8])
      if 'grade' in k or 'dasar' in k:print('    g',v['g'])
    print('errs',errs[:4]);await b.close()
asyncio.run(main())
