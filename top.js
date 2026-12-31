import * as T from 'three';
import {RoundedBoxGeometry as RB} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
import {mergeGeometries} from 'three/examples/jsm/utils/BufferGeometryUtils.js';
import D from './lines.json';
const W=1080,H=1920,L=Object.fromEntries(D.lines.map(l=>[l.id,l]));
const S=id=>L[id].s,E=id=>L[id].e;
const cl=(x,a=0,b=1)=>Math.max(a,Math.min(b,x)),lerp=(a,b,k)=>a+(b-a)*k,sm=k=>{k=cl(k);return k*k*(3-2*k)};
const PI=Math.PI,sin=Math.sin;
const R=new T.WebGLRenderer({antialias:true,preserveDrawingBuffer:true});R.setSize(W,H);R.shadowMap.enabled=true;R.shadowMap.type=T.PCFShadowMap;
const sc=new T.Scene(),cam=new T.PerspectiveCamera(38,W/H,.05,120);
const hemi=new T.HemisphereLight(0xffffff,0xb9a58f,1.9);sc.add(hemi);
const sun=new T.DirectionalLight(0xfff2d8,2.3);sun.position.set(6,12,9);sun.castShadow=true;sun.shadow.mapSize.set(2048,2048);
Object.assign(sun.shadow.camera,{left:-9,right:9,top:9,bottom:-9,near:1,far:40});sun.shadow.bias=-.0006;sun.shadow.normalBias=.03;sc.add(sun);
const RICH=m=>{m.onBeforeCompile=s=>{s.vertexShader=s.vertexShader.replace('#include <common>','#include <common>\nvarying vec3 vOP;').replace('#include <begin_vertex>','#include <begin_vertex>\nvOP=position;');
 s.fragmentShader=s.fragmentShader.replace('#include <common>',`#include <common>
 varying vec3 vOP;float hh(vec3 p){p=fract(p*.3183+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
 float nn(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(hh(i),hh(i+vec3(1,0,0)),f.x),mix(hh(i+vec3(0,1,0)),hh(i+vec3(1,1,0)),f.x),f.y),mix(mix(hh(i+vec3(0,0,1)),hh(i+vec3(1,0,1)),f.x),mix(hh(i+vec3(0,1,1)),hh(i+vec3(1,1,1)),f.x),f.y),f.z);}`)
 .replace('#include <color_fragment>',`#include <color_fragment>
 {float fa=clamp(14./length(vViewPosition),0.,1.);float g=nn(vOP*5.)*.6+nn(vOP*vec3(42.,42.,42.))*.4*fa+.2*(1.-fa);diffuseColor.rgb*=.90+.19*g;}`)
 .replace('#include <opaque_fragment>',`{float rm=pow(1.-clamp(dot(normalize(vViewPosition),normal),0.,1.),3.);outgoingLight+=rm*(diffuseColor.rgb*.55+.10)*(.45+.55*normal.y);}
 #include <opaque_fragment>`)};return m};
