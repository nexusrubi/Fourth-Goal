# The head: MakeHuman base mesh (CC0), fitted to the player, and its skin picture.
# python3 tools/head.py MAKEHUMAN_DATA/ OLD_PLAYER.BIN WORK_FOLDER/   needs node with meshoptimizer beside WORK_FOLDER
import numpy as np, struct
import sys
D=sys.argv[1]
def obj():
    V=[];T=[];F=[];g=''
    for l in open(D+'3dobjs/base.obj'):
        s=l.split()
        if not s: continue
        if s[0]=='v': V.append([float(x) for x in s[1:4]])
        elif s[0]=='vt': T.append([float(x) for x in s[1:3]])
        elif s[0]=='g': g=s[1]
        elif s[0]=='f': F.append((g,[tuple(int(y) for y in x.split('/')[:2]) for x in s[1:]]))
    return np.array(V),np.array(T),F
def tgt(V,name,k):
    for l in open(D+'targets/'+name+'.target'):
        s=l.split()
        if len(s)==4 and s[0][0]!='#': V[int(s[0])]+=k*np.array([float(x) for x in s[1:]])
from PIL import Image
def shape():
    V,T,F=obj(); eye=[np.unique([v[0]-1 for g,f in F if g=='joint-%s-eye'%s for v in f]) for s in 'lr']
    base=V.copy()
    for n,k in [('macrodetails/universal-male-young-averagemuscle-averageweight',.5),('macrodetails/universal-male-young-maxmuscle-averageweight',.5),('macrodetails/african-male-young',.55),('macrodetails/caucasian-male-young',.45),('head/head-square',.35),('chin/chin-width-incr',.3),('nose/nose-scale-horiz-decr',.12),('mouth/mouth-lowerlip-volume-decr',.35),('mouth/mouth-upperlip-volume-decr',.15)]+[('eyes/%s-eye-height%d-incr'%(a,b),.38) for a in 'lr' for b in (1,2,3)]:
        try: tgt(V,n,k)
        except FileNotFoundError as e: print(e)
    lip=[]
    for n in ('mouth/mouth-upperlip-volume-incr','mouth/mouth-lowerlip-volume-incr'):
        X=np.zeros_like(V); tgt(X,n,1); lip.append(np.linalg.norm(X,axis=1))
    P=np.stack([V[:,0],-V[:,2],V[:,1]],1)*.1
    b=[[(v[0]-1,v[1]-1) for v in f] for g,f in F if g=='body']; top=max(P[v[0],2] for f in b for v in f); P[:,2]+=1.9245-top
    b=[f for f in b if min(P[v[0],2] for v in f)>1.555 and max(abs(P[v[0],0]) for v in f)<.17]
    return P,T,b,[P[e].mean(0) for e in eye],lip,F
