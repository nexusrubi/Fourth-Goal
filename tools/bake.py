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
T={'Jersey':(9000,2200,500),'Collar':(700,160,0),'Pants':(4600,1500,400),'Socks':(1400,420,150),'Gloves':(3600,700,160),'Arms':(1700,500,160),'Elbow Band':(400,90,0),'Head':(3600,500,80),'Sleeve Cuff L':(224,60,0),'Sleeve Cuff R':(224,60,0),'Glove Strap L':(200,40,0),'Glove Strap R':(200,40,0),'Belt':(560,140,0),'Belt Buckle':(12,0,0),
'Cleat L':(2200,420,90),'Cleat R':(2200,420,90),'Cleat Midsole L':(900,150,0),'Cleat Midsole R':(900,150,0),'Cleat Plate L':(700,60,0),'Cleat Plate R':(700,60,0),'Cleat Studs L':(500,0,0),'Cleat Studs R':(500,0,0),'Helmet':(3400,900,260),'Facemask':(1654,900,160),'Facemask Top':(200,90,0),'Helmet Parts':(500,100,0),'Helmet Padding':(700,120,0),'Helmet Clips':(500,0,0)}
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
    J[np.isin(J,hard)]=nb['spine03']; J[np.isin(J,[nb['breast L'],nb['breast R']])]=nb['spine03']
    kp=ss(.150,.184,ax)*np.maximum(ss(.200,.225,ax),ss(1.38,1.47,P[:,2])) if m['part']==0 else k; nJ=np.zeros_like(J);nW=np.zeros_like(W); cu=ss(.005,.080,t) if m['part']==0 else np.ones(len(P))
    for i in range(len(P)):
        d={}
        for a,b in zip(J[i],W[i]):
            if b>0: d[a]=d.get(a,0)+b*(1-kp[i])
        if kp[i]>0: a=nb['breast L' if P[i,0]>0 else 'breast R']; q=(.22+.78*cu[i]); d[a]=d.get(a,0)+kp[i]*W[i].sum()*q; a=nb['clavicle L' if P[i,0]>0 else 'clavicle R']; d[a]=d.get(a,0)+kp[i]*W[i].sum()*(1-q)
        for j,(a,b) in enumerate(sorted(d.items(),key=lambda x:-x[1])[:4]): nJ[i,j]=a;nW[i,j]=b
    m['J']=nJ;m['W']=nW
