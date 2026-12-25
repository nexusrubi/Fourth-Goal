# The jersey as it was first made: its own shape, the way it bends, and its layout in metres. Puts it into assets/player.bin
# and makes assets/letters.png and assets/creases.jpg. Run where y2.pkl and node/ are: jersey.py GAME_FOLDER FONT
import pickle,struct,sys,json,subprocess,numpy as np
from PIL import Image,ImageDraw,ImageFont
from scipy.spatial import cKDTree
from scipy.ndimage import distance_transform_edt as edt
G,FONT=sys.argv[1]+'/',sys.argv[2]
raw=open(G+'assets/player.bin','rb').read(); i=4; n,=struct.unpack_from('<I',raw,i); i+=4; names=[]; at=[]
for _ in range(n): l=raw[i]; names.append(raw[i+1:i+1+l].decode()); i+=1+l+4; at.append(struct.unpack_from('<3f',raw,i)); i+=24
i0=i; nv,nx=struct.unpack_from('<II',raw,i); i+=8; W=np.frombuffer(raw,np.uint8,nv*32,i).reshape(-1,32); i+=nv*32; X=np.frombuffer(raw,'<u2',nx,i).astype(int).reshape(-1,3); i1=i+nx*2+(nx%2)*2
nb={x:k for k,x in enumerate(names)}; OP=W[:,:12].copy().view('<f4').reshape(-1,3); part=W[:,15]
s=pickle.load(open('y2.pkl','rb')); byid={o['id']:o for o in s['objects']}
ARM=[k for k,x in enumerate(names) if x.split()[0].rstrip('0123456789') in('upperarm','lowerarm','hand','thumb','index','middle','ring','pinky')]
OB=next(o for o in s['objects'] if o['name']=='Jersey')['mesh']; JP=np.array(OB['pos'],float)
# Round the chest at every height, in metres from the middle of the front and of the back.
A,B=120,34; k=(np.abs(JP[:,0])<.185)&(JP[:,2]<1.66); Q=JP[k]; th=np.arctan2(Q[:,0]/.17,-(Q[:,1]+.015)/.12); r=np.hypot(Q[:,0],Q[:,1]+.015); ia=((th/(2*np.pi)+.5)*A).astype(int)%A; ib=((Q[:,2]-1.05)/.67*B).astype(int).clip(0,B-1); a=np.zeros((B,A)); c=np.zeros((B,A)); np.add.at(a,(ib,ia),r); np.add.at(c,(ib,ia),1)
for _ in range(60):
    a2=a*4+np.roll(a,1,1)+np.roll(a,-1,1); c2=c*4+np.roll(c,1,1)+np.roll(c,-1,1); e=np.pad(a,((1,1),(0,0)),'edge'); g=np.pad(c,((1,1),(0,0)),'edge'); a=(a2+e[2:]+e[:-2])/8; c=(c2+g[2:]+g[:-2])/8
