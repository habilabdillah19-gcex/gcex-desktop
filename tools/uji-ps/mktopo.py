import asyncio
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page();await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1200)
    t=await pg.evaluate("""async()=>{const bin=Uint8Array.from(atob(DEMO_GZ.topo),c=>c.charCodeAt(0));const s=new Blob([bin]).stream().pipeThrough(new DecompressionStream('gzip'));return await new Response(s).text();}""")
    open('/tmp/tut/topo_latihan.str','w').write(t);print(len(t),t[:120]);await b.close()
asyncio.run(main())
