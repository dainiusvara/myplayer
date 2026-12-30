import json,re,numpy as np,soundfile as sf,librosa
from kokoro_onnx import Kokoro
k=Kokoro('kokoro.onnx','voices.bin')
g=k.get_voice_style
import sys
SP=float(sys.argv[1]) if len(sys.argv)>1 else .805
V={'n':(g('am_adam'),SP,1.38),'b':(g('am_puck')*.7+g('am_adam')*.3,.86,1.24)}
L=[
('g1','n',"In my town, gravity turns off every night at nine.",.12),
('g2','n',"Not weaker. Off.",.22),
('g3','n',"At eight fifty nine, a siren screams, and everybody straps in.",.15),
('g5','n',"Beds have seatbelts.",.08),
('g6','n',"Dogs have anchors.",.12),
('g6b','n',"My grandma uses duct tape.",.2),
('g7','n',"And if you forget to lock the fridge, breakfast is on the ceiling.",.22),
('g8','n',"The rich kids have magnet boots. They just walk around like it's nothing.",.18),
('g9','n',"Me? I have a rope. And my grandpa's bowling ball.",.3),
('g9b','n',"It's embarrassing. But it works.",.3),
('b1','n',"But last night, at eight fifty eight, my dog ran out the door.",.12),
('b2','n',"I ran after him. No rope. No ball.",.15),
('b3','n',"I caught him in the middle of the street.",.2),
('b4','n',"And then, I heard it.",1.0),
('b5a','n',"Three.",.28),('b5b','n',"Two.",.28),('b5c','n',"One.",.8),
('f1','n',"My feet left the ground.",.15),
('f2','n',"The cars got small. The houses got small.",.12),
('f2b','n',"I passed a cow. She looked used to it.",.2),
('f3','n',"I grabbed the last thing in town. The flag on the clock tower.",.2),
('f4','n',"And it ripped.",.7),
('f5','n',"I was falling up.",.35),
('m1','n',"Now, nobody who floated away ever came back. And nobody knows why.",.25),
('m2','n',"But when I went through the clouds, I saw lights.",.45),
('m3','n',"Houses. Streets. A whole town, up there.",.5),
('m4','n',"And at the edge stood a boy, holding out his hand.",.25),
('m5','n',"He had my face.",1.0),
('m6','n',"He said,",.05),
('m7','b',"Hurry! Because in my town...",.12),
]
SR=24000;t=.04;out=[];buf=[]
for id,v,tx,gp in L:
    st,sp,pt=V[v];a,_=k.create(tx,voice=st,speed=sp,lang='en-us')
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
    a[:120]*=np.linspace(0,1,120);a[-400:]*=np.linspace(1,0,400)
    out.append(dict(id=id,who=v,text=tx,s=t,e=t+len(a)/SR));buf.append((t,a));t+=len(a)/SR+gp
m=np.zeros(int(t*SR)+10,'f4')
for s,a in buf:i=int(s*SR);m[i:i+len(a)]+=a
sf.write('voice.wav',m,SR);n=800
json.dump(dict(dur=t,lines=out,env=[round(float(np.sqrt((m[i:i+n]**2).mean())),3) for i in range(0,len(m),n)]),open('lines.json','w'))
w=sum(len(o['text'].split()) for o in out);print('total',round(t,2),'wps',w/t)
for o in out:print(o['id'],round(o['s'],2),round(o['e'],2),end=' | ')
import soundfile
y=librosa.resample(m,orig_sr=SR,target_sr=16000);f,v,p=librosa.pyin(y,fmin=80,fmax=400,sr=16000);print('\nf0',np.nanpercentile(f,[10,50,90]))
