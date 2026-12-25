"""Pudar silang 0,3 detik di tiap pergantian isi mendadak pada rekaman naskah (1920x1080, 30 fps).
    python alat/haluskan_video.py masuk.mp4 keluar.mp4
"""
import sys
import numpy as np, subprocess as sp
MASUK,KELUAR=sys.argv[1:3]
W,H,N=1920,1080,9
def diff(f):
    p=sp.run(f"ffmpeg -loglevel error -i {f} -vf crop=700:560:290:130,scale=175:140,format=gray -f rawvideo -".split(),stdout=sp.PIPE).stdout
    a=np.frombuffer(p,np.uint8).reshape(-1,140,175).astype(np.int16); return np.abs(np.diff(a,axis=0)).mean((1,2))
def puncak(d): return [i+1 for i in range(3,len(d)-3) if d[i]>1.5 and d[i]>2.5*max(d[i-3:i].max(),d[i+1:i+4].max(),.5)]
K=puncak(diff(MASUK)); print(len(K),[round(k/30,1) for k in K])
r=sp.Popen(f"ffmpeg -loglevel error -i {MASUK} -f rawvideo -pix_fmt yuv420p -".split(),stdout=sp.PIPE)
w=sp.Popen(f"ffmpeg -loglevel error -y -f rawvideo -pix_fmt yuv420p -s {W}x{H} -r 30 -i - -c:v libx264 -preset medium -crf 17 -pix_fmt yuv420p -movflags +faststart {KELUAR}".split(),stdin=sp.PIPE)
S=W*H*3//2; lalu=beku=None; k0=-99; n=0; Ks=set(K)
while len(b:=r.stdout.read(S))==S:
    if n in Ks: beku=np.frombuffer(lalu,np.uint8).astype(np.float32); k0=n
    if n-k0<N:
        x=(n-k0+1)/(N+1); x=x*x*(3-2*x)
        b=np.rint(beku*(1-x)+np.frombuffer(b,np.uint8)*x).astype(np.uint8).tobytes()
    w.stdin.write(b); lalu=b; n+=1
w.stdin.close(); w.wait(); print(n,"bingkai")
d=diff(KELUAR); print("sisa",[(round(k/30,1),round(float(d[k-1]),1)) for k in puncak(d)])
