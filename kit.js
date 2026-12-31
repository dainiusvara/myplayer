let fdist=8,NOW=0,ROLL=0;
function C(x,y,z,tx,ty,tz,f=40,sh=0){const t=NOW*31;x+=sin(t)*sh;y+=sin(t*1.37)*sh;cam.position.set(x,y,z);fdist=Math.min(Math.hypot(tx-x,ty-y,tz-z),12);cam.fov=f;cam.updateProjectionMatrix();cam.up.set(0,1,0);cam.lookAt(tx,ty,tz);cam.rotateZ(ROLL);const gz=Math.max(tz,z-9),k=(gz-z)/((tz-z)||1e-3),gx=lerp(x,tx,cl(k)),gy=lerp(y,ty,cl(k));sun.target.position.set(gx,gy*.8,gz);sun.position.set(gx+SUN.x,gy*.8+SUN.y,gz+SUN.z)}
const ev=[],pop=[],sfx=(t,n)=>ev.push({t,n}),P=(t,txt,c='#ffe14d',d=1,y=400,sz=170)=>pop.push({t,txt,c,d,y,sz});
const END=D.dur;
const CP2=t=>cars.forEach((c,i)=>{c.visible=true;const[x,z,r]=CP[i];c.position.set(x,.03,z);c.rotation.set(0,r,0)});
const lift=(o,x,y,z,k,i,ry=0)=>{o.visible=true;o.position.set(x+sin(k*.7+i)*.25,y,z);o.rotation.set(sin(k*.9+i*2)*.35,ry+k*.25*(i%2?1:-1),sin(k*.8+i)*.4)};
const tumble=(p,a,rx,rz)=>{p.set(a);p.g.rotation.x=rx;p.g.rotation.z=rz};
const fz=(t,f=7)=>sin(t*f);
const allUp=(t,k)=>{ // everything in the street rising, k = seconds since switch-off
 cars.forEach((c,i)=>{const[x,z,r]=CP[i];lift(c,x,.1+Math.max(0,k-.05*i)**1.35*(.75+.13*i),z,k,i,r)});trs.forEach((c,i)=>lift(c,i?3.3:-3.4,.1+k**1.3*(1.1+.3*i),i?-1:4.5,k*1.6,i+3));lift(bk2,-3.3,.1+k**1.3*.9,-2.5,k,7)};