const mats={},M=c=>mats[c]??=RICH(new T.MeshLambertMaterial({color:c}));
function box(p,w,h,d,c,x=0,y=0,z=0,r=.06){const m=new T.Mesh(r?new RB(w,h,d,3,Math.min(r,w/2.1,h/2.1,d/2.1)):new T.BoxGeometry(w,h,d),typeof c=='object'?c:M(c));m.position.set(x,y,z);m.castShadow=m.receiveShadow=true;p.add(m);return m}
function geo(p,g,c,x,y,z){const m=new T.Mesh(g,M(c));m.position.set(x,y,z);m.castShadow=m.receiveShadow=true;p.add(m);return m}
function tex(w,h,f){const c=document.createElement('canvas');c.width=w;c.height=h;f(c.getContext('2d'),w,h);const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=4;return t}
function sign(p,w,h,x,y,z,f){const m=new T.Mesh(new T.PlaneGeometry(w,h),new T.MeshLambertMaterial({map:tex(512,Math.round(512*h/w),f),transparent:true}));m.position.set(x,y,z);p.add(m);return m}
// faces
const fc={};
function face(eye,ex,mouth,blink,skin='#f6c9a0',gx=0,gy=0){const k=[eye,ex,mouth,blink,skin,gx,gy].join();if(fc[k])return fc[k];
 return fc[k]=new T.MeshLambertMaterial({transparent:true,depthWrite:false,map:tex(768,768,g=>{g.scale(3,3);
  const big=ex=='shock'?1.22:ex=='scream'?1.38:ex=='fear'?1.26:ex=='cry'?1.12:1;g.lineCap='round';
  for(const x of[76,180]){
   if(ex=='joy'){g.strokeStyle='#2b2033';g.lineWidth=11;g.beginPath();g.arc(x,122,24,1.12*PI,1.88*PI);g.stroke()}
   else if((blink&&ex!='shock'&&ex!='scream'&&ex!='joy')||ex=='shut'||ex=='brave'){g.strokeStyle='#2b2033';g.lineWidth=9;g.beginPath();g.arc(x,104,22,.15*PI,.85*PI);g.stroke()}
   else{g.fillStyle='#fff';g.beginPath();g.ellipse(x,108,28*big,35*big,0,0,7);g.fill();
    const pr=ex=='shock'?12:ex=='scream'?8:ex=='fear'?9:ex=='sus'?17:ex=='cry'?24:22,ox=x;{const x=ox+gx*9;{g.translate(0,gy*8);const q=g.createRadialGradient(x,120,2,x,112,pr*1.2);q.addColorStop(0,'#ffffffcc');q.addColorStop(.25,eye);q.addColorStop(.8,eye);q.addColorStop(1,'#1a1420');g.fillStyle=q}g.beginPath();g.ellipse(x,112,pr,pr*1.2,0,0,7);g.fill();
    g.fillStyle='#17101f';g.beginPath();g.ellipse(x,112,pr*.6,pr*.75,0,0,7);g.fill();
    g.fillStyle='#fff';g.beginPath();g.arc(x+8,101,7,0,7);g.fill();g.beginPath();g.arc(x-8,122,3.2,0,7);g.fill();if(ex=='cry'){g.globalAlpha=.55;g.beginPath();g.ellipse(x,126,16,6,0,0,7);g.fill();g.globalAlpha=1}g.translate(0,-gy*8)}g.strokeStyle='#2b2033';g.lineWidth=6;g.beginPath();g.ellipse(x,108,28*big,35*big,0,1.12*PI,1.88*PI);g.stroke()}
   if(ex=='sus'){g.fillStyle=skin;g.fillRect(x-34,66,68,30);g.strokeStyle='#2b2033';g.lineWidth=8;g.beginPath();g.moveTo(x-30,96);g.lineTo(x+30,96);g.stroke()}const s=x<128?1:-1;g.strokeStyle='#3a2618';g.lineWidth=10;g.beginPath();
   const o=ex=='fear'?[4,-26]:ex=='cry'?[4,-24]:ex=='joy'?[-16,-18]:ex=='strain'?[4,22]:ex=='scream'?[-14,-34]:ex=='sus'?[2,14]:ex=='sad'?[-2,-16]:ex=='shock'?[-20,-24]:ex=='smug'?[-4,2]:[-8,-10];
   g.moveTo(x-24*s,62+o[0]);g.lineTo(x+22*s,62+o[1]);g.stroke()}
  g.fillStyle='#ff8f9a88';for(const x of[38,218]){g.beginPath();g.ellipse(x,158,18,11,0,0,7);g.fill()}
  if(ex=='cry'){g.fillStyle='#6fd0ffdd';for(const x of[64,192]){g.beginPath();g.moveTo(x-9,140);g.quadraticCurveTo(x-14,200,x-10,250);g.lineTo(x+10,250);g.quadraticCurveTo(x+13,200,x+8,140);g.fill()}}if(ex=='fear'||ex=='strain'){g.fillStyle='#8fdcffee';for(const[x,y]of[[24,60],[232,84]]){g.beginPath();g.ellipse(x,y,7,12,0,0,7);g.fill()}}if(ex=='strain'){g.fillStyle='#ff3a3a44';for(const x of[56,200]){g.beginPath();g.ellipse(x,160,40,24,0,0,7);g.fill()}}if(ex=='sad'){g.fillStyle='#5cc3ff';g.beginPath();g.ellipse(64,160,8,13,0,0,7);g.fill()}
  g.fillStyle='#5a1a2a';g.strokeStyle='#5a1a2a';g.lineWidth=9;g.beginPath();
  if(ex=='huss'||(ex=='strain'&&mouth)){g.ellipse(128,196,24,30,0,0,7);g.fill();g.fillStyle='#ff7c8c';g.beginPath();g.ellipse(128,214,15,9,0,0,7);g.fill()}
  else if(ex=='strain'){g.fillStyle='#fff';g.fillRect(98,184,60,20);g.strokeRect(98,184,60,20);for(const x of[113,128,143]){g.lineWidth=3;g.beginPath();g.moveTo(x,184);g.lineTo(x,204);g.stroke()}}
  else if(ex=='fear'&&!mouth){g.moveTo(98,200);for(let i=0;i<=6;i++)g.lineTo(98+i*10,200+(i%2?-7:5));g.stroke()}
  else if(ex=='cry'){g.ellipse(128,204,30,mouth?26:18,0,PI,2*PI);g.fill();g.fillStyle='#ff7c8c';g.beginPath();g.ellipse(128,202,16,6,0,PI,2*PI);g.fill()}
  else if(ex=='joy'){g.beginPath();g.arc(128,176,36,0,PI);g.closePath();g.fill();g.fillStyle='#fff';g.fillRect(100,177,56,9);g.fillStyle='#ff7c8c';g.beginPath();g.ellipse(128,203,16,8,0,0,7);g.fill()}
  else if(ex=='scream'){g.ellipse(128,200,34,36,0,0,7);g.fill();g.fillStyle='#fff';g.beginPath();g.ellipse(128,174,24,8,0,0,7);g.fill();g.fillStyle='#ff7c8c';g.beginPath();g.ellipse(128,222,20,11,0,0,7);g.fill()}
  else if(ex=='sus'&&!mouth){g.moveTo(108,196);g.quadraticCurveTo(128,186,150,194);g.stroke()}
  else if(mouth){g.ellipse(128,190,mouth==2?25:20,mouth==2?26:13,0,0,7);g.fill();if(mouth==2){g.fillStyle='#fff';g.beginPath();g.ellipse(128,174,17,7,0,0,7);g.fill()}g.fillStyle='#ff7c8c';g.beginPath();g.ellipse(128,mouth==2?204:196,14,mouth==2?9:5,0,0,7);g.fill()}
  else if(ex=='shock'){g.ellipse(128,196,17,23,0,0,7);g.fill()}
  else if(ex=='sad'){g.arc(128,214,24,1.2*PI,1.8*PI);g.stroke()}
  else if(ex=='flat'||ex=='brave'){g.moveTo(106,192);g.lineTo(150,192);g.stroke()}
  else if(ex=='smug'){g.moveTo(104,190);g.quadraticCurveTo(136,206,156,180);g.stroke()}
  else{g.arc(128,172,30,.15*PI,.85*PI);g.stroke()}
 })})}
