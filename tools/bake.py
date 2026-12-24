import pickle,struct,json,gzip,subprocess,base64,sys
import numpy as np
s=pickle.load(open('y2.pkl','rb'))
O={o['id']:o for o in s['objects']}
bones=[o for o in s['objects'] if o.get('bone')]
bi={o['id']:i for i,o in enumerate(bones)}
par=[bi.get(o.get('attach'),-1) for o in bones]
PART={'Jersey':0,'Collar':1,'Pants':2,'Socks':3,'Gloves':4,'Arms':5,'Elbow Band':6,'Head':7,'Sleeve Cuff L':8,'Sleeve Cuff R':8,'Glove Strap L':9,'Glove Strap R':9,'Belt':10,'Belt Buckle':11,
'Cleat L':12,'Cleat R':12,'Cleat Midsole L':13,'Cleat Midsole R':13,'Cleat Plate L':14,'Cleat Plate R':14,'Cleat Studs L':14,'Cleat Studs R':14,'Helmet':15,'Facemask':16,'Facemask Top':16,'Helmet Parts':17,'Helmet Padding':17,'Helmet Clips':18}
# target triangles near / far / tiny
T={'Jersey':(9000,2200,500),'Collar':(700,160,0),'Pants':(5200,1500,400),'Socks':(1400,420,150),'Gloves':(3600,700,160),'Arms':(1700,500,160),'Elbow Band':(400,90,0),'Head':(3600,500,80),'Sleeve Cuff L':(224,60,0),'Sleeve Cuff R':(224,60,0),'Glove Strap L':(200,40,0),'Glove Strap R':(200,40,0),'Belt':(560,140,0),'Belt Buckle':(12,0,0),
'Cleat L':(2600,420,90),'Cleat R':(2600,420,90),'Cleat Midsole L':(900,150,0),'Cleat Midsole R':(900,150,0),'Cleat Plate L':(700,60,0),'Cleat Plate R':(700,60,0),'Cleat Studs L':(500,0,0),'Cleat Studs R':(500,0,0),'Helmet':(3400,900,260),'Facemask':(1654,900,160),'Facemask Top':(200,90,0),'Helmet Parts':(500,100,0),'Helmet Padding':(700,120,0),'Helmet Clips':(500,0,0)}
meshes=[]
for o in s['objects']:
    if o['name'] not in PART: continue
    m=o['mesh']; P=np.array(m['pos'],float)+np.array(o['pos'])
    n=len(P)
    if o.get('skin'):
        w=o['skin'].get('worn'); sb=[bi[b['id']] for b in o['skin']['bones']]
        if w and len(w)==n: J=np.array([[sb[k] for k in x[0]] for x in w]); W=np.array([x[1] for x in w],float)
        else: J=np.tile([bi[next(i for i in bi if O[i]['name']=='pelvis')],0,0,0],(n,1)); W=np.tile([1,0,0,0],(n,1)).astype(float)
    else: J=np.tile([bi[o['attach']],0,0,0],(n,1)); W=np.tile([1,0,0,0],(n,1)).astype(float)
    tri=[];uv=[]
    for f in m['faces']:
        v=f['v']; u=f.get('uv') or [[0,0]]*len(v)
        if len(u)!=len(v): u=[[0,0]]*len(v)
        for k in range(1,len(v)-1): tri.append((v[0],v[k],v[k+1])); uv.append((u[0],u[k],u[k+1]))
    tri=np.array(tri); uv=np.array(uv,float)
    # smooth normals, welded by place
    key=np.round(P/1e-5).astype(np.int64); _,g=np.unique(key,axis=0,return_inverse=True); g=g.ravel()
    fn=np.cross(P[tri[:,1]]-P[tri[:,0]],P[tri[:,2]]-P[tri[:,0]])
    N=np.zeros((g.max()+1,3))
    for k in range(3): np.add.at(N,g[tri[:,k]],fn)
    N/=np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-12); N=N[g]
    head=o['name']=='Head'
    if head:
        c=np.concatenate([tri.reshape(-1,1),np.round(uv.reshape(-1,2)*4096)],1); q,idx=np.unique(c,axis=0,return_inverse=True); idx=idx.ravel(); v=q[:,0].astype(int); U=q[:,1:]/4096
    else:
        q,idx=np.unique(tri.reshape(-1),return_inverse=True); v=q; U=np.zeros((len(v),2))
    meshes.append(dict(name=o['name'],part=PART[o['name']],P=P[v],N=N[v],U=U,J=J[v],W=W[v],I=idx.reshape(-1).astype(np.uint32),t=T[o['name']]))

