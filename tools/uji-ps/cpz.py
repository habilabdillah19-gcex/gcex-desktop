import asyncio,json,base64
from playwright.async_api import async_playwright
import os
F=os.environ['TOPO']  # topografi / as-built .str milik pengguna (tidak disimpan di repo)
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('warning','error') and 'GL Driver' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.set_input_files('#tpf',F);await pg.wait_for_timeout(9000)
    await pg.evaluate("(()=>{__PS3.ct.open();document.getElementById('ctgo').click();})()");await pg.wait_for_timeout(1200)
    await pg.click('#cpmk');await pg.wait_for_timeout(1500)
    r=await pg.evaluate("__PS3.ct.poly()");print('titik',r['nv'],'arc',r['na'])
    sg=sum(c['grid'] for c in r['C']);sp=sum(c['poly'] for c in r['C']);print('jumlah grid %.3f ha, poligon %.3f ha'%(sg/1e4,sp/1e4))
    for c in r['C'][:8]:print('  %-28s grid %.2f poligon %.2f ha, %d poligon'%(c['nm'],c['grid']/1e4,c['poly']/1e4,c['rings']))
    open('/tmp/tut/z2_catch.dxf','w').write(await pg.evaluate("__PS3.ct.dxf()"));open('/tmp/tut/z2_catch.str','w').write(await pg.evaluate("__PS3.ct.str()"))
    await pg.screenshot(path='/tmp/tut/cp1.png')
    # edit: seret satu titik batas bersama dua catchment terbesar
    await pg.click('#cped');await pg.wait_for_timeout(600)
    arcs=await pg.evaluate("__PS3.ct.arcs()")
    best=None
    for a in arcs:
      if a['L']>=0 and a['R']>=0 and len(a['v'])>6:
        vi=a['v'][len(a['v'])//2];s=await pg.evaluate("__PS3.ct.scr(%d)"%vi)
        if s and 300<s[0]<1000 and 150<s[1]<750:best=(a,vi,s);break
    a,vi,s=best
    ar0=await pg.evaluate("(()=>{const o=[];document.querySelectorAll('#ctres table tr').forEach(t=>o.push(t.textContent));return o;})()")
    v0=await pg.evaluate("__PS3.ct.vx(%d)"%vi)
    await pg.mouse.move(s[0],s[1]);await pg.mouse.down();await pg.mouse.move(s[0]+20,s[1]+10,steps=5);await pg.mouse.move(s[0]+45,s[1]+25,steps=5);await pg.mouse.up();await pg.wait_for_timeout(1200)
    v1=await pg.evaluate("__PS3.ct.vx(%d)"%vi);ar1=await pg.evaluate("(()=>{const o=[];document.querySelectorAll('#ctres table tr').forEach(t=>o.push(t.textContent));return o;})()")
    print('arc L',a['L'],'R',a['R'],'titik',vi,'pindah',[round(x,1) for x in v0],'->',[round(x,1) for x in v1])
    for i,(x,y) in enumerate(zip(ar0,ar1)):
      if x!=y:print('  berubah:',x,'=>',y)
    await pg.wait_for_timeout(500);await pg.screenshot(path='/tmp/tut/cp2.png')
    await pg.evaluate("document.getElementById('ctly').click()");await pg.wait_for_timeout(2500)
    u=await pg.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.9)");open('/tmp/tut/z2p_ly.jpg','wb').write(base64.b64decode(u.split(',')[1]))
    print('errs',errs[:5]);await b.close()
asyncio.run(main())
