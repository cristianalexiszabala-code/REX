/*! REX Fondos v1.8 · fondos animados WebGL2 para REX (procedurales, nítidos hasta 4K)
 *  Uso: const f = RexFondos.montar(document.body, 'agujero', { calidad: 'auto', fpsMax: 60 });
 *  API: f.cambiar(nombre) · f.calidad('auto'|'baja'|'media'|'alta'|'ultra') · f.fps(n)
 *       f.pausar() · f.reanudar() · f.destruir() · f.info()
 */
(function (root) {
'use strict';

/* ---------- GLSL común ---------- */
const HEAD = `#version 300 es
precision highp float;
uniform vec2 uRes;uniform float uTime;uniform vec2 uMouse;uniform float uBlink;uniform float uQ;
uniform float uClick;uniform float uPupil;uniform float uActive;uniform vec2 uOff;
uniform vec4 uAj;uniform vec4 uAj2;uniform vec4 uFC;uniform float uFw;uniform vec2 uClickPos;uniform float uFade;uniform vec3 uTinte;
out vec4 fragColor;
#define rexFC ((gl_FragCoord.xy+uFC.xy)*uFC.zw)
#define PI 3.14159265
#define TAU 6.2831853
float h21(vec2 p){vec3 p3=fract(vec3(p.xyx)*.1031);p3+=dot(p3,p3.yzx+33.33);return fract((p3.x+p3.y)*p3.z);}
vec2 h22(vec2 p){vec3 p3=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));p3+=dot(p3,p3.yzx+33.33);return fract((p3.xx+p3.yz)*p3.zy);}
float h31(vec3 p3){p3=fract(p3*.1031);p3+=dot(p3,p3.zyx+31.32);return fract((p3.x+p3.y)*p3.z);}
vec3 h33(vec3 p3){p3=fract(p3*vec3(.1031,.1030,.0973));p3+=dot(p3,p3.yxz+33.33);return fract((p3.xxy+p3.yxx)*p3.zyx);}
float n2(vec2 p){vec2 i=floor(p),f=fract(p);vec2 u=f*f*(3.-2.*f);
 return mix(mix(h21(i),h21(i+vec2(1,0)),u.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),u.x),u.y);}
float n3(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);
 return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm2(vec2 p,int o){float a=.5,s=0.;mat2 m=mat2(1.6,1.2,-1.2,1.6);for(int i=0;i<6;i++){if(i>=o)break;s+=a*n2(p);p=m*p;a*=.5;}return s;}
vec3 aces(vec3 x){return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.);}
float grain(){return (h21(rexFC+fract(uTime*7.13)*97.)-.5)/255.*1.6;}
vec3 stars2(vec2 p,float px,float th){vec3 c=vec3(0.);
 for(int l=0;l<2;l++){float sc=l==0?28.:64.;vec2 g=p*sc;vec2 id=floor(g);vec2 f=fract(g)-.5;vec2 rn=h22(id+float(l)*13.);
  if(h21(id+7.1*float(l))>th){vec2 o=(rn-.5)*.5;float d=length(f-o)/sc;float sz=min(px*(1.+rn.x),.07/sc);
   float w=1.-smoothstep(.36,.5,max(abs(f.x),abs(f.y)));
   c+=mix(vec3(1.,.85,.72),vec3(.72,.82,1.),rn.y)*exp(-d*d/(sz*sz))*w*(l==0?.9:.5)*(.5+rn.x);}}
 return c;}

/* post-proceso común (v1.3): brillo, contraste, saturación, tono, viñeta, grano, luz del cursor y onda del clic */
vec3 rexHue(vec3 c,float a){const vec3 k=vec3(.57735);float ca=cos(a);return c*ca+cross(k,c)*sin(a)+k*dot(k,c)*(1.-ca);}
vec4 rexPost(vec3 c){
 vec2 uv=rexFC/uRes;vec2 p=(rexFC-.5*uRes)/uRes.y;float ra=uRes.x/uRes.y;
 vec2 m=uMouse*vec2(.5*ra,.5);
 c+=uTinte*.10*exp(-length(p-m)*3.2)*uActive*uAj2.w;
 vec2 cp=uClickPos*vec2(.5*ra,.5);float r=uClick*.9,d=length(p-cp);
 c+=uTinte*.22*exp(-pow((d-r)*22.,2.))*exp(-uClick*2.2)*uAj2.z;
 c+=uTinte*.10*exp(-d*6.)*exp(-uClick*5.)*uAj2.z;
 c*=uAj.x;c=(c-.5)*uAj.y+.5;
 float l=dot(c,vec3(.2126,.7152,.0722));c=mix(vec3(l),c,uAj.z);
 if(abs(uAj.w)>.001)c=rexHue(c,uAj.w);
 vec2 v=uv-.5;c*=1.-uAj2.x*smoothstep(.2,.95,dot(v,v)*2.2);
 c=max(c,0.)+grain()*uAj2.y;
 return vec4(c,uFade);}
`;

/* ---------- 1 · OJO de hilos de luz ---------- */
const OJO = `
float strands(float d,float x,float g,float seed,float dens,float decay,float t){
 if(d<0.)return 0.;
 float s=d/g;
 float wv=(n2(vec2(x*2.2+seed,s*2.5-t*.04))-.5)*.5+.05*sin(x*3.+t*.15+seed);
 float u=s*dens+wv*3.;
 float id=floor(u);float rnd=h21(vec2(id,seed));
 float f=abs(fract(u)-.5);float dw=uFw*fwidth(u);
 float w=.05+.09*rnd;
 float line=1.-smoothstep(w-dw,w+dw,f);
 line=mix(line,w*2.,smoothstep(.3,.8,dw));
 float seg=smoothstep(.32,.62,n2(vec2(x*(1.3+rnd*2.5)+rnd*40.+t*.03*(rnd-.5),id*.71)));
 return line*seg*exp(-s*(decay+rnd*2.))*(.35+.9*rnd);
}
float lashes(float d,float x,float xn,float dens,float len,float seed){
 if(d<0.||d>len*1.6)return 0.;
 float u=(x-d*(1.1*xn+.15*sin(x*40.)))*dens;
 float id=floor(u);float rnd=h21(vec2(id,seed));
 float L=len*(.5+.8*rnd);
 float f=abs(fract(u)-.5);float dw=uFw*fwidth(u);
 float w=.07+.06*rnd;
 float line=1.-smoothstep(w-dw,w+dw,f);
 line=mix(line,w*2.,smoothstep(.3,.8,dw));
 return line*smoothstep(L,L*.2,d)*(.5+.7*rnd);
}
void main(){
 float t=uTime;
 float sc=clamp((uRes.x/uRes.y)/1.3,.55,1.);
 vec2 p=(rexFC-.5*uRes)/uRes.y/sc;
 float px=1./uRes.y/sc;
 float W=.62,H=.255;
 float xn=p.x/W;float b=max(0.,1.-xn*xn);
 float upper=H*pow(b,.72)*(1.+.12*xn);
 float lower=-H*.7*pow(b,.95)*(1.-.1*xn);
 float closeY=-H*.2*pow(b,.9);
 float bl=uBlink;
 float up=mix(upper,closeY,bl);
 float lo=mix(lower,closeY,smoothstep(.5,1.,bl));
 float aa=px*1.2;
 float inEye=smoothstep(-aa,aa,up-p.y)*smoothstep(-aa,aa,p.y-lo);
 vec3 hot=vec3(1.,.19,.07);vec3 white=vec3(1.,.7,.55);
 vec3 col=vec3(0.);
 /* --- interior --- */
 if(inEye>0.){
  vec2 c=vec2(uMouse.x*.2,uMouse.y*.075+.01);
  float R=.205;
  vec2 q=p-c;float rr=length(q);float r=rr/R;
  float a=atan(q.y,q.x);vec2 cs=q/max(rr,1e-5);
  float pr=.36*uPupil;
  float fib=0.;
  int layers=uQ>.5?3:2;
  for(int k=0;k<3;k++){
   if(k>=layers)break;
   float fk=float(k);
   float N=70.+fk*62.;
   float wp=n3(vec3(cs*2.3,r*2.6-t*.035+fk*3.1))-.5;
   float ang=a/TAU*N+wp*2.4+(r-.6)*(fk-1.)*2.6;
   float id=mod(floor(ang),N);
   float rnd=h21(vec2(id,fk*13.1+1.));
   float d=abs(fract(ang)-.5);
   float dw=N/TAU*px/max(rr,1e-4);
   float w=.07+.12*rnd;
   float line=1.-smoothstep(w-dw,w+dw,d);
   line=mix(line,w*2.,smoothstep(.25,.6,dw));
   float r0=pr+.02+.3*rnd*rnd,r1=.8+.2*h21(vec2(id,fk+7.));
   float span=smoothstep(r0,r0+.07,r)*smoothstep(r1,r1-.18,r);
   float shim=.6+.4*n2(vec2(id*.37,t*.25+fk*5.));
   fib+=line*span*(.45+.85*rnd)*shim;
  }
  float dr=px/R;
  float pm=smoothstep(pr-dr,pr+dr,r);
  float rc=pr+.17+.025*sin(a*9.+t*.2)+.015*sin(a*23.);
  float ring=exp(-abs(r-rc)*38.);
  float limb=exp(-abs(r-1.)*20.);
  float rim=exp(-abs(r-pr)*55.);
  float irisM=1.-smoothstep(1.-dr*1.5,1.+dr*1.5,r);
  float e=(fib*.85+ring*.55+.16*smoothstep(1.,.25,r))*pm*irisM+limb*.9+rim*1.1*pm;
  vec3 ic=hot*e+white*pow(max(e-.55,0.),2.)*1.2;
  /* esclera: venas finas */
  float vu=a/TAU*48.+(n2(vec2(r*3.,a*2.))-.5)*1.5;float vdw=48./TAU*px/max(rr,1e-4);
  float vein=(1.-smoothstep(.04-vdw,.04+vdw,abs(fract(vu)-.5)))*.1*(1.-irisM)*exp(-(r-1.)*1.2)*step(.5,h21(vec2(mod(floor(vu),48.),2.)));
  vec3 inner=ic+hot*vein;
  float shade=smoothstep(0.,.07,up-p.y)*smoothstep(0.,.05,p.y-lo);
  inner*=.35+.65*shade;
  inner+=white*.55*exp(-dot(p-c-vec2(-.065,.07),p-c-vec2(-.065,.07))*1600.)*irisM;
  col+=inner*inEye;
 }
 /* --- exterior: hilos, pestañas, ceja --- */
 float g=.26+.74*b;
 float dU=p.y-up,dL=lo-p.y;
 float s=0.;
 s+=strands(dU,p.x,g,1.7,30.,2.4,t);
 s+=strands(dU,p.x*1.3,g,6.1,47.,3.4,t)*.6;
 s+=strands(dL,p.x,g,9.3,24.,3.2,t)*.8;
 s+=strands(dL,p.x*1.2,g,2.9,40.,4.2,t)*.5;
 s+=lashes(dU,p.x,xn,95.,.06+.05*b,3.)*smoothstep(1.,.75,abs(xn))*1.1;
 s+=lashes(dL,p.x,-xn*.6,75.,.03+.02*b,5.)*smoothstep(1.,.7,abs(xn))*.7;
 float eb=p.y-(.40+.11*max(0.,1.-pow(p.x/.95,2.))-.05*p.x);
 s+=strands(eb+.06,p.x*1.1,1.,4.4,42.,7.,t)*smoothstep(-.06,.0,eb)*smoothstep(1.2,.5,abs(p.x))*.9;
 float crease=exp(-abs(dU-.08*g)*110.)*.5*smoothstep(1.,.2,abs(xn));
 float lidU=exp(-abs(dU)/(px*1.5+.0025))+exp(-abs(dU)*45.)*.35;
 float lidL=exp(-abs(dL)/(px*1.5+.0025))*.8+exp(-abs(dL)*45.)*.25;
 float lid=(lidU+lidL)*smoothstep(1.06,.9,abs(xn));
 float duct=exp(-length((p-vec2(-W-.005,-.008))*vec2(1.,2.))*45.);
 col+=hot*(s*.95+crease)*(1.-inEye*.85);
 col+=hot*lid*1.2+white*pow(lid,3.)*.6+white*duct*.8;
 /* brasa ambiental + viñeta */
 col+=vec3(.12,.02,.01)*exp(-length(p*vec2(.8,1.4))*2.2)*.6;
 col*=1.-.45*smoothstep(.5,1.25,length(p*vec2(.85,1.)));
 col=1.-exp(-col*1.25);
 fragColor=rexPost(col);
}`;

/* ---------- 2 · AGUJERO NEGRO ---------- */
const AGUJERO = `
float dtex(float r,float a){
 vec2 cs=vec2(cos(a),sin(a));
 float n=n3(vec3(cs*1.4,r*1.15))*.5+n3(vec3(cs*3.,r*3.7+5.))*.3+n3(vec3(cs*6.,r*10.+9.))*.2;
 if(uQ>.45)n+=(n3(vec3(cs*11.,r*27.+3.))-.5)*.18;
 return n;
}
vec3 sky(vec3 d,float pxa){
 vec3 col=vec3(.012,.008,.006)*(.6+.8*n3(d*2.5));
 float nb=n3(d*3.+7.)*.6+n3(d*7.)*.4;
 col+=vec3(.07,.045,.03)*pow(nb,3.)*1.2;
 for(int l=0;l<2;l++){
  float sc=l==0?90.:220.;
  vec3 gg=d*sc;vec3 id=floor(gg);vec3 f=fract(gg)-.5;
  vec3 rn=h33(id+float(l)*17.3);
  if(rn.x>(l==0?.955:.975)){
   vec3 off=(h33(id+3.1)-.5)*.6;
   float dd=length(f-off);
   float sz=max(sc*pxa*.75,.02);
   float s=exp(-dd*dd/(sz*sz))*min(1.,.0016/(sz*sz))*(l==0?1.:.55);
   col+=mix(vec3(1.,.82,.6),vec3(.75,.85,1.),rn.y)*s*(.4+1.6*rn.z*rn.z);
  }
 }
 return col;
}
vec4 disk(vec3 h,vec3 rd,float t){
 float r=length(h.xz);float a=atan(h.z,h.x);
 float Rin=2.9,Rout=12.;
 float om=1.7*pow(r,-1.5);
 float T=30.,ph=t/T;
 float f1=fract(ph),f2=fract(ph+.5);
 float w1=1.-abs(2.*f1-1.);
 float n=mix(dtex(r,a+om*(f2-.5)*T),dtex(r,a+om*(f1-.5)*T),w1);
 float prof=smoothstep(Rin,Rin+.5,r)*smoothstep(Rout,Rout*.5,r);
 float heat=pow(Rin/r,1.5);
 float dens=pow(clamp(n,0.,1.),2.3)*2.8;
 vec3 v=vec3(-h.z,0.,h.x)/r*sqrt(.5/r);
 float bt=length(v);float gam=inversesqrt(1.-bt*bt);
 float cosT=dot(v/bt,-rd);
 float dop=1./(gam*(1.-bt*cosT));
 float beam=mix(1.,pow(dop,3.),.5);
 vec3 c=mix(vec3(.95,.32,.08),vec3(1.,.78,.55),clamp(heat*1.3-.25,0.,1.));
 c=mix(c,vec3(.92,.95,1.),clamp((dop-1.)*.9,0.,.35)*heat);
 float I=heat*dens*prof*1.5*beam;
 float al=clamp(prof*(.1+1.1*n*n)*(.5+.5*heat),0.,.97);
 return vec4(c*I,al);
}
void main(){
 vec2 uv=(rexFC-.5*uRes)/uRes.y;
 float t=uTime;
 uv.x-=uOff.x;
 float yaw=.15+uMouse.x*.2+.04*sin(t*.025);
 float pit=.105+uMouse.y*.055+.01*sin(t*.031);
 float D=16.;
 vec3 ro=D*vec3(sin(yaw)*cos(pit),sin(pit),-cos(yaw)*cos(pit));
 vec3 fw=normalize(-ro);vec3 rt=normalize(cross(vec3(0,1,0),fw));vec3 up=cross(fw,rt);
 float rl=-.17;uv=mat2(cos(rl),sin(rl),-sin(rl),cos(rl))*uv;
 float fl=2.;
 vec3 rd=normalize(fw*fl+rt*uv.x+up*uv.y);
 vec3 pos=ro,vel=rd;
 vec3 hv=cross(pos,vel);float h2=dot(hv,hv);
 vec3 col=vec3(0.);float tr=1.;
 int steps=170; // con menos pasos el agujero perdía su anillo de luz; casi todos los rayos terminan mucho antes
 float k=mix(1.2,.7,uQ);
 bool hole=false;
 for(int i=0;i<170;i++){
  if(i>=steps)break;
  float r2=dot(pos,pos);float r=sqrt(r2);
  float dt=clamp((.07*r-.03)*k,.035,1.1);
  vel+=-1.5*h2*pos/(r2*r2*r)*dt;
  vec3 np=pos+vel*dt;
  if(pos.y*np.y<0.){
   float f=pos.y/(pos.y-np.y);vec3 hp=mix(pos,np,f);
   float hr=length(hp.xz);
   if(hr>2.8&&hr<12.2){vec4 d=disk(hp,normalize(vel),t);col+=tr*d.rgb;tr*=1.-d.a;}
  }
  float rxz=length(np.xz);
  col+=tr*vec3(1.,.5,.22)*.0022*dt*exp(-abs(np.y)*2.2)*smoothstep(13.,3.,rxz)*smoothstep(2.2,3.2,rxz);
  pos=np;
  if(dot(pos,pos)<1.){hole=true;break;}
  if(tr<.01)break;
  if(r>26.&&dot(pos,vel)>0.)break;
 }
 if(!hole)col+=tr*sky(normalize(vel),1./(fl*uRes.y));
 vec2 suv=(rexFC-.5*uRes)/uRes.y-vec2(uOff.x,0.);
 if(!hole)col+=vec3(.035,.02,.01)*exp(-max(length(suv)-.3,0.)*2.6);
 col=aces(col*.95);
 col=pow(col,vec3(1./2.2));
 vec2 vu=rexFC/uRes-.5;col*=1.-.35*dot(vu,vu)*1.6;
 fragColor=rexPost(col);
}`;

/* ---------- 3 · NEÓN (cintas de luz) ---------- */
const NEON = `
vec3 pal(float x){x=fract(x);
 vec3 a=vec3(.55,.2,1.),b=vec3(.1,.85,1.),c=vec3(1.,.25,.75);
 return x<.333?mix(a,b,smoothstep(0.,.333,x)):x<.666?mix(b,c,smoothstep(.333,.666,x)):mix(c,a,smoothstep(.666,1.,x));}
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;
 float t=uTime*.6;float asp=uRes.x/uRes.y;
 vec2 m=uMouse*vec2(.5*asp,.5);
 vec3 col=mix(vec3(.01,.006,.028),vec3(.035,.012,.065),smoothstep(-.6,.6,p.y));
 float nb=fbm2(p*1.8+vec2(t*.02,0.),4);col+=vec3(.05,.02,.09)*nb*nb;
 for(int i=0;i<6;i++){
  float fi=float(i);float x=p.x;
  float y0=(fi-2.5)*.075+.16*sin(x*1.1+t*.22+fi*1.3)+.05*sin(x*2.6-t*.17+fi*2.1);
  float infl=exp(-pow((x-m.x)*2.4,2.))*uActive;
  y0+=(m.y-y0)*infl*(.42-.04*fi);
  float tw=sin(x*1.7+t*.35+fi*1.9);
  float w=.005+.03*abs(tw);
  float d=p.y-y0;float v=d/w;float dv=uFw*fwidth(v);
  float inside=1.-smoothstep(1.-dv,1.+dv,abs(v));
  float fb=abs(fract(v*3.5+.5)-.5);float fd=dv*3.5;
  float fln=1.-smoothstep(.1-fd,.1+fd,fb);fln=mix(fln,.2,smoothstep(.2,.5,fd));
  float edge=1.-smoothstep(0.,dv*1.5+.1,abs(abs(v)-1.));
  float front=.45+.55*smoothstep(-.4,.4,tw);
  vec3 c=pal(fi*.17+x*.08+t*.03);
  float dist=max(abs(d)-w,0.);
  float glow=.0013/(dist+.004)+exp(-dist*22.)*.1;
  float near=1.+.8*exp(-dot(p-m,p-m)*9.)*uActive;
  col+=c*(inside*(.22+.78*fln)*front*.85+edge*.7*front+glow*.75)*near;
 }
 col+=vec3(.55,.3,1.)*.05*exp(-length(p-m)*6.)*uActive;
 col=1.-exp(-col*1.3);
 fragColor=rexPost(col);
}`;

/* ---------- 4 · POP (negro / amarillo / rosa) ---------- */
const POP = `
vec2 field(vec2 p,float t,float asp,vec2 m){
 vec2 f=vec2(0.);
 for(int i=0;i<5;i++){float fi=float(i);
  vec2 c=vec2(sin(t*.045+fi*2.1)*.42*asp,cos(t*.037+fi*1.7)*.3);
  float r=.13+.05*sin(fi*3.1);
  float v=r*r/(dot(p-c,p-c)+.001);
  if(i==1||i==3)f.y+=v;else f.x+=v;}
 f.y+=.011/(dot(p-m,p-m)+.004)*uActive;
 return f;}
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;
 float px=1./uRes.y;float t=uTime;float asp=uRes.x/uRes.y;
 vec2 m=uMouse*vec2(.5*asp,.5);
 vec3 Y=vec3(1.,.86,.08),P=vec3(1.,.22,.6);
 vec3 col=vec3(.018,.014,.02);
 /* semitono */
 float an=.5236;mat2 R=mat2(cos(an),sin(an),-sin(an),cos(an));
 float cell=.022;
 vec2 q=R*p/cell;vec2 gid=floor(q)+.5;vec2 gq=q-gid;
 vec2 cw=transpose(R)*(gid*cell);
 vec2 fc=field(cw,t,asp,m);float Fc=fc.x+fc.y;
 float lens=exp(-dot(cw-m,cw-m)*16.)*uActive;
 float rad=clamp((Fc-.3)*.75,0.,.7)+lens*.18+.06;
 float aa=px/cell*1.2;
 float dt=1.-smoothstep(rad-aa,rad+aa,length(gq));
 vec3 tc=mix(Y,P,fc.y/(Fc+1e-4));
 col=mix(col,tc*.92,dt*smoothstep(.04,.2,Fc+lens));
 col=mix(col,P*.22,(1.-smoothstep(.07-aa,.07+aa,length(gq)))*(1.-dt)*.5);
 /* formas sólidas con contorno */
 vec2 f=field(p,t,asp,m);float F=f.x+f.y;float fw=uFw*fwidth(F);
 vec3 sc=mix(Y,P,smoothstep(.35,.65,f.y/(F+1e-4)));
 float solid=smoothstep(1.2-fw,1.2+fw,F);
 col=mix(col,sc,solid);
 float ol=1.-smoothstep(0.,fw*2.5,abs(F-1.45));
 col=mix(col,vec3(.02),ol*solid*.9);
 /* tira diagonal (lenta y estable) */
 vec2 sd=normalize(vec2(.94,.34));vec2 sn=vec2(-sd.y,sd.x);
 float along=dot(p,sd);
 float acr=dot(p,sn)+.2-.035*sin(along*2.2+t*.12);
 float sw=.07;
 float band=1.-smoothstep(sw-px*1.2,sw+px*1.2,abs(acr));
 float hu=(along-acr*.8)*26.-t*.06;float hd=uFw*fwidth(hu);
 float hatch=1.-smoothstep(.18-hd,.18+hd,abs(fract(hu)-.5));
 vec3 stripe=mix(Y,vec3(.03),hatch*smoothstep(-sw,sw*.2,acr)*.85);
 col=mix(col,stripe,band);
 float edgeL=1.-smoothstep(0.,px*1.6,abs(abs(acr)-sw-.012)-.002);
 col=mix(col,P,edgeL);
 /* anillo al hacer clic */
 if(uClick<2.){float rr=uClick*.55;float k=1.-uClick/2.;
  float ring=1.-smoothstep(.006-px,.006+px,abs(length(p-m)-rr));col=mix(col,P,ring*k);}
 vec2 vu=rexFC/uRes-.5;col*=1.-.4*dot(vu,vu);
 fragColor=rexPost(col);
}`;

/* ---------- 5 · SUAVE (cielo nocturno pastel) ---------- */
const SUAVE = `
void main(){
 vec2 uv=rexFC/uRes;
 vec2 p=(rexFC-.5*uRes)/uRes.y;
 float px=1./uRes.y;float t=uTime;float asp=uRes.x/uRes.y;
 vec2 m=uMouse;
 float y=uv.y;
 vec3 col=mix(vec3(.97,.78,.72),vec3(.82,.6,.72),smoothstep(0.,.2,y));
 col=mix(col,vec3(.36,.29,.55),smoothstep(.12,.52,y));
 col=mix(col,vec3(.11,.1,.24),smoothstep(.45,1.,y));
 /* velos de aurora */
 vec2 ap=p+m*.015;
 float a1=fbm2(vec2(ap.x*1.1+t*.012,ap.y*.5-t*.008),5);
 float cv=smoothstep(.17,0.,abs(ap.y-.2-.3*(a1-.5)-.07*sin(ap.x*1.4+t*.04)));
 float rays=.55+.45*n2(vec2(ap.x*16.+a1*5.,t*.04));
 col+=vec3(.55,.95,.85)*cv*rays*.16*smoothstep(-.1,.5,y);
 float a2=fbm2(vec2(ap.x*.9-t*.01+4.,ap.y*.6),4);
 float cv2=smoothstep(.14,0.,abs(ap.y-.33-.25*(a2-.5)-.05*sin(ap.x*2.+t*.03)));
 col+=vec3(1.,.65,.85)*cv2*.09*smoothstep(.1,.6,y);
 /* estrellas con paralaje (brillo suave, sin titileo brusco) */
 float sky=smoothstep(.22,.6,y);
 for(int l=0;l<3;l++){
  float fl=float(l);
  float sc=l==0?22.:l==1?40.:72.;
  vec2 sp=(p+m*(.03/(1.+fl*1.5)))*sc;
  vec2 id=floor(sp);vec2 f=fract(sp)-.5;
  vec2 rn=h22(id+fl*31.7);
  if(h21(id*1.37+fl*9.1)>(l==0?.9:l==1?.89:.86)){
   vec2 off=(rn-.5)*.5;float d=length(f-off)/sc;
   float win=1.-smoothstep(.36,.5,max(abs(f.x),abs(f.y)));
   float sz=min(px*(1.+1.4*rn.x)*(l==0?1.4:1.),.07/sc);
   float core=exp(-d*d/(sz*sz));
   float halo=exp(-d*d/(sz*sz*16.))*.12*(l==0?1.:0.);
   float tw=.84+.16*sin(t*(.35+.4*rn.y)+rn.x*TAU);
   col+=mix(vec3(1.,.9,.95),vec3(.85,.9,1.),rn.y)*(core+halo)*win*tw*sky*(l==0?1.:l==1?.7:.45);
  }
 }
 /* luna creciente */
 vec2 mc=vec2(.32*asp,.3)-m*.012;float md=length(p-mc);float mr=.065;
 float disc=1.-smoothstep(mr-px,mr+px,md);
 float sh=1.-smoothstep(mr-px*2.,mr+px*2.,length(p-mc-vec2(-.028,.018)));
 float tex=.9+.1*fbm2((p-mc)*40.,3);
 col=mix(col,vec3(1.,.95,.9)*tex,disc*(1.-sh*.92));
 col+=vec3(1.,.85,.9)*exp(-md*7.)*.16;
 /* estrella fugaz lenta */
 float P=11.;float ci=floor(t/P);float ft=t-ci*P;
 if(ft<1.8){vec2 r=h22(vec2(ci,3.7));
  vec2 s0=vec2((r.x*.9-.2)*asp*.5,.32+.12*r.y);vec2 dir=normalize(vec2(-.85,-.32));
  float pr=ft/1.8;vec2 hd=s0+dir*pr*.45;
  vec2 rel=p-hd;float al=dot(rel,-dir);float pe=length(rel+dir*al);
  float tail=smoothstep(.16,0.,al)*step(0.,al)*exp(-pe/(px*1.2+.0008))*sin(pr*PI);
  col+=vec3(1.,.92,.95)*tail*.8;}
 /* nubes con paralaje */
 for(int k=0;k<2;k++){float fk=float(k);
  vec2 cp=vec2(p.x*1.3+t*.008*(fk+1.)+m.x*.04*(fk+1.),p.y*2.6+fk*3.);
  float c=fbm2(cp,5);
  float cl=smoothstep(.5,.78,c+.32-y*2.-fk*.1);
  vec3 cc=mix(vec3(.98,.8,.86),vec3(.62,.52,.8),fk*.6+.25);
  cc+=vec3(.08,.06,.07)*smoothstep(.55,.8,c);
  col=mix(col,cc,cl*(.85-fk*.2));}
 col+=vec3(1.,.85,.92)*.07*exp(-length(p-m*vec2(.5*asp,.5))*4.)*uActive;
 fragColor=rexPost(col);
}`;

/* ---------- 6 · QUASAR ---------- */
const QUASAR = `
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;p.x-=uOff.x*.7;
 float px=1./uRes.y;float t=uTime;
 vec3 col=vec3(.004,.004,.012);
 col+=stars2(p+uMouse*.02,px,.88)*.9;
 float nb=fbm2(p*1.4+uMouse*.03+vec2(t*.004,0.),5);
 col+=vec3(.07,.025,.11)*pow(nb,2.5)*1.6+vec3(.005,.02,.045)*nb;
 float roll=.38+uMouse.x*.22;float inc=.2+uMouse.y*.1;
 mat2 R=mat2(cos(roll),sin(roll),-sin(roll),cos(roll));
 vec2 q=R*p;float k=max(sin(inc),.06);
 vec2 dq=vec2(q.x,q.y/k);float r=length(dq);float a=atan(dq.y,dq.x);
 float sw=a-log(r+.001)*2.3+t*.16;
 float tx=n3(vec3(cos(sw)*2.,sin(sw)*2.,r*5.))*.6+n3(vec3(cos(2.*sw)*3.,sin(2.*sw)*3.,r*14.))*.4;
 float dI=(exp(-r*5.)*2.2+.22*exp(-r*1.5))*smoothstep(.012,.06,r)*(.35+1.3*tx);
 dI*=1.+.4*cos(a);
 vec3 dc=mix(vec3(.5,.32,1.),vec3(1.,.92,.85),exp(-r*7.));
 dc=mix(dc,vec3(1.,.45,.3),smoothstep(.12,.5,r)*.45);
 col+=dc*dI;
 float s=q.y;float as=abs(s);
 float w=q.x+.035*sin(as*5.-t*.5+sign(s))*as;
 float wd=.005+.045*as;
 float jet=exp(-w*w/(wd*wd))*exp(-as*1.05)*smoothstep(0.,.05,as);
 float knots=.45+.55*n2(vec2(as*9.-t*.9,sign(s)*3.));
 float core=exp(-w*w/(wd*wd*.12));
 vec3 jc=mix(vec3(.35,.5,1.),vec3(.88,.92,1.),core*exp(-as*1.8));
 col+=jc*jet*knots*1.5*(1.+core);
 float d0=length(p);
 col+=vec3(1.,.96,.92)*(.0006/(d0*d0+.00025)+exp(-d0*35.)*1.4);
 float spk=exp(-abs(p.x)/(px*1.3+.0006))*exp(-abs(p.y)*7.)+exp(-abs(p.y)/(px*1.3+.0006))*exp(-abs(p.x)*7.);
 col+=vec3(.8,.85,1.)*spk*.55;
 col+=vec3(.3,.18,.6)*exp(-d0*4.)*.22;
 col=pow(aces(col),vec3(1./2.2));
 vec2 vu=rexFC/uRes-.5;col*=1.-.3*dot(vu,vu)*1.6;
 fragColor=rexPost(col);
}`;

/* ---------- 7 · GALAXIA espiral ---------- */
const GALAXIA = `
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;p.x-=uOff.x*.6;
 float px=1./uRes.y;float t=uTime;
 vec3 col=vec3(.003,.004,.01)+stars2(p+uMouse*.025,px,.86)*.8;
 float roll=-.45+uMouse.x*.15;float inc=1.0+uMouse.y*.2;
 mat2 R=mat2(cos(roll),sin(roll),-sin(roll),cos(roll));
 vec2 q=R*p;q.y/=cos(inc);
 float ga=t*.018;mat2 G=mat2(cos(ga),sin(ga),-sin(ga),cos(ga));
 vec2 qr=G*q;
 float r=length(q)*1.7;float a=atan(qr.y,qr.x);
 float sp=2.*a-log(r+.02)*4.4;
 float arm=pow(.5+.5*cos(sp),5.);
 float clump=n2(qr*16.)*.6+n2(qr*38.)*.4;
 float disk=exp(-r*2.1);
 float bulge=exp(-r*11.)*1.6+exp(-r*3.5)*.25;
 float dust=pow(.5+.5*cos(sp+.6),7.)*smoothstep(.04,.25,r)*exp(-r*1.2);
 vec3 g=vec3(.55,.7,1.)*arm*disk*(.45+1.3*clump)*1.7+vec3(1.,.8,.55)*bulge+vec3(.75,.7,.78)*disk*.3;
 g*=1.-dust*.8*(.6+.4*clump);
 vec2 hg=qr*55.;vec2 hid=floor(hg);vec2 hf=fract(hg)-.5;
 if(h21(hid)>.9){vec2 o=(h22(hid)-.5)*.5;float d=length(hf-o)/55.;float sz=max(px*1.3,.0015);
  g+=vec3(1.,.35,.6)*exp(-d*d/(sz*sz))*arm*disk*2.5*(1.-smoothstep(.36,.5,max(abs(hf.x),abs(hf.y))));}
 g+=stars2(qr*1.3,px*1.3,.7)*disk*1.5;
 col+=g;
 col=pow(aces(col*1.2),vec3(1./2.2));
 fragColor=rexPost(col);
}`;

/* ---------- 8 · AURORA boreal sobre lago ---------- */
const AURORA = `
vec3 skyA(vec2 p,float t,float px,float mx){
 vec3 col=mix(vec3(.02,.07,.1),vec3(.004,.01,.03),smoothstep(-.1,.5,p.y));
 col+=stars2(p+vec2(uMouse.x*.01,0.),px,.87)*smoothstep(-.05,.3,p.y)*.8;
 for(int i=0;i<3;i++){float fi=float(i);
  float x=p.x*(.9+fi*.15)+fi*3.7;
  float sway=.08*sin(x*1.3+t*.1+fi)+(fbm2(vec2(x*.7+t*.02,fi),4)-.5)*.35;
  sway+=.07*exp(-pow((p.x-mx)*2.,2.))*uActive;
  float d=p.y-(.04+fi*.09+sway);
  float lower=exp(min(d,0.)*55.);
  float up=exp(-max(d,0.)*(6.+fi*1.5));
  float str=.4+.6*n2(vec2(x*26.+fbm2(vec2(x*3.,t*.04),3)*6.,t*.12));
  vec3 c=mix(vec3(.15,1.,.55),vec3(.7,.25,.95),smoothstep(0.,.32,d));
  col+=c*lower*up*str*(1.-fi*.25)*.55;}
 return col;
}
vec3 scene(vec2 p,float t,float px,float mx,float hz){
 vec3 col=skyA(p,t,px,mx);
 float m1=hz+.1+.2*fbm2(vec2(p.x*1.3+uMouse.x*.03,1.),5);
 float m2=hz+.02+.11*fbm2(vec2(p.x*2.1+5.+uMouse.x*.07,2.),5);
 col=mix(col,vec3(.02,.05,.07)+col*.12,smoothstep(px,-px,p.y-m1));
 col=mix(col,vec3(.008,.015,.02),smoothstep(px,-px,p.y-m2));
 return col;
}
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;float px=1./uRes.y;float t=uTime;
 float asp=uRes.x/uRes.y;float mx=uMouse.x*.5*asp;
 float hz=-.2;vec3 col;
 if(p.y>hz)col=scene(p,t,px,mx,hz);
 else{float dy=hz-p.y;
  float rip=(n2(vec2(p.x*7.,dy*70.+t*.4))-.5)*.025*(.3+dy*3.);
  col=scene(vec2(p.x+rip,hz+dy*1.05),t,px,mx,hz)*.5;
  col*=1.-smoothstep(0.,.35,dy)*.5;
  col+=vec3(.05,.2,.15)*exp(-dy*30.)*.15;}
 col+=vec3(.15,.5,.35)*.04*exp(-length(p-vec2(mx,uMouse.y*.5))*4.)*uActive;
 col=1.-exp(-col*1.3);
 fragColor=rexPost(col);
}`;

/* ---------- 9 · OCÉANO profundo ---------- */
const OCEANO = `
void main(){
 vec2 uv=rexFC/uRes;vec2 p=(rexFC-.5*uRes)/uRes.y;
 float px=1./uRes.y;float t=uTime;float asp=uRes.x/uRes.y;
 vec2 m=uMouse*vec2(.5*asp,.5);
 vec3 col=mix(vec3(0.,.012,.035),vec3(0.,.11,.2),pow(uv.y,1.6));
 vec2 src=vec2(-.15*asp+uMouse.x*.05,.95);vec2 dv=p-src;float ang=atan(dv.x,-dv.y);
 float rays=n2(vec2(ang*13.+t*.07,t*.04))*.6+n2(vec2(ang*29.-t*.05,3.))*.4;
 rays=pow(rays,3.)*smoothstep(0.,1.,uv.y)*exp(-length(dv)*1.1);
 col+=vec3(.25,.6,.75)*rays*.9;
 float cs=n2(vec2(p.x*9.+t*.1,p.y*3.))*n2(vec2(p.x*13.-t*.08,p.y*5.+2.));
 col+=vec3(.3,.7,.8)*pow(cs,2.)*smoothstep(.75,1.,uv.y)*.5;
 vec2 dm=p-m;float dd=length(dm);
 vec2 pw=p-dm/(dd+1e-4)*.05*exp(-dd*dd*25.)*uActive;
 for(int l=0;l<3;l++){float fl=float(l);
  float sc=l==0?12.:l==1?22.:38.;
  vec2 g=(pw+vec2(0.,t*.012*(1.+fl))+uMouse*.02/(1.+fl))*sc;
  vec2 id=floor(g);vec2 f=fract(g)-.5;vec2 rn=h22(id+fl*17.);
  if(h21(id*1.7+fl)>.7){
   vec2 o=(rn-.5)*.5+.08*vec2(sin(t*.3+rn.x*6.),cos(t*.25+rn.y*6.));
   float d=length(f-o)/sc;float sz=min(px*(1.+rn.x)*(l==0?1.6:1.),.07/sc);
   float win=1.-smoothstep(.38,.5,max(abs(f.x),abs(f.y)));
   float pl=step(.72,rn.y);
   float near=1.+3.*exp(-dd*dd*20.)*uActive;
   float pulse=.7+.3*sin(t*(.5+rn.x)+rn.y*6.);
   vec3 c=mix(vec3(.55,.65,.7)*.5,vec3(.2,1.,.9)*pulse*near,pl);
   col+=c*(exp(-d*d/(sz*sz))+pl*exp(-d*d/(sz*sz*12.))*.25)*win*(l==0?1.:l==1?.7:.45);}
 }
 for(int i=0;i<2;i++){float fi=float(i);
  vec2 c=vec2((fi*.9-.35)*asp*.5+.05*sin(t*.09+fi*3.),mod(t*.012+fi*.55,1.7)-.85)+uMouse*.03*(1.+fi);
  float S=.065-.015*fi;float pu=.5+.5*sin(t*1.1+fi*2.);
  vec2 q=(p-c)/S;
  vec3 jc=i==0?vec3(1.,.4,.8):vec3(.4,.85,1.);
  float e=length(q*vec2(1.+.12*pu,1.3+.25*pu));
  float top=smoothstep(-.25,.05,q.y);
  float rim=exp(-abs(e-1.)*S/(px*1.5+.0015))*top+exp(-abs(e-1.)*4.)*top*.15;
  float fill=smoothstep(1.,.2,e)*top*.25;
  float tent=0.;
  for(int k=0;k<5;k++){float fk=float(k);
   float xk=(fk-2.)*.3*(1.-.2*pu)+.18*sin(q.y*2.5-t*1.4+fk*1.3)*(-q.y)*.4;
   float dist=abs(q.x-xk)*S;
   tent+=exp(-dist/(px*1.2+.0012))*smoothstep(-3.5,-.4,q.y)*step(q.y,0.)*.5;}
  col+=jc*(rim*.9+fill+tent)*(.7+.3*pu);
  col+=jc*.06*exp(-length(q)*.8);}
 col*=1.-.4*smoothstep(.4,1.,length(uv-.5)*1.4);
 col=1.-exp(-col*1.2);
 fragColor=rexPost(col);
}`;

/* ---------- 10 · RETRO (atardecer synthwave) ---------- */
const RETRO = `
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;float px=1./uRes.y;float t=uTime;
 float hz=-.06;vec3 col;
 if(p.y>hz){
  float y=p.y-hz;
  col=mix(vec3(1.,.45,.35),vec3(.42,.1,.45),smoothstep(0.,.25,y));
  col=mix(col,vec3(.05,.02,.13),smoothstep(.2,.55,y));
  col+=stars2(p+uMouse*.01,px,.9)*smoothstep(.2,.45,y)*.8;
  vec2 sc=vec2(-uMouse.x*.05,hz+.2);float sr=.24;float d=length(p-sc);
  float disc=smoothstep(sr+px,sr-px,d);
  vec3 sun=mix(vec3(1.,.25,.55),vec3(1.,.9,.35),smoothstep(-sr,sr,p.y-sc.y));
  float yy=(sc.y-p.y)/sr+.1;
  float cut=1.;
  if(yy>0.){float gap=yy*.42;float sl=fract(yy*6.5-t*.06);float sw=gap/6.5*sr;
   cut=smoothstep(gap-px*6.5/sr,gap+px*6.5/sr,sl);}
  col=mix(col,sun,disc*cut);
  col+=vec3(1.,.35,.5)*exp(-max(d-sr,0.)*9.)*.35;
  float mh=hz+.03+.13*fbm2(vec2(p.x*2.2+uMouse.x*.12,3.),5)*smoothstep(.05,.45,abs(p.x+uMouse.x*.05));
  float mt=smoothstep(px,-px,p.y-mh);
  col=mix(col,vec3(.08,.02,.14),mt);
  col+=vec3(1.,.3,.8)*exp(-abs(p.y-mh)/(px*1.2+.0008))*.7;
 }else{
  float dy=hz-p.y;float z=.12/dy;
  float x=(p.x+uMouse.x*.12)*z;
  vec2 gp=vec2(x*2.,z*2.-t*.35);
  vec2 fw=uFw*fwidth(gp);vec2 gd=abs(fract(gp)-.5)/max(fw,1e-4);
  float ln=1.-min(min(gd.x,gd.y),1.);
  float far=smoothstep(.15,.6,max(fw.x,fw.y));
  ln=mix(ln,.15,far);
  col=vec3(.04,.01,.08)+vec3(1.,.2,.75)*ln*(.4+.6*exp(-dy*2.))*.9;
  col+=vec3(1.,.4,.45)*exp(-dy*14.)*.35;
  col+=vec3(1.,.5,.6)*exp(-abs(p.x+uMouse.x*.05)*6.)*exp(-dy*10.)*.2;
 }
 col+=vec3(1.,.5,.7)*exp(-abs(p.y-hz)/(px*1.5+.001))*.6;
 col=1.-exp(-col*1.3);
 fragColor=rexPost(col);
}`;

/* ---------- 11 · IMAGEN propia con paralaje ---------- */
const IMAGEN = `
uniform sampler2D uTex;uniform vec2 uTexRes;
void main(){
 vec2 uv=rexFC/uRes;float t=uTime;
 float ra=uRes.x/uRes.y,ri=uTexRes.x/max(uTexRes.y,1.);
 vec2 s=ra>ri?vec2(1.,ri/ra):vec2(ra/ri,1.);
 float z=1.08+.015*sin(t*.05);
 vec2 q=(uv-.5)*s/z+.5-uMouse*vec2(.018,.014)+vec2(.006*sin(t*.03),.004*cos(t*.037));
 q.y=1.-q.y;
 vec3 c=texture(uTex,q).rgb;
 vec2 p=(rexFC-.5*uRes)/uRes.y;vec2 m=uMouse*vec2(.5*ra,.5);
 c+=vec3(1.,.95,.9)*.08*exp(-length(p-m)*3.)*uActive;
 c*=1.-.35*dot(uv-.5,uv-.5)*1.6;
 fragColor=rexPost(c);
}`;

/* ---------- 12-16 · v1.5: fondos de FOTO animados (espacio real de la NASA y tu imagen con efectos) ---------- */
const FOTO = `
uniform sampler2D uTex;uniform vec2 uTexRes;
/* encaja la imagen cubriendo la pantalla (z>1 acerca) */
vec2 cubrir(vec2 uv,float z){float ra=uRes.x/uRes.y,ri=uTexRes.x/max(uTexRes.y,1.);vec2 s=ra>ri?vec2(1.,ri/ra):vec2(ra/ri,1.);vec2 q=(uv-.5)*s/z+.5;q.y=1.-q.y;return q;}
vec3 tx(vec2 q){return texture(uTex,q,log2(uFw)).rgb;}
vec3 txb(vec2 q,float b){return texture(uTex,q,b).rgb;}
/* mapa de flujo: el gas se mueve sin estirarse (dos muestras que se relevan) */
vec3 fluir(vec2 q,vec2 dir,float t){float a=fract(t),b=fract(t+.5),w=abs(1.-2.*a);return mix(tx(q-dir*a),tx(q-dir*b),w);}
vec2 rizo(vec2 p,float t){float e=.01;float n=fbm2(p+vec2(0.,t),4);return vec2(fbm2(p+vec2(0.,e+t),4)-n,-(fbm2(p+vec2(e,t),4)-n))/e;}
float lum(vec3 c){return dot(c,vec3(.299,.587,.114));}
vec3 satur(vec3 c,float s){return mix(vec3(lum(c)),c,s);}
`;

/* Montaña Mística (Nebulosa de Carina, Hubble): gas que fluye, roca en primer plano con paralaje, estrellas que titilan, chorros que laten */
const MONTANA = FOTO + `
void main(){
 vec2 uv=rexFC/uRes;float t=uTime;vec2 p=(rexFC-.5*uRes)/uRes.y;
 float z=1.12+.025*sin(t*.045);
 vec2 q0=cubrir(uv,z)+vec2(.008*sin(t*.03),.005*cos(t*.04));
 vec3 c0=tx(q0);
 // profundidad aproximada: roca cálida y oscura = cerca; gas azul = lejos
 float d=clamp((c0.r-c0.b)*2.2+.35*(1.-lum(c0)),0.,1.);
 vec2 q=q0-uMouse*vec2(-.006-.022*d,.005+.016*d);
 vec2 dir=(rizo(q*3.,t*.02)*.006+vec2(.0015,-.004))*(1.-d*.8);
 vec3 c=fluir(q,dir,t*.05);
 // borde de las columnas iluminado por las estrellas jóvenes (brilla y respira)
 float e=1./uTexRes.y*6.;float g=length(vec2(lum(txb(q+vec2(e,0.),3.))-lum(txb(q-vec2(e,0.),3.)),lum(txb(q+vec2(0.,e),3.))-lum(txb(q-vec2(0.,e),3.))));
 c+=vec3(1.,.78,.45)*smoothstep(.03,.12,g)*(.05+.04*sin(t*.9+q.y*30.))*smoothstep(.1,.5,d);
 // estrellas que titilan
 float l=lum(c);float est=smoothstep(.12,.35,l-lum(txb(q,4.)));float id=h21(floor(q*vec2(60.)));
 c+=c*est*(.45*sin(t*(1.5+id*3.)+id*40.));
 // chorros de las estrellas que nacen: laten despacio
 vec2 a=vec2(.68,.13),b=vec2(.25,.34);
 c+=vec3(.6,.85,1.)*(exp(-length((q-a)*vec2(1.,1.6))*28.)*(.25+.2*sin(t*1.1))+exp(-length(q-b)*35.)*(.18+.15*sin(t*.8+2.)));
 // polvo que flota delante (más cerca = se mueve más con el cursor)
 vec2 pp=p*3.+uMouse*.25+vec2(t*.03,t*.012);vec2 ip=floor(pp),fp=fract(pp)-.5;vec2 rn=h22(ip);
 c+=vec3(1.,.85,.7)*smoothstep(.05,0.,length(fp-(rn-.5)*.6))*step(.75,rn.x)*(.25+.25*sin(t+rn.y*30.));
 fragColor=rexPost(c*1.05);
}`;

/* Nebulosa del Cangrejo (Hubble): se expande despacio, filamentos que brillan, púlsar en el centro */
const CANGREJO = FOTO + `
void main(){
 vec2 uv=rexFC/uRes;float t=uTime;vec2 p=(rexFC-.5*uRes)/uRes.y;float ra=uRes.x/uRes.y;
 vec2 cen=vec2(uOff.x*.9,0.)+uMouse*vec2(.02,.015);
 float esc=1.08+.02*sin(t*.07);
 vec2 r=(p-cen)/esc;vec2 q=r+.5;q.y=1.-q.y;
 vec3 c=vec3(0.);
 vec2 dq=q-.5;float rr=length(dq);
 if(max(abs(dq.x),abs(dq.y))<.5){
  vec2 dir=normalize(dq+1e-4)*.012*smoothstep(.0,.25,rr)+rizo(q*4.,t*.03)*.003;
  c=fluir(q,dir,t*.04);
  float fil=n3(vec3(q*38.,t*.25));
  c*=.88+.3*fil*smoothstep(.05,.3,lum(c));
  c*=smoothstep(.5,.44,max(abs(dq.x),abs(dq.y)));
 }
 // estrellas del fondo, con paralaje propio
 c+=stars2(p+uMouse*.03,.0012,.9)*(1.-smoothstep(.0,.25,lum(c)));
 // púlsar: estrella de neutrones que gira; luz azul que late (suave, sin destellos fuertes)
 vec2 pr=(p-cen)/esc-vec2(-.02,.0);float dp=length(pr);
 float pul=.55+.45*pow(.5+.5*sin(t*4.),6.);
 c+=vec3(.55,.75,1.)*(exp(-dp*90.)*1.2*pul+exp(-dp*14.)*.12*pul);
 for(int i=0;i<3;i++){float f=fract(t*.12+float(i)/3.);c+=vec3(.4,.65,1.)*exp(-abs(dp-f*.32)*70.)*(1.-f)*.14;}
 fragColor=rexPost(c);
}`;

/* Júpiter (Juno): las bandas de nubes corren cada una a su velocidad, remolinos, atmósfera y una luna que pasa con su sombra */
const JUPITER = FOTO + `
void main(){
 vec2 uv=rexFC/uRes;float t=uTime;vec2 p=(rexFC-.5*uRes)/uRes.y;
 vec3 c=stars2(p*.9+uMouse*.02,.0011,.88)*.8;
 vec2 cen=vec2(uOff.x*1.1,-.02)+uMouse*vec2(.035,.025);float R=.43;
 vec2 s=(p-cen)/R;float r2=dot(s,s);
 // halo de la atmósfera
 float rr=sqrt(r2);c+=vec3(.55,.7,1.)*exp(-max(rr-1.,0.)*14.)*.22*smoothstep(1.25,1.,rr)*smoothstep(-.6,.6,-s.y+.3);
 if(r2<1.){
  float zz=sqrt(1.-r2);
  vec2 q=vec2(.5+s.x*.4635,.5-s.y*.4455);
  float lat=asin(clamp(s.y,-1.,1.));
  float vel=sin(lat*11.)*.6+sin(lat*23.+1.)*.25;
  vec2 dir=vec2(vel*.012*zz,0.)+rizo(q*6.,t*.015)*.0025*zz;
  vec3 pl=fluir(q,dir,t*.06);
  // luna (Io) que pasa por delante; su sombra va un poco detrás
  float ciclo=fract(t/70.);vec2 lu=vec2(mix(-1.5,1.5,ciclo),.28);
  float som=smoothstep(.075,.06,length(s-lu-vec2(-.12,-.03)));
  pl*=1.-.75*som;
  c=mix(c,pl,smoothstep(1.,.985,rr));
  float dl=length(s-lu);vec2 lm=(s-lu)/.06;vec3 ln=vec3(lm,sqrt(max(0.,1.-dot(lm,lm))));vec3 io=mix(vec3(.95,.82,.4),vec3(.8,.5,.25),n2(lm*4.+7.))*(.08+.92*clamp(dot(ln,normalize(vec3(-.5,.45,.55))),0.,1.));c=mix(c,io,smoothstep(.062,.055,dl));
 }else{
  float ciclo=fract(t/70.);vec2 lu=vec2(mix(-1.5,1.5,ciclo),.28);float dl=length(s-lu);
  if(abs(lu.x)>1.){vec2 lm=(s-lu)/.06;vec3 ln=vec3(lm,sqrt(max(0.,1.-dot(lm,lm))));vec3 io=mix(vec3(.95,.82,.4),vec3(.8,.5,.25),n2(lm*4.+7.))*(.08+.92*clamp(dot(ln,normalize(vec3(-.5,.45,.55))),0.,1.));c=mix(c,io,smoothstep(.062,.055,dl));}
 }
 fragColor=rexPost(c);
}`;

/* Tu imagen + FUEGO (acción): brasas que suben, llamas abajo, calor que ondula, luz que parpadea y líneas de velocidad */
const FUEGO = FOTO + `
float llama(vec2 p,float t){return fbm2(vec2(p.x*3.,p.y*2.-t*1.6),5);}
void main(){
 vec2 uv=rexFC/uRes;float t=uTime;vec2 p=(rexFC-.5*uRes)/uRes.y;float ra=uRes.x/uRes.y;
 float golpe=pow(.5+.5*sin(t*.9),8.);
 vec2 tiembla=vec2(n2(vec2(t*3.,1.))-.5,n2(vec2(1.,t*3.))-.5)*.004*(.4+golpe);
 vec2 q0=cubrir(uv,1.07+.015*golpe)-uMouse*vec2(-.012,.01)+tiembla;
 vec3 c0=tx(q0);float cal=smoothstep(.0,.35,c0.r-c0.b);
 vec2 q=q0+vec2(n2(q0*vec2(9.,5.)+vec2(0.,-t*1.8))-.5,n2(q0*vec2(7.,4.)+vec2(3.,-t*1.5))-.5)*.006*(cal+smoothstep(.45,0.,uv.y));
 vec3 c=tx(q);
 c=satur(c,1.25);c=(c-.5)*1.08+.5;
 float parpa=.85+.15*n2(vec2(t*6.,0.))+.1*golpe;
 c*=mix(vec3(1.),vec3(1.12,.98,.85)*parpa,cal);
 // llamas en la parte de abajo
 float y=uv.y;float f=llama(vec2(uv.x*ra,y),t)*(1.-y*2.6);f=smoothstep(.15,.6,f);
 c+=vec3(1.,.42,.08)*f*.9+vec3(1.,.85,.4)*pow(f,3.)*.6;
 // brasas que suben en tres capas
 for(int l=0;l<3;l++){float fl=float(l);float sc=6.+fl*5.;vec2 g=vec2(p.x*sc,p.y*sc-t*(1.2+fl*.6)*(.8+fl*.3));
  g.x+=sin(g.y*.7+fl)*.6;vec2 id=floor(g),fp=fract(g)-.5;vec2 rn=h22(id+fl*17.);
  if(rn.x>.55){float d=length(fp-(rn-.5)*.6);float br=(.6+.4*sin(t*8.+rn.y*40.));
   c+=mix(vec3(1.,.35,.05),vec3(1.,.85,.4),rn.y)*smoothstep(.09-fl*.02,0.,d)*br*(1.2-fl*.3);}}
 // líneas de velocidad desde el centro, muy suaves
 float an=atan(p.y,p.x);float lin=step(.93,h21(vec2(floor(an*60.),floor(t*6.))))*smoothstep(.35,.9,length(p));
 c+=vec3(1.,.9,.75)*lin*.12*(.3+golpe);
 // destello cálido de vez en cuando
 c+=vec3(1.,.5,.2)*golpe*.08;
 fragColor=rexPost(c);
}`;

/* Tu imagen + CALMA: viento suave, pétalos que caen, rayos de luz y brillitos */
const CALMA = FOTO + `
void main(){
 vec2 uv=rexFC/uRes;float t=uTime;vec2 p=(rexFC-.5*uRes)/uRes.y;float ra=uRes.x/uRes.y;
 vec2 q=cubrir(uv,1.06+.012*sin(t*.12))-uMouse*vec2(-.01,.008);
 // viento: ondula el pelo y la ropa muy suave
 q+=vec2(fbm2(q*3.+vec2(t*.15,0.),3)-.5,fbm2(q*3.+vec2(0.,t*.12)+5.,3)-.5)*.007;
 vec3 c=tx(q);
 c=satur(c,1.12);
 // brillitos donde la imagen ya es brillante
 vec2 gq=q*vec2(140.);vec2 iq=floor(gq);float id=h21(iq);float br=lum(txb((iq+.5)/140.,1.));
 float tw=pow(max(0.,sin(t*1.3+id*60.)),12.);
 c+=vec3(1.,.98,.95)*smoothstep(.22,0.,length(fract(gq)-.5))*step(.93,id)*smoothstep(.55,.85,br)*tw*.9;
 // rayos de luz diagonales que se mueven lento
 float ray=fbm2(vec2((p.x+p.y)*3.-t*.05,t*.03),3);
 c+=vec3(1.,.97,.9)*smoothstep(.45,.8,ray)*.12*smoothstep(-.6,.6,p.y+.3);
 // pétalos que caen (tres capas de profundidad, los cercanos más grandes y borrosos)
 for(int k=0;k<3;k++){float fk=float(k);float sc=4.+fk*3.;vec2 g=p*sc+vec2(t*.25*(1.+fk*.4),t*.45*(1.+fk*.3))+uMouse*(.3-fk*.08);
  vec2 id2=floor(g),fp=fract(g)-.5;vec2 rn=h22(id2+fk*31.);
  if(rn.x>.72){float an=t*(.6+rn.y)+rn.x*20.;mat2 m=mat2(cos(an),-sin(an),sin(an),cos(an));vec2 e=m*(fp-(rn-.5)*.5);
   float d=length(e*vec2(1.,2.2));float bl=.03+(2.-fk)*.03;
   float pe=smoothstep(.09+bl,.09-bl*.3,d);vec3 pc=mix(vec3(.38,.55,.95),vec3(.85,.9,1.),rn.y*.6+.4*smoothstep(.09,0.,d));
   c=mix(c,pc,pe*(.7-fk*.15));}}
 fragColor=rexPost(c);
}`;

/* ---------- DESPEGUE: regalo de lanzamiento (rex-lanzamiento.js lo suma a la lista de quien lo tiene) ---------- */
const DESPEGUE = `
const float DH=.68,DB=-.4;
float poliD(vec2 p,vec2 v[5]){float d=dot(p-v[0],p-v[0]);float s=1.;
 for(int i=0,j=4;i<5;j=i,i++){vec2 e=v[j]-v[i],w=p-v[i];vec2 b=w-e*clamp(dot(w,e)/dot(e,e),0.,1.);d=min(d,dot(b,b));
  bvec3 c=bvec3(p.y>=v[i].y,p.y<v[j].y,e.x*w.y>e.y*w.x);if(all(c)||all(not(c)))s=-s;}
 return s*sqrt(d);}
float segD(vec2 p,vec2 a,vec2 b){vec2 w=p-a,e=b-a;return length(w-e*clamp(dot(w,e)/dot(e,e),0.,1.));}
/* capa con borde oscuro: d en unidades del cohete, a = ancho de un pixel en esas unidades */
void capa(inout vec3 c,float d,vec3 k,float a){c=mix(c,vec3(.141,.102,.2),smoothstep(a,-a,d-1.15));c=mix(c,k,smoothstep(a,-a,d));}
void cohete(inout vec3 col,vec2 q,float a,float t){
 float f1=.88+.12*sin(t*23.)+.1*(n2(vec2(t*9.,1.))-.5);float y=-q.y;
 float k=clamp(y/(19.*f1),0.,1.);float w=5.2*sqrt(max(1.-k,0.))*(.75+.6*k*(1.-k)*2.);
 float fl=smoothstep(a+1.,-a-1.,abs(q.x+.5*sin(t*17.+y*.5)*k)-w)*step(-2.,y)*step(k,.999);
 col=mix(col,mix(vec3(1.,.96,.75),vec3(1.,.45,.2),smoothstep(.1,.85,k+abs(q.x)*.09)),fl);
 vec2 s=vec2(abs(q.x),q.y);
 vec2 A[5]=vec2[5](vec2(5.,16.),vec2(11.5,9.),vec2(13.8,-2.),vec2(10.,-.6),vec2(5.,3.));
 capa(col,poliD(s,A)-.5,q.x<0.?vec3(1.,.55,.32):vec3(.9,.38,.18),a);
 vec2 n=abs(q-vec2(0.,1.8))-vec2(4.2,2.2);capa(col,max(n.x,n.y),vec3(.29,.33,.53),a);
 vec2 r=vec2(8.9,27.),e=vec2(q.x,q.y-16.);float k0=length(e/r),k1=max(length(e/(r*r)),1e-4);
 float d=q.y>16.?k0*(k0-1.)/k1:max(s.x-8.9+1.5*pow((16.-q.y)/12.,2.),4.-q.y);
 vec3 b=vec3(.957,.945,1.);b=mix(b,vec3(1.,.478,.24),smoothstep(-a,a,q.y-33.));
 b=mix(b,vec3(.149,.208,.435),smoothstep(a,-a,abs(q.y-8.3)-1.3));
 b*=1.-.2*smoothstep(1.,7.5,q.x);capa(col,d,b,a);
 float v=length(q-vec2(0.,22.5));capa(col,v-4.9,vec3(1.,.82,.4),a);
 col=mix(col,mix(vec3(.16,.5,.85),vec3(.4,.87,1.),smoothstep(-3.,3.,q.y-22.5-q.x*.6)),smoothstep(a,-a,v-3.3));
 col=mix(col,vec3(1.),.85*smoothstep(a,-a,length(q-vec2(-1.1,23.7))-.95));
 vec2 C[5]=vec2[5](vec2(0.,13.),vec2(1.5,10.),vec2(1.2,-1.),vec2(-1.2,-1.),vec2(-1.5,10.));
 capa(col,poliD(q,C)-.2,vec3(1.,.478,.24),a);}
void main(){
 vec2 p=(rexFC-.5*uRes)/uRes.y;float px=1./uRes.y,t=uTime,asp=uRes.x/uRes.y;vec2 m=uMouse*.5;
 float f=.5-p.y;
 vec3 col=mix(vec3(.027,.039,.125),vec3(.102,.122,.333),smoothstep(0.,.4,f));
 col=mix(col,vec3(.353,.176,.431),smoothstep(.36,.64,f));col=mix(col,vec3(.851,.314,.247),smoothstep(.6,.81,f));
 col=mix(col,vec3(1.,.706,.36),smoothstep(.79,.95,f));
 vec2 ps=p+m*.012+vec2(t*.0006,0.);
 col+=stars2(ps,px,.86)*(.45+.9*n2(ps*34.+t*.55))*smoothstep(.62,.15,f);
 /* una estrella fugaz de vez en cuando */
 float n=floor(t/9.),u=fract(t/9.)*9.;vec2 a0=vec2((h21(vec2(n,3.))-.7)*asp,.25+.2*h21(vec2(n,8.)));
 vec2 di=normalize(vec2(1.,-.38));vec2 ca=a0+di*u*.55;vec2 w=p-ca;float lo=dot(w,-di);
 col+=vec3(1.,.92,.8)*exp(-abs(dot(w,vec2(-di.y,di.x)))/(px*1.1))*smoothstep(.16,0.,lo)*step(0.,lo)*smoothstep(.9,.5,u)*smoothstep(0.,.1,u)*.8;
 /* estela: x = X0 + DX·k², con k de 0 (suelo) a 1 (cohete) */
 float X0=.1*asp-m.x*.03,DX=min(.2*asp,.34);
 vec2 R=vec2(X0+DX,DB+DH)+vec2(.006*sin(t*.5),.011*sin(t*.37))+m*vec2(.02,.012);
 float H=R.y-DB;DX=R.x-X0;float k=(p.y-DB)/H,ks=clamp(k,0.,1.);
 float g=length(p-vec2(X0,DB));col+=vec3(1.,.5,.22)*.42*exp(-g*g*9.)*(.94+.06*sin(t*3.1));
 float an=1.-ks,wd=.007+.016*smoothstep(0.,.25,an)+.062*an*an;
 float cx=X0+DX*ks*ks,pe=sqrt(1.+pow(2.*DX*ks/H,2.));
 vec2 sp=vec2((p.x-cx)/pe,p.y)*vec2(1.,.8);
 float nu=fbm2(vec2(sp.x*13.,sp.y*13.+t*.32)+fbm2(sp*7.+vec2(4.,t*.12),3)*1.4,5);
 float ds=abs(p.x-cx)/pe-wd*(.45+1.15*nu);
 float hu=smoothstep(.3*wd+px,-.55*wd,ds)*smoothstep(-.06,0.,k)*smoothstep(1.,.985,k);
 float lu=.5+.5*clamp(-(p.x-cx)/(wd*1.4),-1.,1.);
 vec3 hc=mix(vec3(1.,.6,.48),vec3(.93,.86,.86),smoothstep(.15,.95,ks));hc=mix(hc*vec3(.72,.6,.72),hc*1.06,lu*.65+nu*.55);
 hc+=vec3(1.,.72,.35)*.6*exp(-an*14.);
 col=mix(col,hc,hu*mix(.93,.72,ks));
 float bx=(p.x-X0)/.34,bh=.075*exp(-bx*bx*2.2)*(.35+1.5*fbm2(vec2(sqrt(bx*bx+.02)*3.-t*.05,p.y*9.+p.x*2.-t*.07),4));
 col=mix(col,mix(vec3(.93,.55,.48),vec3(1.,.83,.64),smoothstep(0.,.06,p.y-DB+.02)),smoothstep(.022,-.03,p.y-DB-bh)*exp(-bx*bx*1.6)*.9);
 /* torre y cerros */
 float ac=max(asp,1.2);float h1=-.4+.0325*(sin((p.x/ac+.5)*9.+1.-m.x*.06)*.6+sin((p.x/ac+.5)*24.3-m.x*.1)*.4);
 float h2=-.447+.0175*(sin((p.x/ac+.5)*14.+1.-m.x*.14)*.6+sin((p.x/ac+.5)*37.8-m.x*.2)*.4);
 vec3 c1=mix(vec3(.3,.12,.28),vec3(.42,.17,.32),exp(-g*g*12.));
 col=mix(col,c1,smoothstep(px,-px,p.y-h1));
 vec2 q=p-vec2(X0-.088,0.);float top=-.242;
 if(abs(q.x)<.06&&q.y<top+.01){vec2 c=vec2(abs(q.x),mod(top-q.y,.0225));float l=abs(c.x-.0125)-.0016;
  l=min(l,max(abs(c.x-(abs(c.y-.01125)*1.11))*.7-.0011,c.x-.0125));l=min(l,max(min(c.y,.0225-c.y)-.0013,c.x-.0125));l=max(l,q.y-top);
  l=min(l,max(abs(q.x-.029)-.017,abs(q.y+.292)-.0026));
  col=mix(col,vec3(.102,.051,.18),smoothstep(px*.8,-px*.8,l));
  col+=vec3(1.,.25,.2)*exp(-length(q-vec2(0.,top+.004))*260.)*(.5+.5*sin(t*2.4));}
 col=mix(col,vec3(.165,.078,.25),smoothstep(px,-px,p.y-h2));
 /* cohete */
 const float E=.0025;float gi=atan(2.*DX/H)*.8;vec2 rq=p-R;
 col+=vec3(1.,.72,.38)*.5*exp(-dot(rq,rq)*190.)*(.93+.07*sin(t*19.));
 if(dot(rq,rq)<.0225){rq=vec2(rq.x*cos(gi)-rq.y*sin(gi),rq.x*sin(gi)+rq.y*cos(gi))/E;cohete(col,rq,px/E*.75,t);}
 fragColor=rexPost(col);
}`;

const FONDOS = {
  ojo:     { nombre: 'Ojo',          src: OJO,     suavizado: 9,   desc: 'Ojo gigante de hilos de luz roja. El iris sigue el cursor y parpadea.' },
  agujero: { nombre: 'Agujero negro', src: AGUJERO, pesado: true, suavizado: 1.6, desc: 'Disco de acreción cálido con lente gravitacional. Paralaje con el cursor.' },
  neon:    { nombre: 'Neón',         src: NEON,    suavizado: 3.5, desc: 'Cintas de luz que se curvan hacia el cursor.' },
  pop:     { nombre: 'Pop',          src: POP,     suavizado: 2.5, desc: 'Negro, amarillo y rosa con semitono. Lupa con el cursor, anillo al hacer clic.' },
  suave:   { nombre: 'Suave',        src: SUAVE,   suavizado: 1.8, desc: 'Cielo nocturno pastel con estrellas en paralaje y luz suave en el cursor.' },
  quasar:  { nombre: 'Quasar',       src: QUASAR,  suavizado: 1.6, desc: 'Núcleo brillante con disco en espiral y dos chorros de luz. El cursor inclina la vista.' },
  galaxia: { nombre: 'Galaxia',      src: GALAXIA, suavizado: 1.6, desc: 'Galaxia espiral que gira despacio. El cursor cambia el ángulo de la vista.' },
  aurora:  { nombre: 'Aurora',       src: AURORA,  suavizado: 2,   desc: 'Aurora boreal sobre montañas y un lago que la refleja. Las cortinas se mecen hacia el cursor.' },
  oceano:  { nombre: 'Océano',       src: OCEANO,  suavizado: 2.5, desc: 'Fondo marino con rayos de luz, plancton que brilla y se aparta del cursor, y medusas.' },
  imagen:  { nombre: 'Mi imagen',    src: IMAGEN,  suavizado: 2.5, desc: 'Tu propia imagen con paralaje suave y luz en el cursor.', oculto: true },
  despegue: { nombre: 'Despegue',     src: DESPEGUE, suavizado: 2,  desc: 'Un cohete sube al atardecer: el humo se mueve y las estrellas titilan.', oculto: true },
  retro:   { nombre: 'Retro',        src: RETRO,   suavizado: 2.2, desc: 'Atardecer synthwave con sol rayado y cuadrícula. El cursor mueve la cámara.' },
  /* v1.5: fotos reales de la NASA animadas (img = archivo en ui/fondos/, se carga al elegirlo) */
  montana: { nombre: 'Montaña Mística', src: MONTANA, img: 'montana.jpg', suavizado: 2, desc: 'Nebulosa de Carina (Hubble). El gas fluye, la roca se mueve con el cursor y las estrellas titilan.' },
  cangrejo:{ nombre: 'Cangrejo',     src: CANGREJO, img: 'cangrejo.jpg', suavizado: 2, desc: 'Nebulosa del Cangrejo (Hubble). Se expande despacio y el púlsar del centro late.' },
  jupiter: { nombre: 'Júpiter',      src: JUPITER, img: 'jupiter.jpg', suavizado: 2, desc: 'Júpiter visto por Juno. Las nubes corren por bandas y una luna pasa con su sombra.' },
  /* v1.5: tu imagen con efectos (usan la imagen de f.imagen(archivo, estilo)) */
  imagenFuego: { nombre: 'Mi imagen · fuego', src: FUEGO, propia: true, suavizado: 3, desc: 'Tu imagen con brasas, llamas, calor y líneas de velocidad.', oculto: true },
  imagenCalma: { nombre: 'Mi imagen · calma', src: CALMA, propia: true, suavizado: 2, desc: 'Tu imagen con viento suave, pétalos y rayos de luz.', oculto: true }
};
const ESTILOS_IMAGEN = { suave: 'imagen', fuego: 'imagenFuego', calma: 'imagenCalma' };
/* v1.8: medido en una Radeon 780M: todos los fondos menos el agujero cuestan ~0,6 ms por cuadro a tamaño real (antes 0,3 a la mitad),
   así que se dibujan directo. El agujero («pesado») cuesta 5 ms: se dibuja a escala y se juntan cuadros (1,6 ms). */
const CALIDADES = { baja: .5, media: .75, alta: 1, ultra: 1 };
const CALIDADES_PESADO = { baja: .5, media: .6, alta: .8, ultra: 1 };
const MAX_PIX = 3840 * 2160;
const VS = '#version 300 es\nin vec2 p;void main(){gl_Position=vec4(p,0.,1.);}';
/* v1.8 · nitidez del agujero: se dibuja con pocos píxeles (escala) pero en cada cuadro se corren medio píxel, y este paso
   junta los últimos cuadros a la resolución real de la pantalla. Lo que se mueve rápido usa solo el cuadro nuevo. */
const FS_JUNTAR = `#version 300 es
precision highp float;
uniform sampler2D uBajo;uniform sampler2D uHist;uniform vec4 uFC;uniform vec2 uTam;uniform float uMov;
out vec4 o;
void main(){
 // las 4 muestras nuevas más cercanas y lo que había guardado justo en esos puntos: si no cambió nada, se queda el detalle guardado
 vec2 lp=gl_FragCoord.xy/uFC.zw-uFC.xy-.5;ivec2 i=ivec2(floor(lp));vec2 f=lp-vec2(i);ivec2 mx=ivec2(uTam)-1;
 vec3 c=vec3(0.),g=vec3(0.);float dif=0.;
 for(int k=0;k<4;k++){
  ivec2 e=ivec2(k&1,k>>1);ivec2 q=clamp(i+e,ivec2(0),mx);
  vec3 n=texelFetch(uBajo,q,0).rgb,v=textureLod(uHist,(vec2(q)+.5+uFC.xy)/uTam,0.).rgb;
  float w=(e.x==1?f.x:1.-f.x)*(e.y==1?f.y:1.-f.y);
  c+=n*w;g+=v*w;vec3 d=abs(n-v);dif+=w*max(d.x,max(d.y,d.z));
 }
 vec3 h=texelFetch(uHist,ivec2(gl_FragCoord.xy),0).rgb;
 o=vec4(clamp(c+(h-g)*max(0.,exp(-dif*5.)-uMov),0.,1.),1.);
}`;
const FS_MOSTRAR = `#version 300 es
precision highp float;
uniform sampler2D uHist;uniform float uGrano;uniform float uT;out vec4 o;
float h21(vec2 p){vec3 p3=fract(vec3(p.xyx)*.1031);p3+=dot(p3,p3.yzx+33.33);return fract((p3.x+p3.y)*p3.z);}
void main(){o=vec4(texelFetch(uHist,ivec2(gl_FragCoord.xy),0).rgb+(h21(gl_FragCoord.xy+fract(uT*7.13)*97.)-.5)/255.*1.6*uGrano,1.);}`;
const SALTOS = [[-.25, -.25], [.25, .25], [.25, -.25], [-.25, .25]]; // con escala .5 caen justo en los 4 píxeles reales
const halton = (i, b) => { let f = 1, r = 0; while (i) { f /= b; r += f * (i % b); i = Math.floor(i / b); } return r - .5; };
const UNIS = ['uRes','uTime','uMouse','uBlink','uQ','uClick','uPupil','uActive','uOff','uTex','uTexRes','uAj','uAj2','uClickPos','uFade','uTinte','uFC','uFw'];
/* ajustes visuales (v1.3); se pueden fijar para todos o solo para un fondo */
const AJUSTES_DEF = { brillo: 1, contraste: 1, saturacion: 1, tono: 0, vineta: .12, grano: 1, ondaClic: 1, luzCursor: .4, cursor: 1, deriva: true, fundido: 700 };
const TINTES = { despegue: [1, .7, .4], ojo: [1, .25, .2], agujero: [1, .7, .4], neon: [.4, .8, 1], pop: [1, .85, .3], suave: [.85, .75, 1], quasar: [.6, .75, 1], galaxia: [.8, .8, 1], aurora: [.4, 1, .7], oceano: [.35, .85, 1], retro: [1, .4, .8], imagen: [1, .95, .9], montana: [1, .75, .5], cangrejo: [.5, .8, 1], jupiter: [1, .85, .65], imagenFuego: [1, .5, .2], imagenCalma: [.7, .8, 1] };
const ease = x => x * x * (3 - 2 * x);

function montar(destino, nombre, opciones) {
  const o = Object.assign({ rutaImagenes: 'fondos/', calidad: 'auto', fpsMax: 60, fpsSinFoco: 15, velocidad: 1, transicion: 450, escucharEn: window }, opciones || {});
  let aj = Object.assign({}, AJUSTES_DEF, o.ajustes || {}); const ajFondo = Object.assign({}, o.ajustesPorFondo || {});
  const ajDe = id => Object.assign({}, aj, ajFondo[id] || {});
  let pendiente = null, previo = null, tFade = 1, tPrevio = 0; const clicPos = { x: 0, y: 0 }; let forzado = null;
  let canvas, propio = false;
  if (destino instanceof HTMLCanvasElement) canvas = destino;
  else {
    canvas = document.createElement('canvas'); propio = true;
    canvas.className = 'rex-fondo';
    Object.assign(canvas.style, { position: 'absolute', top: '0', left: '0', width: '100%', height: '100%', display: 'block', pointerEvents: 'none', zIndex: '0' });
    (destino || document.body).prepend(canvas);
  }
  canvas.style.transition = 'opacity ' + o.transicion + 'ms ease';
  let gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: false });
  if (!gl) {
    canvas.style.background = 'radial-gradient(ellipse at 70% 40%,#3a2416,#0a0706 60%)';
    console.warn('[RexFondos] WebGL2 no disponible: se usa un degradado estático.');
    const nada = () => {}; return { cambiar: nada, calidad: nada, fps: nada, pausar: nada, reanudar: nada, destruir: nada, info: () => ({ webgl2: false }) };
  }

  /* v1.7: GPU integrada o débil (Radeon 780M, Intel UHD/Iris, render por software): en «auto» el
     agujero arranca más ligero. «auto» va a 30 FPS como máximo y solo baja la escala si la GPU no da. */
  const infoGpu = gl.getExtension('WEBGL_debug_renderer_info');
  const gpu = String((infoGpu && gl.getParameter(infoGpu.UNMASKED_RENDERER_WEBGL)) || gl.getParameter(gl.RENDERER) || '');
  const gpuDebil = /Radeon(\(TM\))?( \d{3}M)? Graphics|Vega \d* ?Graphics|Intel(?!.*\bArc\b)|Basic Render|SwiftShader|llvmpipe|Mali|Adreno/i.test(gpu);
  let fijo = false; // «Fondo quieto»: dibuja un cuadro y para (casi 0 % de GPU)
  let actual = FONDOS[nombre] ? nombre : 'agujero';
  let progs = {}, buf = null, vao = null;
  let modo = o.calidad, rachaMala = 0, noSubir = 0;
  const tope = () => { const p = FONDOS[actual].pesado; return modo === 'auto' ? (p ? (gpuDebil ? .5 : .6) : 1) : (p ? CALIDADES_PESADO : CALIDADES)[modo] || 1; };
  const juntar = () => !!FONDOS[actual].pesado && modo !== 'baja'; // «baja» es siempre lo más ligero, sin el paso extra
  let escala = tope();
  let raf = 0, siguiente = 0, ultimo = 0, t = 0, pausado = false, oculto = document.hidden, enFoco = document.hasFocus();
  const reduce = root.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
  const ms = { x: 0, y: 0, tx: 0, ty: 0, activo: 0, ultimoMov: -1e9, sacada: 0 };
  const parpadeo = { inicio: -9, prox: 2.5, doble: false };
  let tex = null, imgFuente = null, juego = false, fpsAntes = null;
  const texs = {}; // v1.5: una textura por fondo de foto { tex, img }
  let nit = null, W = 2, H = 2, w = 2, h = 2, nCuadro = 0, desdeCero = true; const antes = { x: 0, y: 0 }; // v1.8: W×H pantalla, w×h lo que se dibuja
  let clic = 99, fpsMedido = 0, acum = 0, nAcum = 0, tEval = 0, rachaBuena = 0;

  function initGL() {
    buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    vao = gl.createVertexArray(); gl.bindVertexArray(vao);
    gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    progs = {}; nit = null; tex = null; if (imgFuente) subirImagen(imgFuente);
    for (const k in texs) texs[k].tex = crearTex(texs[k].img);
  }
  function subirImagen(img) {
    imgFuente = img;
    if (!tex) tex = gl.createTexture();
    llenarTex(tex, img);
  }
  function crearTex(img) { const t2 = gl.createTexture(); llenarTex(t2, img); return t2; }
  function llenarTex(tt, img) {
    gl.bindTexture(gl.TEXTURE_2D, tt);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  }
  function sh(type, src) {
    const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) { const e = gl.getShaderInfoLog(s); gl.deleteShader(s); throw new Error(e); }
    return s;
  }
  function programa(n, src, unis) {
    if (progs[n]) return progs[n];
    const pr = gl.createProgram();
    gl.attachShader(pr, sh(gl.VERTEX_SHADER, VS));
    gl.attachShader(pr, sh(gl.FRAGMENT_SHADER, src || HEAD + FONDOS[n].src));
    gl.bindAttribLocation(pr, 0, 'p'); gl.linkProgram(pr);
    if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(pr));
    const u = {}; (unis || UNIS).forEach(k => u[k] = gl.getUniformLocation(pr, k));
    return (progs[n] = { pr, u });
  }

  function redimensionar() {
    const r = canvas.getBoundingClientRect();
    const dpr = root.devicePixelRatio || 1;
    W = r.width * dpr; H = r.height * dpr;
    if (W * H > MAX_PIX) { const k = Math.sqrt(MAX_PIX / (W * H)); W *= k; H *= k; }
    W = Math.max(2, Math.round(W)); H = Math.max(2, Math.round(H));
    w = Math.max(2, Math.round(W * escala)); h = Math.max(2, Math.round(H * escala));
    if (!juntar() && !fijo) { W = w; H = h; }
    if (canvas.width !== W || canvas.height !== H) { canvas.width = W; canvas.height = H; if (fijo) arrancar(); } // cambiar el tamaño borra el cuadro
  }
  function lienzo(a, l) {
    const tt = gl.createTexture(), fb = gl.createFramebuffer();
    gl.bindTexture(gl.TEXTURE_2D, tt); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGB10_A2, a, l);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tt, 0);
    return { tt, fb, a, l };
  }
  const soltar = x => { if (x) { gl.deleteTexture(x.tt); gl.deleteFramebuffer(x.fb); } };
  function prepararNitidez() {
    if (!nit) nit = {};
    if (!nit.bajo || nit.bajo.a !== w || nit.bajo.l !== h) { soltar(nit.bajo); nit.bajo = lienzo(w, h); }
    if (!nit.h0 || nit.h0.a !== W || nit.h0.l !== H) { soltar(nit.h0); soltar(nit.h1); nit.h0 = lienzo(W, H); nit.h1 = lienzo(W, H); desdeCero = true; }
  }
  function soltarNitidez() { if (nit) { soltar(nit.bajo); soltar(nit.h0); soltar(nit.h1); nit = null; } }
  const ro = new ResizeObserver(redimensionar); ro.observe(canvas);

  function onMove(e) {
    const r = canvas.getBoundingClientRect();
    ms.tx = Math.max(-1.2, Math.min(1.2, ((e.clientX - r.left) / r.width) * 2 - 1));
    ms.ty = Math.max(-1.2, Math.min(1.2, -(((e.clientY - r.top) / r.height) * 2 - 1)));
    ms.ultimoMov = performance.now();
  }
  function onDown(e) { onMove(e); clic = 0; clicPos.x = ms.tx; clicPos.y = ms.ty; if (actual === 'ojo') parpadeo.prox = t; }
  function onVis() { oculto = document.hidden; oculto ? parar() : arrancar(); }
  function onFocus() { enFoco = true; } function onBlur() { enFoco = false; }
  o.escucharEn.addEventListener('pointermove', onMove, { passive: true });
  o.escucharEn.addEventListener('pointerdown', onDown, { passive: true });
  document.addEventListener('visibilitychange', onVis);
  root.addEventListener('focus', onFocus); root.addEventListener('blur', onBlur);
  canvas.addEventListener('webglcontextlost', e => { e.preventDefault(); parar(); });
  canvas.addEventListener('webglcontextrestored', () => { initGL(); arrancar(); });

  function curvaParpadeo(x) { return x < .38 ? ease(x / .38) : 1 - ease((x - .38) / .62); }

  function frame(now) {
    raf = requestAnimationFrame(frame);
    let fpsObj = enFoco ? o.fpsMax : o.fpsSinFoco;
    if (modo === 'auto') fpsObj = Math.min(fpsObj, 30);
    if (now - ms.ultimoMov > 20000 && tFade >= 1 && !forzado && !fijo) fpsObj = Math.min(fpsObj, 20);
    const intervalo = 1000 / fpsObj;
    if (now < siguiente - 1) return;
    siguiente = Math.max(siguiente + intervalo, now - intervalo);
    const dtMs = ultimo ? now - ultimo : intervalo; ultimo = now;
    const dt = Math.min(dtMs / 1000, .1);
    t += dt * o.velocidad * (reduce ? .4 : 1);
    clic += dt;

    // calidad automática
    acum += dtMs; nAcum++;
    if (now - tEval > 1000) {
      const media = acum / nAcum; fpsMedido = 1000 / media; acum = 0; nAcum = 0; tEval = now;
      if (modo === 'auto' && enFoco) {
        // baja solo si va lento dos segundos seguidos (un tirón suelto la dejaba borrosa) y tarda un minuto en volver a subir
        if (media > intervalo * 1.22) { rachaBuena = 0; if (++rachaMala >= 2 && escala > .42) { escala = Math.max(.4, escala * .85); rachaMala = 0; noSubir = now + 60000; redimensionar(); } }
        else if (media < intervalo * 1.06) { rachaMala = 0; if (++rachaBuena >= 4 && now > noSubir && escala < tope()) { escala = Math.min(tope(), escala * 1.08); rachaBuena = 0; redimensionar(); } }
        else rachaBuena = 0;
      }
    }

    // cursor (suavizado + inactividad)
    const F = FONDOS[actual];
    const quieto = now - ms.ultimoMov > 3500;
    ms.activo += ((quieto ? 0 : 1) - ms.activo) * (1 - Math.exp(-dt * (quieto ? .5 : 3)));
    if (actual === 'ojo' && quieto && now > ms.sacada) {
      ms.tx = (Math.random() * 2 - 1) * .65; ms.ty = (Math.random() * 2 - 1) * .5;
      ms.sacada = now + 900 + Math.random() * 2400;
    }
    const A = ajDe(actual);
    let ox = ms.tx, oy = ms.ty;
    // deriva: si no mueves el ratón, la cámara sigue viva con un vaivén lento
    if (A.deriva && actual !== 'ojo' && !reduce) { const d = 1 - ms.activo; ox = ox * (1 - d) + d * .35 * Math.sin(t * .11); oy = oy * (1 - d) + d * .22 * Math.sin(t * .083 + 1.3); }
    const a = 1 - Math.exp(-dt * F.suavizado);
    ms.x += (ox * A.cursor - ms.x) * a; ms.y += (oy * A.cursor - ms.y) * a;
    if (tFade < 1) tFade = Math.min(1, tFade + dtMs / Math.max(1, A.fundido)); else previo = null;
    tPrevio += dt * o.velocidad;

    // parpadeo
    let bl = 0;
    if (actual === 'ojo') {
      if (t >= parpadeo.prox) { parpadeo.inicio = t; parpadeo.prox = t + 2.8 + Math.random() * 4.5; parpadeo.doble = Math.random() < .18; }
      const bt = t - parpadeo.inicio, dur = .26;
      if (bt < dur) bl = curvaParpadeo(bt / dur);
      else if (parpadeo.doble && bt > dur + .07 && bt < 2 * dur + .07) bl = curvaParpadeo((bt - dur - .07) / dur);
    }

    // v1.4: animaciones guiadas (intro de bienvenida, videos): parpadeo, brillo, mirada y onda controlados desde fuera
    let multBrillo = 1, tonoF = 0, satF = 1;
    if (forzado) {
      let f = null; try { f = forzado.fn((now - forzado.t0) / 1000) || {}; } catch (e) { f = {}; }
      if (f.fin) forzado = null;
      if (f.blink != null) bl = f.blink;
      if (f.brillo != null) multBrillo = f.brillo;
      if (f.tono) tonoF = f.tono;          // v1.6: giro de color extra en grados (intro: Gargantúa morado)
      if (f.sat != null) satF = f.sat;
      if (f.mx != null) { ms.x = f.mx; ms.y = f.my || 0; }
      if (f.clic) { clic = 0; clicPos.x = f.cx || 0; clicPos.y = f.cy || 0; }
    }
    const asp = W / H;
    // solo el agujero junta cuadros; con «Fondo quieto» o 4K también va directo
    const directo = !juntar() || escala >= .99 || (fijo && tFade >= 1 && !forzado);
    let jx = 0, jy = 0;
    if (directo) { soltarNitidez(); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, W, H); }
    else {
      prepararNitidez(); nCuadro++;
      if (Math.abs(escala - .5) < .01) [jx, jy] = SALTOS[nCuadro % 4];
      else { const i = nCuadro % (escala < .5 ? 12 : 6) + 1; jx = halton(i, 2); jy = halton(i, 3); }
      gl.bindFramebuffer(gl.FRAMEBUFFER, nit.bajo.fb); gl.viewport(0, 0, w, h);
    }
    // cuánto mueve el ratón la imagen: al moverla rápido manda el cuadro nuevo (0 = quieta, 1 = no se junta nada)
    const mov = desdeCero || tFade < 1 ? 1 : Math.min(1, Math.hypot(ms.x - antes.x, ms.y - antes.y) / Math.max(dt, .001) * .5);
    const fc = directo ? [0, 0, 1, 1] : [jx, jy, W / w, H / h];
    gl.bindVertexArray(vao);
    if (previo && tFade < 1) {
      gl.disable(gl.BLEND); if (!dibujar(previo, 1, tPrevio)) return;
      gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      dibujar(actual, ease(tFade), t); gl.disable(gl.BLEND);
    } else { gl.disable(gl.BLEND); dibujar(actual, 1, t); }
    if (!directo) {
      desdeCero = false; gl.disable(gl.BLEND); gl.viewport(0, 0, W, H);
      const J = programa('_juntar', FS_JUNTAR, ['uBajo', 'uHist', 'uFC', 'uTam', 'uMov']);
      gl.bindFramebuffer(gl.FRAMEBUFFER, nit.h1.fb); gl.useProgram(J.pr);
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, nit.h0.tt); gl.uniform1i(J.u.uHist, 1);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, nit.bajo.tt); gl.uniform1i(J.u.uBajo, 0);
      gl.uniform4f(J.u.uFC, fc[0], fc[1], fc[2], fc[3]); gl.uniform2f(J.u.uTam, w, h); gl.uniform1f(J.u.uMov, mov);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      const M = programa('_mostrar', FS_MOSTRAR, ['uHist', 'uGrano', 'uT']);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.useProgram(M.pr);
      gl.bindTexture(gl.TEXTURE_2D, nit.h1.tt); gl.uniform1i(M.u.uHist, 0); gl.uniform1f(M.u.uGrano, A.grano); gl.uniform1f(M.u.uT, t);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      const x = nit.h0; nit.h0 = nit.h1; nit.h1 = x;
    }
    antes.x = ms.x; antes.y = ms.y;
    if (fijo && tFade >= 1 && !forzado) parar();
    function dibujar(id, alfa, tt) {
    let P;
    try { P = programa(id); } catch (err) { console.error('[RexFondos] ' + id + ':', err.message); parar(); return false; }
    const Aj = ajDe(id), ti = TINTES[id] || [1, 1, 1];
    gl.useProgram(P.pr);
    gl.uniform2f(P.u.uRes, W, H); gl.uniform4f(P.u.uFC, fc[0], fc[1], fc[2], fc[3]); gl.uniform1f(P.u.uFw, directo ? 1 : escala + (1 - escala) * mov);
    gl.uniform1f(P.u.uTime, tt);
    gl.uniform2f(P.u.uMouse, ms.x, ms.y);
    gl.uniform1f(P.u.uBlink, bl);
    gl.uniform1f(P.u.uQ, Math.max(0, Math.min(1, ((fijo ? 1 : escala) - .4) / .6)));
    gl.uniform1f(P.u.uClick, clic);
    gl.uniform1f(P.u.uPupil, 1 + .05 * Math.sin(t * .6) - .2 * Math.exp(-clic * 2.5) - .06 * ms.activo);
    gl.uniform1f(P.u.uActive, ms.activo);
    gl.uniform2f(P.u.uOff, Math.max(0, Math.min(.3, (asp - 1) * .32)), 0);
    const TX = FONDOS[id].img ? texs[id] : (tex ? { tex, img: imgFuente } : null);
    if (TX && P.u.uTex) { gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, TX.tex); gl.uniform1i(P.u.uTex, 0); gl.uniform2f(P.u.uTexRes, TX.img.width || TX.img.videoWidth || 1, TX.img.height || TX.img.videoHeight || 1); }
    gl.uniform4f(P.u.uAj, Aj.brillo * multBrillo, Aj.contraste, Aj.saturacion * satF, (Aj.tono + tonoF) * Math.PI / 180);
    gl.uniform4f(P.u.uAj2, Aj.vineta, directo ? Aj.grano : 0, Aj.ondaClic, Aj.luzCursor);
    gl.uniform2f(P.u.uClickPos, clicPos.x, clicPos.y); gl.uniform1f(P.u.uFade, alfa); gl.uniform3f(P.u.uTinte, ti[0], ti[1], ti[2]);
    gl.drawArrays(gl.TRIANGLES, 0, 3); return true;
    }
  }
  function arrancar() { if (!raf && !pausado && !oculto && !(juego && !fpsAntes)) { ultimo = 0; siguiente = 0; raf = requestAnimationFrame(frame); } }
  function parar() { if (raf) cancelAnimationFrame(raf); raf = 0; }

  initGL(); redimensionar(); arrancar();

  const yo = {
    cambiar(n) {
      if (!FONDOS[n] || n === actual) return;
      // v1.5: los fondos de foto cargan su imagen la primera vez y luego entran con fundido
      if (FONDOS[n].img && !texs[n]) {
        const yo = this, im = new Image(); pendiente = n; im.decoding = 'async'; im.src = o.rutaImagenes + FONDOS[n].img;
        im.decode().then(() => { texs[n] = { tex: crearTex(im), img: im }; if (pendiente === n) yo.cambiar(n); }).catch(e => console.error('[RexFondos] no se pudo cargar ' + im.src, e));
        return;
      }
      pendiente = null;
      if (FONDOS[n].propia && !tex) return; // sin imagen propia todavía
      // fundido cruzado real entre los dos fondos (sin pasar por negro)
      try { programa(n); } catch (e) { console.error('[RexFondos] ' + n + ':', e.message); return; }
      previo = actual; tPrevio = t; actual = n; t = 0; clic = 99; tFade = 0; escala = tope(); redimensionar(); arrancar();
    },
    calidad(q) { if (q === modo) return; modo = q; escala = tope(); redimensionar(); },
    fps(n) { o.fpsMax = n; },
    fpsSinFoco(n) { o.fpsSinFoco = n; },
    velocidad(v) { if (v == null) return o.velocidad; o.velocidad = v; },
    /* v1.4: f.forzar(t => ({ blink, brillo, mx, my, clic, tono, sat, fin })) guía la animación (t en segundos desde la llamada). f.forzar(null) la quita. */
    forzar(fn) { forzado = fn ? { fn, t0: performance.now() } : null; arrancar(); },
    actual() { return actual; },
    /* Ajustes visuales en vivo: f.ajustes({ brillo: 1.1 }) para todos, o f.ajustes({ grano: 0 }, 'pop') solo para un fondo.
       Sin argumentos devuelve los ajustes del fondo actual. f.ajustes(null, 'pop') quita los del fondo. */
    ajustes(cambios, id) {
      if (cambios === undefined) return ajDe(actual);
      if (id) { if (cambios === null) delete ajFondo[id]; else ajFondo[id] = Object.assign({}, ajFondo[id] || {}, cambios); }
      else aj = Object.assign({}, aj, cambios);
      arrancar(); // en «Fondo quieto» redibuja el cuadro con los ajustes nuevos
      return { todos: Object.assign({}, aj), porFondo: JSON.parse(JSON.stringify(ajFondo)) };
    },
    /* Carga una imagen propia (URL, File/Blob o <img>) y cambia al fondo 'imagen'.
       v1.5: estilo 'suave' (paralaje), 'fuego' (acción: brasas y llamas) o 'calma' (pétalos y luz). Sin fuente: solo cambia el estilo. */
    async imagen(fuente, estilo) {
      const destino = ESTILOS_IMAGEN[estilo] || 'imagen';
      if (!fuente) { if (tex) this.cambiar(destino); return; }
      let img = fuente;
      if (fuente instanceof Blob) img = await createImageBitmap(fuente);
      else if (typeof fuente === 'string') { img = new Image(); img.crossOrigin = 'anonymous'; img.src = fuente; await img.decode(); }
      const max = gl.getParameter(gl.MAX_TEXTURE_SIZE), w = img.width, h = img.height;
      if (Math.max(w, h) > max) { const k = max / Math.max(w, h), c = document.createElement('canvas'); c.width = Math.round(w * k); c.height = Math.round(h * k); c.getContext('2d').drawImage(img, 0, 0, c.width, c.height); img = c; }
      subirImagen(img); if (actual === destino) { previo = null; tFade = 1; arrancar(); } else this.cambiar(destino);
    },
    /* Modo juego: mientras corre un juego, el fondo se pausa (o baja a pocos FPS) para dejar la GPU libre. */
    modoJuego(activo, como) {
      if (activo === juego) return; juego = activo;
      document.documentElement.dataset.rxJuego = activo ? 'si' : 'no'; // quita el vidrio esmerilado (estilos.css)
      if (activo) { if (como === 'lento') { fpsAntes = o.fpsMax; o.fpsMax = 10; } else parar(); }
      else { if (fpsAntes) { o.fpsMax = fpsAntes; fpsAntes = null; } arrancar(); } // vuelve como estaba (si el usuario lo había pausado, sigue pausado)
    },
    /* v1.7: imagen fija del fondo actual (sin animación). f.quieto(true|false); sin argumento dice si lo está. */
    quieto(si) { if (si === undefined) return fijo; fijo = !!si; if (fijo) { previo = null; tFade = 1; if (t < 6) t = 6; } redimensionar(); arrancar(); },
    pausar() { pausado = true; parar(); },
    reanudar() { pausado = false; arrancar(); },
    destruir() {
      parar(); ro.disconnect();
      o.escucharEn.removeEventListener('pointermove', onMove); o.escucharEn.removeEventListener('pointerdown', onDown);
      document.removeEventListener('visibilitychange', onVis);
      root.removeEventListener('focus', onFocus); root.removeEventListener('blur', onBlur);
      const ext = gl.getExtension('WEBGL_lose_context'); if (ext) ext.loseContext();
      if (propio) canvas.remove();
    },
    info() { return { juego, ajustes: ajDe(actual), fondo: actual, modo, escala: +escala.toFixed(2), ancho: canvas.width, alto: canvas.height, dibujaAncho: w, dibujaAlto: h, fps: Math.round(fpsMedido), pausado: pausado || oculto, quieto: fijo, gpu, gpuDebil }; }
  };
  // v1.5: si arranca con un fondo de foto (o de imagen propia), se muestra Galaxia mientras carga la foto
  if (FONDOS[actual].img || FONDOS[actual].propia) { const quiere = actual; actual = 'galaxia'; yo.cambiar(quiere); }
  return yo;
}

