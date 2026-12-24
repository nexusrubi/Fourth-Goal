import sys,os,numpy as np,onnxruntime as rt,soundfile as sf,time
from kokoro_onnx import Kokoro
from lines import every
k,n=int(sys.argv[1]),int(sys.argv[2]); so=rt.SessionOptions(); so.intra_op_num_threads=1; so.inter_op_num_threads=1
K=Kokoro.from_session(rt.InferenceSession('kokoro.onnx',so,providers=['CPUExecutionProvider']),'voices.bin'); L=every()[k::n]; t0=time.time()
for i,(key,v,s,t) in enumerate(L):
    f='w/'+key.replace('/','_')+'.wav'
    if os.path.exists(f): continue
    a,r=K.create(t,voice=v,speed=s,lang='en-us'); e=np.abs(a); q=np.where(e>.012)[0]
    if len(q): a=a[max(q[0]-300,0):q[-1]+1400]
    sf.write(f,a,r)
    if i%25==0: print(i,len(L),round(time.time()-t0),flush=True)
print('done')