R=a/np.maximum(c,1e-9); T=(np.arange(A)+.5)/A*2*np.pi-np.pi; ex,ey=np.sin(T)*.17,-np.cos(T)*.12; m=np.hypot(ex,ey); px=ex/m*R; py=ey/m*R; seg=np.hypot(np.roll(px,-1,1)-px,np.roll(py,-1,1)-py); cum=np.concatenate([np.zeros((B,1)),np.cumsum(seg,1)],1); mid=cum[:,A//2]-seg[:,A//2-1]*.5; tot=cum[:,-1]
def around(u,z):
    f=np.clip((z-1.05)/.67*B-.5,0,B-1.001); b=f.astype(int); w=f-b; x=np.clip(u*A-.5,-.5,A-.5); o=[]
    for q in(b,b+1): j=np.floor(x).astype(int); t=x-j; lo=np.where(j<0,cum[q,0]-seg[q,-1],cum[q,np.maximum(j,0)]); hi=cum[q,np.minimum(j+1,A)]; o.append((lo+(hi-lo)*t-mid[q],tot[q]))
    return o[0][0]*(1-w)+o[1][0]*w,o[0][1]*(1-w)+o[1][1]*w
new=[]
for name,pt,want in(('Jersey',0,9000),('Collar',1,700),('Sleeve Cuff L',8,300),('Sleeve Cuff R',8,300)):
    o=next(o for o in s['objects'] if o['name']==name); m=o['mesh']; P=np.array(m['pos'],float)+np.array(o['pos'])
    bn=[nb[byid[b['id']]['name']] for b in o['skin']['bones']]; wn=o['skin']['worn']; J=np.array([[bn[k] for k in x[0]] for x in wn]); We=np.array([x[1] for x in wn],float); We/=We.sum(1,keepdims=True); J=np.where(np.isin(J,[nb['breast L'],nb['breast R']]),nb['spine03'],J)
    tri=[];uv=[]
    for f in m['faces']:
        v=f['v']; u=f.get('uv') or [[0,0]]*len(v)
        for k in range(1,len(v)-1): tri.append((v[0],v[k],v[k+1])); uv.append((u[0],u[k],u[k+1]))
    tri=np.array(tri); uv=np.array(uv,float); H=np.zeros(uv.shape)
    if pt==0:
        cu,cv=uv.mean(1).T; x=uv[...,0]; y=uv[...,1]; z=1.05+y; top=cv>.868; sl=(cv>.668)&~top; f,t=around(x,z); back=(np.abs(cu-.5)>.25)&~top&~sl; half=f>0; bk=np.where(half,-(t/2-f),t/2+f)
        side=np.select([top,sl,back],[3,2,1],0)[:,None]; mx=np.where(side==3,(x-.5)*.8,np.where(side==2,(x-.5)*.52,np.where(side==1,bk,f))); h=np.where(side==3,(y-.87)/.125*.36,np.where(side==2,(y-.67195)*.19/.19305,y)); print('charts',np.bincount(side.ravel()),'x',mx.min(),mx.max(),'h',h.min(),h.max())
        H=np.stack([mx+.5,(side+np.clip(h/.75,.002,.998))/4],-1)
    k=(We*np.isin(J,ARM)).sum(1); P[:,0]-=np.sign(P[:,0])*.020*k
    key=np.round(P/1e-5).astype(np.int64); _,g=np.unique(key,axis=0,return_inverse=True); g=g.ravel(); fn=np.cross(P[tri[:,1]]-P[tri[:,0]],P[tri[:,2]]-P[tri[:,0]]); N=np.zeros((g.max()+1,3))
    for q in range(3): np.add.at(N,g[tri[:,q]],fn)
    N=(N/np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-12))[g]
    key=np.concatenate([tri.reshape(-1,1),np.round(H.reshape(-1,2)*65535)],1).astype(np.int64); q,ix=np.unique(key,axis=0,return_inverse=True); v=q[:,0]; U=q[:,1:]/65535
    new.append(dict(n=name,part=pt,P=P[v],N=N[v],U=U,J=J[v],W=We[v],I=ix.ravel().astype('<u4'),t=want))
json.dump([dict(n=m['n'],v=len(m['P']),i=len(m['I']),t=[m['t']]) for m in new],open('mi.json','w'))
with open('mi.bin','wb') as f:
    for m in new: f.write(np.concatenate([m['P'],m['N'],m['U']*.6],1).astype('<f4').tobytes()+m['I'].tobytes())