const lista = Object.keys(FONDOS).filter(id => !FONDOS[id].oculto).map(id => ({ id, nombre: FONDOS[id].nombre, desc: FONDOS[id].desc }));
/* Sugiere un fondo que combine con el juego. Recibe lo que REX sepa: motor, género o nombre. */
const REGLAS = [
  [/terror|horror|miedo|creepy|zombi|resident|silent|five nights|fnaf/i, 'ojo'],
  [/cozy|granja|farm|vida|slice|romance|dating|novela visual|visual novel|vn\b/i, 'suave'],
  [/espacio|space|sci-?fi|galax|\bstar\b|nave|cosmic|mass effect|no man/i, 'galaxia'],
  [/cyber|neon|synth|retro|arcade|80s|outrun|ritmo|rhythm/i, 'retro'],
  [/mar|ocean|agua|pirat|subnautica|pesca|fish|abyss/i, 'oceano'],
  [/nieve|snow|invierno|winter|nordic|vikingo|skyrim|montaña/i, 'aurora'],
  [/acci[oó]n|shooter|fps|carreras|racing|lucha|fight/i, 'neon'],
  [/comic|anime|manga|pop|cartoon|plataformas|platform/i, 'pop'],
  [/rpg|fantas|aventura|adventure|jrpg/i, 'quasar']
];
const POR_MOTOR = { 'RPG Maker': 'quasar', 'Ren\'Py': 'suave', 'Unity': 'neon', 'Unreal': 'agujero', 'Godot': 'aurora', 'GameMaker': 'retro', 'TyranoBuilder': 'suave', 'Wolf RPG': 'quasar', 'Kirikiri': 'suave' };
function sugerir(info) {
  const i = info || {}, texto = [i.genero, i.nombre, (i.etiquetas || []).join(' ')].filter(Boolean).join(' ');
  for (const [re, id] of REGLAS) if (re.test(texto)) return id;
  for (const k in POR_MOTOR) if (i.motor && i.motor.toLowerCase().includes(k.toLowerCase())) return POR_MOTOR[k];
  return 'agujero';
}
/* Para dibujar un fondo fuera de REX (rex-fondo, el del escritorio): su shader completo y sus datos. */
function fuente(id) { const F = FONDOS[id]; return F ? { glsl: HEAD + F.src, img: F.img || null, tinte: TINTES[id] || [1, 1, 1], suavizado: F.suavizado } : null; }
const api = { fuente, montar, lista, sugerir, AJUSTES_DEF, estilosImagen: Object.keys(ESTILOS_IMAGEN), version: '1.8.0', regalo: { id: 'despegue', nombre: FONDOS.despegue.nombre, desc: FONDOS.despegue.desc } };
if (typeof module === 'object' && module.exports) module.exports = api;
root.RexFondos = api;
})(typeof window !== 'undefined' ? window : this);
