# Each player's skin tone, taken from the cheeks, nose and forehead in his team photo.
import csv,sys,os,numpy as np
from concurrent.futures import ProcessPoolExecutor as E
from PIL import Image,ImageDraw
def tone(f):
    a=np.asarray(Image.open(f).convert('RGBA')).astype(float); al=a[...,3]; h,w=al.shape
    r=np.where(al.max(1)>128)[0]
    if len(r)<20: return None
    b=a[int(h*.33):int(h*.60),int(w*.42):int(w*.58)].reshape(-1,4); b=b[b[:,3]>200][:,:3]
    mx=b.max(1);mn=b.min(1);s=(mx-mn)/np.maximum(mx,1); R,G,B=b.T
    k=(R>G)&(G>=B*.92)&(s>.16)&(s<.80)&(R>45); b=b[k]
    if len(b)<60: return None
    l=b@[.3,.59,.11]; lo,hi=np.percentile(l,[42,88]); return np.median(b[(l>=lo)&(l<=hi)],0)
if __name__=='__main__':
    F=sorted(f for f in os.listdir('dl/hs')); 
    with E(4) as e: T=list(e.map(tone,['dl/hs/'+f for f in F],chunksize=40))
    D={f[:-4]:t for f,t in zip(F,T) if t is not None}; print(len(F),len(D)); L=np.array([t@[.3,.59,.11] for t in D.values()]); print(np.percentile(L,[0,5,25,50,75,95,100]))
    out={k:'%02X%02X%02X'%tuple(int(round(c)) for c in t) for k,t in D.items()}
    csv.writer(open('dl/skin.csv','w')).writerows(out.items())
    ks=[k for i,k in enumerate(D) if i%28==0][:60]; im=Image.new('RGB',(10*170,6*120),(60,120,90))
    for i,k in enumerate(ks): p=Image.open(f'dl/hs/{k}.png').convert('RGBA').crop((25,0,135,115)); im.paste(p,(i%10*170,i//10*120),p); ImageDraw.Draw(im).rectangle((i%10*170+112,i//10*120+10,i%10*170+162,i//10*120+110),fill='#'+out[k])
    im.save('o/h.png'); lo=sorted(D,key=lambda k:D[k]@[.3,.59,.11]); print([k for k in F if k[:-4] not in D])
    im=Image.new('RGB',(10*170,240),(60,120,90))
    for i,k in enumerate(lo[:10]+lo[-10:]): p=Image.open(f'dl/hs/{k}.png').convert('RGBA').crop((25,0,135,115)); im.paste(p,(i%10*170,i//10*120),p); ImageDraw.Draw(im).rectangle((i%10*170+112,i//10*120+10,i%10*170+162,i//10*120+110),fill='#'+out[k])
    im.save('o/h2.png')
