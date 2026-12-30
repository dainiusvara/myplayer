import sys,base64,subprocess,os
from playwright.sync_api import sync_playwright
k,n=int(sys.argv[1]),int(sys.argv[2])
with sync_playwright() as p:
    b=p.chromium.launch(args=['--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist'])
    pg=b.new_page();pg.goto('file:///home/claude/g/i.html');pg.wait_for_function('window.READY')
    N=round(pg.evaluate('META.dur')*30);a,z=N*k//n,N*(k+1)//n
    f=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','image2pipe','-c:v','mjpeg','-framerate','30','-i','-','-vf','scale=out_color_matrix=bt709:out_range=tv,format=yuv420p','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-c:v','libx264','-crf','18','-preset','veryfast',f'p{k}.tmp.mp4'],stdin=subprocess.PIPE)
    for i in range(a,z): f.stdin.write(base64.b64decode(pg.evaluate(f'frame({i/30})').split(',')[1]))
    f.stdin.close();assert f.wait()==0;os.rename(f'p{k}.tmp.mp4',f'p{k}.mp4')
