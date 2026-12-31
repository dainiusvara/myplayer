import base64,io,json
from playwright.sync_api import sync_playwright
from PIL import Image
L={l['id']:l for l in json.load(open('lines.json'))['lines']}
with sync_playwright() as p:
    b=p.chromium.launch(args=['--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']);pg=b.new_page();pg.on('pageerror',lambda m:print('ERR',m));pg.goto('file:///home/claude/g/i.html');pg.wait_for_function('window.READY')
    pg.evaluate("window.PHOTOMODE=1");im=Image.open(io.BytesIO(base64.b64decode(pg.evaluate("frame(.5)").split(',')[1])));im.crop((0,420,1080,1500)).resize((768,768)).save('photo.jpg',quality=92)
