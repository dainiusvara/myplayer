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
from mood import mood  # mood.py: tempo, chords, quiet windows for this story
MO=mood(S,E,D);bpm=MO['bpm'];q=60/bpm
def saw(m,d,cut=900,dec=6):
    t=T(d);f=hz(m);x=sum(np.sin(2*np.pi*f*k*t)/k for k in range(1,9));return sosfilt(butter(2,cut,'low',fs=SR,output='sos'),x)*np.exp(-t*dec)*np.minimum(1,t/.004)
def pad(ms,d,a=.5):
    t=T(d);x=sum(np.sin(2*np.pi*hz(m)*(1+dt)*t)+.4*np.sin(4*np.pi*hz(m)*(1-dt)*t) for m in ms for dt in(.002,-.002));return x*np.minimum(1,t/a)*np.minimum(1,(d-t)/a)/len(ms)
kick=lambda:(lambda x:np.sin(2*np.pi*(46*x+5*(1-np.exp(-x*32))))*np.exp(-x*12))(T(.28))
hat=lambda a:noise(.05,7000,13000)*np.exp(-T(.05)*80)*a
clap=lambda:noise(.14,1100,4500)*np.exp(-T(.14)*30)
prog=MO['prog'];inw=lambda x,w:any(p<=x<q for p,q in w)
import os
TH=os.path.exists('theme.wav') and not MO.get('own_music')
t=D if TH else 0;bar=0
while t<D:
    rt,ch=prog[bar%4]
    for s in range(16):
        x=t+s*q/4
        if x>=D:break
        if inw(x,MO['stop']):continue
        if inw(x,MO['air']):
            if s%4==0:add(mu,x,mar(ch[(s//4*3)%4]+12,1.0)*.16)
            continue
        up=x>=MO['up']
        if MO.get('dark') and not up:
            if s in(0,3):add(mu,x,np.sin(2*np.pi*(41+3*np.exp(-T(.3)*30))*T(.3))*np.exp(-T(.3)*11)*(.75 if s==0 else .5))
            if s in(4,7,10,12):add(mu,x,mar(ch[(s//3+bar)%4]+12,.4)*.17)
            if s%8==6:add(mu,x,hat(.2))
            continue
        add(mu,x,mar(ch[[0,2,1,3,2,1,3,2][s%8]]+12+(12 if up and s%4==2 else 0),.35)*(.15 if s%2 else .2))
        if s%2==0:add(mu,x,saw(rt-12+(12 if s%8==6 else 0),.22,700,9)*.2)
        if s%4==0:add(mu,x,kick()*.55)
        if s%8==4:add(mu,x,clap()*.3)
        if s%4==2:add(mu,x,hat(.3))
    t+=4*q;bar+=1
for t0,ms,d,g in MO['pads']:add(mu,t0,pad(ms,d,min(.5,d/3))*g)
import os
if MO.get('huss') and os.path.exists('huss.wav'):
    hv,_=sf.read('huss.wav');hv=resample_poly(hv,2,1);low=np.interp(np.arange(0,len(hv),.52),np.arange(len(hv)),hv)
    for b0 in np.arange(0,D,q):
        for a0,b1,g0,big in MO['huss']:
            if a0<=b0<b1 and (g0>0):
                add(fx,b0,hv*g0*rng.uniform(.9,1.05))
                if big:add(fx,b0,low*g0*1.2)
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
    if n=='siren2':add(fx,t,siren(3,.12))
    if n=='boing':x=T(.5);add(fx,t-.35,np.sin(2*np.pi*(240*x+14*np.sin(2*np.pi*9*x)*np.exp(-x*4)))*np.exp(-x*6)*.25)
    if n=='bark':
        x=T(.16);f=520*np.exp(-x*5)+180;p=2*np.pi*np.cumsum(f)/SR;y=np.sign(np.sin(p))*.5+np.sin(p)+noise(.16,600,2500)*.6
        add(fx,t,sosfilt(butter(2,[350,2600],'band',fs=SR,output='sos'),y)*np.sin(np.pi*x/.16)**.7*.33)
    if n=='tick':x=T(.12);add(fx,t,np.sin(2*np.pi*1900*x)*np.exp(-x*55)*.5);y=T(.5);add(fx,t,np.sin(2*np.pi*(40*y+6*(1-np.exp(-y*20))))*np.exp(-y*7)*.8)
    if n=='moo':
        x=T(1.0);f=150+28*np.sin(np.pi*x/1.0);p=2*np.pi*np.cumsum(f)/SR;y=sum(np.sin(k*p)/k for k in range(1,12));y=sosfilt(butter(2,[180,900],'band',fs=SR,output='sos'),y);add(fx,t,y*np.sin(np.pi*x)**.6*.26)
    if n=='drip':
        x=T(.16);f=rng.uniform(500,900);add(fx,t,np.sin(2*np.pi*(f*x+f*4*x**2))*np.exp(-x*26)*.4)
    if n=='squish':x=T(.4);add(fx,t,noise(.4,250,1400)*(.5+.5*np.sin(2*np.pi*22*x))*np.sin(np.pi*x/.4)*.5);add(fx,t+.3,np.sin(2*np.pi*(300*T(.1)+2500*T(.1)**2))*np.exp(-T(.1)*30)*.5)
    if n=='bark2':
        for o in (0,.13):x=T(.1);f=620*np.exp(-x*6)+240;y=np.sin(2*np.pi*np.cumsum(f)/SR);add(fx,t+o,y*np.sin(np.pi*x/.1)*.14)
    if n=='whale':
        x=T(1.1);f=210+130*np.sin(np.pi*x/1.1)**2+8*np.sin(2*np.pi*6*x);p=2*np.pi*np.cumsum(f)/SR;add(fx,t,(np.sin(p)+.4*np.sin(2*p)+.15*np.sin(3*p))*np.sin(np.pi*x/1.1)**.7*.2)
    if n=='pling2':add(fx,t,mar(88+int(rng.integers(0,6)),.2)*.16)
    if n=='pling':
        for i,m in enumerate([79,84]):add(fx,t+i*.08,mar(m,.9)*.3)
    if n=='thud':x=T(.4);add(fx,t,np.sin(2*np.pi*(55*x+5*(1-np.exp(-x*25))))*np.exp(-x*9)*.9);add(fx,t+.07,np.sin(2*np.pi*(55*x+5*(1-np.exp(-x*25))))*np.exp(-x*9)*.7);add(fx,t,clap()*.4)
    if n=='bell':
        x=T(1.6)
        for f,g,dd in((523,.5,2.2),(1046,.35,3),(1254,.3,3.5),(1568,.2,4),(2093,.15,6)):add(fx,t,np.sin(2*np.pi*f*x)*np.exp(-x*dd)*g*.35*np.minimum(1,x/.002))
    if n=='rumble':x=T(1.8);add(fx,t,noise(1.8,35,140)*np.sin(np.pi*x/1.8)**.6*1.3)
    if n=='slide':x=T(2.6);add(fx,t,noise(2.6,900,4200)*np.sin(np.pi*x/2.6)**.5*.13);add(fx,t,np.sin(2*np.pi*(900*x-110*x**2))*np.sin(np.pi*x/2.6)*.05)
    if n in('quack','quackL','quackG'):
        k,du=dict(quack=(1,.2),quackL=(.6,.42),quackG=(.34,.95))[n];x=T(du);f=(330*np.exp(-x/du*.5)+20*np.sin(2*np.pi*28*x))*k;p=2*np.pi*np.cumsum(f)/SR;y=np.sign(np.sin(p))*.6+sum(np.sin(h*p)/h for h in range(1,14))*.6
        y=sosfilt(butter(2,[700*k**.6,2300*k**.6],'band',fs=SR,output='sos'),y);add(fx,t,y*np.minimum(1,x/.012)*np.minimum(1,(du-x)/.05)*(.42 if n=='quack' else .6))
    if n=='honk':
        x=T(.35);f=250+90*(x>.09);p=2*np.pi*np.cumsum(f)/SR;y=sum(np.sin(h*p)/h**.6 for h in range(1,12));add(fx,t,sosfilt(butter(2,[500,1900],'band',fs=SR,output='sos'),y)*np.sin(np.pi*x/.35)**.4*.3)
    if n=='chomp':
        for o in (0,.17,.34):add(fx,t+o,noise(.08,400,3000)*np.exp(-T(.08)*35)*.7)
    if n=='crunch':x=T(.2);add(fx,t,noise(.2,500,5200)*(np.random.default_rng(4).random(len(x))>.55)*np.exp(-x*16)*.95);add(fx,t,np.sin(2*np.pi*62*x)*np.exp(-x*26)*.7)
    if n=='splash':x=T(.8);add(fx,t,noise(.8,500,7000)*np.exp(-x*7)*np.minimum(1,x/.01)*.55);add(fx,t,kick()*.9);[add(fx,t+.18+.09*i,np.sin(2*np.pi*(700+260*(i%3))*T(.07)+30*T(.07)**2)*np.exp(-T(.07)*45)*.25) for i in range(5)]
    if n=='rainbed':x=T(6.0);add(fx,t,noise(6.0,1400,8500)*np.minimum(1,x/.5)*np.minimum(1,(6.0-x)/.5)*.030);add(fx,t,noise(6.0,200,900)*np.minimum(1,x/.5)*np.minimum(1,(6.0-x)/.5)*.03)
    if n=='freeze':x=T(1.1);f=2600*np.exp(-x*2.4)+70;add(fx,t,np.sin(2*np.pi*np.cumsum(f)/SR)*np.exp(-x*3.2)*.34);[add(fx,t+.05*i,mar(96+[0,4,7,11,14][i],.9)*.10) for i in range(5)]
    if n=='clap':add(fx,t,clap()*1.3);add(fx,t+.012,clap()*.8);add(fx,t,kick()*.9)
    if n=='write':x=T(.28);f=1500+900*x/.28;add(fx,t,np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*x/.28)*.10);add(fx,t,noise(.28,2500,7000)*np.sin(np.pi*x/.28)*.12)
    if n=='pop':x=T(.25);add(fx,t,np.sin(2*np.pi*(700*x-900*x**2))*np.exp(-x*22)*.8);add(fx,t,noise(.25,800,7000)*np.exp(-x*28)*.9);add(fx,t,kick()*.9)
    if n=='creak':x=T(.7);f=170+130*x+25*np.sin(2*np.pi*9*x);p=2*np.pi*np.cumsum(f)/SR;add(fx,t,sosfilt(butter(2,[400,2200],'band',fs=SR,output='sos'),np.sign(np.sin(p)))*np.sin(np.pi*x/.7)*.18)
    if n=='crash':x=T(.7);add(fx,t,noise(.7,200,5000)*np.exp(-x*8)*.8);add(fx,t,kick()*.9)
    if n=='gasp':x=T(.45);add(fx,t,noise(.45,900,3800)*np.sin(np.pi*x/.45)**2*.22)
    if n in('boom','thunder'):
        x=T(1.9)
        if n=='boom':add(fx,t,np.sin(2*np.pi*(36*x+10*(1-np.exp(-x*14))))*np.exp(-x*2.6)*1.0);add(fx,t,noise(1.9,60,600)*np.exp(-x*6)*.7)
        else:add(fx,t,noise(1.9,90,2600)*np.exp(-x*3.2)*(.6+.4*np.sin(2*np.pi*7*x))*.4)
    if n in('knock','knockL'):
        g=.8 if n=='knock' else 1.25;x=T(.22);add(fx,t,(np.sin(2*np.pi*(125*x+4*(1-np.exp(-x*60))))*np.exp(-x*26)+noise(.22,300,1800)*np.exp(-x*60)*.8)*g)
        for d,h in((.09,.28),(.19,.14)):add(fx,t+d,np.sin(2*np.pi*120*x)*np.exp(-x*22)*g*h)
    if n=='rattle':
        for i in range(9):add(fx,t+i*.055,noise(.04,900,5000)*np.exp(-T(.04)*70)*.55)
    if n=='tock':x=T(.09);add(fx,t,np.sin(2*np.pi*1500*x)*np.exp(-x*70)*.35)
    if n=='ghost':x=T(.9);f=520+90*np.sin(2*np.pi*1.6*x)+14*np.sin(2*np.pi*6*x);add(fx,t,np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*x/.9)*.13)
    if n=='drone':x=T(2.2);add(fx,t,(np.sin(2*np.pi*55*x)+.7*np.sin(2*np.pi*58.3*x)+.4*np.sin(2*np.pi*82*x))*np.sin(np.pi*x/2.2)*.26)
    if n=='heart':
        for d,h in((0,.95),(.16,.65)):x=T(.2);add(fx,t+d,np.sin(2*np.pi*(48*x+2*(1-np.exp(-x*40))))*np.exp(-x*16)*h)
    if n=='shutter':
        for d in(0,.07):add(fx,t+d,noise(.05,1800,9000)*np.exp(-T(.05)*70)*1.0)
        x=T(.8);add(fx,t+.05,np.sin(2*np.pi*(2400*x+900*x**2))*np.exp(-x*5)*.05)
    if n=='slidep':x=T(.5);add(fx,t,noise(.5,1500,6000)*np.sin(np.pi*x/.5)*.3)
    if n=='mbark':
        x=T(.18);f=430*np.exp(-x*5)+150;p=2*np.pi*np.cumsum(f)/SR;add(fx,t,sosfilt(butter(2,650,'low',fs=SR,output='sos'),np.sign(np.sin(p))+np.sin(p))*np.sin(np.pi*x/.18)**.7*.2)
    if n=='birds':
        for i in range(6):x=T(.12);add(fx,t+i*.21,np.sin(2*np.pi*(2600*x+(3000 if i%2 else -2500)*x**2))*np.sin(np.pi*x/.12)*.09)
    if n in('growl','growlL'):
        d=.9 if n=='growl' else 1.7;x=T(d);f=62+14*np.sin(np.pi*x/d);p=2*np.pi*np.cumsum(f)/SR;y=sum(np.sin(h*p)/h**.7 for h in range(1,16))*(1+.7*np.sign(np.sin(2*np.pi*23*x)));add(fx,t,sosfilt(butter(2,[70,620],'band',fs=SR,output='sos'),y)*np.sin(np.pi*x/d)**.7*(.16 if n=='growl' else .26))
    if n=='squeak':x=T(.28);add(fx,t,np.sin(2*np.pi*(1900*x+1500*np.sin(2*np.pi*3*x)/20))*np.sin(np.pi*x/.28)*.16)
    if n=='whimper':
        for o in(0,.38,.72):x=T(.3);add(fx,t+o,np.sin(2*np.pi*(430*x-190*x**2)+1.4*np.sin(2*np.pi*9*x))*np.sin(np.pi*x/.3)*.24)
    if n=='scream':
        for i in range(5):x=T(.8);f=(620+130*i)*(1+.12*np.sin(np.pi*x/.8)+.015*np.sin(2*np.pi*(7+i)*x));y=np.sin(2*np.pi*np.cumsum(f)/SR);add(fx,t+i*.04,(y+.4*np.sin(4*np.pi*np.cumsum(f)/SR))*np.sin(np.pi*x/.8)**.6*.05)
    if n=='beep':x=T(.09);add(fx,t,np.sign(np.sin(2*np.pi*1100*x))*np.exp(-x*22)*.13)
    if n=='beepH':x=T(.16);add(fx,t,np.sign(np.sin(2*np.pi*1650*x))*np.exp(-x*14)*.17)
    if n=='sneeze':x=T(.5);add(fx,t,noise(.5,900,6000)*np.exp(-x*9)*np.minimum(1,x/.01)*.8);add(fx,t-.25,noise(.25,500,2500)*np.linspace(0,1,int(.25*SR))**2*.25)
    if n=='piano':
        for i,m in enumerate([60,67,72,76,79]):x=T(2.4);f=hz(m);add(fx,t+i*.09,sum(np.sin(2*np.pi*f*h*x)/h**1.7*np.exp(-x*(1.3+.5*h)) for h in range(1,6))*np.minimum(1,x/.004)*.16)
    if n in('whis1','whis2','whis3'):
        # our own whistle: a plain do re mi fa sol la si, the last note falls away. loud = far (echo), quiet = close (dry)
        g,ec=dict(whis1=(.50,.55),whis2=(.20,.35),whis3=(.055,.04))[n];st=.205;y=np.zeros(int(2.6*SR))
        for i,m in enumerate([84,86,88,89,91,93,95]):
            d=st*1.12 if i<6 else .95;x=T(d);f=hz(m)*(1+.012*np.exp(-x*30)*-1+.006*np.sin(2*np.pi*5.6*x)*np.minimum(1,x/.12))*(1 if i<6 else 1-.05*(x/d)**2);w=np.sin(2*np.pi*np.cumsum(f)/SR)+.05*np.sin(4*np.pi*np.cumsum(f)/SR);w=w*np.minimum(1,x/.025)*np.minimum(1,(d-x)/(.03 if i<6 else .6))+sosfilt(butter(2,[1500,5200],'band',fs=SR,output='sos'),rng.standard_normal(len(x)))*.035*np.minimum(1,x/.02)*np.minimum(1,(d-x)/.05);q0=int(i*st*SR);y[q0:q0+len(w)]+=w[:len(y)-q0]
        add(fx,t,y*g)
        for q1 in range(1,6):add(fx,t+q1*.17,y*g*ec*.62**(q1-1))
    if n=='step':x=T(.07);add(fx,t,(noise(.07,180,1500)*np.exp(-x*75)*.30+np.sin(2*np.pi*70*x)*np.exp(-x*55)*.25))
    if n=='grab':add(fx,t,clap()*.5);add(fx,t,kick()*.7)
    if n=='rip':x=T(.45);add(fx,t,noise(.45,1500,9000)*(np.random.default_rng(1).random(len(x))>.4)*np.exp(-x*5)*.42);add(fx,t,wind(1.6,.4))
    if n=='shine':
        for i,m in enumerate([72,76,79,84,88,91]):add(fx,t+i*.07,mar(m,1.1)*.2)
    if n in('fw','fw2'):
        g=1 if n=='fw' else .55;x=T(1.5);add(fx,t,np.sin(2*np.pi*(48*x+7*(1-np.exp(-x*22))))*np.exp(-x*5)*.55*g);add(fx,t,noise(1.5,300,2600)*np.exp(-x*7)*.34*g);cr=noise(1.5,2500,9000)*(rng.random(len(x))>.985)*6;add(fx,t+.12,sosfilt(butter(2,[1800,9000],'band',fs=SR,output='sos'),cr)*np.sin(np.pi*x/1.5)*.20*g)
    if n=='snore':
        for o,lo,hi in((0,120,700),(.55,500,1900)):x=T(.5);add(fx,t+o,noise(.5,lo,hi)*(.6+.4*np.sign(np.sin(2*np.pi*27*x)))*np.sin(np.pi*x/.5)*.2)
    if n=='slurp':x=T(.45);f=900*np.exp(-x*4.5)+120;add(fx,t,np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*x/.45)**.6*.3);add(fx,t,noise(.45,400,3000)*(x/.45)**2*.3)
    if n=='rew':
        for i in range(14):x=T(.05);add(fx,t+i*.055,np.sin(2*np.pi*(1500-60*i)*x)*np.exp(-x*60)*.3)
        x=T(.9);f=900-700*x;add(fx,t,np.sin(2*np.pi*np.cumsum(f)/SR)*np.sin(np.pi*x/.9)*.07)
    if n=='cheer':
        for i in range(7):x=T(1.1);f=(330+75*i)*(1+.25*np.sin(np.pi*np.minimum(1,x/.7))+.01*np.sin(2*np.pi*(6+i)*x));y=np.sin(2*np.pi*np.cumsum(f)/SR);add(fx,t+i*.03,(y+.5*np.sin(4*np.pi*np.cumsum(f)/SR))*np.sin(np.pi*x/1.1)**.5*.04)
        add(fx,t,noise(1.3,700,3600)*np.sin(np.pi*T(1.3)/1.3)**.6*.10)
    if n=='choir':
        for i,m in enumerate([72,79,84]):add(fx,t+i*.05,mar(m,1.4)*.2)
for t0,d,g in MO['risers']:add(fx,t0,riser(d)*g)
for t0,d,g in MO['winds']:add(fx,t0,wind(d,g))
x=T(.3);add(fx,D-.45,riser(.45)*.8)
env=np.sqrt(np.convolve(v**2,np.ones(4800)/4800,'same'));duck=1-.55*np.clip(env/.08,0,1)
bed=0
if TH:  # the Loopzy theme under every video, about 14.5 dB under the voice; silent in MO['stop'], louder after MO['up']
    th,_=sf.read('theme.wav');th=np.tile(th,int(np.ceil(N/len(th))))[:N];g=np.ones(N)
    for p0,p1 in MO['stop']:g[max(0,int(p0*SR)):int(min(D,p1)*SR)]=0
    g[int(min(D,MO['up'])*SR):]*=1.35;k=int(.12*SR);g=np.convolve(g,np.ones(k)/k,'same')
    vr=np.sqrt((v[abs(v)>.01]**2).mean());bed=th*g*vr*.19/np.sqrt((th**2).mean())
m=v*1.0+bed+mu*.5*duck+fx*(1-.35*np.clip(env/.08,0,1))*.8
f=int(.03*SR);m[-f:]*=np.linspace(1,0,f)
m=np.tanh(m*1.05);sf.write('mix.wav',m/np.abs(m).max()*.9,SR)
