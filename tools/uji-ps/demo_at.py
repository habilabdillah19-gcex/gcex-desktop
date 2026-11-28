import asyncio,os,sys,json
from playwright.async_api import async_playwright
from PIL import Image
OUT='/tmp/tut/dimg2/'
FROM=int(os.environ.get('FROM','0'));TO=os.environ.get('TO');SPD=float(os.environ.get('SPD','4'))
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880},device_scale_factor=1.25);errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type=='error' and errs.append('C '+m.text[:200]));pg.on('dialog',lambda d:(errs.append('D '+d.message[:150]),asyncio.ensure_future(d.accept())))
    async def shot(name):
      if name==os.environ['AT']:
        d=await pg.evaluate(os.environ['EVJ'])
        open(os.environ.get('OUTJ','/tmp/tut/at.json'),'w').write(json.dumps(d));print('  AT',json.dumps(d)[:int(os.environ.get('NCH','2500'))],flush=True)
        await pg.screenshot(path='/tmp/tut/at.png')
        if not os.environ.get('GOON'):await pg.evaluate("__PS3.demo.stop&&__PS3.demo.stop()")
      print('  shot',name,flush=True);return True
    await pg.expose_function('__DMSHOT',shot)
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000);await pg.evaluate('window.__KTLOG=[];'+os.environ.get('INITJS',''))
    await pg.evaluate(os.environ.get('JS','0'))
    await pg.evaluate(f"__PS3.demo.spd({SPD})")
    for ch in range(FROM,int(TO) if TO else 8):
      await pg.evaluate(f"__PS3.demo.play({ch},{ch+1})")
      c=await pg.evaluate("(()=>{const c=__PS3.conn();return c&&[c.dang,c.crossDz,c.noReason,c.wavy,(c.XZ||[]).slice(0,4).map(q=>[q[0],q[1],q[3]]),c.wavyx,__PS3.strict().wl];})()")
      print('CH',ch,json.dumps(c)[:400],flush=True)
      if os.environ.get('PJS'):print('PJS',json.dumps(await pg.evaluate(os.environ['PJS']))[:3000],flush=True)
      if os.environ.get('DUMP'):
        d=await pg.evaluate("(()=>{const R=__PS3_curR();return {S:R.S.map(s=>({t:s.t,z:s.z,p:s.pts.map(q=>[+q[0].toFixed(2),+q[1].toFixed(2),+q[2].toFixed(1)])}))};})()")
        open('/tmp/hx/spts.json','w').write(json.dumps(d))
    last=None
    for i in range(3000):
      await pg.wait_for_timeout(1000);st=await pg.evaluate("__PS3.demo.st()")
      c=await pg.evaluate("(c=>c&&[c.dang,c.crossDz,c.noReason,c.wavy,(c.XZ||[]).slice(0,3).map(q=>[q[0],q[1],q[3]])])(__PS3.lastC)")
      if json.dumps([st['ti'],c])!=last:
        print(' ',st['chap'],st['ti'],json.dumps(c)[:300],flush=True);last=json.dumps([st['ti'],c])
      if not st['on']:break
    lg=await pg.evaluate('window.__DMLOG||[]')
    if lg:open('/tmp/tut/dmlog_%s.json'%os.environ.get('FROM','0'),'w').write(json.dumps(lg))
    R={'conn':await pg.evaluate("(c=>c&&{dang:c.dang,crossDz:c.crossDz,noReason:c.noReason,wavy:c.wavy})(__PS3.conn())"),'errs':errs}
    print(R,flush=True);await b.close()
asyncio.run(main())
