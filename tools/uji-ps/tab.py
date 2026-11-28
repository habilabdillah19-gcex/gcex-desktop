import json,sys
d=json.load(open('/tmp/tut/rect_%s.json'%sys.argv[1]));side=sys.argv[2]
def yat(P,x):
    best=None
    for k in range(1,len(P)):
        a,b=P[k-1],P[k]
        if (a[0]-x)*(b[0]-x)<=0 and a[0]!=b[0]:
            y=a[1]+(b[1]-a[1])*(x-a[0])/(b[0]-a[0])
            if side=='N' and y>9100660 and (best is None or y<best):best=y
            if side=='S' and y<9100560 and (best is None or y>best):best=y
    return best
xs=list(range(700,960,10))
print('           ',' '.join('%5d'%x for x in xs))
for s in d:
    if s['t'] in('crest','toe'):
        ys=[yat(s['p'],500000+x) for x in xs]
        if sum(1 for y in ys if y)>len(xs)*0.6 and float(sys.argv[3])<=s['z']<=float(sys.argv[4]):
            print('%-5s%5.0f'%(s['t'],s['z']),' '.join('%5.1f'%(y-9100000-(600 if side=='N' else 400)) if y else '  -  ' for y in ys))
