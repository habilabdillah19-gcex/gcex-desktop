"""Sambung adegan pembuka desktop Windows (hasil rekam_desktop.ps1) ke depan video pamer.
    python alat/gabung_pembuka.py <folder pembuka> <video.mp4> <keluar.mp4>
Kursor digambar di posisi asli yang dicatat perekam (mesin uji tanpa mouse tidak menampilkannya); waktu tunggu (memuat, jendela kosong, ganti ukuran) dipotong;
tulisan "Test Mode / Windows Server" di pojok kanan bawah desktop disamarkan.
"""
import sys, subprocess as sp, numpy as np
from PIL import Image, ImageDraw
D, V, K = sys.argv[1:4]
W, H, F = 1920, 1080, 30
S = W*H*3
def baca(f, vf="null"): return sp.Popen(["ffmpeg","-loglevel","error","-i",f,"-vf",vf,"-f","rawvideo","-pix_fmt","rgb24","-"], stdout=sp.PIPE)
mulai = float(open(D+"/mulai.txt").read())
j = [l.split() for l in open(D+"/jejak.txt") if l.strip()]
g = np.array([[float(a[1])-mulai, float(a[2]), float(a[3])] for a in j]); klik = np.array([x[0] for x, a in zip(g, j) if a[0] == "klik"]); kpos = [tuple(x[1:]) for x, a in zip(g, j) if a[0] == "klik"]
def kursor(t): return (np.interp(t, g[:,0], g[:,1]), np.interp(t, g[:,0], g[:,2]))
BENTUK = [(0,0),(0,17),(4.2,13.2),(7.2,19.6),(10,18.4),(7.1,12.1),(12.4,12.1)]     # sama dengan kursor naskah.rs
def gambar(b, t):
    x, y = kursor(t); x0, y0 = int(x)-40, int(y)-40; Z = 4
    im = Image.new("RGBA", (100*Z, 100*Z)); d = ImageDraw.Draw(im); s = 1.2*1.1
    for q, p in zip(klik, kpos):
        u = (t-q)/.31
        if 0 <= u < 1:
            r = (6+20*u)*1.1; c = ((p[0]-x0)*Z, (p[1]-y0)*Z); d.ellipse([c[0]-r*Z, c[1]-r*Z, c[0]+r*Z, c[1]+r*Z], outline=(255,176,32,int(190*(1-u)**1.6)), width=2*Z)
    P = [((x-x0+a*s)*Z, (y-y0+e*s)*Z) for a, e in BENTUK]
    d.polygon([(a+1.5*Z, e+2*Z) for a, e in P], fill=(0,0,0,60)); d.polygon(P, fill=(255,255,255,255)); d.line(P+P[:1], fill=(20,24,32,255), width=int(1.4*Z), joint="curve")
    im = np.asarray(im.resize((100,100), Image.LANCZOS)).astype(np.float32)
    xa, ya, xb, yb = max(x0,0), max(y0,0), min(x0+100,W), min(y0+100,H)
    if xa < xb and ya < yb:
        c = im[ya-y0:yb-y0, xa-x0:xb-x0]; al = c[...,3:]/255; b[ya:yb, xa:xb] = np.rint(b[ya:yb, xa:xb]*(1-al)+c[...,:3]*al)
# sidik kecil tiap bingkai untuk mencari saat jendela muncul, siap, dan layar penuh
kc = np.frombuffer(baca(D+"/desktop.mp4", f"fps={F},scale=192:108").stdout.read(), np.uint8).reshape(-1,108,192,3).astype(np.int16)
beda = lambda a, b: np.abs(a-b).mean()
akhir = kc[-1]; k3 = int(klik[-1]*F)
penuh = next(i for i in range(k3, len(kc)) if beda(kc[i][:3], kc[k3-3][:3]) > 25)            # jendela mulai menutup desktop
jadi = next(i for i in range(penuh, len(kc)) if beda(kc[i], akhir) < 1.5)                    # tampilan layar penuh sudah digambar ulang
putih = {i for i in range(int(klik[1]*F), k3) if (kc[i][30:60,40:100] > 250).mean() > .9}      # jendela kosong sebelum gambar pertama
a0 = int((g[0,0]-0.9)*F); tk = klik[1]; gerak = g[:,0]; lompat = np.argmax(np.diff(gerak) * (gerak[:-1] > tk))      # jeda terpanjang = menunggu memuat
t1, t2 = gerak[lompat], gerak[lompat+1]; tetap = kc[int((t2-.4)*F)]
siap = next(i for i in range(int(tk*F), len(kc)) if beda(kc[i], tetap) < 0.35)
c1, c2 = int(max(siap/F+1, t1+.2+len(putih)/F)*F), int((t2-.1)*F)
z = min(len(kc)-1, jadi+int((g[-1,0]+.3)*F)-penuh)
buang = putih | set(range(c1, c2)) | set(range(penuh, jadi))
print(f"mulai {a0/F:.1f} · klik {tk:.1f} · jendela siap {siap/F:.1f} · potong {c1/F:.1f}-{c2/F:.1f} · layar penuh {penuh/F:.1f}-{jadi/F:.1f} · putih {len(putih)} · habis {z/F:.1f}")
assert a0 >= 0 and siap/F > tk and c1 < c2 < penuh
w = sp.Popen(f"ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgb24 -s {W}x{H} -r {F} -i - -vf scale=out_color_matrix=bt709:out_range=tv -c:v libx264 -preset medium -crf 17 -pix_fmt yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -movflags +faststart".split()+[K], stdin=sp.PIPE)
r = baca(D+"/desktop.mp4", f"fps={F},delogo=x=1722:y=978:w=196:h=52:enable='lt(n,{penuh})'")
m = 12; ekor = []; n = -1; k = 0; tc = a0/F        # tc = jam kursor: tetap mulus saat bingkai dibuang, disamakan lagi sesudah menunggu
while len(b := r.stdout.read(S)) == S and n < z:
    n += 1
    if n == c2: tc = n/F
    if n < a0 or n in buang: continue
    b = np.frombuffer(b, np.uint8).reshape(H,W,3).copy(); gambar(b, tc); tc += 1/F
    if n > z-m: ekor.append(b)
    else: w.stdin.write(b.tobytes()); k += 1
r.kill()
v = baca(V); lewat = 12; i = 0                                # 12 bingkai pertama video = pudar dari hitam
while len(b := v.stdout.read(S)) == S:
    if i >= lewat:
        q = i-lewat
        if q < len(ekor):
            x = (q+1)/(len(ekor)+1); x = x*x*(3-2*x); b = np.rint(ekor[q]*(1-x)+np.frombuffer(b,np.uint8).reshape(H,W,3)*x).astype(np.uint8).tobytes()
        w.stdin.write(b); k += 1
    i += 1
w.stdin.close(); sys.exit(w.wait() or print(f"{k} bingkai, sambungan di {(k-i+lewat)/F:.1f} dtk"))
