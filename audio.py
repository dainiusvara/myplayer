import json,numpy as np,soundfile as sf
from playwright.sync_api import sync_playwright
from scipy.signal import resample_poly,butter,sosfilt
with sync_playwright() as p:
    b=p.chromium.launch(args=['--use-angle=swiftshader','--enable-unsafe-swiftshader']);pg=b.new_page();pg.goto('file:///home/claude/g/i.html');pg.wait_for_function('window.READY');M=pg.evaluate('META')
SR=48000;D=M['dur'];N=int(D*SR);rng=np.random.default_rng(3)
v,_=sf.read('voice.wav');v=resample_poly(v,2,1);v=np.pad(v,(0,max(0,N-len(v))))[:N]
mu=np.zeros(N);fx=np.zeros(N)
def add(b,t,a):
    i=int(t*SR)
    if i>=N or i<0:return
    a=a[:N-i];b[i:i+len(a)]+=a
def T(d):return np.arange(int(d*SR))/SR
hz=lambda m:440*2**((m-69)/12)
def mar(m,d=.5):t=T(d);f=hz(m);return (np.sin(2*np.pi*f*t)*np.exp(-t*9)+.35*np.sin(2*np.pi*f*4*t)*np.exp(-t*28))*np.minimum(1,t/.003)
def bass(m,d=.3):t=T(d);f=hz(m);return (np.sin(2*np.pi*f*t)+.3*np.sin(4*np.pi*f*t))*np.exp(-t*7)*np.minimum(1,t/.005)
def noise(d,lo,hi):return sosfilt(butter(2,[lo,hi],'band',fs=SR,output='sos'),rng.standard_normal(int(d*SR)))

J=json.load(open('lines.json'))['lines'];S={l['id']:l['s'] for l in J};E={l['id']:l['e'] for l in J}
bpm=132;q=60/bpm
def saw(m,d,cut=900,dec=6):
    t=T(d);f=hz(m);x=sum(np.sin(2*np.pi*f*k*t)/k for k in range(1,9));return sosfilt(butter(2,cut,'low',fs=SR,output='sos'),x)*np.exp(-t*dec)*np.minimum(1,t/.004)
def pad(ms,d,a=.5):
    t=T(d);x=sum(np.sin(2*np.pi*hz(m)*(1+dt)*t)+.4*np.sin(4*np.pi*hz(m)*(1-dt)*t) for m in ms for dt in(.002,-.002));return x*np.minimum(1,t/a)*np.minimum(1,(d-t)/a)/len(ms)
