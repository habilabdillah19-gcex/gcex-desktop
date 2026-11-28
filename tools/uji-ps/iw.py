import asyncio,os,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1500,'height':900});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:errs.append('C '+m.text[:300]) if m.type in('warning','error') else None)
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1200);ev=pg.evaluate;W=pg.wait_for_timeout
    await pg.set_input_files('#tpf','/tmp/tut/topo_latihan.str');await W(3000)
    CX,CY=500820,9100610;z=250;R=[[CX-130,CY-50],[CX+130,CY-50],[CX+130,CY+50],[CX-130,CY+50]]
    await ev("a=>__PS.setBase(a[0],a[1],'poly',a[2])",[R,z,'bot']);await W(400)
    await ev("v=>{const b=document.querySelector('#rpat [data-v='+v+']');if(b)b.click();else{const e=document.getElementById('rpat');e.value=v;e.dispatchEvent(new Event('change'));}}",os.environ.get('RPAT','spiral'))
    print(await ev(os.environ.get('EVJ','0')))
    print(errs);await b.close()
asyncio.run(main())
