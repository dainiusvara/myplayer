# Our own huss, made from nothing: a short squeaky puff (pitch jumps 330 -> 455 -> 300 Hz in 0.09 s) plus a sharp s
import numpy as np,soundfile as sf
from scipy.signal import butter,sosfilt,lfilter,resample_poly
SR=48000
def res(x,f,bw):R=np.exp(-np.pi*bw/SR);return lfilter([1-R],[1,-2*R*np.cos(2*np.pi*f/SR),R*R],x)
norm=lambda x:x/np.sqrt((x**2).mean()+1e-12)
def huss(seed=1,up=1.0,F=((560,110,1.0),(930,140,1.0),(1900,190,1.5),(3000,300,.45),(4100,400,.25)),breath=.30,late=0.):
    r=np.random.default_rng(seed);n=int(.175*SR);t=np.arange(n)/SR;pre=int(.022*SR)
    c=np.interp(t,[0,.012,.028,.045,.06,.075,.09,.11],np.array([330,375,440,456,450,425,365,300])*up)*(1+.006*np.sin(2*np.pi*31*t+seed))
    p=np.cumsum(c)/SR%1;g=np.where(p<.42,.5-.5*np.cos(np.pi*p/.42),np.where(p<.58,np.cos(np.pi*(p-.42)/.32),0));src=np.diff(g,prepend=0)*30+r.standard_normal(n)*.05
    e=np.interp(t,[0,.008,.030,.055,.078,.100,.125],[0,.95,1,.62,.34,.09,0]);op=np.interp(t,[0,.02,.045,.09],[.25,.5,1,.8])
    v=sum(norm(res(src,f*(1+.03*up),b))*w*(op if f>1500 else 1) for f,b,w in F);v=norm(v*e)*e.max()
    h=sum(norm(res(r.standard_normal(n+pre),f,b*2))*w for f,b,w in F[:4])*np.r_[np.linspace(0,1,pre)**1.5,np.interp(t,[0,.02,.08],[1,.5,.12])*np.interp(t,[.08,.13],[1,0])]
    s=sosfilt(butter(3,[5200,11500],'band',fs=SR,output='sos'),r.standard_normal(n));s=norm(s)*np.interp(t,[0,.055+late,.082+late,.118+late,.150+late],[.04,.10,1,.85,0])
    o=np.zeros(n+pre);o[pre:]+=v*.30;o+=norm(h)*.30*.16*breath/.3;o[pre:]+=s*.052;return o
def sets(k=2,**a):
    out=np.zeros(int((k*.968+.05)*SR))
    for q in range(k):
        for j,(o,g) in enumerate(((0,1),(.213,.98),(.401,.95))):x=huss(1+j,**a);i=int((.03+q*.968+o)*SR);out[i:i+len(x)]+=x[:len(out)-i]*g
    return np.tanh(out*1.25)
if __name__=='__main__':
    a=sets();sf.write('huss_new.wav',a/abs(a).max()*.85,SR)
