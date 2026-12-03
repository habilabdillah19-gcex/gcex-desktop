import asyncio,json,base64
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1440,'height':880});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()");await pg.wait_for_timeout(500)
    S=await pg.evaluate("__PS3.rb.surf()")
    await pg.evaluate("document.getElementById('lytg').click()");await pg.wait_for_timeout(1000)
    await pg.evaluate("(()=>{const s=(i,v)=>{const e=document.getElementById(i);e.value=v;e.dispatchEvent(new Event('change'));};s('lyt','Desain Pit Final');s('lys','Rencana tambang jangka panjang — data latihan fiktif');s('lya','HA');s('lyc','RS');s('lyd','MK');s('lyo','PT Contoh Tambang (fiktif)');s('lyn','PS-PF-001');})()")
    async def snap(paper,name,rb):
      if rb:await pg.evaluate("__PS3.rb.run(%s,'ds:res',{mode:'int',step:10})"%json.dumps(S[0][0]))
      else:await pg.evaluate("__PS3.rb.clear()")
      await pg.evaluate("(()=>{const e=document.getElementById('lyp');e.value='%s';e.dispatchEvent(new Event('change'));})()"%paper);await pg.wait_for_timeout(1200)
      u=await pg.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.9)");open('/tmp/tut/'+name,'wb').write(base64.b64decode(u.split(',')[1]))
    await snap('A4L','ly_a4l.jpg',False);await snap('A4L','ly_a4l_rb.jpg',True);await snap('A4P','ly_a4p.jpg',False)
    print('errs',errs);await b.close()
asyncio.run(main())
