import json,sys
import matplotlib;matplotlib.use('Agg');import matplotlib.pyplot as plt
d=json.load(open(sys.argv[1]));xl=[float(v) for v in sys.argv[3].split(',')] if len(sys.argv)>3 else None
fig,ax=plt.subplots(figsize=(15,10))
for r in d.get('foot',[]):ax.fill([q[0] for q in r],[q[1] for q in r],color='#ffe9a8',alpha=0.5)
cm={'old':'#888','crest':'#d00','toe':'#06c','floor':'#080','road':'#e80'}
for s in d['S']:
    P=s['p'];c=cm.get(s['t'],'k')
    if s['t']=='old' and not s['closed']:c='#06c'
    if s['t']=='old' and not s['flat']:c='#b60'
    ax.plot([q[0] for q in P],[q[1] for q in P],'-',color=c,lw=0.8,marker='.' if xl else None,ms=2)
    if xl:
      m=P[len(P)//2]
      for q in P[::max(1,len(P)//6)]:
        if xl[0]<q[0]<xl[1] and xl[2]<q[1]<xl[3]:ax.text(q[0],q[1],str(q[2]),fontsize=6,color=c)
for q in d.get('NR',[]):ax.plot(q[0],q[1],'kx',ms=7)
for q in d.get('XZ',[]):ax.plot(q[0],q[1],'mo',ms=8,mfc='none')
if d.get('wx'):ax.plot(d['wx'][0],d['wx'][1],'g^',ms=10)
ax.set_aspect('equal')
if xl:ax.set_xlim(xl[0],xl[1]);ax.set_ylim(xl[2],xl[3])
fig.savefig(sys.argv[2],dpi=70,bbox_inches='tight')