nb={o['name']:i for i,o in enumerate(bones)}

# --- The jersey: a fitted body, and short sleeves that hang over hard shoulder cups. The cups are one stiff piece each and
# ride on the spare "breast" bones, which the game turns with the whole shoulder, so they never bend with the arm.
IN=.020
ARM=[i for i,o in enumerate(bones) if o['name'].split()[0].rstrip('0123456789') in('upperarm','lowerarm','hand','thumb','index','middle','ring','pinky')]
for i in ARM: x=bones[i]['pos']; bones[i]['pos']=[x[0]-IN*(1 if x[0]>0 else -1),x[1],x[2]]
for m in meshes:
    k=(m['W']*np.isin(m['J'],ARM)).sum(1)/np.maximum(m['W'].sum(1),1e-9); m['P']=m['P'].copy(); m['P'][:,0]-=np.sign(m['P'][:,0])*IN*k
def ss(a,b,x): t=np.clip((x-a)/(b-a),0,1); return t*t*(3-2*t)
S0=np.array([.18,.02,1.58]); BETA=.62
def droop(P,k):
    s_=np.sign(P[:,0]); x=np.abs(P[:,0])-S0[0]; z=P[:,2]-S0[2]; b=BETA*k; Q=P.copy(); Q[:,0]=s_*(S0[0]+x*np.cos(b)+z*np.sin(b)); Q[:,2]=S0[2]-x*np.sin(b)+z*np.cos(b); return Q
def smooth_n(P,I):
    key=np.round(P/2e-5).astype(np.int64); _,g=np.unique(key,axis=0,return_inverse=True); g=g.ravel(); t=I.reshape(-1,3).astype(int); fn=np.cross(P[t[:,1]]-P[t[:,0]],P[t[:,2]]-P[t[:,0]]); N=np.zeros((g.max()+1,3))
    for k in range(3): np.add.at(N,g[t[:,k]],fn)
    return (N/np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-12))[g]
for m in meshes:
    if m['part']==7:
        P=m['P']=m['P'].copy(); x=np.abs(P[:,0]); k=ss(.060,.115,x)*(1-ss(1.66,1.72,P[:,2])); P[:,2]-=.045*k; P[:,1]=.02+(P[:,1]-.02)*(1-.15*k)