subprocess.run(['node','dec.mjs'],cwd='node',check=True); info=json.load(open('mo.json')); D=np.frombuffer(open('mo.bin','rb').read(),'<u4')
keep=~np.isin(part[X[:,0]],(0,1,8)); used=np.unique(X[keep]); mp=np.full(nv,-1); mp[used]=np.arange(len(used)); VV=[W[used]]; XX=[mp[X[keep]]]; cnt=len(used); o=0
for m,l in zip(new,info):
    q,ix=np.unique(D[o:o+l[0]],return_inverse=True); o+=l[0]; old=np.where(part==m['part'])[0]; dd,ii=cKDTree(OP[old]).query(m['P'][q],k=4); w=1/(dd+.003); w/=w.sum(1,keepdims=True); ao=(W[old][:,28:30][ii]*w[...,None]).sum(1)
    r=np.zeros((len(q),32),np.uint8); r[:,:12]=m['P'][q].astype('<f4').view(np.uint8).reshape(-1,12); r[:,12:15]=np.round(m['N'][q]*127).astype('i1').view(np.uint8); r[:,15]=m['part']; r[:,16:20]=np.round(m['U'][q]*65535).astype('<u2').view(np.uint8).reshape(-1,4); r[:,20:24]=m['J'][q]; w4=np.round(m['W'][q]*255).astype(int); w4[:,0]+=255-w4.sum(1); r[:,24:28]=w4; r[:,28:30]=np.round(ao)
    VV.append(r); XX.append(ix.reshape(-1,3)+cnt); cnt+=len(q)
NV=np.concatenate(VV); NX=np.concatenate(XX); NX=NX[np.argsort(NV[NX[:,0],15],kind='stable')]; assert cnt<65536; I=NX.astype('<u2').tobytes(); I+=b'\0\0' if NX.size%2 else b''
open(G+'assets/player.bin','wb').write(raw[:i0]+struct.pack('<II',cnt,NX.size)+NV.tobytes()+I+raw[i1:]); print(cnt,'corners',len(NX),'triangles, was',nv,len(X))
# The letters: how far inside each is, so an outline of any width can be drawn sharp at any size. 200 to the em, 256 to a cell.
K=3; f=ImageFont.truetype(FONT,200*K); im=np.zeros((1280,2048),np.uint8); adv=[]; cap=f.getbbox('0'); cy=(cap[1]+cap[3])/2
for n,ch in enumerate('0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-.\''):
    a=Image.new('L',(256*K,256*K)); ImageDraw.Draw(a).text((28*K,128*K-cy),ch,font=f,fill=255); q=np.asarray(a)>127; d=(edt(q)-edt(~q))/(200*K); d=d.reshape(256,K,256,K).mean((1,3)); im[n//8*256:n//8*256+256,n%8*256:n%8*256+256]=np.clip(d/.16+.5,0,1)*255; adv.append(round(f.getlength(ch)/200/K,4))
Image.fromarray(im).save(G+'assets/letters.png',optimize=True); print('float[39]('+','.join('%.4f'%a for a in adv)+')','cap',(cap[3]-cap[1])/200/K)
# The soft creases, light and dark: front in the left half, back in the right, .7 m wide and .67 m high each.
N=1024; q=np.zeros((N,N),np.float32); y,x=np.indices((N,N)); zz=1.72-(y+.5)/N*.67; hx=(((x+.5)/N*2)%1-.5)*.7
for s_ in(1,-1):
    for cx,cz,ang,ln,wd in((.150,1.455,36,.055,.007),(.150,1.420,18,.060,.006),(.155,1.385,-2,.055,.006),(.120,1.155,-14,.065,.007),(.090,1.180,9,.060,.006),(.140,1.200,24,.050,.006),(.050,1.145,-6,.060,.006),(.02,1.215,4,.05,.006)):
        an=np.radians(ang*s_); dx=hx-s_*cx; dz=zz-cz; u=dx*np.cos(an)+dz*np.sin(an); v=-dx*np.sin(an)+dz*np.cos(an)+.010*np.sin(u*34+ang); q+=.26*np.exp(-(u/ln)**2)*(np.exp(-((v-wd*.6)/wd)**2)-1.1*np.exp(-((v+wd*.6)/wd)**2))
Image.fromarray(np.clip((1+q)*127.5,0,255).astype(np.uint8)).save(G+'assets/creases.jpg',quality=88)
