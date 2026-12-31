import json,re,numpy as np,soundfile as sf,librosa
from kokoro_onnx import Kokoro
k=Kokoro('kokoro.onnx','voices.bin')
g=k.get_voice_style
import sys
SP=float(sys.argv[1]) if len(sys.argv)>1 else .805
V={'k':(g('am_adam')*.8+g('am_fenrir')*.2,.78,1.36),'c':(g('am_adam')*.8+g('am_fenrir')*.2,1.1,1.18),'n':(g('am_adam')*.8+g('am_fenrir')*.2,.80,1.18),'M':(g('am_onyx')*.7+g('bm_george')*.3,.82,.60),'g':(g('bf_emma')*.6+g('af_bella')*.4,.85,.90),'d':(g('am_onyx')*.6+g('bm_george')*.4,.92,.80),'b':(g('am_puck')*.7+g('am_adam')*.3,.86,1.24),'m':(g('af_heart'),.95,1.06),'o':(g('am_michael'),.95,.92)}
import script;from script import L  # script.py = the story, one entry per line: id, voice, text, pause after
import json as _j,os
def tone(a):
    if not os.path.exists('voice_eq.json'):return a
    f,db=_j.load(open('voice_eq.json'));F=np.fft.rfft(a,len(a)+4096);x=np.fft.rfftfreq(len(a)+4096,1/24000);return np.fft.irfft(F*10**(np.interp(x,f,db)/20))[:len(a)].astype('f4')
SR=24000;t=getattr(script,'LEAD',.04);out=[];buf=[]
def huss3():  # one deadpan set of three: huss huss huss, 2.5 a second, narrator voice plus a real breath
    from scipy.signal import butter,sosfilt
    a,_=k.create('hˈʌs',voice=V['k'][0],speed=1.15,lang='en-us',is_phonemes=True);a=librosa.resample(a,orig_sr=int(SR*1.36),target_sr=SR);i=np.where(abs(a)>.012)[0];a=a[max(0,i[0]-60):i[-1]][:int(.36*SR)];a=a/np.sqrt((a**2).mean())*.12;a[-900:]*=np.linspace(1,0,900);a[:900]*=np.linspace(0,1,900)**1.5
    r=np.random.default_rng(4);out=np.zeros(int(1.22*SR),'f4')
    for j in range(3):
        x=np.arange(int(.33*SR))/SR;br=sosfilt(butter(2,[700,3600],'band',fs=SR,output='sos'),r.standard_normal(len(x)))*np.minimum(1,x/.03)*np.exp(-x*7)*.20;o=int(j*.40*SR);b=a*(1,.94,1.04)[j];q0=int(.045*SR);out[o+q0:o+q0+len(b)]+=b[:max(0,len(out)-o-q0)];out[o:o+len(br)]+=br.astype('f4')
    return np.tanh(out*1.3)
for row in L:
    if row[1]=='h':  # ('id','h',"HUSS! HUSS! HUSS!",pause)
        a=huss3();out.append(dict(id=row[0],who='h',text=row[2],s=t,e=t+len(a)/SR));buf.append((t,a,0));t+=len(a)/SR+row[3];continue
    id,v,tx,gp=row[:4];X=row[4] if len(row)>4 else {}
    st,sp,pt=V[v];sp*=X.get('sp',1);pt*=X.get('pt',1);a,_=k.create(tx,voice=st,speed=sp,lang='en-us')
    a=librosa.resample(a,orig_sr=int(SR*pt),target_sr=SR,res_type='soxr_hq')
    i=np.where(abs(a)>.012)[0];a=a[max(0,i[0]-240):i[-1]+700]
    # acting without a vocoder: stretch the natural melody (rng), slide (rise, semitones), shiver (trem)
    if v!='c':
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
    a=a[keep];a=tone(a) if v in 'nck' else a;a=a*.12/np.sqrt((a**2).mean());a=np.tanh(a*1.15)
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

# crowd chant: huss.wav, six voices plus breath
from scipy.signal import butter,sosfilt
H=np.zeros(int(.62*SR));rr=np.random.default_rng(2)
for i,(vn,pt) in enumerate([('am_adam',1.0),('am_puck',1.3),('af_bella',1.05),('am_onyx',.85),('af_heart',1.25),('am_michael',1.12)]):
    a,_=k.create('Huss!',voice=g(vn),speed=1.25,lang='en-us');a=librosa.resample(a,orig_sr=int(SR*pt),target_sr=SR);q=np.where(abs(a)>.012)[0];a=a[q[0]:q[-1]];a=a[:int(.45*SR)];a=a/np.sqrt((a**2).mean())*.1;a[-600:]*=np.linspace(1,0,600);o=int(rr.uniform(0,.018)*SR);H[o:o+len(a)]+=a
x=np.arange(len(H))/SR;H+=sosfilt(butter(2,[900,3200],'band',fs=SR,output='sos'),rr.standard_normal(len(H)))*np.exp(-x*13)*np.minimum(1,x/.01)*.25
sf.write('huss.wav',np.tanh(H*1.6)*.8,SR)
