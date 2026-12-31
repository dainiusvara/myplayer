import json,re,numpy as np,soundfile as sf,librosa
from kokoro_onnx import Kokoro
k=Kokoro('kokoro.onnx','voices.bin')
g=k.get_voice_style
import sys
SP=float(sys.argv[1]) if len(sys.argv)>1 else .805
V={'n':(g('am_fenrir')*.45+g('am_puck')*.55,.90,1.26),'d':(g('am_onyx')*.6+g('bm_george')*.4,.92,.80),'b':(g('am_puck')*.7+g('am_adam')*.3,.86,1.24),'m':(g('af_heart'),.95,1.06),'o':(g('am_michael'),.95,.92)}
from script import L  # script.py = the story, one entry per line: id, voice, text, pause after
SR=24000;t=.04;out=[];buf=[]
for row in L:
    id,v,tx,gp=row[:4];X=row[4] if len(row)>4 else {}
    st,sp,pt=V[v];sp*=X.get('sp',1);pt*=X.get('pt',1);a,_=k.create(tx,voice=st,speed=sp,lang='en-us')
    a=librosa.resample(a,orig_sr=int(SR*pt),target_sr=SR,res_type='soxr_hq')
    i=np.where(abs(a)>.012)[0];a=a[max(0,i[0]-240):i[-1]+700]
    # squeeze long inner pauses
    e=np.convolve(abs(a),np.ones(480)/480,'same');q=e<.006;keep=np.ones(len(a),bool);s=None
    for j in range(len(a)+1):
        if j<len(a) and q[j]:
            if s is None:s=j
        elif s is not None:
            if j-s>int(.17*SR):keep[s+int(.085*SR):j-int(.085*SR)]=False
            s=None
    a=a[keep];a=a*.12/np.sqrt((a**2).mean());a=np.tanh(a*1.15)
    a=a*X.get('vol',1);a[:120]*=np.linspace(0,1,120);a[-400:]*=np.linspace(1,0,400)
    out.append(dict(id=id,who=v,text=tx,s=t,e=t+len(a)/SR));buf.append((t,a,X.get('room',0)));t+=len(a)/SR+gp
m=np.zeros(int(t*SR)+10,'f4')
wet=np.zeros(int(t*SR)+SR*3,'f4')
for s,a,rv in buf:
    i=int(s*SR);m[i:i+len(a)]+=a
    if rv:
        ir=np.random.default_rng(5).standard_normal(int(SR*1.3))*np.exp(-np.arange(int(SR*1.3))/SR*5);ir/=np.sqrt((ir**2).sum());w=np.convolve(a,ir)*rv*.55;wet[i:i+len(w)]+=w[:len(wet)-i]
dry=m.copy();m=m+wet[:len(m)]
sf.write('voice.wav',m,SR);m=dry;n=800
json.dump(dict(dur=t,lines=out,env=[round(float(np.sqrt((m[i:i+n]**2).mean())),3) for i in range(0,len(m),n)]),open('lines.json','w'))
w=sum(len(o['text'].split()) for o in out);print('total',round(t,2),'wps',w/t)
for o in out:print(o['id'],round(o['s'],2),round(o['e'],2),end=' | ')
import soundfile
y=librosa.resample(m,orig_sr=SR,target_sr=16000);f,v,p=librosa.pyin(y,fmin=80,fmax=400,sr=16000);print('\nf0',np.nanpercentile(f,[10,50,90]))
