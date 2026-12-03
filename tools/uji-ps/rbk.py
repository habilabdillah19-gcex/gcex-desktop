import asyncio,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page()
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.evaluate("__PS3.demo.prepK()")
    print(await pg.evaluate("(()=>{const R=__PS3_curR(),d=R.day[0],P=d.pts;let a=0;for(let i=0;i<P.length;i++){const p=P[i],q=P[(i+1)%P.length];a+=p[0]*q[1]-q[0]*p[1];}return {t:d.t,n:P.length,area:Math.round(Math.abs(a/2)),gap:Math.hypot(P[0][0]-P[P.length-1][0],P[0][1]-P[P.length-1][1]),types:[...new Set(R.S.map(s=>s.t))]};})()"))
    await b.close()
asyncio.run(main())