for m in meshes:
    if m['part'] not in(0,1,8): continue
    P=m['P']; ax=np.abs(P[:,0]); t=(ax-.18)*.838-(P[:,2]-1.58)*.546
    k=ss(.160,.196,ax) if m['part']==0 else (np.ones(len(P)) if m['part']==8 else np.zeros(len(P)))
    m['U']=np.stack([np.clip(t,0,.3)/.3*k,np.clip(P[:,1]+.5,0,1)],1)
    Q=droop(P,k)
    if m['part']==0:
        w=np.exp(-((P[:,2]-1.225)/.085)**2)*(1-k); Q[:,0]*=1-.085*w; f=np.where(P[:,1]<0,.150,.06); Q[:,1]=-.01+(Q[:,1]+.01)*(1-f*w)
        w=np.exp(-((P[:,2]-1.46)/.10)**2)*(1-k); Q[:,1]=.0+Q[:,1]*(1-.055*w)
    # Low, close pads: the top of the shoulder slopes from the neck, and chest and back lie flatter.
    x=np.abs(Q[:,0]); sg=np.sign(Q[:,0]); up=np.maximum(Q[:,2]-1.545,0); Q[:,2]-=up*(.46*ss(.085,.19,x))
    w=ss(1.38,1.50,Q[:,2])*(1-ss(1.60,1.66,Q[:,2])); Q[:,1]=.012+(Q[:,1]-.012)*(1-.115*w)
    x=np.abs(Q[:,0]); o=np.maximum(x-.150,0); Q[:,0]=sg*(x-o*.17)
    if m['part']!=1: Q[:,1]=.018+(Q[:,1]-.018)*(1-.10*k)
    m['P']=Q; N=smooth_n(Q,m['I']); m['N']=np.where(((N*m['N']).sum(1)<-.2)[:,None],-N,N)
    J=m['J'];W=m['W']; hard=[nb[n] for n in nb if n.split()[0] in('clavicle','upperarm','lowerarm','neck','head')]
    J[np.isin(J,hard)]=nb['spine03']
    kp=ss(.150,.184,ax) if m['part']==0 else k; nJ=np.zeros_like(J);nW=np.zeros_like(W)
    for i in range(len(P)):
        d={}
        for a,b in zip(J[i],W[i]):
            if b>0: d[a]=d.get(a,0)+b*(1-kp[i])
        if kp[i]>0: a=nb['breast L' if P[i,0]>0 else 'breast R']; d[a]=d.get(a,0)+kp[i]*W[i].sum()
        for j,(a,b) in enumerate(sorted(d.items(),key=lambda x:-x[1])[:4]): nJ[i,j]=a;nW[i,j]=b
    m['J']=nJ;m['W']=nW
def extra(name,part,P,I,bw,t):
    P=np.array(P,float); I=np.array(I); fn=np.cross(P[I[:,1]]-P[I[:,0]],P[I[:,2]]-P[I[:,0]]); N=np.zeros_like(P)
    for k in range(3): np.add.at(N,I[:,k],fn)
    N/=np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-12)
    J=np.zeros((len(P),4),int);W=np.zeros((len(P),4))
    for i,l in enumerate(bw):
        for k,(b,w) in enumerate(l): J[i,k]=nb[b];W[i,k]=w
    U=np.zeros((len(P),2)); U[:,0]=(P[:,0]-P[:,0].min())/max(np.ptp(P[:,0]),1e-6); U[:,1]=(P[:,2]-P[:,2].min())/max(np.ptp(P[:,2]),1e-6)
    meshes.append(dict(name=name,part=part,P=P,N=N,U=U,J=J,W=W,I=I.reshape(-1).astype(np.uint32),t=t))
def grid(f,nu,nv):
    P=[f(u/nu,v/nv) for v in range(nv+1) for u in range(nu+1)]; I=[]
    for v in range(nv):
        for u in range(nu): a=v*(nu+1)+u; I+=[(a,a+1,a+nu+2),(a,a+nu+2,a+nu+1)]
    return P,I
from math import sin,cos,pi
def vis(u,v):
    a=(u-.5)*2*1.32; z=1.758+.088*v; k=1-.10*(1-v); return ((.113*k)*sin(a),-.072-(.133*k)*cos(a),z-.012*(1-v)*abs(sin(a)))
P,I=grid(vis,20,4); extra('visor',19,P,I,[[('head',1)]]*len(P),(400,80,0))
def tube(c,r,n):
    P=[];I=[]
    for i,(q,k) in enumerate(zip(c,r)):
        d=np.array(c[min(i+1,len(c)-1)])-np.array(c[max(i-1,0)]); d=d/np.linalg.norm(d); a=np.cross(d,[0,1,.2]); a/=np.linalg.norm(a); b=np.cross(d,a)
        for j in range(n): t=2*pi*j/n; P.append(tuple(np.array(q)+k*(a*cos(t)+b*sin(t))))
    for i in range(len(c)-1):
        for j in range(n): x=i*n+j;y=i*n+(j+1)%n; I+=[(x,y,y+n),(x,y+n,x+n)]
    return P,I
