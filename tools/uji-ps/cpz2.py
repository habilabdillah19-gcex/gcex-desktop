import asyncio,json
from playwright.async_api import async_playwright
import os
F=os.environ['TOPO']  # topografi / as-built .str milik pengguna (tidak disimpan di repo)
async def main():
  async with async_playwright() as p:
    b=await p.chromium.launch(executable_path='/opt/pw-browsers/chromium-1243/chrome-linux64/chrome',args=['--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    c=await b.new_context(viewport={'width':1440,'height':880},accept_downloads=True);pg=await c.new_page();errs=[]
    pg.on('pageerror',lambda e:errs.append(str(e)[:300]));pg.on('console',lambda m:m.type in('warning','error') and 'GL Driver' not in m.text and errs.append('C '+m.text[:200]))
    await pg.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg.wait_for_timeout(1000)
    await pg.set_input_files('#tpf',F);await pg.wait_for_timeout(9000)
    await pg.evaluate("(()=>{__PS3.ct.open();document.getElementById('ctgo').click();})()");await pg.wait_for_timeout(1200)
    await pg.click('#cpmk');await pg.wait_for_timeout(1500)
    print('label checkbox tampil',await pg.is_visible('#cplb'))
    # ganti nama lewat tabel
    await pg.click('#ctres .ctnm');await pg.wait_for_timeout(300)
    await pg.fill('#ctres .ctnm input','Sump utara');await pg.press('#ctres .ctnm input','Enter');await pg.wait_for_timeout(900)
    nm=await pg.evaluate("document.querySelector('#ctres .ctnm').textContent");print('nama baris 1 ->',nm)
    await pg.screenshot(path='/tmp/tut/lb1.png')
    # hapus titik sambungan (junction): cari titik yang dipakai 2 arc
    r=await pg.evaluate("""(()=>{const A=__PS3.ct.arcs(),cnt={};A.forEach(a=>{for(const k of [a.v[0],a.v[a.v.length-1]]){cnt[k]=(cnt[k]||0)+1;}});
      const j=Object.keys(cnt).filter(k=>cnt[k]===2).map(Number);const mid=A.find(a=>a.v.length>6);return {j:j.slice(0,3),na:A.length,mid:mid?mid.v[3]:-1};})()""")
    before=await pg.evaluate("__PS3.ct.poly?0:0") 
    a0=await pg.evaluate("(()=>__PS3.ct.arcs().length)()")
    t0=await pg.evaluate("(()=>{let s=0;document.querySelectorAll('#ctres .ctnm').forEach(()=>{});return s;})()")
    ok1=await pg.evaluate("__PS3.ct.del(%d)"%r['mid']);print('hapus titik tengah arc:',ok1)
    ok2=await pg.evaluate("__PS3.ct.del(%d)"%r['j'][0]) if r['j'] else None
    a1=await pg.evaluate("(()=>__PS3.ct.arcs().length)()")
    print('hapus titik sambungan:',ok2,'jumlah arc',a0,'->',a1)
    tot=await pg.evaluate("(()=>{let s=0;__PS3.ct.arcs();return 0;})()")
    L=await pg.evaluate("__PS3.ct.poly?null:null")
    areas=await pg.evaluate("(()=>{const o=[];document.querySelectorAll('#ctres table tr').forEach(t=>o.push(t.textContent));return o.slice(1,4);})()")
    print('tabel',areas)
    # simpan project
    async with pg.expect_download() as di:
      await pg.evaluate("document.getElementById('pjs').click()")
    d=await di.value;await d.save_as('/tmp/tut/z2_catch.pit.json')
    import os;print('project',round(os.path.getsize('/tmp/tut/z2_catch.pit.json')/1024),'KB')
    j=json.load(open('/tmp/tut/z2_catch.pit.json'));print('kunci catch:',sorted(j.get('catch',{}).keys()),'titik',len(j['catch']['V']),'arc',len(j['catch']['A']))
    # muat ulang di halaman baru
    pg2=await c.new_page();e2=[]
    pg2.on('pageerror',lambda e:e2.append(str(e)[:200]))
    await pg2.goto('file:///mnt/user-data/outputs/Pit_Studio.html');await pg2.wait_for_timeout(1200)
    await pg2.set_input_files('#pjo','/tmp/tut/z2_catch.pit.json');await pg2.wait_for_timeout(6000)
    rs=await pg2.evaluate("(()=>{const o=[];document.querySelectorAll('#ctres table tr').forEach(t=>o.push(t.textContent));return o.slice(0,4);})()")
    print('setelah dibuka ulang:',rs)
    await pg2.evaluate("(()=>{__PS3.ct.open();})()");await pg2.wait_for_timeout(600)
    await pg2.screenshot(path='/tmp/tut/lb2.png')
    await pg2.evaluate("document.getElementById('ctly').click()");await pg2.wait_for_timeout(2500)
    import base64
    u=await pg2.evaluate("document.getElementById('lycv').toDataURL('image/jpeg',0.9)");open('/tmp/tut/lb_ly.jpg','wb').write(base64.b64decode(u.split(',')[1]))
    print('errs1',errs[:4]);print('errs2',e2[:4]);await b.close()
asyncio.run(main())
