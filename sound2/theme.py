# Loopzy theme 2: original, stereo, slow (72 bpm): felt piano, warm strings, deep sub, soft heartbeat. Own chords and melody.
import numpy as np,soundfile as sf
from scipy.signal import butter,sosfilt,fftconvolve
SR=48000;BPM=72;q=60/BPM;BARS=20;N=int(BARS*4*q*SR);rng=np.random.default_rng(4);X=SR*7
hz=lambda m:440*2**((m-69)/12);T=lambda d:np.arange(int(d*SR))/SR
dry=np.zeros((N+X,2));wet=np.zeros((N+X,2))
def add(b,t,a,g=1,pan=0):
    i=int(t*SR);a=a[:len(b)-i];th=(pan+1)*np.pi/4;b[i:i+len(a),0]+=a*g*np.cos(th)*1.414;b[i:i+len(a),1]+=a*g*np.sin(th)*1.414
fl=lambda x,c,k='low',o=2:sosfilt(butter(o,c,k,fs=SR,output='sos'),x)
def piano(m,d=3.2,v=1):
    x=T(d);f=hz(m);y=sum(np.sin(2*np.pi*f*h*np.sqrt(1+.0004*h*h)*x+h)*np.exp(-x*(.9+.55*h+.012*(m-50)*h))/h**(2.1-.5*v) for h in range(1,9))
    return (y*np.minimum(1,x/.006)+fl(rng.standard_normal(len(x)),500)*np.exp(-x*60)*.25)*np.minimum(1,(d-x)/.3)*v
def strings(m,d,det):
    x=T(d);p=2*np.pi*hz(m)*det*x+.05*np.sin(2*np.pi*5.1*x+m);y=sum(np.sin(h*p+h*m)/h for h in range(1,8));return fl(y,950)*np.minimum(1,x/.9)*np.minimum(1,(d-x)/.9)
def sub(m,d):x=T(d);f=hz(m);return (np.sin(2*np.pi*f*x)+.22*np.sin(4*np.pi*f*x))*np.minimum(1,x/.03)*np.minimum(1,(d-x)/.25)*(.55+.45*np.exp(-x*1.6))
CH=[(26,[62,65,69,76]),(34,[62,65,70,74]),(29,[60,65,69,76]),(28,[60,64,67,74]),(31,[62,67,70,74])]   # Dm9 Bb F C/E Gm
OR=[0,1,2,3,0,1,4,3,0,1,2,3,0,4,1,3,0,1,2,3]
MEL=[[(0,81),(1.5,77),(2.5,76)],[(0,74),(2,77),(3,81)],[(0,84),(1.5,81),(3,79)],[(.5,79),(2,76),(3,74)],[(0,82),(1.5,79),(2.5,77)]]
for b in range(BARS):
    t=b*4*q;r,c=CH[OR[b]];lv=[.55,.75,1.0,1.0,.8][b//4]
    add(dry,t,sub(r+(12 if r<28 else 0),4*q+.2),.50*lv+.12)
    for j,m in enumerate(c):
        for s in(-1,1):add(wet,t,strings(m-(12 if j==3 else 0),4*q+1.0,1+s*.0028),.045*lv,s*.75)
    for i,k in enumerate([0,2,1,3,2,1,3,2]):add(wet,t+i*q/2+rng.uniform(0,.012),piano(c[k],2.6,.55+.15*(i%4==0)),.15*lv+.04,-.35+.1*k)
    for s,m in MEL[OR[b]]:
        if b%8!=7:add(wet,t+s*q,piano(m,3.4,.9),.26*(.8+.2*lv),.28)
        if b>=8:add(wet,t+s*q,piano(m-12,3,.6),.12,-.1)
    if b>=2:
        for o,g in((0,1),(.34,.6),(2,.85),(2.34,.5)):x=T(.35);add(dry,t+o*q,np.sin(2*np.pi*(44*x+2.2*(1-np.exp(-x*40))))*np.exp(-x*11),.55*g*lv)
    if b>=4:
        for i in range(8):x=T(.06);add(dry,t+(i+.5)*q/2,fl(rng.standard_normal(len(x)),[5000,11000],'band')*np.exp(-x*80),.035*lv,(-1)**i*.5)
x=T(3);L=[]
for k in range(2):
    ir=np.random.default_rng(20+k).standard_normal(len(x))*np.exp(-x*1.9);ir=fl(ir,[220,4200],'band');L.append(fftconvolve(wet[:,k],ir/np.sqrt((ir**2).sum()))[:len(wet)])
m=dry+wet*.7+np.stack(L,1)*.55;m[:X]+=m[N:N+X];m=m[:N];m=np.tanh(m/np.abs(m).max()*1.6);sf.write('theme.wav',m/np.abs(m).max()*.9,SR);print('theme',round(N/SR,1))