kick=lambda:(lambda x:np.sin(2*np.pi*(46*x+5*(1-np.exp(-x*32))))*np.exp(-x*12))(T(.28))
hat=lambda a:noise(.05,7000,13000)*np.exp(-T(.05)*80)*a
clap=lambda:noise(.14,1100,4500)*np.exp(-T(.14)*30)
stop0,stop1=E['b4']-.05,E['b5c']+.12
air0,air1=S['m1']-.4,S['m3']-.12
prog=[(45,[57,60,64,69]),(41,[57,60,65,69]),(48,[55,60,64,67]),(43,[55,59,62,67])]
t=0;bar=0
while t<D:
    rt,ch=prog[bar%4]
    for s in range(16):
        x=t+s*q/4
        if x>=D:break
        if stop0<=x<stop1:continue
        if air0<=x<air1:
            if s%4==0:add(mu,x,mar(ch[(s//4*3)%4]+12,1.0)*.16)
            continue
        up=x>=stop1
        add(mu,x,mar(ch[[0,2,1,3,2,1,3,2][s%8]]+12+(12 if up and s%4==2 else 0),.35)*(.15 if s%2 else .2))
        if s%2==0:add(mu,x,saw(rt-12+(12 if s%8==6 else 0),.22,700,9)*.2)
        if s%4==0:add(mu,x,kick()*.55)
        if s%8==4:add(mu,x,clap()*.3)
        if s%4==2:add(mu,x,hat(.3))
    t+=4*q;bar+=1
add(mu,air0,pad([57,60,64,71],air1-air0+.5,.8)*.16)
add(mu,S['m3']-.2,pad([60,64,67,72,76],E['m4']-S['m3']+.6,.5)*.13)
add(mu,E['m5']-.05,pad([45,51,57],1.6,.05)*.2)
def riser(d):x=T(d);return noise(d,500,5000)*(x/d)**2*.35+np.sin(2*np.pi*(180*x+260*x**2/d))*(x/d)**2*.12
def siren(d,a):
    x=T(d);f=520+230*np.sin(2*np.pi*.75*x-1.4);p=2*np.pi*np.cumsum(f)/SR;y=np.sin(p)+.45*np.sin(2*p)+.3*np.sin(3*p);return y*np.minimum(1,x/.25)*np.minimum(1,(d-x)/.4)*a
def wind(d,a):
    x=T(d);return noise(d,250,1100)*(.6+.4*np.sin(2*np.pi*.6*x))*np.sin(np.pi*x/d)**.6*a
for e in M['ev']:
    t,n=e['t'],e['n'];
    if n=='whoosh':x=T(.2);add(fx,max(0,t-.1),noise(.2,700,3500)*np.sin(np.pi*x/.2)**2*.12)
    if n=='drop':
        x=T(1.5);add(fx,t,np.sin(2*np.pi*(38*x+9*(1-np.exp(-x*9))))*np.exp(-x*2.6)*.75);add(fx,t+.05,np.sin(2*np.pi*(160*x+240*x**2))*np.exp(-x*2.2)*.13)
    if n=='hit':x=T(.9);add(fx,t,np.sin(2*np.pi*(44*x+6*(1-np.exp(-x*20))))*np.exp(-x*4)*.75);add(fx,t,clap()*.35)
    if n=='siren':add(fx,t,siren(2.9,.085))
    if n=='siren2':add(fx,t,siren(E['b5c']-t+.1,.12))
    if n=='boing':x=T(.5);add(fx,t-.35,np.sin(2*np.pi*(240*x+14*np.sin(2*np.pi*9*x)*np.exp(-x*4)))*np.exp(-x*6)*.25)
    if n=='bark':
        x=T(.16);f=520*np.exp(-x*5)+180;p=2*np.pi*np.cumsum(f)/SR;y=np.sign(np.sin(p))*.5+np.sin(p)+noise(.16,600,2500)*.6
        add(fx,t,sosfilt(butter(2,[350,2600],'band',fs=SR,output='sos'),y)*np.sin(np.pi*x/.16)**.7*.33)
    if n=='tick':x=T(.12);add(fx,t,np.sin(2*np.pi*1900*x)*np.exp(-x*55)*.5);y=T(.5);add(fx,t,np.sin(2*np.pi*(40*y+6*(1-np.exp(-y*20))))*np.exp(-y*7)*.8)
    if n=='moo':
        x=T(1.0);f=150+28*np.sin(np.pi*x/1.0);p=2*np.pi*np.cumsum(f)/SR;y=sum(np.sin(k*p)/k for k in range(1,12));y=sosfilt(butter(2,[180,900],'band',fs=SR,output='sos'),y);add(fx,t,y*np.sin(np.pi*x)**.6*.26)
    if n=='grab':add(fx,t,clap()*.5);add(fx,t,kick()*.7)
    if n=='rip':x=T(.45);add(fx,t,noise(.45,1500,9000)*(np.random.default_rng(1).random(len(x))>.4)*np.exp(-x*5)*.42);add(fx,t,wind(1.6,.4))
    if n=='shine':
        for i,m in enumerate([72,76,79,84,88,91]):add(fx,t+i*.07,mar(m,1.1)*.2)
    if n=='choir':
        for i,m in enumerate([72,79,84]):add(fx,t+i*.05,mar(m,1.4)*.2)
add(fx,S['b5a']-.3,riser(E['b5c']+.1-S['b5a']+.3)*.6)
add(fx,E['b5c']+.1,wind(S['m1']-E['b5c'],.22));add(fx,S['m1']-.3,wind(S['m3']-S['m1'],.12))
x=T(.3);add(fx,D-.45,riser(.45)*.8)
env=np.sqrt(np.convolve(v**2,np.ones(4800)/4800,'same'));duck=1-.55*np.clip(env/.08,0,1)
m=v*1.0+mu*.5*duck+fx*(1-.35*np.clip(env/.08,0,1))*.8
f=int(.03*SR);m[-f:]*=np.linspace(1,0,f)
m=np.tanh(m*1.05);sf.write('mix.wav',m/np.abs(m).max()*.9,SR)
