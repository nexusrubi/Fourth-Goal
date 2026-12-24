# Cuts the recordings, makes them small and packs them with everything the commentators say.
import subprocess,os,sys,json,struct
from concurrent.futures import ThreadPoolExecutor as T
D='dl/fs/'; W='../voice/w/'; O='o/snd'; os.makedirs(O,exist_ok=True)
def c(n,i,a=0,l=None,g=0,f='',ch=1,br='56k',r=32000): return (n,D+f'{i}.mp3',a,l,g,f,ch,br,r)
L=[c('bed',324756,20,40,-3,'highpass=f=60,lowpass=f=5200',2,'72k'),c('roar',328623,38,27,0,'afade=t=in:d=0.35,afade=t=out:st=22:d=5',2,'72k'),c('cheer',397434,0,19,0,'afade=t=out:st=14:d=5',2,'72k'),c('goal',237679,0,16,0,'afade=t=out:st=11:d=5',2,'72k'),c('ooh',237683,0,8,0,'afade=t=out:st=5:d=3',2,'64k'),c('ooh2',237682,0,8,0,'afade=t=out:st=5:d=3',2,'64k'),c('boo',324893,0,7,0,'afade=t=out:st=5:d=2',2,'64k'),
 c('whistle',538422),c('drum',35224,0,9,-2,'afade=t=out:st=7:d=2',2,'64k'),
 c('hit0',322927,20.93,.55,6,'afade=t=out:st=0.35:d=0.2'),c('hit1',322927,3.55,.5,6,'afade=t=out:st=0.3:d=0.2'),c('hit2',322927,11.62,.55,6,'afade=t=out:st=0.35:d=0.2'),c('hit3',322927,17.62,.4,6,'afade=t=out:st=0.2:d=0.2'),c('hit4',322927,6.42,.45,6,'afade=t=out:st=0.25:d=0.2'),
 c('clash0',816987,0,1.0,0,'afade=t=out:st=0.7:d=0.3'),c('clash1',813397,0,2.4,0,'afade=t=out:st=2.0:d=0.4'),c('fall',853591,0,1.4,0),c('catch0',94647,0.3,.5),c('catch1',514989,0,.7),c('kick',433722,0,1.0,3),c('throw',463763,0,.8),c('step',635052,0,6)]
def one(x):
    n,f,a,l,g,fl,ch,br,r=x; o=f'{O}/{n}.mp3'; t=['silenceremove=start_periods=1:start_threshold=-42dB'] if n in('catch0','catch1','kick','throw','clash0','clash1','fall','whistle') else []
    if fl: t.append(fl)
    if n not in('bed','step'): t.append('loudnorm=I=-15:TP=-1.5' if l and l>4 else 'alimiter=limit=0.9'); 
    if g: t.append(f'volume={g}dB')
    cmd=['ffmpeg','-y','-v','error','-ss',str(a)]+(['-t',str(l)] if l else [])+['-i',f]+(['-af',','.join(t)] if t else [])+['-ac',str(ch),'-ar',str(r),'-b:a',br,o]; subprocess.run(cmd,check=True); return n
with T(4) as e: print(list(e.map(one,L)))
# A real announcer calling a real game: which stretch of the recording is which call.
R={'td':[(194.05,196.65),(195.25,196.65)],'big':[(38.1,39.5),(404.75,406.5),(620.5,621.5),(22.9+1.35,26.4)],'wow':[(173.3,175.0),(24.25,26.4)],'tkl':[(322.25,323.6),(577.35,578.9),(126.25,127.4)],'shoe':[(625.35,628.0)],'sack':[(677.6,679.1)],'fum':[(127.7,130.1)],'catch':[(455.95,456.75)],'pun':[(329.2,331.2)]}
v=[]
for k,l in R.items():
    for n,(x,y) in enumerate(l):
        o=f'{O}/v{k}-{n}.mp3'; subprocess.run(['ffmpeg','-y','-v','error','-ss',str(x),'-t',str(y-x),'-i',D+'422243.mp3','-af',f'highpass=f=110,afftdn=nr=8,acompressor=threshold=-22dB:ratio=2.5:makeup=3,loudnorm=I=-15:TP=-1.5,afade=t=in:d=0.03,afade=t=out:st={y-x-.08:.2f}:d=0.08','-ac','1','-ar','32000','-b:a','56k',o],check=True); v.append(f'v{k}-{n}')
N=[x[0] for x in L]+v; B=[open(f'{O}/{n}.mp3','rb').read() for n in N]; H='\n'.join(f'{n}\t{len(b)}' for n,b in zip(N,B)).encode()
open('/home/user/fourth-goal/assets/sounds.bin','wb').write(struct.pack('<I',len(H))+H+b''.join(B)); print(len(N),sum(map(len,B))/1e6,'MB')
