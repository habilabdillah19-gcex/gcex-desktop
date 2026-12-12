"""Uji prototipe Pit Shell Optimization (Playwright + scipy, data sintetis).
Jalankan: python uji_optimasi.py   (butuh: pip install playwright numpy scipy)"""
import os
from pathlib import Path
KROM={'executable_path':'/opt/pw-browsers/chromium'} if os.path.exists('/opt/pw-browsers/chromium') else {}
import sys, json, numpy as np
from playwright.sync_api import sync_playwright
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import maximum_flow
HTML= Path(os.environ.get('PSO_HTML') or Path(__file__).with_name('Pit_Shell_Optimization.html')).resolve().as_uri()  # PSO_HTML: uji app-pso/index.html
def tunggu(pg,t=300000):
    pg.wait_for_function("()=>!document.querySelector('#bJalan').disabled",timeout=t)
def ambil(pg,i):
    return pg.evaluate("""(i)=>{const h=__pso.hasil,M=__pso.model,s=h.shell[i];return {nx:M.nx,ny:M.ny,nz:M.nz,mask:Array.from(s.mask),val:Array.from(h.val),busur:h.busur,topo:Array.from(M.topo),z0:M.z0,dz:M.dz,st:s.st,label:s.label}}""",i)
def cek_closure(d):
    nx,ny,nz=d['nx'],d['ny'],d['nz'];C=nx*ny
    m=np.array(d['mask'],bool).reshape(nz,ny,nx)
    topo=np.array(d['topo']).reshape(ny,nx); zc=d['z0']+(np.arange(nz)+.5)*d['dz']
    air=zc[:,None,None]>topo[None]
    bad=0
    K,J,I=np.nonzero(m)
    for di,dj,mm in d['busur']:
        a,b,kk=I+di,J+dj,K+mm; ok=(a>=0)&(b>=0)&(a<nx)&(b<ny)&(kk<nz)
        need=~air[kk[ok],b[ok],a[ok]]
        bad+=int((~m[kk[ok],b[ok],a[ok]]&need).sum())
    return bad,air
def optimum_scipy(d,air):
    nx,ny,nz=d['nx'],d['ny'],d['nz']
    val=np.array(d['val']).reshape(nz,ny,nx); keep=~air
    node=-np.ones(keep.shape,np.int64); n=keep.sum(); node[keep]=np.arange(n); S,T=n,n+1
    v=np.round(val[keep]).astype(np.int64)  # dibulatkan USD
    rows=[np.full((v>0).sum(),S),np.nonzero(v<0)[0]]; cols=[np.nonzero(v>0)[0],np.full((v<0).sum(),T)]; caps=[v[v>0],-v[v<0]]
    K,J,I=np.nonzero(keep)
    tepi=np.zeros(n,bool)  # aturan prototipe: blok yang kerucut lerengnya keluar batas model tidak boleh digali
    for di,dj,mm in d['busur']:
        a,b,kk=I+di,J+dj,K+mm; tepi|=(kk<nz)&((a<0)|(b<0)|(a>=nx)|(b>=ny))
    rows.append(np.nonzero(tepi)[0]); cols.append(np.full(tepi.sum(),T)); caps.append(np.full(tepi.sum(),2**30))
    for di,dj,mm in d['busur']:
        a,b,kk=I+di,J+dj,K+mm; ok=(a>=0)&(b>=0)&(a<nx)&(b<ny)&(kk<nz)
        src=node[K[ok],J[ok],I[ok]]; dst=node[kk[ok],b[ok],a[ok]]; mk=dst>=0
        rows.append(src[mk]); cols.append(dst[mk]); caps.append(np.full(mk.sum(),2**30))
    G=csr_matrix((np.concatenate(caps).astype(np.int32),(np.concatenate(rows),np.concatenate(cols))),shape=(n+2,n+2))
    f=maximum_flow(G,S,T,method='dinic').flow_value
    return v[v>0].sum()-f  # tak layak bila >= 2**30
gagal=0
def hasil(nama,ok,ket=''):
    global gagal; print(('LULUS ' if ok else 'GAGAL ')+nama,ket); gagal+=0 if ok else 1
with sync_playwright() as p:
    b=p.chromium.launch(**KROM); pg=b.new_page(viewport={'width':1600,'height':950},device_scale_factor=1)
    galat=[]; pg.on('pageerror',lambda e:galat.append(str(e))); pg.on('console',lambda m:galat.append(m.text) if m.type=='error' else None)
    pg.goto(HTML); pg.wait_for_timeout(500)
    hasil('terbuka tanpa galat',not galat,galat)
    # 1 bersarang default
    pg.click('#bJalan'); tunggu(pg)
    st=pg.inner_text('#status'); print(st)
    ns=pg.evaluate('__pso.hasil.shell.length'); hasil('bersarang menghasilkan 7 shell',ns==7,ns)
    masks=[np.array(ambil(pg,i)['mask'],bool) for i in range(ns)]
    hasil('shell bersarang (monoton)',all((masks[i]<=masks[i+1]).all() for i in range(ns-1)))
    d=ambil(pg,5)  # RF 1.0
    bad,air=cek_closure(d); hasil('RF 1.0 memenuhi precedence',bad==0,bad)
    opt=optimum_scipy(d,air); js=float(np.array(d['val'])[np.array(d['mask'],bool)].sum())
    hasil('RF 1.0 optimal vs scipy',abs(js-opt)<=max(1e-6*abs(opt),5000),f'js={js:.0f} scipy={opt:.0f}')
    print('stat RF1',json.dumps({k:round(v,2) for k,v in d['st'].items()}))
    pass
    # 2 sudut per sektor + ultimate
    pg.evaluate("()=>{__pso.nilai.modeLereng='sektor';__pso.nilai.sektor='0:50, 90:35, 180:55, 270:40';__pso.nilai.mode='ultimate';__pso.bangunFormulir();}")
    pg.click('#bJalan'); tunggu(pg); print(pg.inner_text('#status'))
    d=ambil(pg,0); bad,air=cek_closure(d); hasil('ultimate sektor memenuhi precedence',bad==0,bad)
    opt=optimum_scipy(d,air); js=float(np.array(d['val'])[np.array(d['mask'],bool)].sum())
    hasil('ultimate sektor optimal vs scipy',abs(js-opt)<=max(1e-6*abs(opt),5000),f'js={js:.0f} scipy={opt:.0f}')
    # 3 pushback dengan pit eksisting sintetis
    pg.evaluate("()=>{const n=__pso.nilai;n.modeLereng='global';n.mode='pushback';n.modePit='sintetis';n.lebarLantai=30;n.srMaks=10;__pso.bangunFormulir();__pso.modelKotor();}")
    pg.click('#bJalan'); tunggu(pg,900000); print(pg.inner_text('#status'))
    nk=pg.evaluate('__pso.hasil.kandidat.length'); ns=pg.evaluate('__pso.hasil.shell.length')
    hasil('pushback menghasilkan kandidat',nk>0,nk)
    if ns:
        d=ambil(pg,0); bad,air=cek_closure(d); print(d['label'],json.dumps({k:round(v,2) for k,v in d['st'].items()}))
        hasil('pushback SR < batas',d['st']['sr']<10,d['st']['sr'])
    pass
    hasil('tanpa galat konsol',not galat,galat)
    b.close()
sys.exit(1 if gagal else 0)