def tris(b): return np.array([(f[0],f[i],f[i+1]) for f in b for i in range(1,len(f)-1)])
def render(P,ix,yaw,col,N,w=700,c=(0,-.05,1.76),s=2300,nrm=None):
    ca,sa=np.cos(yaw),np.sin(yaw); R=np.array([[ca,sa,0],[-sa,ca,0],[0,0,1]]); Q=(P-c)@R.T; n=N@R.T
    x=w/2+Q[:,0]*s; y=w/2-Q[:,2]*s; z=Q[:,1]; im=np.zeros((w,w,3))+.35; zb=np.full((w,w),9.)
    L=np.array([-.45,-.75,.5]); L/=np.linalg.norm(L)
    for t in ix:
        X,Y=x[t],y[t]; d=(X[1]-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(Y[1]-Y[0])
        if d>=0: continue
        x0,x1,y0,y1=int(max(X.min(),0)),int(min(X.max()+2,w)),int(max(Y.min(),0)),int(min(Y.max()+2,w))
        if x0>=x1 or y0>=y1: continue
        gx,gy=np.meshgrid(np.arange(x0,x1),np.arange(y0,y1)); a=((X[1]-gx)*(Y[2]-gy)-(X[2]-gx)*(Y[1]-gy))/d; b_=((X[2]-gx)*(Y[0]-gy)-(X[0]-gx)*(Y[2]-gy))/d; e=1-a-b_
        m=(a>=0)&(b_>=0)&(e>=0); zz=a*z[t[0]]+b_*z[t[1]]+e*z[t[2]]; m&=zz<zb[y0:y1,x0:x1]
        if not m.any(): continue
        nn=a[...,None]*n[t[0]]+b_[...,None]*n[t[1]]+e[...,None]*n[t[2]]; nn/=np.linalg.norm(nn,axis=-1,keepdims=True)+1e-9; l=.25+.85*np.clip(nn@L,0,1)
        cc=a[...,None]*col[t[0]]+b_[...,None]*col[t[1]]+e[...,None]*col[t[2]]; im[y0:y1,x0:x1][m]=(cc*l[...,None])[m]; zb[y0:y1,x0:x1][m]=zz[m]
    return im
def normals(P,ix):
    N=np.zeros_like(P); f=np.cross(P[ix[:,1]]-P[ix[:,0]],P[ix[:,2]]-P[ix[:,0]])
    for k in range(3): np.add.at(N,ix[:,k],f)
    return N/(np.linalg.norm(N,axis=1,keepdims=True)+1e-12)
# Puts the MakeHuman (CC0) head on the player: python3 tools/head.py
import struct,json,subprocess
import trimesh
from scipy.spatial import cKDTree
from scipy.ndimage import gaussian_filter
G='./'; H=sys.argv[3]
rr=np.random.default_rng(5); ss=lambda a,b,x:(lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1))
raw=open(sys.argv[2],'rb').read(); i=8
for k in range(struct.unpack_from('<I',raw,4)[0]): i+=1+raw[i]+28
i0=i; v,x=struct.unpack_from('<II',raw,i); W=np.frombuffer(raw[i+8:i+8+v*32],np.uint8).reshape(v,32).copy(); X=np.frombuffer(raw[i+8+v*32:i+8+v*32+x*2],'<u2').astype(int).reshape(-1,3); i1=i+8+v*32+(x+x%2)*2
OP=W[:,:12].copy().view('<f4'); old=W[:,15]==7; keep=~old[X[:,0]]
P,T,b,eye,lip,FF=shape()
b=[f for f in b if not np.mean([T[q[1],1] for q in f])<.15 and not np.mean([T[q[1],0] for q in f])<.2]
t=tris(b)[:,:,0]
# the neck goes where the old one went, so collars still fit
OT=trimesh.Trimesh(OP,X[old[X[:,0]]],process=False); used=np.unique(t)
q,_,_=trimesh.proximity.closest_point(OT,P[used]); k=(1-ss(1.655,1.705,P[used][:,2]-.10*np.clip(P[used][:,1]+.02,0,.1)*2))[:,None]; P[used]=P[used]*(1-k)+q*k
t=t[(P[t][:,:,2].max(1)>1.53)]
n=normals(P,t); eyeP=[]; 
R=[np.array([[v[0]-1 for v in f] for g,f in FF if g=='helper-%s-eye'%s]) for s in 'lr']
used=np.unique(t); m=np.full(len(P),-1); m[used]=np.arange(len(used)); HP=P[used]; HN=n[used]; HT=m[t]; L=np.maximum(lip[0]/lip[0].max(),lip[1]/lip[1].max())[used]
ec=[P[np.unique(r)].mean(0) for r in R]; er=np.mean([np.linalg.norm(P[np.unique(r)]-c,axis=1).max() for r,c in zip(R,ec)]); print('eye',ec,er)
json.dump(dict(c=[list(map(float,c)) for c in ec],r=float(er)),open(H+'eye.json','w'))
# fewer triangles where nobody looks
imp=np.where((HP[:,1]<-.075)&(HP[:,2]>1.69),1.,.25)
np.save(H+'s.npy',np.concatenate([HP,HN,(L*.3)[:,None],(imp*.0)[:,None]],1).astype('<f4')); open(H+'s.bin','wb').write(np.concatenate([HP,HN,(L*.3)[:,None],(imp*0)[:,None]],1).astype('<f4').tobytes()+HT.astype('<u4').tobytes())
open(H+'../node/hd.mjs','w').write('''
import fs from 'fs'; import {MeshoptSimplifier as S} from 'meshoptimizer'; await S.ready; const [n,m,k]=process.argv.slice(3).map(Number); const b=fs.readFileSync(process.argv[2]); const ab=b.buffer.slice(b.byteOffset,b.byteOffset+b.length);
const v=new Float32Array(ab,0,n*8), ix=new Uint32Array(ab,n*32,m); const pos=new Float32Array(n*3),at=new Float32Array(n*4); const lock=new Uint8Array(n); for(let i=0;i<n;i++){pos.set(v.subarray(i*8,i*8+3),i*3);at.set(v.subarray(i*8+3,i*8+7),i*4);} 
const r=S.simplifyWithAttributes(ix,pos,3,at,4,[.12,.12,.12,.2],null,k*3,0.05,[])[0]; fs.writeFileSync(process.argv[2]+'.out',Buffer.from(r.buffer,r.byteOffset,r.byteLength)); console.log(r.length/3)''')
print(len(HP),len(HT)); subprocess.run(['node','hd.mjs',H+'s.bin',str(len(HP)),str(HT.size),'4600'],cwd=H+'../node',check=True)
S=np.frombuffer(open(H+'s.bin.out','rb').read(),'<u4').astype(int).reshape(-1,3)
# eyes: the front of each ball
E_P=[];E_T=[];c0=0
for c in ec:
    a=np.linspace(0,1.25,9); r=[(0,0)]+[(x,y) for x in a[1:] for y in np.arange(16)/16*2*np.pi]; p=np.array([[np.sin(x)*np.cos(y),-np.cos(x),np.sin(x)*np.sin(y)] for x,y in r]); f=[(0,1+j,1+(j+1)%16) for j in range(16)]
    for q in range(7):
        for j in range(16): A,B=1+q*16+j,1+q*16+(j+1)%16; f+=[(A,A+16,B+16),(A,B+16,B)]
    f=np.array(f); nn=np.cross(p[f[:,1]]-p[f[:,0]],p[f[:,2]]-p[f[:,0]]); 
    if (nn*p[f].mean(1)).sum()<0: f=f[:,::-1]
    E_P.append((c,p)); E_T.append(f+c0); c0+=len(p)