def mou(u,v):
    a=v*pi; t=u*2*pi; return (.031*sin(a)*cos(t),-.179-.010*cos(a)*-1-.006*(1-abs(cos(t))*sin(a)),1.742+.019*sin(a)*sin(t))
P,I=grid(mou,18,8); extra('mouth',20,P,I,[[('head',1)]]*len(P),(290,60,0))
P,I=tube([(0,-.186,1.742),(0,-.203,1.738),(.004,-.214,1.722),(.006,-.214,1.700),(.002,-.205,1.688)],[.008,.007,.006,.006,.010],8); extra('mouth',20,P,I,[[('head',1)]]*len(P),(64,0,0))
def tow(u,v):
    z=1.085-.33*v; w=.050+.018*v; return (.085+(u-.5)*2*w,-.158-.030*v-.007*sin(u*9)*v-.012*sin(v*3),z)
P,I=grid(tow,8,8); extra('towel',21,P,I,[[('pelvis',max(0,min(1,(p[2]-.86)/.2))),('thigh L',1-max(0,min(1,(p[2]-.86)/.2)))] for p in P],(128,40,8))

M=next(m for m in meshes if m['name']=='Facemask')['P']
q=M[(abs(M[:,0]-.045)<.010)&(M[:,1]<-.19)]; B=q[q[:,2].argmin()]; print('bar',B)
def hang():
    # A strap looped round the lowest bar. The mouthguard hangs from it upside down: lip shield on top, the arch below
    # it with both ends pointing at the ground and the groove for the teeth facing out.
    x,y,z=B; P=[];I=[]
    def add(p,i):
        k=len(P); P.extend(p); I.extend([tuple(c+k for c in t) for t in i])
    add(*tube([(x+.002*cos(t),y-.0072*cos(t),z+.0035+.0095*sin(t)) for t in np.linspace(0,2*pi,13)],[.0024]*13,6))
    add(*tube([(x,y-.004,z-.005),(x+.001,y-.010,z-.013),(x+.001,y-.0125,z-.022),(x+.001,y-.0125,z-.031)],[.0032,.0027,.0027,.0036],8))
    c=np.array([x+.001,y-.0125,z-.046]) # middle of the lip shield
    # shield: a curved oval plate, thicker at the rim, with a slot to breathe through
    nu,nv=28,5; V=[];J=[]
    for side in(0,1):
        for v in range(nv+1):
            for u in range(nu):
                t=u/nu*2*pi; f=.30+.70*v/nv; ex=.0315*np.sign(cos(t))*abs(cos(t))**.80*f; ez=.0148*np.sign(sin(t))*abs(sin(t))**.85*f
                rim=.0011+.0012*max(0,(v/nv-.6)/.4)*(1 if v<nv else .55); bow=.009*(ex/.0315)**2
                V.append(tuple(c+np.array([ex,-.0045+bow+(-rim if side==0 else rim),ez])))
    S=(nv+1)*nu
    for side in(0,1):
        for v in range(nv):
            for u in range(nu):
                a=side*S+v*nu+u;b=side*S+v*nu+(u+1)%nu; q=[(a,b,b+nu),(a,b+nu,a+nu)]; J+=q if side==0 else [(i,k,j) for i,j,k in q]
    for v in(0,nv):
        for u in range(nu): a=v*nu+u;b=v*nu+(u+1)%nu; J+=[(a,b,b+S),(a,b+S,a+S)]
    add(V,J)
    # tray: a groove swept round the arch
    prof=[(-.0070,.000),(-.0070,-.0105),(-.0050,-.0112),(-.0038,-.0100),(-.0034,-.0032),(.0034,-.0032),(.0038,-.0100),(.0050,-.0112),(.0070,-.0105),(.0070,.000)]
    V=[];J=[];n=34;top=c+np.array([0,.0035,-.0135])
    for k in range(n+1):
        a=(k/n*2-1)*1.0; g=abs(a); 
        if g<.62: th=g/.62*pi/2; px=.0215*sin(th); pz=-.0235*(1-cos(th)); O=np.array([sin(th)/.0215,cos(th)/.0235])
        else: e=(g-.62)/.38; px=.0215+.0022*e; pz=-.0235-.0205*e; O=np.array([1,.1])
        O=O/np.linalg.norm(O); sx=1 if a>=0 else -1; w=1+.12*max(0,g-.5)
        for(o,d) in prof: V.append(tuple(top+np.array([sx*(px+O[0]*o*w),d+.004*g,pz+O[1]*o*w])))
    q=len(prof)
    for k in range(n):
        for j in range(q): a=k*q+j;b=k*q+(j+1)%q; J+=[(a,b,b+q),(a,b+q,a+q)]
    for k,f in((0,1),(n,-1)):
        for(i,j,l) in((0,1,4),(1,2,3),(1,3,4),(0,4,5),(0,5,9),(5,8,9),(5,6,8),(6,7,8)): t=(k*q+i,k*q+j,k*q+l); J.append(t if f>0 else t[::-1])
    # bite marks: little posts on the floor of the groove
    add(V,J)
    return P,I