let seed=1;
function person(p,o){const g=new T.Group();g.rotation.order='YXZ';p.add(g);const id=seed++;const B=(c)=>new T.MeshBasicMaterial({color:c});
 const b=new T.Group();g.add(b);
 const limb=(x,y,w,h,d,c,c2)=>{const q=new T.Group();q.position.set(x,y,0);b.add(q);box(q,w,h,d,c,0,-h/2,0,.08);if(c2){box(q,w*1.04,h*.3,d*1.12,c2,0,-h*.87,d*.05,.07);if(y>1){const sg=x<0?1:-1;box(q,.09,.17,.11,c2,sg*w*.52,-h*.80,d*.28,.04);for(let i=-1;i<2;i++)box(q,.012,.1,.012,0x7a4a38,i*.06,-h*.95,d*.615,0);box(q,w*1.1,.07,d*1.1,c,0,-h*.70,0,.03)}else{box(q,w*1.09,.07,d*1.2,0xf2f2f6,0,-h*.985,d*.06,.03);for(let i=0;i<2;i++)box(q,w*.5,.025,.03,0xffffff,0,-h*.80-i*.07,d*.62,.01);box(q,w*1.06,.05,d*1.06,new T.Color(c).multiplyScalar(.8).getHex(),0,-h*.69,0,.02)}}return q};
 const boots=[];const lL=limb(-.2,.62,.34,.62,.38,o.pants,o.shoe||0xffffff),lR=limb(.2,.62,.34,.62,.38,o.pants,o.shoe||0xffffff);
 box(b,.86,.74,.5,o.shirt,0,.95,0,.12);
 if(o.dress)box(b,.98,.34,.62,o.shirt,0,.6,0,.1);
 if(o.stripe)box(b,.875,.16,.515,o.stripe,0,.95,0,.06);
 if(o.star){sign(b,.4,.4,0,1,.262,(c)=>{c.translate(256,256);c.fillStyle='#ffe45c';c.beginPath();for(let i=0;i<10;i++){const r=i%2?100:240;c.lineTo(r*sin(i*PI/5),-r*Math.cos(i*PI/5))}c.fill()})}
 if(o.apron)box(b,.6,.7,.06,0xffffff,0,.85,.25,.03);
 if(o.sash){const s=box(b,.16,1.0,.54,0xe23b4e,0,.96,.0,.03);s.rotation.z=.75;s.scale.y=.95}
 if(o.boots)for(const q of[lL,lR]){box(q,.42,.26,.5,0x3b4260,0,-.52,.03,.06);box(q,.44,.07,.52,B(0x3df0ff),0,-.6,.03,.02);box(q,.44,.04,.52,B(0x3df0ff),0,-.42,.03,.01)}
 const aL=limb(-.56,1.28,.25,.72,.3,o.shirt,o.skin),aR=limb(.56,1.28,.25,.72,.3,o.shirt,o.skin);
 const h=new T.Group();h.position.y=1.34;b.add(h);box(h,1.0,.92,.88,o.skin,0,.47,0,.16);
 const f=new T.Mesh(new T.PlaneGeometry(.9,.84),face(o.eye,'happy',0,0));f.position.set(0,.45,.446);h.add(f);
 for(const x of[-.53,.53])box(h,.12,.24,.2,o.skin,x,.42,0,.05);box(h,.13,.12,.1,o.skin,0,.36,.47,.04);box(b,.87,.09,.52,0x2a2233,0,.63,0,.03);box(b,.14,.1,.54,0xd9c27a,0,.63,0,.02);
 if(o.hood){box(b,.9,.26,.62,o.shirt,0,1.3,-.06,.12);box(b,.5,.22,.08,o.dark,0,.79,.24,.05);for(const x of[-.1,.1])box(b,.035,.26,.03,0xffffff,x,1.12,.262,.01)}
 if(o.shades){box(h,.42,.22,.07,0x14121c,-.23,.5,.47,.05);box(h,.42,.22,.07,0x14121c,.23,.5,.47,.05);box(h,.2,.05,.06,0x14121c,0,.55,.47,.01)}
 const hc=o.hair,hd=new T.Color(hc).multiplyScalar(.82).getHex(),hl=new T.Color(hc).lerp(new T.Color(0xffffff),.12).getHex();for(const x of[-1,1])box(h,.05,.13,.1,new T.Color(o.skin).multiplyScalar(.82).getHex(),x*.585,.42,.02,.02);if(!o.hood)box(b,.5,.09,.53,new T.Color(o.shirt).lerp(new T.Color(0xffffff),.35).getHex(),0,1.3,0,.04);if(o.style=='short'||o.style=='long'||o.style=='bun'||o.style=='pig'){const el=(x,y,z,a,b2,c,rz,rx,col)=>{const m=geo(h,new T.SphereGeometry(1,18,14),col,x,y,z);m.scale.set(a,b2,c);m.rotation.set(rx,0,rz);return m};const up=o.cap?0:1;
  for(let i=0;i<7;i++){const x=-.45+i*.15;el(x,.90-.02*Math.abs(i-3)+(i%2)*.02,.44,.12,.15+.025*(i%3),.10,.42-.13*i*.7,-.1,i%2?hc:hd)}for(const s of[-1,1])for(let i=0;i<3;i++)el(s*.53,.80-.04*i,.30-.26*i,.075,.25,.16,s*.08,0,i%2?hd:hc);
  if(up&&o.style=='short'){for(let i=0;i<8;i++)el(-.36+(i%4)*.24,1.04+.04*(i%2),.22-.42*Math.floor(i/4),.19,.13,.27,.25-.15*(i%4),.15,[hc,hd,hc][i%3]);el(.16,1.18,.30,.17,.12,.24,-.35,-.5,hc);el(.32,1.12,.24,.13,.10,.2,-.7,-.4,hc)}}
 if(o.style=='short'){box(h,1.08,.3,.96,hc,0,.9,-.02,.12);box(h,1.08,.6,.3,hc,0,.68,-.36,.1);const q=box(h,.5,.24,.3,hc,.2,1.04,.3,.1);q.rotation.z=.25}
 if(o.style=='spike'){box(h,1.06,.24,.94,hc,0,.9,-.02,.1);for(let i=0;i<4;i++){const q=box(h,.24,.4,.5,hc,-.38+i*.25,1.1,0,.08);q.rotation.z=.3-.2*i}}
 if(o.style=='long'){box(h,1.1,.28,.98,hc,0,.92,-.02,.13);box(h,1.1,1.25,.32,hc,0,.36,-.38,.12);box(h,.2,.95,.6,hc,-.5,.46,-.12,.08);box(h,.2,.95,.6,hc,.5,.46,-.12,.08)}
 if(o.style=='bun'){box(h,1.08,.28,.96,hc,0,.92,-.02,.13);box(h,1.08,.6,.3,hc,0,.66,-.36,.1);box(h,.46,.42,.46,hc,0,1.22,-.1,.18)}
 if(o.style=='pig'){box(h,1.08,.28,.96,hc,0,.92,-.02,.13);box(h,1.06,.5,.3,hc,0,.7,-.36,.1);box(h,.3,.6,.32,hc,-.66,.5,-.1,.12);box(h,.3,.6,.32,hc,.66,.5,-.1,.12)}
 if(o.hat=='top'){box(h,1.3,.1,1.2,0x2b2440,0,.98,0,.04);box(h,.86,.72,.8,0x2b2440,0,1.36,0,.06);box(h,.88,.16,.82,0xe23b4e,0,1.1,0,.03)}
 if(o.hat=='chef'){box(h,.94,.3,.84,0xffffff,0,1.0,0,.06);box(h,1.16,.44,1.06,0xffffff,0,1.32,0,.2)}
 if(o.cap){box(h,1.12,.22,1.0,0xffffff,0,.98,0,.09);const a=box(h,.95,.42,.86,0x3a8dff,0,1.2,0,.16);const b2=box(h,.62,.4,.6,0x3a8dff,.2,1.46,0,.16);b2.rotation.z=-.5;const c3=box(h,.36,.55,.36,0x3a8dff,.56,1.42,0,.13);c3.rotation.z=-1.9;geo(h,new T.SphereGeometry(.15,16,12),0xffe45c,.84,1.28,0)}
 if(o.glass){for(const x of[-.2,.2]){const r=geo(h,new T.TorusGeometry(.16,.025,8,24),0x3a2a55,x,.47,.47)}box(h,.1,.03,.03,0x3a2a55,0,.48,.48,0)}
 if(o.stache)box(h,.42,.1,.08,hc,0,.28,.46,.04);
 g.visible=false;
 return{g,h,aL,aR,lL,lR,b,o,set(a={}){const t=NOW;const d={x:0,y:0,z:0,ry:0,rx:0,s:1,ex:'happy',talk:0,aL:0,aR:0,aLz:-.06,aRz:.06,lL:0,lR:0,hx:0,hy:0,hz:0,walk:0,gx:0,gy:0,...a};
  g.visible=true;const br=1+.012*sin(t*4+id);g.position.set(d.x,d.y,d.z);g.rotation.set(d.rx,d.ry,0);g.scale.setScalar(d.s);b.scale.y=br;
  if(d.walk){const w=sin(t*11+id)*.65*d.walk;d.lL+=w;d.lR-=w;d.aL-=w*.8;d.aR+=w*.8;g.position.y+=Math.abs(sin(t*11+id))*.06*d.s}
  aL.rotation.set(-d.aL,0,d.aLz);aR.rotation.set(-d.aR,0,d.aRz);lL.rotation.x=-d.lL;lR.rotation.x=-d.lR;
  const e=D.env[Math.floor(t*30)]||0,m=d.m??(d.talk?(e>.14?2:e>.035?1:0):0);
  h.rotation.set(d.hx+(d.talk?e*.25:0),d.hy,d.hz+sin(t*1.7+id)*.025);
  const bl=((t+id*.73)%2.7)<.1&&!d.nob&&d.ex!='flat';f.material=face(o.eye,d.ex,m,bl?1:0,'#'+o.skin.toString(16).padStart(6,'0'),Math.round(d.gx*3)/3,Math.round(d.gy*3)/3)}}}
