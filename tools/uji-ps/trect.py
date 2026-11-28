import asyncio,os,json
from playwright.async_api import async_playwright
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    pg=await b.new_page(viewport={'width':1500,'height':900});errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('dialog',lambda d:(errs.append('D '+d.message[:200]),asyncio.ensure_future(d.accept())))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1200);await pg.evaluate(os.environ.get('INITJS','0'));ev=pg.evaluate;W=pg.wait_for_timeout
    await pg.set_input_files('#tpf','/tmp/tut/topo_latihan.str');await W(3000)
    CX,CY=500820,9100610;z=250;R=[[CX-130,CY-50],[CX+130,CY-50],[CX+130,CY+50],[CX-130,CY+50]]
    MD=os.environ.get('MODE','bot')
    if MD!='bot':z=float(os.environ.get('Z','335'));R=[[CX-220,CY-140],[CX+220,CY-140],[CX+220,CY+140],[CX-220,CY+140]]
    await ev("a=>__PS.setBase(a[0],a[1],'poly',a[2])",[R,z,MD]);await W(400)
    if os.environ.get('RR') is not None:await ev("v=>{const e=document.getElementById('rR');e.value=v;e.dispatchEvent(new Event('change'));}",os.environ['RR'])
    if os.environ.get('RPAT'):await ev("v=>{const b=document.querySelector('#rpat [data-v='+v+']');if(b)b.click();else{const e=document.getElementById('rpat');e.value=v;e.dispatchEvent(new Event('change'));}}",os.environ['RPAT'])
    for pss in os.environ.get('PSS','3').split(','):
      await ev("v=>{const e=document.getElementById('pss');e.value=v;e.dispatchEvent(new Event('change'));document.getElementById('res').innerHTML='';document.getElementById('go').click()}",pss)
      for i in range(200):
        await W(1000);t=await ev("document.getElementById('res').innerText")
        if t and 'Menghitung' not in t and len(t)>30:break
      c=await ev("(()=>{window.__WVL=[];const c=__PS3.conn();return c&&[c.dang,c.crossDz,c.noReason,c.wavy,c.list&&c.list.filter(e=>e.dang||e.d>1).slice(0,6),JSON.stringify(c.ends).slice(0,300),window.__WVL.map(w=>[Math.round(w[0]),Math.round(w[1])])]})()");print('pss',pss,c,flush=True);rd=(await ev("JSON.stringify((window.__RD||[]).slice(-(+'%s')))"%os.environ.get('RDLOG','0'))) if os.environ.get('RDLOG') else '';print('RD',rd[:7000]);print('WARN',t[:700].replace('\n',' / '))
      d=await ev("(()=>{const R=__PS3_curR();return R.S.map(s=>({t:s.t,z:s.z,flat:s.t!=='road',closed:true,p:s.pts.map(q=>[+q[0].toFixed(2),+q[1].toFixed(2),+q[2].toFixed(1)])}))})()")
      json.dump(d,open('/tmp/tut/rect_%s.json'%pss,'w'))
    print(errs);await b.close()
asyncio.run(main())