P,I=hang(); extra('hang',23,P,I,[[('head',1)]]*len(P),(1500,330,0))
C=np.array([0,-.052,1.842]); E=np.array([.0855,.106,.087])
def line_z(y): return 1.758+(1.888-1.758)*max(0,min(1,(.02-y)/.15))
def scalp(n,rng,keep=lambda p:True):
    out=[]; k=0
    while len(out)<n and k<n*60:
        k+=1; i=k; f=(i*.618034)%1; h=1-2*((i*.754877+.3)%1)
        if h<-.35: continue
        t=f*2*pi; r=(1-h*h)**.5; d=np.array([r*cos(t),r*sin(t),h]); p=C+E*d
        if p[2]<line_z(p[1])+.004: continue
        if not keep(p): continue
        nn=d/E; out.append((p,nn/np.linalg.norm(nn)))
    return out
def back(z): return .070+max(0,min(.075,(1.70-z)*.22))
def strand(p,d,L,seg,droop,curl,rng,sweep=(0,0,0),lid=1.02):
    c=[p]; d=np.array(d,float); ph=rng.rand()*6.28; ds=L/seg; q=np.array(p,float); s2=np.array(sweep,float)
    for i in range(seg):
        d=d*(1-droop)+np.array([0,0,-1.])*droop+s2*.5; d/=np.linalg.norm(d); q=q+d*ds
        e=(q-C)/(E*lid); l=np.linalg.norm(e)
        if l<1: q=C+E*lid*e/l
        if q[2]<1.72 and q[1]<back(q[2]) and abs(q[0])<.15 and q[1]>-.03: q[1]=back(q[2])
        if q[1]<=-.03 and q[2]<1.70: q[1]=min(q[1],-.115-(1.70-q[2])*.2)
        o=np.array([cos(ph+i*curl[1]),sin(ph+i*curl[1]),.3*sin(ph*2+i*curl[1])])*curl[0]*min(1,i/2) if curl else 0
        c.append(tuple(q+o))
    return [tuple(x) for x in c]
def many(ss,rad,n,flat=1):
    P=[];I=[]
    for c in ss:
        a,b=tube(c,[rad]*(len(c)-2)+[rad*.85,rad*.25],n); k=len(P); P+=a; I+=[tuple(x+k for x in t) for t in b]
    return P,I
def hem(n,rng,wide=1.25): # just inside the back edge of the helmet
    o=[]
    for k in range(n):
        a=((k+.5)/n-.5)*2*wide; o.append((np.array([.090*sin(a),-.030+.092*cos(a),1.742+.006*rng.rand()]),np.array([sin(a)*.5,cos(a)*.6,-.6])))
    return o
