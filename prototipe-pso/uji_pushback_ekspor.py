"""Uji prototipe Pit Shell Optimization (Playwright + scipy, data sintetis).
Jalankan: python uji_pushback_ekspor.py   (butuh: pip install playwright numpy scipy)"""
import os
from pathlib import Path
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
import sys,numpy as np
from playwright.sync_api import sync_playwright
gagal=0
def hasil(n,ok,k=''):
    global gagal; print(('LULUS ' if ok else 'GAGAL ')+n,k); gagal+=0 if ok else 1
with sync_playwright() as p:
    b=p.chromium.launch(**KROM); pg=b.new_page(viewport={'width':1600,'height':950},accept_downloads=True)
    e=[]; pg.on('pageerror',lambda x:e.append(str(x)))
    pg.goto(Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()); pg.wait_for_timeout(300)
    pg.evaluate("()=>{const n=__pso.nilai;n.mode='pushback';n.modePit='sintetis';n.srMaks=12;__pso.bangunFormulir();__pso.modelKotor();__pso.wilayah={x1:10150,x2:10600,y1:20100,y2:20450};}")
    pg.click('#bJalan'); pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled",timeout=600000)
    print(pg.inner_text('#status'))
    ns=pg.evaluate('__pso.hasil.shell.length'); hasil('pushback SR<12 menghasilkan shell',ns==1,ns)
    st=pg.evaluate('__pso.hasil.shell[0].st'); hasil('SR shell < 12',st['sr']<12,round(st['sr'],2))
    # lantai lolos opening cakram & berada di wilayah
    r=pg.evaluate("""(()=>{const M=__pso.model,h=__pso.hasil,s=h.shell[0],C=M.nx*M.ny;let kmin=1e9;for(let q=0;q<s.mask.length;q++) if(s.mask[q]){const k=(q/C)|0;if(k<kmin)kmin=k;}
      const lt=[];for(let c=0;c<C;c++) if(s.mask[c+C*kmin]) lt.push(c);return {kmin,rl:s.rl,lt,nx:M.nx,ny:M.ny,dx:M.dx,dy:M.dy,x0:M.x0,y0:M.y0}})()""")
    nx,ny=r['nx'],r['ny']; F=np.zeros((ny,nx),bool)
    for c in r['lt']: F[c//nx,c%nx]=True
    from scipy.ndimage import binary_opening
    R=int(np.ceil(15/r['dx'])); yy,xx=np.mgrid[-R:R+1,-R:R+1]; SE=np.hypot(xx*r['dx'],yy*r['dy'])<=15+1e-6
    op=binary_opening(F,structure=SE)
    hasil('lantai lolos opening cakram 30 m',(F&~op).sum()==0,f'RL {r["rl"]}, {F.sum()} sel, gagal {int((F&~op).sum())}')
    xs=r['x0']+(np.nonzero(F)[1]+.5)*r['dx']; ys=r['y0']+(np.nonzero(F)[0]+.5)*r['dy']
    hasil('lantai di dalam wilayah',(xs>=10150).all() and (xs<=10600).all() and (ys>=20100).all() and (ys<=20450).all())
    # ekspor STR/DTM
    with pg.expect_download() as d1:
        pg.click('#eStr')
    with pg.expect_download() as d2: pass
    f1=d1.value; f2=d2.value; s=open(f1.path(),'rb').read(); d=open(f2.path(),'rb').read()
    hasil('STR & DTM CRLF',b'\r\n' in s and b'\r\n' in d and b'\n' not in s.replace(b'\r\n',b''))
    L=s.decode().split('\r\n'); pts=[l for l in L[2:] if l.startswith('1,')]
    tri=[list(map(int,l.split(',')[1:4])) for l in d.decode().split('\r\n') if l and l[0].isdigit() and 'END' not in l]
    hasil('indeks segitiga valid',max(max(t) for t in tri)<=len(pts) and min(min(t) for t in tri)>=1,f'{len(pts)} titik, {len(tri)} segitiga')
    hasil('header STR & akhir END',L[1].startswith('0, 0.000') and 'END' in L[-2] and d.decode().split('\r\n')[-2]=='END')
    # volume: (permukaan dasar - permukaan shell) x dx dy  vs blok tergali x vol
    v=pg.evaluate("""(()=>{const M=__pso.model,s=__pso.hasil.shell[0],C=M.nx*M.ny;let nb=0;for(const x of s.mask) nb+=x;
      let vol=0;for(let c=0;c<C;c++){const dasar=M.pit?M.pit[c]:M.topo[c];let bot=Infinity;for(let k=0;k<M.nz;k++) if(s.mask[c+C*k]){bot=M.z0+k*M.dz;break;}const z=Math.min(dasar,bot);vol+=(dasar-z)*M.dx*M.dy;}
      return [vol,nb*M.dx*M.dy*M.dz]})()""")
    print('volume permukaan',round(v[0]),'volume blok',round(v[1]))
    hasil('selisih volume < 5%',abs(v[0]-v[1])/v[1]<0.05,f'{100*(v[0]-v[1])/v[1]:.2f}%')
    # ekspor outline crest & lantai
    with pg.expect_download() as d3:
        pg.click('#eOutline')
    o=open(d3.value.path(),'rb').read(); OL=o.decode().split('\r\n')
    hasil('outline: CRLF, header & END',b'\n' not in o.replace(b'\r\n',b'') and OL[1].startswith('0, 0.000') and OL[-2].endswith('END'))
    poli={1:[],2:[]}; cur=[]
    for l in OL[2:]:
        if not l: continue
        a=l.split(',')
        if a[0].strip()=='0':
            if cur: poli[cur[0][0]].append(cur); cur=[]
        else: cur.append((int(a[0]),float(a[2]),float(a[1]),float(a[3]),a[4]))
    tutup=all(P[0][1:4]==P[-1][1:4] for k in poli for P in poli[k])
    hasil('outline: poligon crest & lantai tertutup',poli[1] and poli[2] and tutup,f'{len(poli[1])} crest, {len(poli[2])} lantai')
    def di1(Q,x,y):  # titik di dalam poligon (aturan genap-ganjil, tanpa matplotlib)
        dalam=False
        for (_,x1,y1,_z1,_d1),(_,x2,y2,_z2,_d2) in zip(Q,Q[1:]+Q[:1]):
            if (y1>y)!=(y2>y) and x<x1+(y-y1)*(x2-x1)/(y2-y1): dalam=not dalam
        return dalam
    def di(P,x,y): return sum(di1(Q,x,y) for Q in P)%2==1
    g=pg.evaluate("""(()=>{const M=__pso.model,s=__pso.hasil.shell[0],C=M.nx*M.ny,dasar=M.pit||M.topo,a=[];
      for(let c=0;c<C;c++){let bot=Infinity;for(let k=0;k<M.nz;k++) if(s.mask[c+C*k]){bot=M.z0+k*M.dz;break;} a.push(bot<dasar[c]-1e-9?1:0);} return a})()""")
    G=np.array(g).reshape(ny,nx); salah=0
    for j in range(ny):
        for i in range(nx):
            x=r['x0']+(i+.5)*r['dx']; y=r['y0']+(j+.5)*r['dy']
            salah+=di(poli[1],x,y)!=bool(G[j,i])
    hasil('outline crest memisahkan kolom tergali dari tidak tergali',salah==0,f'{int(G.sum())} kolom tergali, {salah} salah')
    sl=sum(di(poli[2],r['x0']+(i+.5)*r['dx'],r['y0']+(j+.5)*r['dy'])!=bool(F[j,i]) for j in range(ny) for i in range(nx))
    hasil('outline lantai memisahkan sel lantai, Z = RL lantai',sl==0 and all(abs(p[3]-r['rl'])<1e-6 for P in poli[2] for p in P),f'{int(F.sum())} sel, {sl} salah')
    k=pg.evaluate("(()=>{const M={nx:3,ny:3,dx:10,dy:10,x0:0,y0:0};return konturBiner(M,[1,0,0,0,1,0,0,0,0]).length})()")
    hasil('kontur: sel bersinggungan diagonal = dua poligon',k==2,k)
    hasil('tanpa galat',not e,e)
    b.close()
sys.exit(1 if gagal else 0)
