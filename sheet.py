import sys,base64,io,time
from playwright.sync_api import sync_playwright
from PIL import Image
with sync_playwright() as p:
    b=p.chromium.launch(args=['--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist'])
    pg=b.new_page(viewport=dict(width=1080,height=1920));pg.on('console',lambda m:print(m.text[:300]));pg.on('pageerror',lambda m:print('ERR',m))
    pg.goto('file:///home/claude/g/i.html');pg.wait_for_function('window.READY',timeout=60000)
    M=pg.evaluate('META');print(M['dur'])
    ts=[float(x) for x in sys.argv[2:]]
    if not ts:
        s=M['shots']+[M['dur']]
        for a,c in zip(s,s[1:]): ts+=[a+(c-a)*.3,a+(c-a)*.85]
    t0=time.time();im=[]
    for t in ts: im.append(Image.open(io.BytesIO(base64.b64decode(pg.evaluate(f'frame({t})').split(',')[1]))).resize((270,480)))
    print('s/frame',(time.time()-t0)/len(ts))
    n=8
    for k in range(0,len(im),n*2):
        q=im[k:k+n*2];S=Image.new('RGB',(270*n,480*((len(q)+n-1)//n)))
        for i,x in enumerate(q):S.paste(x,(i%n*270,i//n*480))
        S.save(f'{sys.argv[1]}{k//(n*2)}.jpg')
