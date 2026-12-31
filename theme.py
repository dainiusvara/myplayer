# The Loopzy theme: one original dark, dreamy loop used under EVERY video (theme.wav, stereo-safe mono, 48 kHz)
import numpy as np,soundfile as sf
from scipy.signal import butter,sosfilt,fftconvolve
SR=48000;BPM=113;q=60/BPM;BARS=32;N=int(BARS*4*q*SR);rng=np.random.default_rng(11)
hz=lambda m:440*2**((m-69)/12);dry=np.zeros(N+SR*6);wet=np.zeros(N+SR*6)
T=lambda d:np.arange(int(d*SR))/SR
def add(b,t,a,g=1):i=int(t*SR);a=a[:len(b)-i];b[i:i+len(a)]+=a*g
filt=lambda x,lo,hi:sosfilt(butter(2,[lo,hi],'band',fs=SR,output='sos'),x)
def pad(ms,d):
    x=T(d);y=sum(np.sin(2*np.pi*hz(m)*(1+e)*x+m)+.35*np.sin(4*np.pi*hz(m)*(1-e)*x) for m in ms for e in(.0025,-.002,.0007));return y/len(ms)/3*np.minimum(1,x/1.2)*np.minimum(1,(d-x)/1.2)*(1+.18*np.sin(2*np.pi*.23*x))
def bell(m,d=2.6):x=T(d);f=hz(m);return (np.sin(2*np.pi*f*x+1.4*np.sin(2*np.pi*f*3.01*x)*np.exp(-x*7))*np.exp(-x*2.1)+.25*np.sin(2*np.pi*f*2*x)*np.exp(-x*4))*np.minimum(1,x/.004)
def sub(m,d=1.5):x=T(d);f=hz(m);return np.sin(2*np.pi*(f*x+3*(1-np.exp(-x*28))))*np.exp(-x*2.3)*np.minimum(1,x/.004)
CH=[(33,[57,60,64,71]),(29,[53,57,60,64]),(38,[50,57,60,65]),(28,[52,56,59,65])]
MEL=[[(0,76),(3,72),(6,81)],[(0,77),(4,76)],[(2,74),(5,81),(7,77)],[(0,80),(3,76),(6,71)]]
for b in range(0,BARS,2):
    t=b*4*q;r,c=CH[(b//2)%4];add(wet,t,pad(c,8*q+1.4),.55);add(dry,t,pad([r+12,r+19],8*q+.8),.30)
    add(dry,t,sub(r+(12 if r<33 else 0)),.62);add(dry,t+5.5*q,sub(r+(12 if r<33 else 0),.9),.30)
    for s,m in MEL[(b//2)%4]:
        v=.26*rng.uniform(.8,1.1);m2=m+(12 if b>=16 and s%3==0 else 0);add(wet,t+s*q,bell(m2),v)
        for k in(1,2,3):add(wet,t+s*q+k*.75*q,bell(m2,1.6),v*.42**k)
    for i in range(16):
        x=T(.05);add(dry,t+i*q/2+.01*(i%2),filt(rng.standard_normal(len(x)),6500,13000)*np.exp(-x*110),.10 if i%4==2 else .045)
    if b>=8:
        for i in range(0,8,2):
            x=T(.16);add(dry,t+i*q,np.sin(2*np.pi*(50*x+2.4*(1-np.exp(-x*45))))*np.exp(-x*17),.42)
air=filt(rng.standard_normal(len(wet)),250,1500)*(.5+.5*np.sin(2*np.pi*np.arange(len(wet))/SR*.07));wet+=air*.012
x=np.arange(int(2.8*SR))/SR;ir=rng.standard_normal(len(x))*np.exp(-x*2.1);ir=sosfilt(butter(2,[250,6000],'band',fs=SR,output='sos'),ir);ir/=np.sqrt((ir**2).sum())
m=dry+wet*.55+fftconvolve(wet,ir)[:len(wet)]*.75;m[:SR*6]+=m[N:N+SR*6];m=m[:N];m=np.tanh(m*1.1);sf.write('theme.wav',m/np.abs(m).max()*.9,SR);print('theme',N/SR)
