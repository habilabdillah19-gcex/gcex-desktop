import sys
from PIL import Image,ImageDraw
d=sys.argv[1];out=sys.argv[2];names=sys.argv[3:]
W=760;ims=[]
for n in names:
    im=Image.open(f'{d}/{n}.jpg');h=int(im.height*W/im.width);im=im.resize((W,h));ImageDraw.Draw(im).text((6,4),n,fill=(255,0,0));ims.append(im)
cols=2;rows=(len(ims)+1)//2;H=max(i.height for i in ims)
S=Image.new('RGB',(W*cols,H*rows),'white')
for k,im in enumerate(ims):S.paste(im,((k%cols)*W,(k//cols)*H))
S.save(out,quality=80)