def g(a): t=np.abs(a)/np.pi; return 1.75*t-.75*t**2
def uv(p): return np.stack([g(np.arctan2(p[:,0],-(p[:,1]+.045)))*.96+.02,np.clip((p[:,2]-1.62)/.315,0,.96)+.02],1)
u=np.unique(S); mm=np.full(len(HP),-1); mm[u]=np.arange(len(u)); NP=HP[u]; NN=HN[u]
AP=np.concatenate([NP]+[c+p*er for c,p in E_P]); AN=np.concatenate([NN]+[p for c,p in E_P]); AT=np.concatenate([mm[S]]+[e+len(NP) for e in E_T]); UV=uv(AP); UV[len(NP):]=1
# weights and helmet shade from the head he had
o=np.where(old)[0]; kd=cKDTree(OP[o]); dd,ii=kd.query(AP,k=10); w=1/(dd+.004)**2; w/=w.sum(1,keepdims=True)
jw=np.zeros((len(AP),64)); 
for a in range(10):
    for c in range(4): np.add.at(jw,(np.arange(len(AP)),W[o[ii[:,a]],20+c]),w[:,a]*W[o[ii[:,a]],24+c])
j=np.argsort(-jw,1)[:,:4]; w4=np.take_along_axis(jw,j,1); w4/=w4.sum(1,keepdims=True); w4=np.round(w4*255).astype(int); w4[:,0]+=255-w4.sum(1)
ot=np.clip((W[o][:,28:30][ii]*w[...,None]).sum(1)/255,0,1)
HM=trimesh.Trimesh(HP,HT,process=False); rm=trimesh.ray.ray_triangle.RayMeshIntersector(HM); d=rr.normal(size=(len(AP),40,3)); d/=np.linalg.norm(d,axis=2,keepdims=True); d+=AN[:,None]*1.02; d/=np.linalg.norm(d,axis=2,keepdims=True)
org=(AP+AN*.0009)[:,None].repeat(40,1).reshape(-1,3); loc,ir,_=rm.intersects_location(org,d.reshape(-1,3),multiple_hits=False); f=np.zeros(len(org)); f[ir]=np.exp(-np.linalg.norm(loc-org[ir],axis=1)/.035); so=1-f.reshape(-1,40).mean(1)
big=np.clip(ot/np.maximum(np.quantile(ot[:,1:],.6),.3),0,1); ao=np.stack([np.minimum(ot[:,0],1)*.35+.65*ot[:,0]*so,so],1); ao[:,1]=np.where(AP[:,2]<1.62,np.minimum(so,ot[:,1]),so); ao=np.clip(ao,.12,1)
rec=np.zeros((len(AP),32),np.uint8); rec[:,:12]=AP.astype('<f4').view(np.uint8).reshape(-1,12); rec[:,12:15]=np.round(AN*127).astype('i1').view(np.uint8); rec[:,15]=7; rec[:,16:20]=np.round(np.clip(UV,0,1)*65535).astype('<u2').view(np.uint8).reshape(-1,4); rec[:,20:24]=j; rec[:,24:28]=w4; rec[:,28:30]=np.round(ao*255)
kv=np.unique(X[keep]); mp=np.full(v,-1); mp[kv]=np.arange(len(kv)); 
first=np.where(~keep)[0][0]; KX=mp[X[keep]]; at=(keep[:first]).sum(); NX=np.concatenate([KX[:at],AT+len(kv),KX[at:]]); NV=np.concatenate([W[kv],rec]); print('verts',len(NV),'head',len(AP),'tris',len(AT)); assert len(NV)<65536
I=NX.astype('<u2').tobytes(); I+=b'\0\0' if NX.size%2 else b''
open(G+'assets/player.bin','wb').write(raw[:i0]+struct.pack('<II',len(NV),NX.size)+NV.tobytes()+I+raw[i1:])
np.savez(H+'h.npz',P=HP,N=HN,T=HT,L=L,so=0)
# Skin: red is tone, green is hair (brows, lashes, beard), blue is lips.
import trimesh,json
from PIL import ImageDraw,ImageFilter
from scipy.ndimage import gaussian_filter as gf, map_coordinates
H=sys.argv[3]; h=np.load(H+'h.npz'); M=trimesh.Trimesh(h['P'],h['T'],process=False); E=json.load(open(H+'eye.json')); ex,ey,ez=np.abs(E['c'][0]); ez=E['c'][0][2]; er=E['r']
rr=np.random.default_rng(3); ss=lambda a,b,x:(lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1)); bump=lambda x,c,w: np.exp(-((x-c)/w)**2)
N=1024; q=256; uu=(np.arange(q)+.5)/q; vv=1-(np.arange(q)+.5)/q
def inv(u): u=np.clip((u-.02)/.96,0,1); return (1.75-np.sqrt(np.maximum(1.75**2-3*u,0)))/1.5*np.pi
TH,Z=np.meshgrid(inv(uu),1.62+(vv-.02)*.315); D=np.stack([np.sin(TH),-np.cos(TH),0*TH],-1); O=np.stack([0*TH,0*TH-.045,Z],-1)
loc,ir,it=M.ray.intersects_location(O.reshape(-1,3),D.reshape(-1,3),multiple_hits=True); r=np.linalg.norm(loc[:,:2]-[0,-.045],axis=1); od=np.argsort(r); pos=np.zeros((q*q,3)); lp=np.zeros(q*q); r3=trimesh.triangles.points_to_barycentric(M.triangles[it],loc); LL=(h['L'][h['T'][it]]*r3).sum(1); hit=np.zeros(q*q)
for k in od: pos[ir[k]]=loc[k]; lp[ir[k]]=LL[k]; hit[ir[k]]=1
print('hit',hit.mean()); up=lambda a: map_coordinates(a.reshape(q,q),np.meshgrid((np.arange(N)+.5)/N*q-.5,(np.arange(N)+.5)/N*q-.5,indexing='ij'),order=1,mode='nearest')
X,Y,ZZ=[up(pos[:,k]) for k in range(3)]; X=np.abs(X); L=up(lp); th=inv((np.arange(N)+.5)/N)[None].repeat(N,0); Z=(1.62+((1-(np.arange(N)+.5)/N)-.02)*.315)[:,None].repeat(N,1)
def nz(s): a=gf(rr.normal(size=(N,N)),s); return a/a.std()
# landmarks from the sculpt
mid=h['P'][np.abs(h['P'][:,0])<.004]; nose=mid[np.argmin(np.where((mid[:,2]>1.75)&(mid[:,2]<ez),mid[:,1],9))]; li=h['P'][h['L']>.5]; lz=(li[:,2].min()+li[:,2].max())/2; lw=np.abs(li[:,0]).max(); chin=1.706; print('nose',nose,'lips',lz,lw,li[:,2].min(),li[:,2].max(),'chin',chin,'eye',ex,ez,er)
t=np.ones((N,N)); 
t*=1+.022*nz(26)+.016*nz(7)+.020*nz(1.6)                       # blotches and pores
t*=1-.13*bump(Z,ez+.010,.010)*bump(X,ex,.019)                      # lid crease
t*=1-.17*bump(Z,ez-.013,.006)*bump(X,ex-.004,.017)                 # under the eye
t*=1-.10*bump(X,.013,.007)*bump(Z,ez+.004,.013)                    # beside the bridge
t*=1+.09*bump(X,0,.006)*ss(nose[2]-.004,ez,Z)*ss(ez+.03,ez,Z)          # bridge of the nose
t*=1+.07*bump(X,.040,.016)*bump(Z,ez-.027,.012)                    # cheekbones
t*=1+.05*bump(X,0,.035)*bump(Z,ez+.055,.02)
fold=nose[2]-.002-(X-.019)*1.55; t*=1-.10*bump(Z,fold,.0035)*ss(.016,.021,X)*ss(.036,.028,X)   # smile lines
for k,zf in enumerate((ez+.046,ez+.057,ez+.068)): t*=1-.035*bump(Z,zf+.003*np.cos(X*60+k),.0012)*ss(.042,.02,X)
t*=1-.12*bump(X,0,.005)*bump(Z,(lz+nose[2])/2-.003,.006)*.6           # under the nose
t*=1-.10*bump(Z,lz-.0155,.004)*bump(X,0,.018)                      # under the lip
lips=ss(.30,.62,L)*(1-.0); t*=1-.05*lips*(nz(1.2)*.5+.5*np.sin(X*2600)); t*=1-.55*bump(Z,lz+.0008*0+.0,.0011)*ss(lw*1.02,lw*.8,X)*0
# hair, one stroke at a time
S=2; hi=Image.new('L',(N*S,N*S)); dr=ImageDraw.Draw(hi)
ux=lambda x,y: (1.75*(np.abs(np.arctan2(x,-(y+.045)))/np.pi)-.75*(np.abs(np.arctan2(x,-(y+.045)))/np.pi)**2)*.96+.02
def surf(x,z): j=int(np.clip((1-((z-1.62)/.315+.02))*N,0,N-1)); i=np.argmin(np.abs(X[j,:620]-x)); return i,j
def stroke(x,z,dx,dz,w,c):
    i,j=surf(x,z); i2,j2=surf(x+dx,z+dz); dr.line([(i*S,j*S),((i+i2)/2*S+rr.normal(),(j+j2)/2*S-1),(i2*S,j2*S)],fill=int(c),width=w)