def hw(P): return [[('head',max(0,min(1,(p[2]-1.60)/.10))),('spine03',1-max(0,min(1,(p[2]-1.60)/.10)))] for p in P]
def blob(c,e,n,amp,rng,cut=None):
    P=[];I=[];m=n*2
    for v in range(n+1):
        for u in range(m):
            t=u/m*2*pi; f=v/n*pi; d=np.array([sin(f)*cos(t),sin(f)*sin(t),cos(f)]); k=1+amp*(sin(d[0]*23+d[2]*17)*sin(d[1]*21+1)*sin(d[2]*25+2)+.6*(rng.rand()-.5)); p=np.array(c)+np.array(e)*d*k
            if cut: p=np.array(cut(p))
            P.append(tuple(p))
    for v in range(n):
        for u in range(m): a=v*m+u;b=v*m+(u+1)%m; I+=[(a,b,b+m),(a,b+m,a+m)]
    return P,I
def style(k,tail,full,t0,f0):
    P,I=tail; 
    if len(P): extra('tail%d'%k,40+2*k,P,I,hw(P),t0)
    P,I=full
    if len(P): extra('full%d'%k,41+2*k,P,I,hw(P),f0)
r=np.random.RandomState(4)
sw=lambda p:(p[0]*3.5,.22 if p[1]>-.12 else -.02,0)
# 1 long dreads, 2 short dreads, 3 braids, 4 afro, 5 long and straight, 6 curly mullet, 7 ponytail, 8 mohawk, 9 twists
style(1,many([strand(p,d,.17+.10*r.rand(),7,.35,(.004,1.1),r) for p,d in hem(24,r)],.0085,6),many([strand(p,n*.45+np.array([0,.25,-.55]),.19+.07*r.rand(),8,.42,(.004,1.0),r,sw(p),1.05) for p,n in scalp(120,r)],.0082,6),(1700,420,0),(7600,1400,0))
style(2,many([strand(p,d,.075+.03*r.rand(),4,.3,(.003,1.3),r) for p,d in hem(24,r)],.0075,6),many([strand(p,n,.085+.03*r.rand(),5,.24,(.004,1.2),r,(0,0,0),1.05) for p,n in scalp(170,r)],.0072,6),(1000,260,0),(7600,1300,0))
def corn(x0,L):
    c=[]
    for t in np.linspace(0,1,9):
        a=(-.42+1.02*t)*pi/1.0; y=sin(a*.9); 
        d=np.array([x0*(1-.25*t),-cos(t*pi*.88+.60),sin(t*pi*.88+.60)]); d/=np.linalg.norm(d); c.append(tuple(C+E*1.02*d))
    e=c[-1]; return c+strand(np.array(e),np.array([0,.4,-1]),L,6,.5,(.002,2.),r)[1:]
style(3,many([strand(p,d,.15+.03*r.rand(),7,.5,(.0016,2.6),r) for p,d in hem(13,r)],.0072,6),many([corn(x,.14) for x in np.linspace(-.92,.92,12)],.0078,6),(950,260,0),(2100,700,0))
style(4,blob((0,.052,1.715),(.083,.045,.050),12,.06,r),blob((0,-.028,1.880),(.138,.142,.118),26,.045,r,lambda p:(p[0],max(p[1],-.150-.0) if p[2]<1.90 else p[1],max(p[2],1.775))),(560,180,0),(2600,700,0))
style(5,many([strand(p,d,.24+.05*r.rand(),7,.6,(.0015,.7),r) for p,d in hem(34,r)],.0095,5),many([strand(p,n*.12+np.array([(1 if p[0]>0 else -1)*(.9 if p[2]>1.86 else .1),.55,-.35]),.30+.05*r.rand(),10,.40,(.0009,.6),r,(p[0]*2.5,.10,0),1.035) for p,n in scalp(330,r)],.0066,4),(2100,460,0),(8600,1500,0))
style(6,many([strand(p,d,.11+.05*r.rand(),9,.35,(.011,1.5),r) for p,d in hem(34,r)],.0062,5),many([strand(p,n,(.055 if p[1]<.0 else .14)+.03*r.rand(),8,.3,(.010,1.6),r,(0,.05,0),1.04) for p,n in scalp(170,r)],.0062,5),(2600,460,0),(9000,1400,0))
def pony(p,n):
    k=np.array([0,.070,1.885]); c=[p]; 
    for t in np.linspace(.2,1,5): q=np.array(p)*(1-t)+k*t; e=(q-C)/(E*1.035); l=np.linalg.norm(e); q=C+E*1.035*e/l if l<1 else q; c.append(tuple(q))
    return [tuple(x) for x in c]+strand(np.array(c[-1]),np.array([(r.rand()-.5)*.7,1,.35]),.20+.04*r.rand(),6,.42,(.003,.8),r)[1:]