const SK=[0xf6c9a0,0xc98a5a,0x8d5a3b,0xffdcc0];
const OUT={
 milo:{skin:SK[0],hair:0x7a3f1d,style:'short',shirt:0x2f8cff,dark:0x1f6fd6,hood:1,stripe:0xffffff,pants:0x34406b,eye:'#3b7a3a',shoe:0xff5a4a},
 pj:{skin:SK[0],hair:0x7a3f1d,style:'short',shirt:0x3a8dff,stripe:0xffe45c,pants:0x3a8dff,eye:'#3b7a3a',shoe:0xffffff,cap:1},
 fake:{skin:0xd98a45,hair:0x8a4f24,style:'none',shirt:0xd98a45,pants:0xd98a45,eye:'#ff3030',shoe:0xfff3e0},
 twin:{skin:SK[0],hair:0x7a3f1d,style:'short',shirt:0xfff3d6,dark:0xe9cf8a,hood:1,stripe:0xffb52e,pants:0xd9b56a,eye:'#3b7a3a',shoe:0xffffff},
 rich:{skin:SK[3],hair:0xf0c04a,style:'spike',shirt:0xf4f4ff,stripe:0xffc93d,pants:0x5b3f9c,eye:'#3d7fc8',shades:1,boots:1},
 gran:{skin:SK[3],hair:0xd9d9e6,style:'bun',shirt:0xb06ad6,dress:1,pants:0xe8c8a8,eye:'#3d5fa8',glass:1,shoe:0xff9ec8},
 dad:{skin:SK[0],hair:0x4a2a1a,style:'short',shirt:0x7fb8ff,stripe:0xffffff,pants:0x7fb8ff,eye:'#5b3418',stache:1},
 pip:{skin:SK[1],hair:0x24170f,style:'spike',shirt:0xffb21f,pants:0x3a7d5c,eye:'#5b3418'},
 teach:{skin:SK[3],hair:0xb5522b,style:'bun',shirt:0x8a56d8,pants:0x4b3a6e,dress:1,glass:1,eye:'#3d5fa8',shoe:0x4b2a2a},
 baker:{skin:SK[0],hair:0x5a4030,style:'none',hat:'chef',shirt:0xe9eef5,pants:0x6a7284,apron:1,stache:1,eye:'#5b3418',shoe:0x333333},
 mayor:{skin:SK[3],hair:0x9a9aa8,style:'none',hat:'top',shirt:0x3c4a82,pants:0x2b2440,sash:1,stache:1,eye:'#3d5fa8',shoe:0x222222},
 mom:{skin:SK[0],hair:0x8b4a22,style:'long',shirt:0xff7f8f,pants:0x5470a8,eye:'#3b7a3a',shoe:0xffffff},
 momc:{skin:SK[0],hair:0x8b4a22,style:'long',shirt:0xd8a060,dark:0xb8803c,hood:1,pants:0x3a4a78,eye:'#3b7a3a',shoe:0x6a3a2a},
 luna:{skin:0xdfe3ff,hair:0xb9a6ff,style:'long',shirt:0x2a2f6b,dress:1,star:1,pants:0xcfd6ff,eye:'#8a5bff',shoe:0xffe45c},
 girl:{skin:SK[2],hair:0x1d1420,style:'pig',shirt:0xff5fa8,pants:0x5a3f9c,eye:'#4a2a16'},
 man:{skin:SK[1],hair:0x2d1c14,style:'short',shirt:0x25b38a,pants:0x7a5a3a,eye:'#4a2a16',shoe:0x333333},
 kid:{skin:SK[3],hair:0xf0c04a,style:'spike',shirt:0xff6b3d,pants:0x39507a,eye:'#3d7fc8'}};