def brow(s): x=.0125+s*.041; z=ez+.0150+.0052*np.sin(min(s*1.2,1)*np.pi*.55)-.0060*max(s-.68,0)/.32; return x,z
for k in range(900):
    s=rr.uniform(0,1)**.92; x,z=brow(s); th_=.0036*(1-.62*max(s-.45,0)/.55)*min(1,.55+s*2); o=rr.uniform(-1,1); a=np.interp(s,[0,.15,.5,1],[1.25,.75,.25,-.35])+rr.normal()*.13-o*.22; l=rr.uniform(.0035,.0065)*(1-.25*s); stroke(x,z+o*th_,np.cos(a)*l,np.sin(a)*l,rr.choice([1,2,2]),rr.uniform(190,255))
B=np.asarray(hi.filter(ImageFilter.GaussianBlur(.9)).resize((N,N),Image.LANCZOS)).astype(float)/255; soft=gf(B,5)*.55; B=np.clip(B*.95+soft,0,1)
# lashes and lid line
be=np.zeros((N,N)); 
jaw=ss(ez-.052,ez-.066,Z+0*X)*ss(-.020,-.045,Y)                          # beard: jaw, chin, lip, sideburns
line=lz+.004+np.clip(X-.020,0,1)*.62; cheek=ss(line+.006,line-.004,Z)*ss(-.028,-.048,Y)
side=ss(-.022,-.030,Y)*ss(-.058,-.050,Y)*ss(ez+.012,ez-.004,Z)*ss(.055,.062,X); mus=ss(-.08,-.1,Y)*ss(.030,.024,X)*ss(nose[2]-.008,nose[2]-.013,Z)*(Z>lz-.03); neck=ss(chin-.022,chin-.002,Z)
be=np.clip(np.maximum(np.maximum(cheek,side*.9),mus),0,1)*neck*(1-ss(.1,.35,L)); be*=1-.75*bump(X,.0,.022)*0; be*=1-.6*bump(X,.013,.006)*bump(Z,lz-.016,.005)
grain=np.clip(.62+.30*nz(.75)+.12*nz(2.),0,1); be=gf(be,3)*grain
# green: brows upstairs, beard downstairs
low=ss(ez-.018,ez-.022,Z+0*X)*1.; gside=(Y>-.066)&(Z<ez+.02); gr=np.where((Z<ez-.02)|gside,be,B)
img=np.stack([np.clip(t*.5,0,1),np.clip(gr,0,1),np.clip(lips,0,1)],-1); Image.fromarray((img*255).round().astype('u1')).save('./assets/head.jpg',quality=93,subsampling=0)
json.dump(dict(ex=float(ex),ey=float(-abs(ey)),ez=float(ez),er=float(er)),open(H+'mark.json','w'))