style(7,many([strand(np.array([(r.rand()-.5)*.045,.062,1.722]),np.array([(r.rand()-.5)*.5,1,-.6]),.20+.05*r.rand(),7,.45,(.003,.8),r) for _ in range(20)],.0078,5),many([pony(p,n) for p,n in scalp(105,r)],.0078,5),(1200,300,0),(7000,1200,0))
style(8,([],[]),many([strand(p,n+np.array([0,.25,0]),.055+.012*r.rand(),4,.02,(.0015,1.),r) for p,n in scalp(120,r,lambda p:abs(p[0])<.017)],.0062,5),(0,0,0),(3400,700,0))
style(9,([],[]),many([strand(p,n,.040+.012*r.rand(),4,.05,(.004,1.8),r) for p,n in scalp(260,r,lambda p:p[2]>1.868)],.0060,5),(0,0,0),(7600,1300,0))
# How much of the sky each point sees past the rest of him.
import trimesh
from trimesh.ray.ray_pyembree import RayMeshIntersector
meshes=[m for m in meshes if m['part']!=22]
def ap(m): return droop(m['P'],ss(.17,.19,np.abs(m['P'][:,0]))) if m['part'] in(4,5,6,9) else m['P']
def rays(ms):
    V=np.concatenate([ap(m) for m in ms]); o=0; F=[]
    for m in ms: F.append(m['I'].reshape(-1,3).astype(int)+o); o+=len(m['P'])
    return RayMeshIntersector(trimesh.Trimesh(V,np.concatenate(F),process=False))
full=[m for m in meshes if m['part']<19]; bare=[m for m in full if m['part'] not in(15,16,17,18)]
rf,rb=rays(full),rays(bare); rr=np.random.RandomState(1)
def ao(m,rm,K=72,off=.0022,fall=.14):
    n=m['N']; P=ap(m)+n*off; hit=np.zeros(len(P))
    for k in range(K):
        d=rr.normal(size=(len(P),3)); d/=np.linalg.norm(d,axis=1,keepdims=True); d=d+n*1.02; d/=np.maximum(np.linalg.norm(d,axis=1,keepdims=True),1e-6)
        loc,ir,_=rm.intersects_location(P,d,multiple_hits=False); f=np.linalg.norm(loc-P[ir],axis=1); hit[ir]+=np.exp(-f/fall)
    return np.clip(1-hit/K*1.05,.10,1)
for m in meshes:
    m['A']=np.stack([ao(m,rf),ao(m,rb)],1) if m['part']<40 else np.stack([ao(m,rays(bare+[m]),40,.003,.05)]*2,1)
json.dump([dict(n=m['name'],v=len(m['P']),i=len(m['I']),t=m['t']) for m in meshes],open('mi.json','w'))
with open('mi.bin','wb') as f:
    for m in meshes:
        f.write(np.concatenate([m['P'],m['N'],m['U']*0.3],1).astype('<f4').tobytes()); f.write(m['I'].astype('<u4').tobytes())
