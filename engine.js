let LINES=0;const gold=glowS(tw,0,0,0,10,0xffc060,.6);gold.material.fog=false;gold.material.depthTest=false;
for(const s of shots.slice(1))sfx(s[0],'whoosh');
const props=[...xprops,...cars,...trs,bk2,dg.g,cw.g,siren,anchor,ball,...holes,flag,rp.m,leash.m,lay,gold,bedS,blk,...strp,...pill,clkA,tape,arm,door,...food,...milk];
const words=[];for(const l of D.lines){const w=l.text.split(' '),n=w.map(x=>x.replace(/\W/g,'').length+1.6+(/[,.?!]$/.test(x)?2.2:0)),tot=n.reduce((a,b)=>a+b);let t=l.s,ch=[];const ck=[];w.forEach((x,i)=>{const d=(l.e-l.s)*n[i]/tot;ch.push({x,s:t,e:t+d});t+=d;if(ch.length==3||/[,.?!]$/.test(x)||ch.map(q=>q.x).join(' ').length>13){ck.push(ch);ch=[]}});if(ch.length)ck.push(ch);ck.forEach((c,i)=>words.push({s:c[0].s,e:i<ck.length-1?ck[i+1][0].s:l.e+.12,c,who:l.who}))}
const mk=(w,h)=>{const c=document.createElement('canvas');c.width=w;c.height=h;return c};
const O=mk(W,H),g=O.getContext('2d');document.body.appendChild(O);const b1=mk(270,480),bg=b1.getContext('2d');
const vg=mk(W,H);{const c=vg.getContext('2d'),r=c.createRadialGradient(W/2,H*.46,H*.33,W/2,H*.46,H*.68);r.addColorStop(0,'rgba(20,8,50,0)');r.addColorStop(1,'rgba(20,8,50,.5)');c.fillStyle=r;c.fillRect(0,0,W,H)}
function txt(s,x,y,c,sz){g.font=`900 ${sz}px Montserrat`;g.lineJoin='round';g.strokeStyle='#140c1c';g.lineWidth=sz*.24;g.strokeText(s,x,y);g.fillStyle=c;g.fillText(s,x,y)}
function draw(t){NOW=t;ROLL=0;LINES=0;let i=shots.length-1;while(i&&shots[i][0]>t)i--;const[s0,n,e,f]=shots[i];
 for(const n of["sky","slide","mroom"])ppl[n].milo.lL.children[1].visible=true;clo.rotation.z=0;rug.position.y=.04;rug.rotation.z=0;beamGl.material.opacity=.8;fat(ppl.bakery.milo,1);tier.forEach(g=>g.visible=true);for(const k in loc){loc[k].visible=k==n;for(const p in ppl[k])ppl[k][p].g.visible=false}props.forEach(p=>p.visible=false);below.visible=true;puffsOff();cars.forEach(c=>c.scale.setScalar(1));redL.intensity=0;warm.intensity=0;warm.color.set(0xffb060);cw.h.rotation.set(0,0,0);cw.lg.forEach(q=>q.rotation.x=0);env(e);
 clock.t(e=='day'?14*3600+600:e=='dusk'?9*3600-60:9*3600);flock.reset();feath.forEach(m=>m.scale.set(1,1,1));f(t,t-s0,ppl[n]);dome.position.copy(cam.position);R.render(sc,cam);
 g.setTransform(1,0,0,1,0,0);g.globalAlpha=1;g.globalCompositeOperation='source-over';
 const pk=t-s0<.1&&i?1+.05*(1-(t-s0)/.1):1;g.drawImage(R.domElement,(W-W*pk)/2,(H-H*pk)/2,W*pk,H*pk);
 bg.filter='brightness(1.05) contrast(2.6) blur(5px)';bg.drawImage(O,0,0,270,480);g.globalCompositeOperation='screen';g.globalAlpha=n=='room'||n=='kitchen'?.13:.3;g.drawImage(b1,0,0,W,H);g.globalCompositeOperation='source-over';g.globalAlpha=1;g.drawImage(vg,0,0);
 if(LINES){g.strokeStyle='#fff';for(let j=0;j<46;j++){const a=j*2.399+Math.floor(t*24)*.7,r0=620+((j*97+Math.floor(t*24)*53)%260);g.globalAlpha=.5*LINES;g.lineWidth=3+(j%4)*2;g.beginPath();g.moveTo(W/2+Math.cos(a)*r0,860+sin(a)*r0*1.25);g.lineTo(W/2+Math.cos(a)*1400,860+sin(a)*1750);g.stroke()}g.globalAlpha=1}
 g.textBaseline='middle';g.textAlign='center';for(const p of pop){const k=t-p.t;if(k<0||k>p.d)continue;const z=k<.2?1.25*sin(k/.2*PI*.62):1.17-.17*cl((k-.2)/.12);g.save();g.globalAlpha=cl((p.d-k)/.12);g.translate(W/2,p.y);g.rotate(-.045);g.scale(z,z);txt(p.txt,0,0,p.c,p.sz);g.restore()}
 const w=words.find(w=>t>=w.s&&t<w.e);if(w){let sz=108;const sp=.27;g.font=`900 ${sz}px Montserrat`;const tx=w.c.map(q=>q.x.toUpperCase());let m=tx.map(x=>g.measureText(x).width),tot=m.reduce((a,b)=>a+b)+(m.length-1)*sz*sp;if(tot>900){const r=900/tot;sz*=r;m=m.map(x=>x*r);tot=900}
  const z=.78+.22*sm((t-w.s)/.09);g.save();g.translate(W/2-10,1330);g.scale(z,z);g.textAlign='left';let x=-tot/2;const pos=m.map(q=>{const r=x;x+=q+sz*sp;return r});tx.forEach((q,j)=>txt(q,pos[j],0,'#fff',sz));tx.forEach((q,j)=>{if(t>=w.c[j].s&&t<w.c[j].e+(j==tx.length-1?1:0)){g.fillStyle=w.who=='b'?'#ffb52e':w.who=='m'?'#ff9fc0':w.who=='o'?'#9fd8ff':'#ffe14d';g.fillText(q,pos[j],0)}});g.restore()}
 const fl=t>END-.12?(t-END+.12)/.12:t<.06?0:0;if(fl>0){g.globalAlpha=fl*.85;g.fillStyle='#fff';g.fillRect(0,0,W,H);g.globalAlpha=1}
 return O}
function puffsOff(){}
window.META={dur:END,ev,shots:shots.map(s=>s[0])};window.frame=(t,q=.92)=>draw(t).toDataURL('image/jpeg',q);
document.fonts.load('900 100px Montserrat').then(()=>{window.READY=1});
