# Penutupan panggilan (call closure) fungsi Pit Studio HTML: semua fungsi yang terpanggil dari akar yang diberikan,
# dikelompokkan per berkas a*.js dengan ukurannya — untuk menakar porsi port.
# Pakai (dari web-src-ps/):  python ../pitstudio-rs/alat/telusur_panggilan.py runNew volOf
import re,glob,sys
src={}
for f in sorted(glob.glob('a*.js')):
    t=open(f,encoding='utf-8').read()
    ms=list(re.finditer(r'(?m)^(?:async )?function ([A-Za-z0-9_$]+)\s*\(',t))
    for i,m in enumerate(ms):
        end=ms[i+1].start() if i+1<len(ms) else len(t)
        src.setdefault(m.group(1),(f,t[m.start():end]))
roots=sys.argv[1:]
seen=set();st=list(roots)
while st:
    n=st.pop()
    if n in seen or n not in src: continue
    seen.add(n)
    for w in set(re.findall(r'\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\(',src[n][1])):
        if w in src and w not in seen: st.append(w)
from collections import defaultdict
by=defaultdict(list);tot=0
for n in seen:
    by[src[n][0]].append(n);tot+=len(src[n][1])
for f in sorted(by): print(f,sum(len(src[n][1]) for n in by[f]),' '.join(sorted(by[f])))
print('TOTAL',tot,len(seen))