open('node/dec.mjs','w').write('''
import fs from 'fs'; import {MeshoptSimplifier as S} from 'meshoptimizer'; await S.ready;
const mi=JSON.parse(fs.readFileSync('../mi.json')); const b=fs.readFileSync('../mi.bin'); const ab=b.buffer.slice(b.byteOffset,b.byteOffset+b.length);
let o=0; const out=[]; const info=[];
for(const m of mi){ const v=new Float32Array(ab,o,m.v*8); o+=m.v*32; const ix=new Uint32Array(ab,o,m.i); o+=m.i*4; const l=[];
 let base=S.compactMesh?ix:ix;
 for(const t of m.t){ if(!t){l.push(0);continue}
  const pos=new Float32Array(m.v*3),at=new Float32Array(m.v*5); for(let i=0;i<m.v;i++){pos.set(v.subarray(i*8,i*8+3),i*3);at.set(v.subarray(i*8+3,i*8+8),i*5)}
  const k=Math.min(t*3,m.i); let r=S.simplifyWithAttributes(ix,pos,3,at,5,[.25,.25,.25,1,1],null,k,0.05,[])[0];
  if(r.length>k*1.25&&S.simplifySloppy){ r=S.simplifySloppy(ix,pos,3,null,k,0.1)[0]; }
  out.push(Buffer.from(r.buffer,r.byteOffset,r.byteLength)); l.push(r.length)}
 info.push(l); console.log(m.n,m.i/3,l.map(x=>x/3).join(' '))}
fs.writeFileSync('../mo.bin',Buffer.concat(out)); fs.writeFileSync('../mo.json',JSON.stringify(info));
''')
subprocess.run(['node','dec.mjs'],cwd='node',check=True)
info=json.load(open('mo.json')); raw=np.frombuffer(open('mo.bin','rb').read(),'<u4')
out=[];o=0;lod=[[[],[]] for _ in range(3)]
cnt=[0,0,0]
for m,l in zip(meshes,info):
    for k,n in enumerate(l):
        if not n: continue
        ix=raw[o:o+n]; o+=n
        q,idx=np.unique(ix,return_inverse=True)
        a=np.zeros(len(q),dtype=[('p','<f4',3),('n','i1',4),('uv','<u2',2),('j','u1',4),('w','u1',4),('ao','u1',4)])
        a['p']=m['P'][q]; a['n'][:,:3]=np.round(m['N'][q]*127); a['n'][:,3]=m['part']
        a['uv']=np.clip(np.round(m['U'][q]*65535),0,65535); a['j']=m['J'][q]
        w=np.round(m['W'][q]*255).astype(int); w[:,0]+=255-w.sum(1); a['w']=np.clip(w,0,255); a['ao'][:,:2]=np.round(m['A'][q]*255)
        lod[k][0].append(a); lod[k][1].append(idx.ravel()+cnt[k]); cnt[k]+=len(q)
b=b'FGP2'+struct.pack('<I',len(bones))
for i,x in enumerate(bones):
    n=x['name'].encode(); b+=struct.pack('<B',len(n))+n+struct.pack('<i3f3f',par[i],*x['pos'],*x['bone'])
for k in range(3):
    V=np.concatenate(lod[k][0]); I=np.concatenate(lod[k][1]).astype('<u2'if cnt[k]<65536 else '<u4'); assert cnt[k]<65536
    b+=struct.pack('<II',len(V),len(I))+V.tobytes()+I.tobytes()+(b'\0\0' if len(I)%2 else b''); print('lod',k,len(V),len(I)//3)
# the throw
t=json.loads(gzip.open('../mocap/out/fa0/s.real').read()); nm={o['name']:o for o in t['objects'] if o.get('keys')}
F=len(nm['pelvis']['keys']); b+=struct.pack('<I',F)
for f in range(F):
    k=nm['pelvis']['keys'][f]; b+=struct.pack('<3f',*k['pos'])
    for x in bones: b+=struct.pack('<4h',*[int(round(c*32767)) for c in nm[x['name']]['keys'][f]['rot']])
bk=nm['Football']['keys']
for f in range(F): b+=struct.pack('<3f4f',*bk[min(f,len(bk)-1)]['pos'],*bk[min(f,len(bk)-1)]['rot'])
open('player.bin','wb').write(b); print(len(b)/1e6,'MB')
h=next(o for o in s['objects'] if o['name']=='Head'); open('head0.img','wb').write(base64.b64decode(h['mats'][0]['tex']['bytes']))
