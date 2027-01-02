import json,re,numpy as np,soundfile as sf,librosa
from kokoro_onnx import Kokoro
k=Kokoro('kokoro.onnx','voices.bin')
g=k.get_voice_style
import sys
SP=float(sys.argv[1]) if len(sys.argv)>1 else .805
V={'s':(g('af_bella')*.6+g('af_sky')*.4,1.02,1.16),'k':(g('am_adam')*.8+g('am_fenrir')*.2,.86,1.36),'c':(g('am_adam')*.8+g('am_fenrir')*.2,1.1,1.18),'n':(g('am_adam')*.8+g('am_fenrir')*.2,1.06,1.10),'M':(g('am_onyx')*.7+g('bm_george')*.3,.82,.60),'g':(g('bf_emma')*.6+g('af_bella')*.4,.85,.90),'d':(g('am_onyx')*.6+g('bm_george')*.4,.92,.80),'b':(g('am_puck')*.7+g('am_adam')*.3,.86,1.24),'m':(g('af_heart'),.95,1.06),'o':(g('am_michael'),.95,.92)}
import script;from script import L  # script.py = the story, one entry per line: id, voice, text, pause after
import json as _j,os
def tone(a):
    if not os.path.exists('voice_eq.json'):return a
    f,db=_j.load(open('voice_eq.json'));F=np.fft.rfft(a,len(a)+4096);x=np.fft.rfftfreq(len(a)+4096,1/24000);return np.fft.irfft(F*10**(np.interp(x,f,db)/20))[:len(a)].astype('f4')
SR=24000;t=getattr(script,'LEAD',.04);out=[];buf=[]
import hussmake as hm,json as _js
HP=_js.load(open('huss_p.json'))  # our own huss, built from nothing by hussmake.py
def huss3():  # one set of three: 0, .213, .401 s; sets repeat every .968 s; about 5 dB louder than the voice
    a=hm.sets(1,**HP);a=librosa.resample(a.astype('f4'),orig_sr=48000,target_sr=SR)[:int(.90*SR)];return (a/abs(a).max()*.88).astype('f4')
for row in L:
    if row[1]=='h':  # ('id','h',"HUSS! HUSS! HUSS!",pause)
        a=huss3()
        if row[0][0]=='m':a=librosa.resample(a,orig_sr=int(SR*.56),target_sr=SR)*.8  # m... = the big tired one
        out.append(dict(id=row[0],who='h',text=row[2],s=t,e=t+len(a)/SR));buf.append((t,a,0));t+=len(a)/SR+row[3];continue
    id,v,tx,gp=row[:4];X=row[4] if len(row)>4 else {}
    st,sp,pt=V[v];sp*=X.get('sp',1);pt*=X.get('pt',1);a,_=k.create(tx,voice=st,speed=sp,lang='en-us')
    a=librosa.resample(a,orig_sr=int(SR*pt),target_sr=SR,res_type='soxr_hq')
    i=np.where(abs(a)>.012)[0];a=a[max(0,i[0]-240):i[-1]+700]
    # acting without a vocoder: stretch the natural melody (rng), slide (rise, semitones), shiver (trem)
    if v not in 'cns':
        import pyworld as pw
        f0,tt=pw.harvest(a.astype('f8'),SR,f0_floor=60,f0_ceil=500);vo=f0>0
        if vo.sum()>8:
            lf=np.interp(tt,tt[vo],np.log2(f0[vo]));lf=np.convolve(np.pad(lf,12,'edge'),np.hanning(25)/np.hanning(25).sum(),'valid');lf-=np.median(lf)
            n0=np.arange(len(a))/SR;R=np.interp(n0,tt,np.clip(lf,-.7,.7))*(X.get('rng',.65 if v=='k' else 1.5)-1)+X.get('rise',0)/12*(n0/n0[-1]-.5)+X.get('trem',0)/12*np.sin(2*np.pi*6.3*n0)
            pos=np.cumsum(2.0**R);pos=pos*1.0;a=np.interp(np.arange(0,pos[-1]),pos,a).astype('f4') if False else np.interp(np.arange(int((2.0**-R).sum())),np.cumsum(2.0**-R),a).astype('f4')
            if X.get('trem'):a=a*(1-.22*(.5+.5*np.sin(2*np.pi*6.3*np.arange(len(a))/SR)))
    # squeeze long inner pauses
    e=np.convolve(abs(a),np.ones(480)/480,'same');q=e<.006;keep=np.ones(len(a),bool);s=None
    for j in range(len(a)+1):
        if j<len(a) and q[j]:
            if s is None:s=j
        elif s is not None:
            if j-s>int(.17*SR):keep[s+int(.085*SR):j-int(.085*SR)]=False
            s=None
    a=a[keep];a=tone(a) if v in 'nck' else a;a=a*.12/np.sqrt((a**2).mean());a=a*1.1 if v in 'ns' else np.tanh(a*1.15)
    a=a*X.get('vol',1)
    if X.get('breath'):
        nb=int(.34*SR);from scipy.signal import butter,sosfilt;br=sosfilt(butter(2,[700,3800],'band',fs=SR,output='sos'),np.random.default_rng(7).standard_normal(nb))*np.sin(np.pi*np.linspace(0,1,nb))**1.5*.05*X['breath'];buf.append((t,br.astype('f4'),0));t+=.36
    a[:120]*=np.linspace(0,1,120);a[-400:]*=np.linspace(1,0,400)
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

# crowd chant: huss.wav, the same sound as a small crowd (six pitches)
H=np.zeros(int(.4*48000));rr=np.random.default_rng(2)
for q,u in enumerate((.72,.82,.92,1.0,1.08,1.18)):
    a=hm.huss(10+q,up=u,**HP);o=int(rr.uniform(0,.014)*48000);H[o:o+len(a)]+=a*.5
sf.write('huss.wav',librosa.resample(np.tanh(H*1.3).astype('f4')*.8,orig_sr=48000,target_sr=SR),SR)
