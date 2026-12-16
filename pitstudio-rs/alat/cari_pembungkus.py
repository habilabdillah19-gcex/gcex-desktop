# Daftar penugasan ulang (pembungkus / monkey-patch) fungsi global HTML menurut urutan URUT di bangun_ps.py —
# fungsi asli di a5 bisa dibungkus a11, a14, a16 ...; port harus mengikuti rantai ini. Juga mencetak fungsi yang
# didefinisikan di lebih dari satu berkas (DUP).
# Pakai (dari web-src-ps/):  python ../pitstudio-rs/alat/cari_pembungkus.py showResult dayOf
import re,sys,ast
src=open('bangun_ps.py').read()
URUT=ast.literal_eval(re.search(r'URUT = (\[.*?\])',src,re.S).group(1))
names=sys.argv[1:]
dup={}
for f in URUT:
    if f.startswith('@'):continue
    t=open(f,encoding='utf-8').read()
    for m in re.finditer(r'(?m)^(?:async )?function ([A-Za-z0-9_$]+)\s*\(',t):
        dup.setdefault(m.group(1),[]).append(f)
    for n in names:
        for m in re.finditer(r'(?<![\w.$])'+re.escape(n)+r'\s*=\s*(?!=)',t):
            ln=t.count('\n',0,m.start())+1
            print(f'{n}: {f}:{ln}')
print('DUP', {k:v for k,v in dup.items() if len(v)>1})