# Clean sleeve ends: a round, even knit band in place of the ragged one, and nothing closing the hole.
def ring_fix():
    jm=next(m for m in meshes if m['part']==0)
    for sd in(1,-1):
        cm=next(m for m in meshes if m['part']==8 and m['P'][:,0].mean()*sd>0); Q=cm['P']; c=(Q.max(0)+Q.min(0))/2
        ax_=np.linalg.svd(Q-Q.mean(0))[2][2]; ax_=ax_*np.sign(-ax_[2]); u=np.cross(ax_,[0,1.,0]); u/=np.linalg.norm(u); v=np.cross(ax_,u)
        def loc(P): d=P-c; return np.arctan2(d@v,d@u),np.hypot(d@u,d@v),d@ax_
        th,r,h=loc(Q); bins=np.floor((th+np.pi)/(2*np.pi)*48).astype(int)%48; T=[];R=[];H=[]
        for b in range(48):
            k=bins==b
            if k.any(): i=np.where(k)[0][np.argmax(r[k])]; T.append(th[i]);R.append(r[i]);H.append(h[k].max())
        def fit(T,Y,n):
            T=np.array(T); A=np.stack([np.ones(len(T))]+[f(k*T) for k in range(1,n+1) for f in(np.cos,np.sin)],1); x=np.linalg.lstsq(A,np.array(Y),rcond=None)[0]
            return lambda t:np.stack([np.ones(np.shape(t))]+[f(k*np.asarray(t)) for k in range(1,n+1) for f in(np.cos,np.sin)],-1)@x
        fr,fh=fit(T,R,3),fit(T,H,2); print('cuff',sd,c.round(3),ax_.round(2),np.round([min(R),max(R),min(H),max(H)],3))
        n=56; prof=[(.0008,-.0135),(.0022,-.0115),(.0025,-.006),(.0021,.000),(.0008,.0016),(-.0016,.0008),(-.0030,-.006),(-.0045,-.026)]; P=[];U=[]
        for dr,dh in prof:
            for i in range(n+1): t=-np.pi+2*np.pi*i/n; rr=fr(t)+dr; P.append(c+u*np.cos(t)*rr+v*np.sin(t)*rr+ax_*(fh(t)+dh)); U.append((.11/.3,i/n))
        P=np.array(P);I=[]
        for k in range(len(prof)-1):
            for i in range(n): a=k*(n+1)+i; I+=[(a,a+1,a+n+2),(a,a+n+2,a+n+1)]
        I=np.array(I); fn=np.cross(P[I[:,1]]-P[I[:,0]],P[I[:,2]]-P[I[:,0]]); mid=P[I].mean(1); 
        out=(fn*(mid-c)).sum(1)[:2*n].sum()
        if out<0: I=I[:,[0,2,1]]
        b=nb['breast L' if sd>0 else 'breast R']; J=np.zeros((len(P),4),int); J[:,0]=b; W=np.zeros((len(P),4)); W[:,0]=1
        cm.update(P=P,I=I.reshape(-1).astype(np.uint32),U=np.array(U),J=J,W=W); N=smooth_n(P,cm['I']); 
        cm['N']=N; cm['t']=(len(I),len(I)//4,0)
        # the shirt: its end follows the band, and the piece across the hole goes
        P=jm['P']; s2=P[:,0]*sd>.10; th,r,h=loc(P); near=s2&(h-fh(th)>-.034)&(r<fr(th)+.03)&(jm['U'][:,0]*.3>.03); F=jm['I'].reshape(-1,3).astype(int); inner=near&(r<fr(th)*.80); drop=inner[F].any(1)&(near[F].all(1)); print('dropped',drop.sum()); jm['I']=F[~drop].reshape(-1).astype(np.uint32)
        k=ss(-.050,-.018,h-fh(th))*s2*(jm['U'][:,0]*.3>.05)*(r>fr(th)*.80); rr=r+(np.minimum(r,fr(th)+.0008)-r)*k; hh=h+(np.minimum(h,fh(th)-.004)-h)*k; jm['P']=np.where((k>0)[:,None],c+np.outer(np.cos(th)*rr,u)+np.outer(np.sin(th)*rr,v)+np.outer(hh,ax_),P)
    N=smooth_n(jm['P'],jm['I']); jm['N']=np.where(((N*jm['N']).sum(1)<-.2)[:,None],-N,N)
ring_fix()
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
# --- The cleats: laces with a bow, a tongue, a pull tab, a sculpted sole and studs, built on the left and mirrored.
for m in meshes:
    if m['part']==3: # the ankle turns with the shoe, not with the shin, and keeps inside it
        P=m['P']=m['P'].copy(); f=1-ss(.135,.215,P[:,2]); L=P[:,0]>0
        k=.24*(1-ss(.105,.150,P[:,2])); c=np.stack([np.where(L,.186,-.186),np.full(len(P),.016)],1); P[:,:2]=c+(P[:,:2]-c)*(1-k)[:,None]
        J=np.zeros((len(P),4),int); W=np.zeros((len(P),4)); keep=f<=0
        for i in range(len(P)):
            if keep[i]: J[i]=m['J'][i]; W[i]=m['W'][i]
            else: J[i,0]=nb['foot L' if L[i] else 'foot R']; J[i,1]=nb['calf L' if L[i] else 'calf R']; W[i,:2]=f[i],1-f[i]
        m['J']=J; m['W']=W
import trimesh
from trimesh.ray.ray_pyembree import RayMeshIntersector
meshes[:]=[m for m in meshes if m['part'] not in(13,14)]
UP=[m for m in meshes if m['name']=='Cleat L'][0]; RAY=RayMeshIntersector(trimesh.Trimesh(UP['P'],UP['I'].reshape(-1,3).astype(int),process=False))
YS=[-.186,-.18,-.16,-.14,-.12,-.10,-.08,-.06,-.04,-.02,0,.02,.04,.06,.08,.10,.109]
CX=[.211,.2095,.216,.2165,.2165,.2175,.2175,.213,.2065,.199,.1925,.1865,.184,.182,.1805,.1805,.1805]
HW=[.001,.0255,.0415,.0495,.0565,.0585,.0585,.059,.0555,.0505,.0475,.0467,.0465,.0445,.041,.0325,.001]
def mid(y): return float(np.interp(y,YS,CX))
def skin(x,y):
    l,_,_=RAY.intersects_location(np.array([[x,y,.3]]),np.array([[0,0,-1.]]),multiple_hits=False); return float(l[0][2]) if len(l) else None
def over(x,y,h):
    z=skin(x,y); e=.004; a,b,c,d=[skin(x+i,y+j) for i,j in((e,0),(-e,0),(0,e),(0,-e))]
    if None in(z,a,b,c,d): return np.array([x,y,(z or .1)+h])
    n=np.array([-(a-b)/(2*e),-(c-d)/(2*e),1.]); n[:2]=np.clip(n[:2],-1.6,1.6); n/=np.linalg.norm(n); return np.array([x,y,z])+n*h
def rope(c,r,n=6,flat=1.):
    """A lace along points: a flat oval, closed at both ends."""
    c=np.array(c); P=[];I=[]; up=np.array([0,0,1.])
    for i,q in enumerate(c):
        d=c[min(i+1,len(c)-1)]-c[max(i-1,0)]; d/=np.linalg.norm(d); a=np.cross(d,up); a/=max(np.linalg.norm(a),1e-6); b=np.cross(a,d); k=r*(.45 if i in(0,len(c)-1) else 1)
        for j in range(n): t=2*pi*j/n; P.append(q+k*(a*cos(t)+b*sin(t)*flat))
    for i in range(len(c)-1):
        for j in range(n): x,y=i*n+j,i*n+(j+1)%n; I+=[(x,y,y+n),(x,y+n,x+n)]
    for e,o in((0,1),(len(c)-1,-1)):
        P.append(c[e]); k=len(P)-1
        for j in range(n): t=(k,e*n+(j+1)%n,e*n+j); I.append(t if o==1 else t[::-1])
    return P,I
def join(l):
    P=[];I=[]
    for p,i in l: b=len(P); P+=list(p); I+=[tuple(b+k for k in t) for t in i]
    return P,I
ROW=[-.112+i*.0135 for i in range(6)]; lace=[]
HALF=lambda i: .0215+.0008*i
for i,y in enumerate(ROW):
    if i==0: lace.append(rope([over(mid(y)+x,y,.0022) for x in np.linspace(-HALF(i),HALF(i),9)],.0031,6,.62))
    else:
        for s_ in(-1,1): lace.append(rope([over(mid(y0:=ROW[i-1]+(y-ROW[i-1])*t)+s_*(HALF(i-1)*(1-t)-HALF(i)*t),y0,.0022+(.0030 if s_>0 else .0006)*np.exp(-((t-.5)/.2)**2)) for t in np.linspace(0,1,10)],.0031,6,.62))
# the bow
kn=over(mid(-.040),-.040,.0050); lace.append(rope([kn+np.array([x,0,0]) for x in(-.0055,-.002,.002,.0055)],.0048,8,.85))
for s_ in(-1,1):
    L=[(0,0,.001),(.010,-.006,.006),(.021,-.012,.004),(.029,-.016,-.003),(.028,-.020,-.006),(.019,-.018,-.001),(.009,-.009,.003),(0,-.001,.001)]; c=[kn+np.array([s_*a,b,z]) for a,b,z in L]; lace.append(rope(c,.0026,6,.6))
    c=[kn+np.array([s_*a,b,z]) for a,b,z in[(0,0,0),(.008,.004,.003),(.018,.003,-.004),(.026,-.002,-.014),(.030,-.006,-.022)]]; lace.append(rope(c,.0024,6,.6))
LACE=join(lace)
# the tongue, standing up in front of the shin, and the loop at the heel
def ton(u,v):
    a=(u-.5)*2; w=.0235*(1-.18*v*v)*(1-.25*max(v-.8,0)*5*abs(a)**3); y=-.053+.025*v; z=.112+.052*v-.010*a*a; return (mid(y)-.004*v+a*w,y+.013*a*a,z)
def thick(f,h,nu,nv):
    A,I=grid(f,nu,nv); A=np.array(A); T=np.array(I); n=smooth_n(A,T.reshape(-1)); k=len(A); B=A-n*h; o=[]
    ring=[u for u in range(nu)]+[v*(nu+1)+nu for v in range(nv)]+[nv*(nu+1)+u for u in range(nu,0,-1)]+[v*(nu+1) for v in range(nv,0,-1)]
    for i in range(len(ring)): a,b=ring[i],ring[(i+1)%len(ring)]; o+=[(b,a,a+k),(b,a+k,b+k)]
    return list(A)+list(B),[tuple(t) for t in T]+[(a+k,c+k,b+k) for a,b,c in T]+o
TON=thick(ton,.0055,10,8)
if np.cross(np.array(TON[0][1])-TON[0][0],np.array(TON[0][11])-TON[0][0])[1]>0: TON=(TON[0],[t[::-1] for t in TON[1]])
TAB=rope([(mid(.09),y,z) for y,z in[(.084,.118),(.092,.128),(.0975,.141),(.095,.152),(.088,.153),(.083,.145),(.081,.134)]],.0062,6,.35)
# the sole: a wall with a lip and a groove that climbs over the toes, round the outline of the foot
def outline(n):
    y=np.linspace(-1,1,n); y=(np.sin(y*pi/2)+1)/2; y=-.186+y*.295; c=np.interp(y,YS,CX); h=np.interp(y,YS,HW); L=np.stack([c+h,y],1); R=np.stack([c-h,y],1)[::-1][1:-1]; P=np.concatenate([L,R]); 
    for _ in range(2): P=(np.roll(P,1,0)+2*P+np.roll(P,-1,0))/4
    return P
OUT=outline(34); on=np.roll(OUT,-1,0)-np.roll(OUT,1,0); on=np.stack([on[:,1],-on[:,0]],1); on/=np.linalg.norm(on,axis=1,keepdims=True)
def wall(prof,close):
    P=[];I=[];n=len(OUT);k=len(prof(0))
    for i in range(n):
        for o,z in prof(OUT[i,1]): P.append((*(OUT[i]+on[i]*o),z))
    for i in range(n):
        for j in range(k-1): a,b=i*k+j,((i+1)%n)*k+j; I+=[(a,b,b+1),(a,b+1,a+1)]
    if close:
        P.append((*OUT.mean(0),prof(0)[0][1])); c=len(P)-1; I+=[(c,((i+1)%n)*k,i*k) for i in range(n)]
    return P,I
def rise(y): return .014*ss(-.150,-.182,np.array(y))+.009*ss(.080,.106,np.array(y))
MID=wall(lambda y:[(-.004,.0165),(.0015,.0168),(.0036,.0190),(.0036,.0235),(.0022,.0250),(.0036,.0265),(.0034,.0320+float(rise(y))),(.0014,.0355+float(rise(y))),(-.0030,.0360+float(rise(y)))],False)
PLATE=wall(lambda y:[(-.0060,.0100),(-.0010,.0112),(.0012,.0135),(.0004,.0168),(-.004,.0170)],True)
stud=[]
for x,y,big in[(-.034,-.146,0),(.030,-.150,0),(-.044,-.112,1),(.042,-.118,1),(-.002,-.128,0),(-.044,-.074,1),(.044,-.082,1),(.0,-.092,0),(-.031,.040,1),(.031,.040,1),(-.026,.078,1),(.026,.078,1)]:
    c=np.array([mid(y)+x,y]); r0,r1=(.0092,.0050) if big else(.0072,.0040); P=[];I=[]; n=8; pr=[(r0*1.18,.0125),(r0,.0095),(r0*.86,.0040),(r1*1.05,-.0030),(r1*.8,-.0042)]
    for r_,z in pr:
        for j in range(n): t=2*pi*(j+.5)/n; P.append((c[0]+r_*cos(t),c[1]+r_*sin(t)*1.18,z))
    for i in range(len(pr)-1):
        for j in range(n): a,b=i*n+j,i*n+(j+1)%n; I+=[(a,a+n,b+n),(a,b+n,b)]
    P.append((*c,-.0044)); I+=[(len(P)-1,(len(pr)-1)*n+(j+1)%n,(len(pr)-1)*n+j) for j in range(n)]; stud.append((P,I))
STUD=join(stud)
def outward(P,I):
    P=np.array(P,float); T=np.array(I); return P,T
for sd,s_ in(('L',1),('R',-1)):
    for nm,pt,(P,I),t in(('laces',24,LACE,(len(LACE[1]),260,0)),('tongue',25,TON,(len(TON[1]),60,0)),('tab',25,TAB,(len(TAB[1]),24,0)),('midsole',13,MID,(len(MID[1]),220,0)),('plate',14,PLATE,(len(PLATE[1]),70,40)),('studs',14,STUD,(len(STUD[1]),200,0))):
        P,I=outward(P,I); P=P*np.array([s_,1,1]); I=I if s_>0 else I[:,::-1]; extra(nm+' '+sd,pt,P,I,[[('foot '+sd,1)]]*len(P),t)
        # check which way it faces
        m=meshes[-1]; T=m['I'].reshape(-1,3).astype(int); q=m['P']; vol=np.einsum('ij,ij->i',q[T[:,0]],np.cross(q[T[:,1]],q[T[:,2]])).sum()/6 if nm in('laces','tab','studs','plate','tongue') else ((m['N'][:,:2]*(q[:,:2]-[s_*.2,-.03])).sum())
        if vol<0: m['I']=T[:,::-1].reshape(-1).astype(np.uint32); m['N']=-m['N']; print('turned',nm,sd)
# How much of the sky each point sees past the rest of him.
import trimesh
from trimesh.ray.ray_pyembree import RayMeshIntersector
meshes=[m for m in meshes if m['part']!=22]
def ap(m): return droop(m['P'],ss(.17,.19,np.abs(m['P'][:,0]))) if m['part'] in(4,5,6,9) else m['P']
def rays(ms):
    V=np.concatenate([ap(m) for m in ms]); o=0; F=[]
    for m in ms: F.append(m['I'].reshape(-1,3).astype(int)+o); o+=len(m['P'])
    return RayMeshIntersector(trimesh.Trimesh(V,np.concatenate(F),process=False))
full=[m for m in meshes if m['part']<19 or m['part'] in(24,25)]; bare=[m for m in full if m['part'] not in(15,16,17,18)]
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
