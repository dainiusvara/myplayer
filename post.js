// Cinema pass: depth based contact shadows (AO), soft background blur, glow, colour grade
const RTm=new T.WebGLRenderTarget(W,H,{samples:4,type:T.HalfFloatType});RTm.depthTexture=new T.DepthTexture(W,H);RTm.depthTexture.type=T.UnsignedIntType;
const RTa=new T.WebGLRenderTarget(W/2,H/2,{type:T.UnsignedByteType}),RTb=new T.WebGLRenderTarget(W/4,H/4,{type:T.HalfFloatType}),RTc=new T.WebGLRenderTarget(W/4,H/4,{type:T.HalfFloatType});
const fsC=new T.OrthographicCamera(-1,1,1,-1,0,1),fsS=new T.Scene(),fsQ=new T.Mesh(new T.PlaneGeometry(2,2));fsQ.frustumCulled=false;fsS.add(fsQ);
const VS='varying vec2 u;void main(){u=uv;gl_Position=vec4(position.xy,0.,1.);}';
const sh=(fs,un)=>new T.ShaderMaterial({vertexShader:VS,fragmentShader:'varying vec2 u;'+fs,uniforms:un,depthTest:false,depthWrite:false});
const LZ='uniform sampler2D d;uniform float n,f;float lz(vec2 p){float z=texture2D(d,p).x*2.-1.;return 2.*n*f/(f+n-z*(f-n));}';
const mAO=sh(LZ+`uniform float k;void main(){float z=lz(u);if(z>70.){gl_FragColor=vec4(1.);return;}
 float dzx=lz(u+vec2(1.5/1080.,0.))-lz(u-vec2(1.5/1080.,0.)),dzy=lz(u+vec2(0.,1.5/1920.))-lz(u-vec2(0.,1.5/1920.));
 vec2 g=vec2(dzx/3.*1080.,dzy/3.*1920.);g=clamp(g,-60.,60.);float r=.34*k/z;float a=0.;float ph=fract(sin(dot(floor(gl_FragCoord.xy),vec2(12.9898,78.233)))*43758.5)*6.28;
 for(int i=0;i<10;i++){float t=float(i)+.5,q=t*2.399+ph,s=r*sqrt(t/10.);vec2 o=vec2(cos(q)*1.777,sin(q))*s*.5;float zz=lz(u+o),e=z+dot(g,o)-zz;a+=smoothstep(.015,.10,e)*(1.-smoothstep(.35,.9,e));}
 gl_FragColor=vec4(vec3(1.-a/10.),1.);}`,{d:{value:RTm.depthTexture},n:{value:.05},f:{value:120},k:{value:1}});
const mDn=sh('uniform sampler2D c;void main(){vec2 p=vec2(1./1080.,1./1920.);vec3 s=vec3(0.);for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2)s+=texture2D(c,u+p*vec2(float(i),float(j))*1.5).rgb;gl_FragColor=vec4(s*.25,1.);}',{c:{value:RTm.texture}});
const mBl=sh('uniform sampler2D c;uniform vec2 v;void main(){vec3 s=texture2D(c,u).rgb*.2;for(int i=1;i<=4;i++){float w=.16-.03*float(i-1);s+=(texture2D(c,u+v*float(i)).rgb+texture2D(c,u-v*float(i)).rgb)*w*.87;}gl_FragColor=vec4(s,1.);}',{c:{value:null},v:{value:new T.Vector2()}});
const mFin=sh(LZ+`uniform sampler2D c,ao,b;uniform float fd,dof,glow,sat;uniform vec3 kp[2];
 vec3 sr(vec3 x){return mix(x*12.92,1.055*pow(max(x,vec3(0.)),vec3(.41666))-.055,step(.0031308,x));}
 void main(){float z=lz(u);vec3 x=texture2D(c,u).rgb;vec3 bb=texture2D(b,u).rgb;
 float A=0.;vec2 p=vec2(2./1080.,2./1920.);for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++)A+=texture2D(ao,u+p*vec2(float(i),float(j))).r;A/=9.;
 float bk=dof*smoothstep(fd+4.,fd+24.,z);x=mix(x,bb,bk*.85);x*=mix(vec3(1.),mix(vec3(.42,.32,.55),vec3(1.),A),1.-bk*.6);
 x+=max(bb-.72,0.)*glow;
 float l=dot(x,vec3(.2126,.7152,.0722));{float kk=0.;for(int i=0;i<2;i++){vec2 q=(u-kp[i].xy)*vec2(.5625,1.);kk=max(kk,1.-smoothstep(kp[i].z*.55,kp[i].z,length(q)));}float s2=mix(sat,1.,kk);vec3 gr=l*mix(vec3(.80,.92,1.18),vec3(1.),sat);x=mix(gr,x,s2);}x=mix(vec3(dot(x,vec3(.2126,.7152,.0722))),x,1.14);x=max(x,0.);x=x*(1.+x*.06)/(1.+x*.16);x=clamp(sr(x*1.09),0.,1.);x=mix(x,x*x*(3.-2.*x),.22);gl_FragColor=vec4(clamp(x,0.,1.),1.);}`,{c:{value:RTm.texture},ao:{value:RTa.texture},b:{value:RTb.texture},d:{value:RTm.depthTexture},n:{value:.05},f:{value:120},fd:{value:8},dof:{value:1},glow:{value:.35},sat:{value:1},kp:{value:[new T.Vector3(0,0,.001),new T.Vector3(0,0,.001)]}});
function pass(m,rt){fsQ.material=m;R.setRenderTarget(rt);R.render(fsS,fsC)}
let FOCUS=0,DOF=1,SAT=1,KEEP=[],GHOST=[];
const GM=new Map(),ghostM=m=>{if(GM.has(m))return GM.get(m);const q=new T.MeshLambertMaterial({map:m.map||null,transparent:true,opacity:.62,depthWrite:true}),l=.35+.65*(m.color?m.color.r*.3+m.color.g*.55+m.color.b*.15:1);q.color.setRGB(l*.72,l*.84,l*1.1);q.emissive.setRGB(.05,.08,.16);GM.set(m,q);return q};
function cinema(focus){const U=mFin.uniforms;U.sat.value=SAT;cam.updateMatrixWorld();for(let i=0;i<2;i++){const k=KEEP[i];if(k){const v=new T.Vector3(k[0],k[1],k[2]),d=v.distanceTo(cam.position);v.project(cam);U.kp.value[i].set(v.x*.5+.5,v.y*.5+.5,k[3]/d/Math.tan(cam.fov*PI/360)*.5)}else U.kp.value[i].set(0,0,.001)}const gs=[];for(const g of GHOST)g.traverse(m=>{if(m.isMesh){gs.push([m,m.material]);m.material=ghostM(m.material)}});R.setRenderTarget(RTm);R.render(sc,cam);mAO.uniforms.k.value=1/Math.tan(cam.fov*PI/360);R.shadowMap.autoUpdate=false;pass(mAO,RTa);pass(mDn,RTb);mBl.uniforms.c.value=RTb.texture;mBl.uniforms.v.value.set(1.6/270,0);pass(mBl,RTc);mBl.uniforms.c.value=RTc.texture;mBl.uniforms.v.value.set(0,1.6/480);pass(mBl,RTb);mFin.uniforms.fd.value=FOCUS||focus;mFin.uniforms.dof.value=DOF;pass(mFin,null);R.shadowMap.autoUpdate=true;for(const[m,q]of gs)m.material=q}
