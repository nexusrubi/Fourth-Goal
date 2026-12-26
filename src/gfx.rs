//! Draws the stadium and players with OpenGL, the same on computers and phones.
use crate::{body::{Pose, Rig, NB}, look::Dress, stadium::{self, Shape, Vert}, teams::{self, all, base}};
use egui_glow::glow::{self, HasContext, PixelUnpackData::Slice};
use glam::{vec3, Mat4, Quat, Vec3, Vec4};

type Prog = glow::Program;
struct Mesh { vao: glow::VertexArray, n: i32 }
#[derive(Clone)] pub struct Man { pub pose: Box<Pose>, pub dress: Dress, pub tall: f32, pub heft: f32, /** 0 finest. */ pub lod: usize, /** 0 none, or a ring under his feet of this color. */ pub mark: Option<[f32; 4]> }
#[derive(Clone)] pub struct Shot { pub eye: Vec3, pub at: Vec3, pub fov: f32, pub men: Vec<Man>, pub balls: Vec<(Vec3, Quat)>, pub home: usize, pub time: f32, pub night: bool, pub cheer: f32, /** Line to gain and of scrimmage, along the field in metres. */ pub lines: Option<(f32, f32)>, pub flip: bool, pub stage: bool, /** An open field, no stadium. */ pub open: bool, /** How soft the background is, as a part of the picture's height. */ pub blur: f32, pub scale: f32, /** For a video: drawn at its full size and at its best, however long that takes. */ pub film: bool, /** 0 low to 2 high. */ pub fine: usize, pub score: [i32; 6], pub rings: Vec<(Vec3, f32, [f32; 4])> }
pub struct Gfx { men: Prog, sun: Prog, world: Prog, sky: Prog, ball: Prog, blit: Prog, ring: Prog, dark: Prog, /** Even noise in one look instead of four sums. */ grain: glow::Texture, /** His letters, and the soft creases in his shirt. */ cloth: [glow::Texture; 2], lods: Vec<Mesh>, /** Where each setting of each program is, once asked. */ at: std::cell::RefCell<std::collections::HashMap<(Prog, usize, usize), Option<glow::UniformLocation>>>, /** Every haircut, and where each lies. */ hair: (Mesh, Vec<[[(i32, i32); 3]; 2]>), /** The other helmets, and where each of their shells and masks lies. */ helms: Helm, bones: glow::Texture, atlas: glow::Texture, head: glow::Texture, logos: Vec<Option<glow::Texture>>, turn: u32, place: Option<(usize, Mesh, Vec<Block>)>, /** The stadium of a clip, while a menu shows another. */ other: Option<(usize, Mesh, Vec<Block>)>, balls: Mesh, empty: glow::VertexArray, shadow: (glow::Framebuffer, glow::Texture), target: Option<Target>, spare: Option<Target>, pub rig: std::sync::Arc<Rig> }
type Helm = (Mesh, [[(i32, i32); 2]; 7], [[(i32, i32); 2]; 8], [(i32, i32); 2]);
/// A piece of the stadium: first corner, how many, and the box round it.
struct Block { at: i32, n: i32, lo: Vec3, hi: Vec3 }
struct Target { n: i32, tiny: (glow::Framebuffer, glow::Texture), w: i32, h: i32, fb: glow::Framebuffer, col: glow::Renderbuffer, dep: glow::Renderbuffer, out: glow::Framebuffer, tex: glow::Texture, deep: glow::Texture }
const SH: i32 = if cfg!(any(target_os = "android", target_arch = "wasm32")) { 1024 } else { 2048 };
/// Phones and browsers.
pub const SMALL: bool = cfg!(any(target_os = "android", target_os = "ios", target_arch = "wasm32"));
/// The most rows of points the 3D picture gets, low to high. Phones have far more than they can light one by one.
pub const ROWS: [f32; 3] = if SMALL { [540.0, 800.0, 1080.0] } else { [720.0, 1080.0, 1440.0] };
const MOST: i32 = 32;

const LIGHT: &str = "
uniform vec3 uEye; uniform vec3 uSun; uniform vec3 uSunC; uniform vec3 uUp; uniform vec3 uDown; uniform vec3 uRim; uniform vec3 uRimC; uniform mat4 uShade; uniform sampler2DShadow uMap; uniform float uTime; uniform float uShadeOn; uniform float uNight; uniform float uSoft; uniform int uTaps;
float shade(vec3 w, vec3 n){ if(uShadeOn<.5) return 1.; vec4 q=uShade*vec4(w+n*(.010+.004*uSoft),1.); vec3 p=q.xyz*.5+.5; if(p.x<0.||p.x>1.||p.y<0.||p.y>1.||p.z>1.) return 1.; float s=0.; const float d=1./2048.;
 float t=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.2832; for(int i=0;i<uTaps;i++){ float k=float(i)+.5; float a=k*2.39996+t; vec2 o=vec2(cos(a),sin(a))*sqrt(k/float(uTaps))*uSoft*d; s+=texture(uMap,vec3(p.xy+o,p.z-.0009)); } return s/float(uTaps); }
float ton(float x){ return x<.52?x:.52+.48*(1.-exp(-(x-.52)/.48)); }
vec3 aces(vec3 x){ float l=max(x.r,max(x.g,x.b))+1e-5; vec3 y=x*(ton(l)/l); return clamp(mix(y,vec3(ton(l)),clamp((l-1.)*.18,0.,.55)),0.,1.); }
// What a shiny thing sees around it: turf, dark stands, the banks of floodlights, then sky.
vec3 around(vec3 r, float a){ float z=r.z; float w=.03+a*.9; float az=atan(r.y,r.x);
 vec3 up=mix(vec3(.030,.036,.055),uUp*1.5,1.-uNight); vec3 st=mix(vec3(.060,.056,.054),vec3(.20,.20,.21),1.-uNight)*(.7+.5*sin(az*31.)*sin(z*70.+az*9.)*(1.-smoothstep(.0,.2,a)));
 vec3 c=mix(uDown*vec3(.75,1.05,.6),st,smoothstep(-w,w,z)); c=mix(c,up,smoothstep(.42-w,.42+w,z));
 float pan=smoothstep(.10+w,.03,abs(z-.50))*smoothstep(.12,.30+a,abs(sin(az*2.+.5)))/(1.+a*7.); c+=uNight*pan*vec3(3.4,3.5,3.7); c+=uSunC*(1.-uNight)*pow(max(dot(r,uSun),0.),30./(.05+a*4.))*1.2; return c; }
float ggx(float nh, float a){ float d=nh*nh*(a*a-1.)+1.; return a*a/(3.1416*d*d+1e-5); }
vec3 lit(vec3 c, vec3 n, vec3 w, float rough, float metal, float sh, float ao){ c=c*c; vec3 v=normalize(uEye-w); vec3 h=normalize(v+uSun), h2=normalize(v+uRim); float nl=max(dot(n,uSun),0.), nl2=max(dot(n,uRim),0.), nv=max(dot(n,v),.02);
 float a=rough*rough; vec3 f0=mix(vec3(.04),c,metal); vec3 F=f0+(1.-f0)*pow(1.-max(dot(h,v),0.),5.); vec3 F2=f0+(1.-f0)*pow(1.-max(dot(h2,v),0.),5.); float g=.25/(max(nl,nv)*.9+.1), g2=.25/(max(nl2,nv)*.9+.1);
 vec3 dif=c*(1.-metal); vec3 amb=mix(uDown,uUp,n.z*.5+.5)*ao; vec3 e=around(reflect(-v,n),a);
 vec3 Fv=f0+(max(vec3(1.-rough),f0)-f0)*pow(1.-nv,5.); float so=clamp(ao*1.25-.25,0.,1.);
 return dif*(uSunC*nl*sh+uRimC*nl2*(.35+.65*ao)+amb)+min(F*ggx(max(dot(n,h),0.),a)*g,vec3(8.))*uSunC*nl*sh*3.14+min(F2*ggx(max(dot(n,h2),0.),a)*g2,vec3(8.))*uRimC*nl2*so*3.14+e*Fv*so*(1.-.55*rough); }
";
const MAN_V: &str = "
layout(location=0) in vec3 aP; layout(location=1) in vec4 aN; layout(location=2) in vec2 aU; layout(location=3) in uvec4 aJ; layout(location=4) in vec4 aW; layout(location=5) in vec4 aA; layout(location=6) in vec4 aH; layout(location=7) in vec4 aM;
uniform mat4 uVP; uniform sampler2D uBones; uniform int uWho; uniform int uHide; uniform int uUnder; uniform int uOpen; uniform float uHeft; uniform float uBuff; uniform int uBrace; out float vA; out vec3 vX; out vec3 vZ;
out vec3 vR; out vec3 vRN; out vec3 vW; out vec3 vN; out vec2 vU; flat out int vPart;
// What a mask covers of his head: 1 the whole of it but his eyes, 2 up to his nose, 3 his neck and jaw, 4 a tight collar.
float covers(int k, vec3 p){ float ax=abs(p.x); if(k==1){ vec2 q=vec2(ax/.069,(p.z-1.8175-.05*ax)/.0265); float e=pow(pow(abs(q.x),3.)+pow(abs(q.y),3.),.3333); return 1.-(1.-smoothstep(.93,1.03,e))*step(p.y,-.05); }
 if(k==2) return 1.-smoothstep(-.0015,.0015,p.z-(1.797-.10*ax+.20*max(p.y+.09,0.)*step(ax,.2))); if(k==3) return 1.-smoothstep(-.0015,.0015,p.z-(1.706+.36*max(p.y+.10,0.)-.25*max(p.y+.01,0.))); if(k==4) return 1.-smoothstep(-.0015,.0015,p.z-(1.668+.10*max(p.y+.05,0.))); return 0.; }
float band(int k, vec3 p){ if(k==0) return 0.; float z=p.z-(1.872-.22*max(p.y+.09,0.)); if(k==2) return smoothstep(-.014,-.011,z); return smoothstep(-.016,-.013,z)*(1.-smoothstep(.018,.021,z)); }
float hump(float x, float c, float w){ x=(x-c)/w; return exp(-x*x); }
float body0(float ax){ return 1.-smoothstep(.12,.22,ax); }
mat4 bone(uint j){ int x=int(j)*3; vec4 a=texelFetch(uBones,ivec2(x,uWho),0),b=texelFetch(uBones,ivec2(x+1,uWho),0),c=texelFetch(uBones,ivec2(x+2,uWho),0); return mat4(a.x,b.x,c.x,0.,a.y,b.y,c.y,0.,a.z,b.z,c.z,0.,a.w,b.w,c.w,1.); }
void main(){ int part=int(round(aN.w*127.)); vPart=part; vR=aP; vec3 n=normalize(aN.xyz); vRN=n; vU=aU;
 if(part==10||part==11||part<40&&((uHide>>part)&1)==1){ gl_Position=vec4(2.,2.,2.,1.); vW=vec3(0.); vN=vec3(0.,0.,1.); vA=1.; vX=vN; vZ=vN; return; }
 vec3 p=aP; if((part>=15&&part<=19)||part==23){ if(uUnder==1&&part==15) { vec3 w=p-vec3(0.,-.050,1.800); p-=normalize(w)*.0095*smoothstep(1.802,1.814,p.z); } if(uUnder==1&&part==18&&p.z>1.80&&abs(p.x)>.070) p.x*=.86; p=vec3(0.,-.050,1.790)+(p-vec3(0.,-.050,1.790))*vec3(.985,.985,.985); const float a=.235; vec2 q=p.yz-vec2(.0,1.70); p.yz=vec2(q.x*cos(a)-q.y*sin(a)+.022,q.x*sin(a)+q.y*cos(a)+1.7105); n.yz=vec2(n.y*cos(a)-n.z*sin(a),n.y*sin(a)+n.z*cos(a)); } float ax=abs(p.x); vA=uOpen==1?aA.y:aA.x; if(part==0) vA=mix(max(vA,.92),vA,smoothstep(1.10,1.22,aP.z));
 if(part<4||part==5||part==6||part==8||part==10||part==11||part==21){ float mb=uBuff*(uBuff<0.?.62:1.); float g=aH.w*uHeft+aM.w*mb; p+=n*g; if(part==10) p.z-=n.z*g; n=normalize(n-(aH.xyz*uHeft+aM.xyz*mb)*1.15); }
 if(part==5&&ax>.15&&p.z>1.3){ // slimmer where the sleeve covers it, so it never shows through the cloth
  vec3 d=vec3(sign(p.x)*.838,0.,-.546), q=p-vec3(sign(p.x)*.16,.012,1.58); float t=dot(q,d); vec3 o=q-d*t; p-=o*.17*(1.-smoothstep(.070,.105,t)); }
 if(part==2){ /* tucked in behind the belt, under the shirt */ float k=smoothstep(1.070,1.084,aP.z); p.xy-=normalize(n.xy+1e-5)*.022*k; p.z=min(p.z,1.092); }
 if(part==6) p+=n*(.006+.004*max(uBuff,0.)); if(part==8) p+=n*.0035; if(part==3&&p.z>.46) p-=n*.006*smoothstep(.46,.50,p.z); if(part==10){ p.z-=.013; p+=n*.001; p.xy+=normalize(n.xy+1e-5)*.010*max(uHeft,0.); } if(part==21){ p.y-=.05*uHeft; }
 if((part==3||part==25)&&aP.z<.24){ int b=(uBrace>>8)&15; float top=b==2?.215:b==3||b==4?.185:b==5?.200:0.; if(top>0.) p+=n*(part==25?.0015:.0055)*(1.-smoothstep(top-.003,top+.001,aP.z)); }
 if(part==5&&ax>.18&&aP.z>.8){ int k=(p.x>0.?uBrace>>12:uBrace>>14)&3; float t=(ax-.18)*.838-(aP.z-1.58)*.546; if(k>0) p+=n*.0026*(k==2?1.-smoothstep(.233,.239,t):k==3?smoothstep(.296,.302,t):1.); }
 if((uBrace&63)!=0&&(part==2||part==5)){ int sd=p.x>0.?1:2; int kd=(uBrace>>4)&3; float t=(ax-.18)*.838-(aP.z-1.58)*.546; // Braces stand a little off him, their hinges more
  if(part==2&&(uBrace&sd)!=0){ float k=smoothstep(.528,.546,aP.z)*smoothstep(.768,.750,aP.z); float h=kd==0?smoothstep(.80,.95,vRN.x*sign(aP.x)):0.; p+=n*k*(.006+.007*h); }
  if(part==5&&((uBrace>>2)&sd)!=0&&ax>.18&&aP.z>.9){ float k=smoothstep(.192,.206,t)*smoothstep(.350,.336,t); float h=kd==0?smoothstep(.80,.95,vRN.z*.838+abs(vRN.x)*.546):0.; p+=n*k*(.006+.005*h); } }
 if(part==7&&!(aU.x>.99&&aU.y>.99)){ int nk=(uBrace>>16)&15, wk=(uBrace>>20)&7; if(nk>0&&nk<5) p+=n*.0042*covers(nk,aP); if(wk>0&&uOpen==1) p+=n*(wk==2?.006:.0050)*band(wk,aP); }
 if(part==5&&ax>.18&&((uBrace>>26)&(p.x>0.?1:2))!=0){ int wk=(uBrace>>23)&7; float t=(ax-.18)*.838-(aP.z-1.58)*.546; float on=0.; if(wk==1) on=smoothstep(.447,.450,t)*.0032; else if(wk==2) on=smoothstep(.425,.434,t)*smoothstep(.500,.491,t)*.0085; else if(wk==3) on=smoothstep(.392,.396,t)*smoothstep(.500,.496,t)*.0065; else if(wk==4) on=smoothstep(.292,.296,t)*.0034; else if(wk==5) for(int i=0;i<3;i++){ float x=t-.420-.028*float(i); on+=smoothstep(.0105,.007,abs(x))*.006; } p+=n*on; }
 mat4 m=bone(aJ.x)*aW.x; if(aW.y>0.)m+=bone(aJ.y)*aW.y; if(aW.z>0.)m+=bone(aJ.z)*aW.z; if(aW.w>0.)m+=bone(aJ.w)*aW.w;
 vec4 w=m*vec4(p,1.); vW=w.xyz; vN=mat3(m)*n; vX=normalize(m[0].xyz); vZ=normalize(m[2].xyz); gl_Position=uVP*vec4(w.xyz,1.); }";
/// Players in flat colours, for test machines without a graphics chip: they take minutes over the real one.
const MAN_PLAIN: &str = "
in vec3 vR; in vec3 vRN; in vec3 vW; in vec3 vN; in vec2 vU; flat in int vPart; in float vA; in vec3 vX; in vec3 vZ; out vec4 o; uniform vec4 uCol[37];
void main(){ vec3 c=vPart==0?uCol[0].rgb:vPart==2?uCol[5].rgb:vPart==3?uCol[8].rgb:vPart==15?uCol[10].rgb:uCol[15].rgb; o=vec4(c*(.45+.55*max(dot(normalize(vN),vec3(-.4,-.5,.77)),0.)),1.); }";
const MAN_F: &str = "
#define EX .0293
#define EZ 1.8189
in vec3 vR; in vec3 vRN; in vec3 vW; in vec3 vN; in vec2 vU; flat in int vPart; in float vA; in vec3 vX; in vec3 vZ; uniform int uOpen; uniform int uShell; out vec4 o;
uniform vec4 uCol[37]; uniform sampler2D uAtlas; uniform sampler2D uHead; uniform sampler2D uLogo; uniform int uNum; uniform int uName[14]; uniform int uLen; uniform float uFlip; uniform float uFine; uniform float uBump; uniform float uBuffF;
float hash(vec2 p){ p=fract(p*vec2(123.34,456.21)); p+=dot(p,p+45.32); return fract(p.x*p.y); }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
vec2 glyph(int g, vec2 q, vec2 dx, vec2 dy){ if(q.x<0.||q.x>1.||q.y<0.||q.y>1.) return vec2(0.); vec2 u=(vec2(float(g%8),float(g/8))+vec2(q.x,1.-q.y)*.984+.008)/vec2(8.,5.); return textureGrad(uAtlas,u,dx*vec2(.125,-.2),dy*vec2(.125,-.2)).rg; }
// What a mask covers of his head: 1 the whole of it but his eyes, 2 up to his nose, 3 his neck and jaw, 4 a tight collar.
float covers(int k, vec3 p){ float ax=abs(p.x); if(k==1){ vec2 q=vec2(ax/.069,(p.z-1.8175-.05*ax)/.0265); float e=pow(pow(abs(q.x),3.)+pow(abs(q.y),3.),.3333); return 1.-(1.-smoothstep(.93,1.03,e))*step(p.y,-.05); }
 if(k==2) return 1.-smoothstep(-.0015,.0015,p.z-(1.797-.10*ax+.20*max(p.y+.09,0.)*step(ax,.2))); if(k==3) return 1.-smoothstep(-.0015,.0015,p.z-(1.706+.36*max(p.y+.10,0.)-.25*max(p.y+.01,0.))); if(k==4) return 1.-smoothstep(-.0015,.0015,p.z-(1.668+.10*max(p.y+.05,0.))); return 0.; }
float band(int k, vec3 p){ if(k==0) return 0.; float z=p.z-(1.872-.22*max(p.y+.09,0.)); if(k==2) return smoothstep(-.014,-.011,z); return smoothstep(-.016,-.013,z)*(1.-smoothstep(.018,.021,z)); }
// Two digits across, one in the middle if there is only one. q is centred, in numbers of digit heights.
uniform sampler2D uLetters; uniform sampler2D uCrease;
const float ADV[40]=float[40](.578,.578,.578,.578,.578,.578,.578,.578,.578,.578,.666,.652,.624,.688,.604,.584,.678,.708,.308,.612,.672,.548,.896,.738,.708,.638,.708,.648,.588,.612,.696,.656,.956,.646,.616,.608,.380,.278,.248,.300);
// How far inside a letter this is, in ems: x from where it starts, y from its middle.
float inside(int g, vec2 e, vec2 dx, vec2 dy){ vec2 k=vec2(e.x*200.+28.,128.-e.y*200.)/256.; if(k.x<.004||k.x>.996||k.y<.004||k.y>.996) return -.08; vec2 m=vec2(200./2048.,-200./1280.); return (textureGrad(uLetters,(vec2(float(g%8),float(g/8))+k)/vec2(8.,5.),dx*m,dy*m).r-.5)*.16; }
float digits(vec2 e, vec2 dx, vec2 dy){ if(uNum<10) return inside(uNum,e+vec2(.289,0.),dx,dy); return max(inside(uNum/10,e+vec2(.578,0.),dx,dy),inside(uNum%10,e,dx,dy)); }
// Sewn on: a soft shadow round it, its outline, the letter, and a dashed thread just inside. em and edge in metres.
void sew(inout vec3 c, inout float on, float d, float em, float edge, vec3 fill, vec3 rim, vec2 dx, vec2 dy, vec2 q){ float w=max(length(dx),length(dy))*.7+1e-5, a=d+edge/em; float o=smoothstep(-w,w,a), f=smoothstep(-w,w,d); c*=1.-.42*exp(-max(-a,0.)*em/.0026)*step(-.079,d);
 c=mix(c,rim,o); c=mix(c,fill,f); float th=smoothstep(.0011,.0014,d*em)*(1.-smoothstep(.0019,.0022,d*em))*step(.5,fract((q.x+q.y)*215.))*(1.-smoothstep(.0006,.0016,w*em)); c=mix(c,fill*.66+.03,th*.8); on=max(on,o); }
// Open knit: rows of small holes between raised threads, sizes in metres.
void weave(inout vec3 c, vec2 q, float p){ vec2 k=q*(3.14159/p)*vec2(1.,1.15); float h=clamp((abs(cos(k.x)*cos(k.y))-.45)/.4,0.,1.); float w=max(length(dFdx(q)),length(dFdy(q)))/p; h=mix(h,.26,smoothstep(.22,.60,w)); float l=dot(c,vec3(.3,.59,.11)); float a=mix(.52,.13,smoothstep(.45,.80,l)); c=c*(1.-a*h)+(1.-h)*a*.05; }
vec2 number(vec2 q, float w){ vec2 dx=dFdx(q)/vec2(w,1.),dy=dFdy(q)/vec2(w,1.); if(uNum<10) return glyph(uNum,vec2(q.x/w+.5,q.y+.5),dx,dy); float x=q.x/w+1.; int k=x<1.?uNum/10:uNum%10; return glyph(k,vec2(fract(clamp(x,0.,1.9999)),q.y+.5)+vec2(x<0.?-9.:x>=2.?9.:0.,0.),dx,dy); }
// Patterns shared by sleeves, socks and shoes. q runs round and along in metres; 1 where the second color goes.
float print(int k, vec2 q, float f){ float w=fwidth(q.y)+fwidth(q.x)+1e-5;
 if(k==1){ float x=.5+q.x/.052, y=q.y/.075; float i=floor(x); x=fract(x)-.5; y=fract(y+i*.5)-.5; float d=y>0.?abs(x-.10-y*-.35+.02):abs(x+.10+y*-.35*-1.+.06); d=min(abs(x-(y>.02?.16-y*.55:y<-.02?-.16-y*.55:-y*3.)),1.); return smoothstep(.10+w*9.,.10-w*9.,d)*step(abs(y),.42); }
 if(k==2){ vec2 g=q*vec2(62.,46.); g.x+=.5*step(.5,fract(g.y*.5)); vec2 h=vec2(fract(g.x)-.5,fract(g.y)); float d=length(vec2(h.x,h.y-.1)*vec2(1.,.8)); return smoothstep(.46,.58,d); }
 if(k==3){ float a=noise(vec2(q.x*75.,3.))*.075+noise(vec2(q.x*190.+7.,9.))*.030; return smoothstep(a+w,a-w,q.y); }
 if(k==4){ float a=noise(q*46.+7.), b=noise(q*95.+2.); return max(smoothstep(.74,.76,a),smoothstep(.80,.82,b)); }
 if(k==5){ vec2 g=floor(q*46.); return step(.5,fract((g.x+g.y)*.5)); }
 if(k==6){ vec2 g=q*24.; g.x+=.5*step(.5,fract(floor(g.y)*.5)); vec2 h=fract(g)-.5; float a=atan(h.x,h.y); float r5=.17+.13*abs(fract(a*.7958+.5)-.5)*-2.+.13; return smoothstep(r5+.03,r5-.03,length(h)); }
 if(k==7){ float a=.5+.5*noise(vec2(q.x*62.,4.)); a=a*a*.16+.022*step(.6,noise(vec2(floor(q.x*70.),2.))); float dr=smoothstep(a+w,a-w,q.y); return dr; }
 return 0.; }
// What the shop sells. q in metres: 1 galaxy, 2 lightning, 3 leopard, 4 gold, 5 toxic, 6 ice.
vec3 lux(int k, vec2 q, vec3 a, vec3 b, inout float r, inout float m){
 if(k==1){ float n1=noise(q*24.+3.)*.6+noise(q*61.)*.4, n2=noise(q*19.+31.)*.65+noise(q*70.+9.)*.35; vec3 c=mix(vec3(.012,.010,.045),vec3(.30,.05,.52),smoothstep(.38,.72,n1)); c=mix(c,vec3(.04,.32,.75),smoothstep(.52,.80,n2)*.9); c=mix(c,vec3(.98,.35,.70),smoothstep(.66,.86,n1*.7+n2*.4)); for(int i=0;i<2;i++){ vec2 g=q*(i==0?150.:270.); vec2 f=floor(g); float h=noise(f*3.7+float(i)*13.); vec2 d=fract(g)-.5; c+=vec3(1.,.96,.9)*step(.74,h)*smoothstep(.20,.03,length(d))*(i==0?1.:.6); } r=.34; return c; }
 if(k==2){ float w=9.; vec2 z=vec2(q.x+(noise(vec2(q.y*46.,1.))-.5)*.034+(noise(vec2(q.y*150.,5.))-.5)*.011,q.y); float d=abs(fract(z.x*19.+.25)-.5)/19.; float br=abs(fract((q.x+q.y*.55+(noise(vec2(q.y*90.,8.))-.5)*.03)*15.)-.5)/15.+.0016*step(noise(q*22.),.52)*4.; float e=min(d,br); vec3 c=a*.12+vec3(.006,.010,.030); c+=mix(b,vec3(.35,.65,1.),.45)*exp(-e*520.)*.9; c=mix(c,vec3(.95,.98,1.),smoothstep(.0014,.0005,e)); r=.4; return c; }
 if(k==3){ vec2 g=q*52.; vec2 f=floor(g); float best=9.; vec2 at=vec2(0.); for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++){ vec2 o=f+vec2(x,y); vec2 c=o+vec2(noise(o*5.3+2.),noise(o*7.1+17.))*.9; float d=length((g-c)*vec2(1.,.85)); if(d<best){ best=d; at=o; } } float wob=(noise(q*150.)-.5)*.24; float ang=noise(g*1.7+at); float ring=smoothstep(.30,.34,best+wob)*smoothstep(.54,.49,best+wob)*step(.36,ang); vec3 base=mix(vec3(.86,.60,.26),vec3(.94,.78,.50),noise(q*30.)); vec3 c=mix(base,vec3(.52,.28,.09),smoothstep(.36,.30,best+wob)); c=mix(c,vec3(.035,.022,.015),ring); r=.62; return c; }
 if(k==4){ float br=noise(vec2(q.x*30.,q.y*900.))*.12+noise(q*34.)*.14; r=.24; m=.55; return vec3(1.,.74,.24)*(.90+br); }
 if(k==5){ float n1=noise(q*36.)+.4*noise(q*88.); float v=smoothstep(.10,.02,abs(n1-.70)); vec3 c=mix(vec3(.012,.030,.016),vec3(.02,.13,.035),noise(q*55.)); c=mix(c,vec3(.36,1.,.08),v); c+=vec3(.12,.40,.02)*exp(-abs(n1-.70)*9.); r=.30; return c; }
 float n1=noise(q*30.), n2=noise(q*78.); float cr=smoothstep(.050,.010,abs(n1-.5))+.6*smoothstep(.045,.010,abs(n2-.52)); r=.12; m=.10; return mix(mix(vec3(.30,.62,.90),vec3(.74,.92,1.),noise(q*16.)),vec3(1.),min(cr,1.)*.85); }
float ridge(vec2 p){ float n=1.-abs(2.*noise(p)-1.); return n*n; }
// Cloth: how high the folds stand at a place on him.
// Pulled tight over the pads: soft creases from under the arms and just above the belt, and nothing across his number.
float shirt(vec3 p){ float ax=abs(p.x); vec2 w=vec2(noise(p.xz*6.+p.y*3.),noise(p.zx*7.+4.))-.5; float low=smoothstep(1.20,1.09,p.z), pit=exp(-pow((ax-.165)/.045,2.))*exp(-pow((p.z-1.41)/.10,2.));
 float a=ridge(vec2(p.x*5.+p.y*6.,p.z*15.)+w*2.2), b=ridge(vec2((ax*.7+p.z)*15.,(p.z-ax)*4.+p.y*5.)+w*1.6+9.); return a*.0030*low+b*.0036*pit; }
// A soft pad under the cloth, with rounded corners.
float pad(vec2 q, vec2 h){ vec2 d=abs(q)-h+.022; return smoothstep(.009,-.009,length(max(d,0.))+min(max(d.x,d.y),0.)-.022); }
float pant(vec3 p){ float ax=abs(p.x); vec2 w=vec2(noise(p.xz*9.),noise(p.zy*9.+3.))-.5; float hip=exp(-pow((p.z-.98)/.09,2.))*smoothstep(.16,.03,ax), kb=exp(-pow((p.z-.60)/.07,2.))*smoothstep(-.02,.05,p.y), th=smoothstep(.55,.70,p.z)*smoothstep(1.05,.9,p.z);
 return ridge(vec2((p.z+ax*.8)*24.,ax*6.+p.y*5.)+w*2.)*.0026*hip+ridge(vec2(p.z*34.,p.x*8.)+w)*.0024*kb+ridge(vec2(p.x*7.+p.y*7.,p.z*13.)+w*2.4)*.0010*th+(pad(vec2(ax-.135,p.z-.815),vec2(.046,.085))*.0034+pad(vec2(ax-.150,p.z-.615),vec2(.040,.050))*.0030)*smoothstep(-.03,-.06,p.y); }
// Knitted cloth: rows of small holes. How deep a hole is here, fading out before it shimmers.
// Tattoos, shaded the way they are needled: how dark, 0 to 1. A rose, a skull and curling smoke, each about one across.
float rose(vec2 p){ float r=length(p); if(r>1.12) return 0.; float d=0.; for(int k=0;k<3;k++){ float n=k==0?6.:k==1?5.:3.,R=k==0?.60:k==1?.36:.15,w=k==0?.46:k==1?.36:.24; for(int i=0;i<6;i++){ if(float(i)>=n) break; float a=6.2832*(float(i)+.37*float(k))/n; vec2 c=vec2(cos(a),sin(a)); vec2 f=p-c*R; float u=dot(f,c),v=dot(f,vec2(-c.y,c.x)); float e=length(vec2(u*1.05-.10*cos(v*7.),v*.86))-w; float q=smoothstep(.015,-.015,e); float sh=.08+.74*smoothstep(w*.55,-w*.95,u)+.18*smoothstep(.10,.02,abs(e+.09))*step(0.,u); d=mix(d,sh,q); d=max(d,smoothstep(.040,.014,abs(e))); } } float a=atan(p.y,p.x); return max(d,smoothstep(.17,.13,r)*smoothstep(.16,.05,abs(fract(r*9.+a*.16)-.5))); }
float skull(vec2 p){ float h=length(vec2(p.x,(p.y-.22)*1.05))-.62; float j=max(abs(p.x)-.36+.10*p.y*p.y,abs(p.y+.50)-.34); float b=min(h,j); float d=smoothstep(.02,-.02,b)*(.10+.55*smoothstep(-.30,.0,b)); d=max(d,smoothstep(.045,.015,abs(b))); vec2 e=vec2(abs(p.x)-.27,p.y-.10); d=max(d,smoothstep(.20,.15,length(e*vec2(1.,1.15)))); d=max(d,smoothstep(.04,.0,max(abs(p.x)*1.6+(p.y+.22)*.7-.07,abs(p.y+.22)-.12))); float t=step(abs(p.y+.60),.16)*step(abs(p.x),.31); d=max(d,t*max(smoothstep(.05,.02,abs(fract(p.x*7.)-.5)),smoothstep(.030,.012,abs(p.y+.60)))); d=max(d,.6*smoothstep(.03,.0,abs(p.x-.18+.12*sin(p.y*14.)*.4))*step(.45,p.y)*step(h,-.02)); return d; }
float smoke(vec2 q){ vec2 w=q+vec2(noise(q*1.3+4.),noise(q*1.3+11.))*1.5; float n=noise(w*1.6)*.65+noise(w*3.7)*.35; float c=abs(fract(n*3.2)-.5)*2.; return .10+.45*n*n+.42*smoothstep(.80,.98,c); }
float bump(float x,float c,float w){ x=(x-c)/w; return exp(-x*x); }
float quad(float g, float z){ float a=abs(g); float up=(z-.80)*.55; float h=bump(g,.10+up*.3,.34)*bump(z,.83,.135); h=max(h,bump(g,1.02+up*.5,.42)*bump(z,.785,.115)*.95); h=max(h,bump(g,-.72,.36)*bump(z,.672,.046)*1.05); h=max(h,bump(g,-1.25,.45)*bump(z,.88,.10)*.6); h=max(h,bump(g,2.35,.36)*bump(z,.78,.13)*.9); h=max(h,bump(g,-2.45,.36)*bump(z,.77,.13)*.9); return h; }
float knit(vec3 p, vec3 rn, float per){ float u=abs(rn.x)>.72?p.y:p.x; vec2 k=vec2(u,p.z+p.y*.0)*per; if(abs(rn.z)>.75) k=vec2(p.x,p.y)*per; float fade=1.-smoothstep(.22,.60,max(fwidth(k.x),fwidth(k.y))); k.x+=.5*floor(mod(k.y,2.)); vec2 f=fract(k)-.5; return smoothstep(.36,.14,length(f*vec2(1.,1.15)))*fade; }
float line(float x, float a, float b){ float w=fwidth(x)*.7+1e-5; return smoothstep(a-w,a+w,x)*(1.-smoothstep(b-w,b+w,x)); }
// Two rows of thread along a line at x.
float sewn(float x, float along){ return line(x,-.0010,.0010)*.6+(line(x-.004,-.0007,.0007)+line(x+.004,-.0007,.0007))*step(.38,fract(along*170.)); }
#define DENT(H,K) { float hh=H; n=normalize(n-(cross(dFdy(vW),n)*dFdx(hh)+cross(n,dFdx(vW))*dFdy(hh))*(K)); }
// Near and still: measured round the spot. Otherwise from the points beside it, a quarter of the work.
#define BUMP(F) if(uBump>.5) { float h0=F(p); if(uBump>1.5){ const float e=.0035; vec3 g=vec3(F(p+vec3(e,0.,0.))-h0,F(p+vec3(0.,e,0.))-h0,F(p+vec3(0.,0.,e))-h0)/e; g-=dot(g,vRN)*vRN; tilt(n,-g); } else { vec3 a=dFdx(vW), b=dFdy(vW), c1=cross(b,n), c2=cross(n,a); float det=dot(a,c1); vec3 g=(c1*dFdx(h0)+c2*dFdy(h0))/(abs(det)+1e-9)*sign(det); n=normalize(n-g*min(1.,1.2/max(length(g),1e-4))); } cav=h0; }
// The moulded parts of each shell at a place on it: how high, how dark (a hole), and how near a seam. l out to the side, a from the crown forward, in metres.
float cut(float d, float w){ return 1.-smoothstep(w*.4,w,abs(d)); }
vec2 vent(vec2 q, float w, float h){ float d=length(vec2(q.x,max(abs(q.y)-h,0.))); return vec2(1.-smoothstep(w*.80,w,d), smoothstep(w*1.8,w*1.15,d)*smoothstep(w*.9,w*1.12,d)); }
vec3 shell(int k, float l, float a){ vec3 o=vec3(0.); vec2 t;
  #define VENT(X,Y,W,H,S) t=vent(vec2(l-(X)-(a-(Y))*(S),a-(Y)),W,H); o.x+=t.y*.0009-t.x*.0040; o.y=max(o.y,t.x);
  #define SEAM(D,W,M) { float e=cut(D,W)*(M); o.x-=e*.0014; o.z=max(o.z,e); }
  if(k==1){ float pn=step(.076,a)*step(a,.158); SEAM(l-.031,.0016,pn) SEAM(a-.077,.0016,step(l,.031)) o.x+=.0010*step(l,.030)*pn; VENT(.074,.052,.0052,.012,.10) VENT(.080,-.012,.0052,.014,.06) VENT(.084,-.078,.0052,.013,-.06) VENT(.018,-.105,.0036,.012,0.) VENT(.018,-.150,.0036,.010,0.) SEAM(l-.047-.014*smoothstep(.05,-.12,a)-.011,.0010,step(a,.10)*step(-.17,a)) t=vent(vec2(l-.022,a-.146),.0030,0.); o.x+=t.x*.0010; o.z=max(o.z,t.y*.8); }
  else if(k==2){ for(int i=0;i<3;i++){ float c=float(i)*.0325; for(int j=0;j<4;j++){ float y=.078-float(j)*.066+(i==1?-.030:0.); if(i==0) continue; VENT(c,y,.0040,.017,-.05) } } VENT(0.,.060,.0036,.013,0.) VENT(0.,-.010,.0036,.013,0.) VENT(0.,-.080,.0036,.013,0.) SEAM(l-.093,.0012,step(a,.125)*step(-.17,a)) }
  else if(k==3){ float on=step(a,.140)*step(-.185,a); for(int i=0;i<3;i++){ float x=.020+float(i)*.030; SEAM(l-x,.0015,on) } SEAM(a-.095,.0014,step(l,.080)) SEAM(a-.030,.0014,step(l,.020)+step(.050,l)*step(l,.080)) SEAM(a+.005,.0014,step(.020,l)*step(l,.050)) SEAM(a+.060,.0014,step(l,.020)+step(.050,l)*step(l,.080)) SEAM(a+.095,.0014,step(.020,l)*step(l,.050)) VENT(.035,.052,.0044,.014,0.) VENT(.035,-.050,.0044,.014,0.) VENT(.065,.000,.0044,.014,0.) VENT(.065,-.100,.0044,.014,0.) VENT(0.,-.015,.0040,.013,0.) VENT(0.,-.110,.0040,.013,0.) }
  else if(k==4){ VENT(.052,.034,.0038,0.,0.) VENT(.052,-.070,.0038,0.,0.) VENT(.082,-.020,.0034,0.,0.) }
  else if(k==5){ float c=.036+.030*smoothstep(.06,-.10,a); SEAM(l-c-.0035,.0016,step(a,.140)*step(-.185,a)) SEAM(a-.092-l*.45,.0014,step(l,c)) SEAM(a+.030-l*.35,.0014,step(c,l)*step(l,.104)) SEAM(a+.112+l*.2,.0014,step(l,c)) VENT(.022,.030,.0042,.013,.35) VENT(.026,-.060,.0042,.013,-.25) VENT(.078,.038,.0048,.014,.45) VENT(.086,-.030,.0046,.013,.25) VENT(.088,-.090,.0044,.012,0.) VENT(.014,.118,.0030,.007,.6) }
  else if(k==6){ float c=.060-.022*smoothstep(.02,.12,a); SEAM(l-c-.0125,.0013,step(a,.145)*step(-.18,a)) SEAM(l-c+.0125,.0010,step(a,.125)*step(-.17,a)) VENT(.082,.046,.0040,.017,.22) VENT(.085,-.012,.0040,.017,.10) VENT(.087,-.070,.0040,.017,0.) VENT(.014,.045,.0034,.015,.18) VENT(.014,-.015,.0034,.015,0.) VENT(.014,-.085,.0034,.015,-.18) }
  return o; }
uniform int uBrace; int wristOn(){ return (uBrace>>26)&3; }
void tilt(inout vec3 n, vec3 d){ n=normalize(n+vX*d.x+cross(vZ,vX)*d.y+vZ*d.z); }
void main(){
 vec3 n=normalize(vN); if(!gl_FrontFacing && vPart>=19) n=-n; vec3 c=vec3(1.,0.,1.); float r=.7,m=0.,ao=1.,cav=0.,num=0.; vec3 fibre=vec3(0.); vec3 p=vR; float s=sign(p.x); float ax=abs(p.x);
 float near=1.-smoothstep(1.6,6.5,distance(uEye,vW));
 if(vPart==0){ c=uCol[0].rgb; r=.93;
   int wv=int(uCol[0].a+.5)-1; if(wv>0){ // The pattern in the cloth: the same color a little lighter or darker, so his number still reads
     float lm=dot(c,vec3(.3,.59,.11)); vec3 t2=lm>.42?c*.84:c*1.35+vec3(.030); vec3 t3=lm>.42?c*.74:c*1.8+vec3(.055); vec2 q=vec2(p.x,p.z)+vec2(0.,p.y*.35); float side=vRN.y<0.?1.:-1.;
     if(wv==1){ float x=abs(fract(p.x/.024+.5)-.5)*.024; float w=max(fwidth(p.x),.0004); c=mix(c,uCol[1].rgb,(1.-smoothstep(.0008,.0008+w,x))*step(ax,.19)*.75); }
     else if(wv==2){ float h=q.y*46.+sin(q.x*34.+noise(q*9.)*5.)*1.5+noise(q*14.)*3.; float f=abs(fract(h)-.5)*2.; c=mix(c,t2,smoothstep(.45,.55,f)); c=mix(c,t3,smoothstep(.86,.93,f)); }
     else if(wv==3){ vec2 k=q+.012*vec2(noise(q*60.),noise(q*60.+9.)); c=mix(c,t2,smoothstep(.50,.53,noise(k*vec2(22.,34.)))); c=mix(c,t3,smoothstep(.62,.65,noise(k*vec2(26.,40.)+7.))); c=mix(c,uCol[0].rgb*.62,smoothstep(.66,.69,noise(k*vec2(24.,36.)+21.))); }
     else if(wv==4){ float f=smoothstep(1.36,.98,p.z); float d=hash(floor(q*230.)); c=mix(c,uCol[3].rgb,step(d,f*f*.95)*.85*step(ax,.24)); }
     else if(wv==5){ float h=(q.y+ax*.8)*15.; float f=fract(h); c=mix(c,t2,step(.5,f)); c=mix(c,t3,step(.90,f)); }
     else if(wv==6){ vec2 g=q*34.; g.x*=1.1547; g.y+=.5*step(.5,fract(g.x*.5)); vec2 f=abs(fract(vec2(g.x,g.y))-.5); float d=max(f.x*.9+f.y*.35,f.y); c=mix(c,t2,smoothstep(.36,.40,d)); c=mix(c,t3,step(.6,hash(floor(g)))*.35); }
     else if(wv==7){ float a1=noise(q*11.),a2=noise(q*19.+4.); float cr=min(abs(a1-.5),abs(a2-.48)*.8); c=mix(c,uCol[3].rgb,(1.-smoothstep(.004,.016,cr))*.75); c=mix(c,t2,smoothstep(.55,.75,a2)*.6); }
     else if(wv==8){ vec2 k=vec2(q.x*side-q.y*.42,q.y); float x=k.x/.030; float id=floor(x); float w=.5-abs(fract(x)-.5); float y=fract(k.y*3.6+hash(vec2(id,2.))*1.); float cl=smoothstep(.0,.35,y)*smoothstep(1.,.65,y)*.34; c=mix(c,mix(t3,uCol[3].rgb,.35),step(.5-w,cl)); } }
   // Its layout: front, back, sleeves and shoulder tops, each in metres across and up.
   int side=int(vU.y*4.); float mx=vU.x-.5, h=fract(vU.y*4.)*.75, z=1.05+h; vec2 mdx=dFdx(vU)*vec2(1.,3.), mdy=dFdy(vU)*vec2(1.,3.); if(p.z<1.0745){ z=p.z; side=p.y<-.022?0:1; mx=side==0?p.x:-p.x; h=.022; } float sleeve=side==2?1.:0., arm=side==2?h-.03:0.; vec2 q=vec2(mx,z); vec3 rim=distance(uCol[2].rgb,uCol[0].rgb)<.16&&distance(uCol[3].rgb,uCol[1].rgb)>.25?uCol[3].rgb:uCol[2].rgb;
   if(side==2){ int cut=int(uCol[3].a+.5); vec3 a1=uCol[3].rgb,a2=uCol[4].rgb;
     if(cut==0){ c=mix(c,a1,line(arm,.066,.098)); c=mix(c,a2,line(arm,.076,.088)); }
     else if(cut==1){ // a thick band between two rows of sewn blocks
       vec3 bk=uCol[9].rgb; float rows=line(arm,.030,.042)+line(arm,.074,.086); float k=atan(p.y-.012,p.z-1.55+(ax-.17)*.55)*15.; float gap=smoothstep(.055,.055+fwidth(k)*.8+1e-4,.5-abs(fract(k)-.5)); c=mix(c,uCol[0].rgb,line(arm,.026,.112)*sleeve);
       c=mix(c,bk*(1.-.10*step(.5,fract(arm*900.))*near),rows*gap*sleeve); c=mix(c,a1,line(arm,.047,.069)*sleeve); float th=line(arm,.0478,.0488)+line(arm,.0672,.0682); c*=1.-.30*th*near*step(.4,fract(k*6.)); }
     else if(cut==2){ for(int i=0;i<3;i++){ float q=.038+float(i)*.019; c=mix(c,i==1?a2:a1,line(arm,q,q+.012)*sleeve); } }
     else if(cut==3){ c=mix(c,a2,line(arm,.042,.088)*sleeve); c=mix(c,a1,line(arm,.049,.081)*sleeve); }
     else if(cut==4){ c=mix(c,a1,smoothstep(.070,.0705,arm)*sleeve); c=mix(c,a2,line(arm,.064,.0705)*sleeve); } }
   if(side<2){
     if(side==0){ float em=.205*1.36; vec2 s2=vec2(1./(em*.92),1./em), e=vec2(mx,z-1.385)*s2; sew(c,num,digits(e,mdx*s2,mdy*s2),em,.0055,uCol[1].rgb,rim,mdx*s2,mdy*s2,q);
       // The crest under his collar, and the maker's tag by the hem
       vec2 l=vec2(mx,z-1.560)/.040+.5; if(l.x>0.&&l.x<1.&&l.y>0.&&l.y<1.){ vec4 g=textureGrad(uLogo,l,mdx/.040,mdy/.040); c=mix(c,g.rgb,g.a); num=max(num,g.a); }
       vec2 t=abs(vec2(mx+.096,z-1.148))-vec2(.022,.012); if(max(t.x,t.y)<0.){ c=vec3(.80,.81,.79); num=1.; float em2=.0125, x=(mx+.1135)/em2; int w[5]=int[5](31,10,27,16,10); vec2 d1=mdx/em2,d2=mdy/em2; for(int i=0;i<5;i++){ float a=inside(w[i],vec2(x,(z-1.148)/em2),d1,d2); float v=max(length(d1),length(d2))*.7; c=mix(c,vec3(.09,.15,.13),smoothstep(-v,v,a)); x-=ADV[w[i]]; } } }
     else { float em=.245*1.36; vec2 s2=vec2(1./(em*.94),1./em), e=vec2(mx,z-1.325)*s2; sew(c,num,digits(e,mdx*s2,mdy*s2),em,.0055,uCol[1].rgb,rim,mdx*s2,mdy*s2,q);
       if(abs(z-1.520)<.045){ float em2=.056*1.36, gap=.131, all=-gap; for(int i=0;i<uLen;i++) all+=ADV[uName[i]]+gap; float sq=min(1.,.285/(all*em2)); vec2 s3=vec2(1./(em2*sq),1./em2); vec2 d1=mdx*s3,d2=mdy*s3; float x=mx*s3.x+all*.5, d=-.08; for(int i=0;i<uLen;i++){ d=max(d,inside(uName[i],vec2(x,(z-1.520)*s3.y),d1,d2)); x-=ADV[uName[i]]+gap; } sew(c,num,d,em2,.0028,uCol[1].rgb,rim,d1,d2,q); } }
     c*=texture(uCrease,vec2((mx/.7+.5)*.5+(side==1?.5:0.),(1.72-(z<1.080?2.16-z:z))/.67)).r*2.; if(z<1.0){ float e=smoothstep(.0016,.0006,abs(z-.9895)); c*=1.-.35*e*near; DENT(-smoothstep(.0035,.0,abs(z-.9850))*.0012,near) }
     // Side panels in a tighter, darker knit, with a seam and a row of stitches
     float g=abs(abs(atan(p.x/.17,-(p.y+.015)/.12))-1.5708), lim=.20+.10*clamp((z-1.38)/.08,0.,1.), low=clamp((1.47-z)/.01,0.,1.); c*=1.-.22*low*step(g,lim)*(1.-num); float sm=line(g,lim-.007,lim+.007)*low; c*=1.-.45*sm*near; float st=line(g,lim+.014,lim+.022)*low*step(fract(z*200.),.6); c=mix(c,c*.4+.21,st*near*.6); }
   if(side==2){ q=vec2(mx,arm); float em=.054*1.36; vec2 k2=vec2(1.,.76)/em, e=-vec2(mx,arm-.024)*k2; sew(c,num,digits(e,-mdx*k2,-mdy*k2),em,.0022,uCol[1].rgb,rim,mdx/em,mdy/em,q); }
   if(p.z>1.40){ // cut in panels over the pads: a yoke across the chest and a seam round each cap
     float yk=p.y<.0?p.z-(1.502+.42*ax):p.z-(1.560+.10*ax); float sm=smoothstep(.0020,.0006,abs(yk))*step(ax,.200)*(1.-num); float cp=abs((ax-.196)*.93-(p.z-1.58)*.36); float s3=smoothstep(.0022,.0007,cp)*(1.-num); float sq=max(sm,s3); c*=1.-.42*sq*near; DENT(sq*.0016,near) float st=max(smoothstep(.0009,.0003,abs(abs(yk)-.0045))*step(ax,.200),smoothstep(.0009,.0003,abs(cp-.0045)))*step(fract((ax+p.y+p.z)*190.),.6)*(1.-num); c=mix(c,c*.45+.20,st*near*.5); }
   weave(c,q,.0046); c*=1.+.10*(noise(q*34.)-.5); }
 else if(vPart==1||vPart==8){ c=uCol[3].rgb; r=.8; float rib=sin((vPart==1?atan(p.y,p.x)*120.:p.y*900.)); c*=1.-.10*rib*near; }
 else if(vPart==2){ c=uCol[5].rgb; r=.42; float out1=smoothstep(.6,.85,vRN.x*s); float t=atan(vRN.y,vRN.x*s); float la=atan(p.y+.006-.030*smoothstep(.75,.55,p.z),ax-mix(.146,.118,smoothstep(.6,1.05,p.z))); float st=0.; { int cut=int(uCol[5].a+.5); float x=abs(la)/.36; vec3 m1=uCol[6].rgb,m2=uCol[30].rgb,m3=uCol[31].rgb; float w=fwidth(x)*.7+1e-5;
     #define UPTO(E) (1.-smoothstep(E-w,E+w,x))
     if(cut==0){ st=UPTO(.75); c=mix(c,m1,st); }
     else if(cut==1){ st=UPTO(.98); c=mix(c,m2,st); c=mix(c,m3,UPTO(.74)); c=mix(c,m1,UPTO(.55)); }
     else if(cut==2){ st=UPTO(1.05); c=mix(c,m3,st); c=mix(c,m2,UPTO(.86)); c=mix(c,m3,UPTO(.66)); c=mix(c,m1,UPTO(.44)); }
     else if(cut==3){ st=UPTO(.80); c=mix(c,m1,st-UPTO(.28)); }
     else if(cut==4){ st=UPTO(1.05); c=mix(c,m2,st); c=mix(c,m1,UPTO(.88)); }
else if(cut==6){ float a=abs(atan(p.y-.02*(1.-smoothstep(.50,.72,p.z)),ax-(p.z<.9?.135:.135-(p.z-.9)*.55)))*.08754; c=mix(c,m1,line(a,-1.,.021)); vec3 mid=distance(vec3(.93),m1)>.25?vec3(.93):uCol[5].rgb; c=mix(c,mid,line(a,-1.,.0085)); c*=1.-.3*line(a,.0219,.0231)*near; } }
   { float a=atan(p.y-.02*(1.-smoothstep(.50,.72,p.z)),ax-(p.z<.9?.135:.135-(p.z-.9)*.55))*.08754; weave(c,vec2(a,p.z),.0034); c*=1.+.09*(noise(vec2(a*70.,p.z*33.))-.5); r=.68; }
   { // The leg shows through tight cloth: three heads in front, the drop over the knee, two cords behind, and the seat
     float k=smoothstep(.55,.95,p.z); float g=atan(ax-mix(.160,.119,k),-(p.y-mix(.012,-.042,k))); float z=p.z; float h=quad(g,z); float w=clamp(.55+.55*uBuffF,.4,1.25)*(1.-smoothstep(1.02,1.06,z)); DENT(h*.0135*w,1.) c*=1.-.30*w*(1.-smoothstep(.0,.45,h))*smoothstep(.56,.68,z)*smoothstep(1.02,.94,z); }
   vec4 kb=uCol[32]; int km=int(kb.a+.5); if((km&(p.x>0.?1:2))!=0&&p.z>.538&&p.z<.758){ int kd=km>>2; float z=p.z; vec3 was=c; float kx=ax-.150; float front=step(vRN.y,-.1); float d=length(vec2(kx,(z-.645)*.85)); float ed=line(z,.538,.543)+line(z,.753,.758);
     if(kd==2){ float x1=line(z,.555,.590)+line(z,.705,.740); float cr=max(1.-smoothstep(.011,.013,abs((z-.647)-kx*1.3)),1.-smoothstep(.011,.013,abs((z-.647)+kx*1.3)))*line(z,.585,.71); float on=max(x1,cr); c=mix(c,kb.rgb,on); r=mix(r,.7,on); c*=1.-.25*on*near*(.5+.5*sin(z*1500.)); }
     else { c=kd==0?vec3(.035,.036,.040):kb.rgb; r=.8; float kn=knit(p,vRN,340.); c*=1.-.30*kn*near; n=normalize(vN); DENT(-kn*.0006,near)
       if(kd==0){ float sh=line(z,.548,.592)+line(z,.700,.748); c=mix(c,kb.rgb,sh); r=mix(r,.38,sh); float lip=line(z,.548,.552)+line(z,.588,.592)+line(z,.700,.704)+line(z,.744,.748); c*=1.-.45*lip; float open=front*(1.-smoothstep(.030,.032,d)); c=mix(c,was,open); c=mix(c,vec3(.012),front*smoothstep(.030,.032,d)*(1.-smoothstep(.035,.037,d)));
         float sx=vRN.x*s; float bar=smoothstep(.90,.92,sx)*line(z,.560,.738); float hub=smoothstep(.86,.88,sx)*(1.-smoothstep(.020,.022,abs(z-.645))); float mt=max(bar,hub); c=mix(c,vec3(.50,.51,.53),mt); r=mix(r,.30,mt); m=mix(m,.75,mt); c*=1.-.6*hub*smoothstep(.0045,.0030,abs(abs(z-.645)-.010)); }
       else { float ring=front*smoothstep(.026,.028,d)*(1.-smoothstep(.037,.039,d)); c=mix(c,kb.rgb*.45+.04,ring); DENT(ring*.0016,1.) c=mix(c,kb.rgb*.5,ed); } } } }
 else if(vPart==3){ c=uCol[8].rgb; r=.8; if(p.z>.40&&uCol[25].a>0.) c=uCol[25].rgb; { /* Two stripes round the calf with a lighter one between them, in the colors of his sleeves. */ vec3 k0=c,k1=uCol[3].rgb,k2=uCol[4].rgb; if(distance(k1,k0)<.20) k1=uCol[1].rgb; if(distance(k2,k0)<.20||distance(k2,k1)<.12) k2=distance(vec3(.93),k1)>.25&&distance(vec3(.93),k0)>.25?vec3(.93):k0; int cf=int(uCol[8].a+.5); vec3 b1=uCol[25].a>0.?uCol[25].rgb:k1; vec2 cq=vec2(atan(p.y-.02,ax-.16)*.055,p.z);
   if(cf==0){ c=mix(c,k1,line(p.z,.300,.350)); c=mix(c,k2,line(p.z,.316,.334)); }
   else if(cf==2){ /* Tight panels over the muscle, with raised seams between them */ float g=abs(cq.x)-.030-.030*sin((p.z-.18)*9.); float pn=smoothstep(.001,-.001,g)*smoothstep(.17,.175,p.z); c=mix(c,mix(c,b1,.75),pn); float sm=smoothstep(.0022,.0008,abs(g))*smoothstep(.17,.175,p.z); c*=1.-.45*sm; DENT(sm*.0012,near) c*=1.-.22*step(.5,fract(p.z*62.))*(1.-pn)*near; }
   else if(cf==3){ float f=noise(cq*vec2(40.,30.)); c=mix(c,b1,step(.50,f)); c=mix(c,k0*.45,step(.64,noise(cq*vec2(38.,34.)+5.))); }
   else if(cf==4) c=mix(c,b1,print(1,cq,0.)*step(.16,p.z)); else if(cf==5) c=mix(c,b1,smoothstep(.44,.20,p.z)); else if(cf==6) c=mix(c*.80,b1,print(2,cq,0.)*.85);
   else if(cf==7){ float f=print(3,cq-vec2(0.,.255),0.); c=mix(c,vec3(1.,.72,.08),print(3,cq-vec2(0.,.268),0.)); c=mix(c,vec3(.95,.12,.02),f); }
   else if(cf>8&&cf<12) c=lux(cf==9?3:cf==10?2:1,cq,c,b1,r,m);
   else if(cf>11){ // Bare to the knee with a short sock, and a tight sleeve over one calf or both
     vec3 sk=uCol[15].rgb; bool on=cf==13||(cf==14&&p.x>0.); vec3 kb2=uCol[25].a>0.?uCol[25].rgb:uCol[8].rgb; float sock=1.-smoothstep(.2185,.2200,p.z); c=sk*(.93+.12*noise(cq*vec2(900.,500.)*.06)); r=.44; float mu=max(bump(cq.x,.020,.017),bump(cq.x,-.020,.017))*bump(p.z,.400,.075)*step(0.,p.y-.0); DENT(mu*.005,1.)
     if(on){ float sl=line(p.z,.232,.520); vec3 d=kb2; float rb=line(p.z,.232,.252)+line(p.z,.462,.500); d*=1.-.28*rb*(.5+.5*sin(cq.x*3400.))*near; float pn=smoothstep(.0012,-.0004,abs(abs(cq.x)-.030-.012*sin((p.z-.22)*11.))-.0010); d=mix(d,mix(d,vec3(1.),.45),pn*near); vec2 mk=vec2(cq.x+.052,p.z-.425); float v=abs(abs(mk.x)*.8+mk.y); d=mix(d,dot(d,vec3(.33))>.5?vec3(.05):vec3(.94),smoothstep(.0028,.0019,min(v,abs(v-.0070)))*step(abs(mk.x),.012)); d*=1.-.4*(line(p.z,.2315,.2335)+line(p.z,.4600,.4615)); c=mix(c,d,sl); r=mix(r,.62,sl); }
     vec3 sc=k0; sc*=1.-.25*(.5+.5*sin(cq.x*2600.))*near; sc=mix(sc,k1,line(p.z,.196,.206)); c=mix(c,sc,sock); r=mix(r,.8,sock); c*=1.-.35*line(p.z,.2175,.2205); }
   else if(cf==8){ float tp=line(p.z,.17,.245)+line(p.z,.355,.385); float lp=fract(p.z*46.+cq.x*3.); c=mix(c,vec3(.93)*(1.-.22*smoothstep(.12,.0,lp)),tp); r=mix(r,.7,tp); }
   int bt=int(uCol[19].a+.5); float top=bt==2?.215:bt==3||bt==4?.185:bt==5?.200:0.; if(p.z<top){ vec3 u1=uCol[19].rgb,u2=uCol[20].rgb; float ed=line(p.z,top-.012,top); bool fr=p.y<-.02;
     if(bt==4){ float lp=fract(p.z*44.+cq.x*7.); c=vec3(.93)*(1.-.24*smoothstep(.14,.0,lp)*near)*(.95+.08*noise(cq*180.)); }
     else { c=mix(u1,u2,ed); c*=1.-.30*line(p.z,top-.0135,top-.012); if(bt!=5){ float pd=smoothstep(.024,.020,abs(ax-.165))*step(p.y,.0); c=mix(c,u1*.45,pd*(1.-ed)); float zg=abs(fract((p.z-(ax-.165)*.55)*58.)-.5), zh=abs(fract((p.z+(ax-.165)*.55)*58.)-.5); float lc=pd*smoothstep(.13,.07,min(zg,zh)); c=mix(c,vec3(.93),lc); if(bt==3){ float sp=line(p.z,.140,.170); c=mix(c,u2,sp); c*=1.-.4*(line(p.z,.139,.141)+line(p.z,.169,.171)); } } } } } weave(c,vec2(atan(p.y-.02,ax-.16)*.08754,p.z),.0034); }
 else if(vPart==4&&uCol[13].a<.5){ c=uCol[15].rgb*(.92+.12*noise(p.xy*60.)); r=.5; } else if(vPart==4){ int k=int(uCol[13].a+.5); vec3 g=uCol[13].rgb, g2=uCol[27].rgb; c=g; r=.55; float back=dot(vRN,normalize(vec3(s*.55,0.,.83))); float along=ax*.838-p.z*.546; float tip=smoothstep(-.145,-.115,along-.10); vec2 q=vec2(p.x*s-p.z*.2,p.y)*vec2(260.,300.); float dots=sin(q.x)*sin(q.y)*.5+.5;
   if(back<-.1){ c=k==2||k==3?g2:c*.86; r=.33; c*=1.-.22*near*dots; if(k==13){ vec2 q=vec2(p.y*s*6.8+.5,(ax-.755)*6.8+.5); vec4 lg=texture(uLogo,vec2(q.x,q.y)); if(q.x>0.&&q.x<1.&&q.y>0.&&q.y<1.) c=mix(g2,lg.rgb,lg.a); else c=g2; r=.42; } if(k==10||k==8||k==16) c=mix(c,g2,.85); if(k==4){ vec2 l=vec2(p.y-.0,ax-.70)*30.; c=mix(c,g2,step(abs(fract(l.x+l.y)-.5),.18)); } }
   else { float rib=line(fract((ax*.83-p.z*.55)*22.+p.y*9.),.0,.16)*step(.68,ax)*near;
     if(k==1) c=mix(c,g2,rib*.75);
     else if(k==2){ c=mix(c,g2,step(.5,fract((ax*.838-p.z*.546)*16.))*step(.70,ax)); }
     else if(k==3){ float f=noise(p.xy*70.+p.z*40.); c=mix(c,g2,step(.52,f)); c=mix(c,g*.45,step(.62,noise(p.yx*60.+9.))); }
     else if(k==4){ c=mix(c,g2,smoothstep(.62,.76,ax)); }
     else if(k==5){ r=.16; m=.95; c=mix(c,vec3(.95),.15); c=mix(c,g2,rib); }
     else if(k==6){ vec2 h=vec2(p.x*s*42.,p.y*42.); vec2 f=fract(h)-.5; float pd=smoothstep(.42,.30,max(abs(f.x),abs(f.y))); c=mix(g2,c,pd); tilt(n,vec3(f.x,f.y,0.)*pd*1.1*step(ax,.74)); r=.4; }
     else if(k==8){ float w=noise(vec2(p.y*60.,ax*22.))*.050+.020*sin(p.y*190.); float t=ax-.70-w; c=mix(vec3(.95,.12,.02),vec3(1.,.72,.08),smoothstep(-.030,.012,t)); c=mix(c,g,smoothstep(.010,.014,t)); }
     else if(k==9){ float w=abs(fract(ax*24.+noise(vec2(ax*30.,p.y*34.))*1.1)-.5); c=mix(c,g2,smoothstep(.20,.16,w+abs(p.y)*1.6)); }
     else if(k==10){ float w=.725+.022*noise(vec2(p.y*85.,3.))+.020*step(.55,noise(vec2(floor(p.y*120.),1.))); c=mix(g2,g,smoothstep(w-.001,w+.001,ax)); r=.28; }
     else if(k==11){ vec2 f=vec2(ax,p.y)*190.; float w=step(.5,fract((floor(f.x)+floor(f.y))*.5)); c=mix(g*.45,g*.95,w*(.5+.5*fract(f.x))); r=.22; c=mix(c,g2,rib); }
     else if(k==12){ float f=noise(p.xy*46.+p.z*30.); float cr2=smoothstep(.06,.0,abs(f-.5)); c=mix(g,vec3(.93,.98,1.),cr2*.85); c=mix(c,g2,smoothstep(.70,.80,f)*.6); r=.18; }
     else if(k==13){ c=mix(c,g2,rib*.75); }
     else if(k==14){ vec2 f=floor(vec2(ax*46.,p.y*46.)); c=mix(c,g2,step(.5,fract((f.x+f.y)*.5))*step(.70,ax)); }
     else if(k==15){ vec2 q=vec2(p.y*70.,ax*52.); q.x+=.5*step(.5,fract(q.y*.5)); vec2 f=vec2(fract(q.x)-.5,fract(q.y)); float d=length(vec2(f.x,f.y-.1)*vec2(1.,.8)); c=mix(c*(.65+.5*d),g2,smoothstep(.50,.60,d)*.8); tilt(n,vec3(0.,0.,(d-.4)*.5)); r=.35; }
     else if(k==16){ float x=ax*18.; float bone=smoothstep(.0052,.0040,abs(fract(p.y*42.+.5)-.5)/42.+.0045*pow(abs(fract(x)-.5)*2.,4.)*-1.+.0012); c=mix(c,vec3(.93,.91,.84),bone*step(.10,fract(x))*step(.69,ax)); }
     else if(k>16&&k<21){ c=lux(k==17?1:k==18?3:k==19?5:4,vec2(p.x*s-p.z*.3,p.y),g,g2,r,m); c=mix(c,c*.45,rib*.6); }
     else if(k==21){ vec2 v=vec2(ax*20.+sin(p.y*70.)*.5,p.y*20.); float w=abs(fract(v.x+v.y*1.6)-.5); c=mix(c,g2,smoothstep(.20,.17,w)*smoothstep(.66,.70,ax)); c=mix(c,mix(g,g2,.5),smoothstep(.05,.03,abs(w-.27))); }
     else if(k==22){ float x=ax*62.; float f=abs(fract(x)-.5)*2.; float on=line(ax,.672,.752); c=mix(c,mix(g,g2,.65),on*step(.35,f)); tilt(n,vec3((fract(x)-.5)*1.3*on,0.,0.)); r=.36; }
     else if(k==23){ float f=noise(p.xy*120.+3.),f2=noise(p.xy*260.+8.); c=mix(c,g2,smoothstep(.66,.69,f)); c=mix(c,vec3(.95),smoothstep(.74,.77,f2)*.9); }
     else if(k==24){ float y=p.y+.045+.020*sin(ax*60.); float w=abs(y)-.0016; float b2=fract(ax*46.); float barb=smoothstep(.0014,.0006,abs(abs(y)-abs(b2-.5)*.03))*step(abs(b2-.5),.28); c=mix(c,g2,max(smoothstep(.0008,.0,w),barb)); }
     else if(k==7){ float bolt=abs(p.y+.004+.012*sign(sin(ax*140.))); c=mix(c,g2,step(bolt,.007)); }
     { // How it is made: a stretch panel over the back, a pad on every knuckle, a piped edge and a stitched line down each finger
       float hand=line(ax,.668,.742); float yy=p.y+.045; float pn=length(vec2((ax-.705)*1.1,yy*.9)); float ed=smoothstep(.0016,.0006,abs(pn-.030)); c*=1.-.40*ed*near; float mesh=(1.-smoothstep(.028,.030,pn))*near; c*=1.-.24*mesh*step(.30,length(fract(vec2(ax,p.y)*380.)-.5)*1.15);
       float kn2=line(ax,.742,.760)*(.5+.5*cos(yy*290.)); tilt(n,vec3((ax-.751)*s*52.*kn2,sin(yy*290.)*.35*line(ax,.742,.760),0.)); c=mix(c,c*1.12+.02,kn2*.5); float js=line(fract(ax*31.),.0,.10)*step(.765,ax); c*=1.-.30*js*near; float hl=hand*.0; c+=hl; } } } else if(vPart==5||vPart==7){ bool skin=true; vec3 sk=uCol[15].rgb; c=sk; r=.46; vec3 fur=mix(vec3(.050,.034,.025),uCol[24].rgb,.16*min(uCol[24].a,1.));
   if(vPart==7&&vU.x>.99&&vU.y>.99){ // his eyes: the white, the iris with its rays and dark rim, the pupil, and the lid's shadow
     vec2 e=vec2(p.x-s*EX,p.z-EZ); float d=length(e), a=atan(e.y,e.x), w=max(fwidth(d),.0002); vec3 wh=mix(vec3(.86,.83,.80),vec3(.74,.56,.50),smoothstep(.006,.015,d)*(.6+.4*noise(e*900.)));
     vec3 ir=uCol[29].rgb*(.65+.9*smoothstep(.0052,.0026,d)*(.55+.45*noise(vec2(a*9.,d*300.)))); ir*=1.-.72*smoothstep(.0046,.0060,d); c=mix(ir,wh,smoothstep(.0060-w,.0062+w,d)); c=mix(vec3(.012),c,smoothstep(.0024-w,.0024+w,d)); c*=mix(1.,.34,smoothstep(.0030,.0085,e.y)); r=.10; skin=false; }
   else if(vPart==7){ vec3 t=texture(uHead,vec2(vU.x,1.-vU.y)).rgb; float tone=t.r*2.; c=sk*mix(vec3(tone),vec3(1.+(tone-1.)*.7,tone,1.+(tone-1.)*1.15),.8); float up=smoothstep(EZ-.020,EZ-.017,p.z)*smoothstep(-.066,-.07,p.y);
     c=mix(c,mix(c*vec3(.84,.68,.67),vec3(.46,.27,.25),.18),t.b*.75); r=mix(.48,.36,t.b); float h=mix(t.g*uCol[29].a,t.g,up); c=mix(c,fur,clamp(h*.92,0.,.94)); r=mix(r,.7,h);
     // blood under the skin: nose, cheeks and ears
     float bl=exp(-dot(vec2(ax-.040,p.z-EZ+.030),vec2(ax-.040,p.z-EZ+.030))*2600.)*.6+exp(-pow((p.z-1.777)/.011,2.)-pow(ax/.017,2.))*.8*step(p.y,-.12)+smoothstep(.076,.084,ax)*.7*step(1.75,p.z); c*=mix(vec3(1.),vec3(1.07,.90,.88),bl*.8);
     if(uCol[15].a>.5&&p.y<-.05){ vec2 q=vec2(ax-.0315,p.z-(EZ-.0225)+.10*(ax-.0315)); q+=(vec2(noise(p.xz*700.),noise(p.zx*700.+7.))-.5)*.0022; float k=length(max(abs(q)-vec2(.0125,.0021),0.))-.0016; float ink=smoothstep(.0009,-.0006,k)*(.86+.14*noise(p.xz*1500.)); c=mix(c,vec3(.022),ink); r=mix(r,.6,ink); }
     float po=noise(p.xz*vec2(1700.,1500.)+p.y*900.); tilt(n,vec3(po-.5,0.,noise(p.zx*1600.+3.)-.5)*.10*near); }
   if(vPart==5){ vec4 sl=p.x>0.?uCol[16]:uCol[17]; float st=(ax-.18)*.838-(p.z-1.58)*.546; int sk2=int(sl.a+.5); bool on=sk2>0&&!(sk2==2&&st>.235)&&!(sk2==3&&st<.300); if(on){ vec3 b2=uCol[28].rgb; c=sl.rgb; float ang=atan((p.z-1.58)*.838+(ax-.18)*.546,p.y);
     if(sk2==4) c=mix(c,b2,step(.5,fract(st*14.))); else if(sk2==5){ float f=noise(vec2(st*42.,ang*3.)); c=mix(c,b2,step(.50,f)); c=mix(c,sl.rgb*.45,step(.64,noise(vec2(st*36.+5.,ang*2.7)))); }
     else if(sk2==6) c=mix(c,b2,smoothstep(.10,.50,st)); else if(sk2==7){ vec2 h=vec2(st*46.,ang*3.2); h.x+=.5*step(.5,fract(h.y*.5)); vec2 f=fract(h)-.5; float pd=smoothstep(.46,.30,length(f))*smoothstep(.16,.19,st)*smoothstep(.40,.37,st); c=mix(c,mix(c,b2,.35),pd); n=normalize(n+vN*pd*.4+vX*f.x*pd*.5); }
     else if(sk2==8){ float wv=abs(fract(st*9.+.10*sin(ang*3.))-.5); c=mix(c,b2,smoothstep(.17,.15,wv)); c=mix(c,mix(sl.rgb,b2,.5),smoothstep(.03,.01,abs(wv-.24))); }
     vec2 aq=vec2(ang*.042,st);
     if(sk2==9) c=mix(c,b2,print(7,aq-vec2(0.,.27),0.)); else if(sk2==10) c=mix(c,b2,print(1,aq,0.)); else if(sk2==11){ float g=print(2,aq,0.); c=mix(c*.78,b2,g*.9); tilt(n,vec3(0.,0.,(g-.5)*.18*near)); }
     else if(sk2==12){ vec2 fq=vec2(aq.x,.50-st); c=mix(c,vec3(1.,.72,.08),print(3,fq-vec2(0.,.112),0.)); c=mix(c,vec3(.95,.12,.02),print(3,fq-vec2(0.,.095),0.)); c=mix(c,vec3(.45,.02,.02),print(3,fq-vec2(0.,.040),0.)); }
     else if(sk2==13){ vec2 g=aq*330.; float tw=step(.5,fract((floor(g.x)+floor(g.y))*.5)); c=mix(sl.rgb*.42,sl.rgb*.95+.02,tw*(.5+.5*fract(g.x))); c=mix(c,b2,line(st,.235,.243)+line(st,.300,.308)); }
     else if(sk2==14) c=mix(c,b2,print(5,aq*.8,0.)); else if(sk2==15) c=mix(c,b2,print(6,aq,0.)); else if(sk2==16) c=mix(c,b2,print(4,aq,0.)); float lr=.5, lm=0.; if(sk2>16) c=lux(sk2==17?1:sk2==18?2:sk2==19?3:4,aq,sl.rgb,b2,lr,lm);
     // Cut and sewn: a seam down the inside and one behind, a ribbed cuff at each end, creases in the bend, and the maker's mark
     float s0=abs(abs(ang)-1.45)*.042; float sm=smoothstep(.0020,.0007,s0); c*=1.-.40*sm*near; DENT(sm*.0011,near) c=mix(c,c*.6+.25,step(.5,fract(st*190.))*smoothstep(.0008,.0,abs(s0-.0042))*.7*near);
     float e1=sk2==2?.235:.492, e0=sk2==3?.300:-1.; float cu=line(st,e1-.016,e1+.05)+(e0>0.?line(st,e0-.01,e0+.016):0.); c=mix(c,mix(b2,c,.12),min(cu,1.)); c*=1.-.30*min(cu,1.)*(.5+.5*sin(ang*170.))*near; c*=1.-.45*(line(st,e1-.0175,e1-.0155)+(e0>0.?line(st,e0+.0155,e0+.0175):0.));
     float be=exp(-pow((st-.268)/.030,2.))*smoothstep(-.1,.5,-vRN.y); float cr3=ridge(vec2(st*85.,ang*2.2)); float fold=ridge(vec2(st*26.+ang*1.3,ang*1.6-st*7.)); c*=1.-.40*be*cr3*near-.20*fold*fold*near; DENT(fold*.0016,near) DENT(cr3*be*.0016,near)
     { vec2 k=vec2(ang-.35,st-(sk2==2?.175:.345))*vec2(.042,1.); float v=abs(abs(k.x)*.8+k.y); float mk=smoothstep(.0026,.0018,min(v,abs(v-.0065)))*step(abs(k.x),.011); c=mix(c,dot(c,vec3(.33))>.5?vec3(.05):vec3(.95),mk*.9); }
     weave(c,aq,.0022); c*=1.+.10*(noise(vec2(ang*3.,st*40.))-.5); r=lr; m=lm; skin=false; } else { float t=(ax-.18)*.838-(p.z-1.58)*.546; c*=.93+.12*noise(p.xz*55.+p.y*30.); r=.42; tilt(n,vec3((noise(p.xz*90.)-.5)*.05)); int ik=int(uCol[28].a+.5); if(ik>0&&ax>.18){ float g=atan((p.z-1.58)*.838+(ax-.18)*.546,p.y); vec2 q=vec2(g*.042,t); float k=0.; float wv=noise(q*vec2(60.,40.))-.5;
       if(ik==1) k=line(t,.165,.177)+line(t,.183,.187)+line(t,.345,.352)+line(t,.358,.380)*step(.35,abs(fract(q.x*60.)-.5)*2.)+line(t,.386,.393);
       else if(ik==2){ float a=abs(fract(q.x*11.+sin(t*38.)*.55)-.5); float b=abs(fract(q.x*11.+sin(t*38.+2.1)*.55+.33)-.5); k=max(smoothstep(.13,.10,a*(1.+.9*sin(t*60.))),smoothstep(.09,.06,b))*line(t,.10,.30); }
       else if(ik==3){ vec2 f=fract(q*vec2(24.,24.))-.5; float d=abs(f.x)+abs(f.y); k=(1.-smoothstep(.03,.06,abs(d-.42))+1.-smoothstep(.02,.05,abs(d-.24))+smoothstep(.10,.07,d))*line(t,.13,.455); }
       else if(ik==4){ float a=t*24.+.35*sin(q.x*95.+floor(t*24.)*1.7); float f=fract(a); k=max(smoothstep(.20,.12,abs(f-.5)),smoothstep(.07,.02,abs(f-.85)))*line(t,.29,.47); }
       else if(ik==5){ float a=ridge(q*vec2(34.,26.)+wv*.8), b=noise(q*vec2(24.,20.)+3.); k=max(smoothstep(.80,.90,a),smoothstep(.55,.80,b)*.55); vec2 f=q*vec2(17.,11.); vec2 id=floor(f); f=fract(f)-.5; float ro=length(f), an2=atan(f.y,f.x); if(hash(id)>.35){ float pet=abs(fract(ro*7.+an2*.32+.12*sin(an2*5.))-.5); float rs=smoothstep(.40,.36,ro); k=mix(k,smoothstep(.20,.08,pet)*.95,rs); } k*=line(t,.06,.475); }
       else if(ik>=7){ float u=g/6.2832+.5; float edge=line(t,.10,.47)*smoothstep(.475,.455,t+.012*wv);
         if(ik==7||ik==8){ float n=ik==7?3.:2.; float s1=.264/n; vec2 c=vec2(u*n+(ik==8?.30:0.),t/(s1*(ik==8?.86:.98))+.1); float row=floor(c.y); c.x+=.5*mod(row,2.); vec2 id=vec2(mod(floor(c.x),n),row); vec2 f=(fract(c)-.5)*2.; float bg=smoke(vec2(cos(g),sin(g))*2.+vec2(t*30.,t*22.)); vec2 lf=abs(f)-vec2(.92); float leaf=smoothstep(.34,.28,length(lf*vec2(1.,1.))); k=mix(bg*.75,.40+.45*smoothstep(.05,.0,abs(lf.x-lf.y)),leaf); float tw=hash(id+2.)*6.28; mat2 R=mat2(cos(tw),-sin(tw),sin(tw),cos(tw)); bool sk=ik==8&&mod(row,2.)<.5; vec2 e=f/(sk?.86:.94); float d=sk?skull(vec2(e.x,-e.y)):rose(R*e); float in1=sk?smoothstep(.02,-.02,min(length(vec2(e.x,(-e.y-.22)*1.05))-.64,max(abs(e.x)-.37,abs(-e.y+.50)-.35))):smoothstep(1.02,.96,length(e)); k=mix(k,d,in1); }
         else if(ik==9){ vec2 c=vec2(u*9.,t*46.); float best=0.,z=9.; for(int i=1;i>=-1;i--){ float ro=floor(c.y)+float(i); float ox=.5*mod(ro,2.); vec2 f=vec2(fract(c.x+ox)-.5,c.y-ro-.5); float d=length(f*vec2(1.25,.80)); if(d<.72){ best=mix(.10,.72,smoothstep(.15,.68,d))*(.75+.25*hash(vec2(floor(c.x+ox),ro))); best=max(best,smoothstep(.61,.67,d)); best=max(best,.5*smoothstep(.06,.02,abs(f.x))*step(d,.45)); } } k=best; float wa=.5+.5*sin(g*2.+t*26.); float sm=smoke(vec2(cos(g),sin(g))*2.+vec2(t*26.,3.)); k=mix(k,sm,smoothstep(.70,.80,wa)); k=max(k,smoothstep(.05,.02,abs(wa-.74))); }
         else if(ik==10){ vec2 c=vec2(u*5.,t*13.+.25*sin(g*2.)); float ro=floor(c.y); c.x+=.5*mod(ro,2.); vec2 f=vec2(fract(c.x)-.5,fract(c.y)); float w=.46*pow(max(1.-f.y,0.),.35)*smoothstep(0.,.10,f.y+.05); float in1=smoothstep(w+.02,w-.02,abs(f.x)); float barb=abs(fract(f.y*9.-abs(f.x)*7.)-.5); k=in1*(.14+.45*smoothstep(.0,.42,abs(f.x))+.35*smoothstep(.16,.06,barb))+.80*(1.-in1); k=max(k,smoothstep(.045,.015,abs(f.x))); k=max(k,smoothstep(.05,.015,abs(abs(f.x)-w))); }
         else { vec2 c=vec2(u*4.,t*15.+.2); float ro=floor(c.y); c.x+=.5*mod(ro,2.); vec2 f=(fract(c)-.5)*2.; float a=mod(atan(f.x,-f.y),1.2566)-.6283,r5=length(f); vec2 h=r5*vec2(cos(a),abs(sin(a))); vec2 tip=vec2(.82,0.),in5=.36*vec2(cos(.6283),sin(.6283)); vec2 dr=normalize(in5-tip); float d5=dot(h-tip,vec2(-dr.y,dr.x))*-1.; k=smoke(vec2(cos(g),sin(g))*2.+vec2(t*24.,8.))*.85; k=mix(k,a>0.?.72:.08,smoothstep(.02,-.02,d5)); k=max(k,smoothstep(.07,.03,abs(d5))); }
         k*=edge; k=clamp(k,0.,1.)*.92; }
       else { float em=.036; float y=(1.45-g)*.045*s; vec2 e=vec2((t-.300)/em,y/em); float d=-.08, x=e.x; vec2 d1=dFdx(vec2(t,y))/em,d2=dFdy(vec2(t,y))/em; for(int i=0;i<uLen;i++){ d=max(d,inside(uName[i],vec2(x,e.y),d1,d2)); x-=ADV[uName[i]]+.06; } k=smoothstep(-.015,.015,d)*step(t,.47); }
       c=mix(c,c*vec3(.16,.19,.24)+vec3(.006,.008,.012),clamp(k,0.,1.)*.86); } ao=1.-.16*max(uBuffF,0.)*exp(-pow((t-.075)/.020,2.))-.12*max(uBuffF,0.)*exp(-pow(p.y/.012,2.))*exp(-pow((t-.16)/.07,2.)); } } 
   if(vPart==7){ float hl=1.758+.130*clamp((.02-p.y)/.15,0.,1.); float hr=smoothstep(hl-.006,hl+.010,p.z+(noise(p.xz*90.+p.y*50.)-.5)*.010)*min(uCol[24].a,1.)*smoothstep(-.20,-.13,p.y+(p.z-1.85)); if(uCol[24].a>1.5&&hr>.05){ vec2 q=vec2(p.x,p.y-.035); float w=length(q*vec2(1.,.92))+max(1.86-p.z,0.)*.9; float wv=sin(w*560.+noise(p.xy*55.)*1.5); tilt(n,vec3(q/max(length(q),.001),0.)*cos(w*560.+noise(p.xy*55.)*1.5)*.45*hr); hr=min(hr*(.90+.10*wv),1.); } c=mix(c,uCol[24].rgb*(.55+.6*noise(p.xz*420.+p.y*300.)),hr*.93); r=mix(r,.75,hr); if(hr>.5) skin=false; } if(skin){ float wl=max(dot(n,uSun)*.6+.4,0.); ao*=1.; c*=mix(vec3(1.06,.97,.93),vec3(1.),wl); }
   if(vPart==5){ vec4 eb=uCol[33]; int em=int(eb.a+.5); float t=(ax-.18)*.838-(p.z-1.58)*.546; if((em&(p.x>0.?1:2))!=0&&ax>.18&&t>.200&&t<.342){ int kd=em>>2; float top=vRN.z*.838+vRN.x*s*.546;
     if(kd==2){ float on=line(t,.212,.236)+line(t,.306,.330); float a=atan((p.z-1.58)*.838+(ax-.18)*.546,p.y)*.045; on=max(on,(1.-smoothstep(.009,.011,abs(fract((t-.271+a)*7.+.5)-.5)/7.))*line(t,.230,.312)); c=mix(c,eb.rgb*(1.-.25*near*(.5+.5*sin(t*1500.))),min(on,1.)); r=mix(r,.7,min(on,1.)); }
     else { c=kd==0?vec3(.035,.036,.040):eb.rgb; r=.8; float kn=knit(p,vRN,340.); c*=1.-.30*kn*near; if(kd==0){ float sh=line(t,.210,.238)+line(t,.304,.332); c=mix(c,eb.rgb,sh); r=mix(r,.38,sh); c*=1.-.45*(line(t,.210,.213)+line(t,.235,.238)+line(t,.304,.307)+line(t,.329,.332)); float bar=smoothstep(.90,.92,top)*line(t,.218,.324); float hub=smoothstep(.82,.85,top)*(1.-smoothstep(.013,.015,abs(t-.271))); float mt=max(bar,hub); c=mix(c,vec3(.50,.51,.53),mt); r=mix(r,.30,mt); m=mix(m,.75,mt); c*=1.-.6*hub*smoothstep(.0035,.0020,abs(abs(t-.271)-.006)); } else c=mix(c,eb.rgb*.5,line(t,.200,.206)+line(t,.336,.342)); } } } 
   if(vPart==7&&!(vU.x>.99&&vU.y>.99)){ int nk=int(uCol[34].a+.5), wk=int(uCol[35].a+.5); vec2 hq=vec2(atan(p.x,-p.y-.03)*.09,p.z); if(nk>0&&nk<5){ float k=covers(nk,p); vec3 b=uCol[34].rgb; if(k>.01){ float fold=nk==1||nk==3?ridge(vec2(hq.y*42.+sin(hq.x*30.)*.8,hq.x*9.))*smoothstep(1.735,1.69,p.z):0.; vec3 d=b*(1.-.35*fold)+.012*fold; d*=1.-.16*near*(.5+.5*sin(hq.x*2600.)); float e=1.-abs(k*2.-1.); d*=1.-.35*smoothstep(.0,.8,e); if(nk==1){ float ch=smoothstep(.0011,.0004,abs(abs(p.x)-.0045*0.-.0))*step(p.y,-.05)*step(p.z,1.775)*near; d*=1.-.35*ch; } vec2 mk=vec2(p.x-.046,p.z-1.722); if(nk<3&&p.y<-.05){ float v=abs(abs(mk.x)*.8+mk.y); float w=smoothstep(.0020,.0013,min(v,abs(v-.0050)))*step(abs(mk.x),.0085); d=mix(d,dot(b,vec3(.33))>.5?vec3(.05):vec3(.92),w); } c=mix(c,d,k); r=mix(r,.86,k); } }
     if(wk>0&&uOpen==1){ float k=band(wk,p); vec3 d=uCol[35].rgb*(1.-.14*near*(.5+.5*sin(p.z*3000.))); if(wk==3) d*=1.-.35*ridge(vec2(hq.y*70.,hq.x*8.)); vec2 l=vec2(p.x,p.z-1.874)/.030+.5; if(p.y<-.1&&wk!=3&&l.x>0.&&l.x<1.&&l.y>0.&&l.y<1.){ vec4 g=texture(uLogo,vec2(l.x,l.y)); d=mix(d,g.rgb,g.a); } c=mix(c,d,k); r=mix(r,.85,k); } }
   if(vPart==5&&ax>.18&&uCol[36].a>.5){ int wk=int(uCol[36].a+.5); int sd=wristOn(); if((sd&(p.x>0.?1:2))!=0){ float t=(ax-.18)*.838-(p.z-1.58)*.546; float g=atan((p.z-1.58)*.838+(ax-.18)*.546,p.y); vec3 b=uCol[36].rgb; float k=0.; vec3 d=b;
     if(wk==1||wk==4){ float t0=wk==1?.447:.292; k=step(t0,t); float lp=fract(t*(wk==1?70.:40.)+g*.16); d=b*(1.-.26*smoothstep(.16,.0,lp)*near)*(.94+.09*noise(vec2(g*60.,t*700.))); d*=1.-.3*line(t,t0,t0+.0015); }
     else if(wk==2){ k=line(t,.427,.498); d=b*(.86+.22*noise(vec2(g*150.,t*2600.)))*(1.-.25*smoothstep(.45,.5,abs((t-.4625)/.071))); vec2 q=vec2((g+1.2*s)*.042,t-.4625); float v=abs(abs(q.x)*.8+q.y); d=mix(d,dot(b,vec3(.33))>.5?vec3(.05):vec3(.92),smoothstep(.0028,.0020,min(v,abs(v-.0070)))*step(abs(q.x),.012)); }
     else if(wk==3){ k=line(t,.393,.499); d=b; float a=abs(g-1.35)*.042; float in1=(1.-smoothstep(.0285,.0300,a))*line(t,.404,.488); d*=1.-.3*line(a,.0300,.0320); vec3 card=vec3(.93); float row=(t-.408)/.0095; float tx=step(.38,fract(row))*step(.42,noise(vec2(floor(row)*7.3,a*620.+floor(row)*31.)))*step(a,.026); card=mix(card,fract(floor(row)*.5)>.25?vec3(.12,.16,.40):vec3(.10),tx); d=mix(d,card,in1); }
     else if(wk==5){ for(int i=0;i<3;i++){ float x=abs(t-.420-.028*float(i)); float on=smoothstep(.0112,.0106,x); k=max(k,on); d=mix(d,(i==1?vec3(.93):b)*(1.-.18*near*(.5+.5*sin(g*260.))),on); } }
     c=mix(c,d,k); r=mix(r,wk==3?.5:.85,k); m*=1.-k; } }
 }
 else if(vPart==6){ c=uCol[18].rgb; r=.75; c*=1.-.12*near*(.5+.5*sin((ax*.83-p.z*.55)*1600.)); int bd=int(uCol[18].a+.5); if((bd==1&&p.x<0.)||(bd==2&&p.x>0.)) discard; }
 else if(vPart==9&&uCol[13].a<.5){ c=uCol[15].rgb; r=.5; } else if(vPart==9){ c=uCol[14].rgb; r=.6; float t=(ax-.18)*.838-(p.z-1.58)*.546; c*=1.-.20*near*(.5+.5*sin(p.y*1500.)); float tab=line(p.y,-.045,-.022)*step(.1,vRN.z); c=mix(c,uCol[27].rgb*.9+.04,tab); c*=1.-.4*near*(line(p.y,-.046,-.044)+line(p.y,-.023,-.021))*step(.1,vRN.z); }
 else if(vPart==10){ c=vec3(.05); r=.45; if(vRN.y<0.){ // The buckle is part of the belt, so it goes wherever the belt does.
   float rim=(1.-smoothstep(.027,.0285,ax))*max(smoothstep(.0205,.022,ax),1.-smoothstep(.0015,.003,ax)); c=mix(c,vec3(.60),rim); r=mix(r,.38,rim); m=.75*rim; } } else if(vPart==11){ c=vec3(.62); r=.42; m=.75; }
 else if(vPart==12){ vec3 u1=uCol[19].rgb,u2=uCol[20].rgb; c=u1; r=.62; float x=ax-.205; float up=vRN.z;
   // A knitted upper, a glossy cap over the toes and round the heel, the stripe down the side, laces, and a soft collar
   float kn=knit(p,vRN,260.); c*=1.-.34*kn; DENT(-kn*.0012,1.3)
   float toe=smoothstep(.002,-.002,p.y+.118+x*x*6.-.22*(p.z-.05)), heel=smoothstep(-.002,.002,p.y-.062+.35*(p.z-.07)); float cap=max(toe,heel); float edge=cap*(1.-cap)*4.; c=mix(c,mix(u1,u2,.30)*.92,cap); r=mix(r,.20,cap); DENT(cap*.0015,1.) c*=1.-.35*edge*near; if(cap>.5){ float d=smoothstep(.30,.18,length(fract(vec2(x+p.y,p.z+p.y)*170.)-.5)); c*=1.-.16*d*near; }
   float sw=line(p.z-.075-.45*(p.y+.03)*(p.y+.03)*4.+.2*(p.y+.02),-.010,.012)*step(-.13,p.y)*step(p.y,.07)*step(.25,abs(vRN.x)); c=mix(c,u2,sw); r=mix(r,.25,sw); DENT(sw*.0012,1.) c*=1.-.30*sw*(1.-sw)*4.*near;
   float cn=mix(.2170,.1990,smoothstep(-.090,-.020,p.y)); float wx=abs(ax-cn); float ton=smoothstep(.0205,.0185,wx)*step(-.117,p.y)*step(p.y,-.020)*step(.2,up); c=mix(c,u1*.45,ton); r=mix(r,.9,ton);
   float stay=smoothstep(.0315,.0300,wx)*(1.-ton)*step(-.122,p.y)*step(p.y,-.030)*step(.1,up); c=mix(c,mix(u1,u2,.85),stay*(1.-cap)); r=mix(r,.35,stay); DENT(stay*.0012,1.) float eye=smoothstep(.0030,.0020,length(vec2(wx-.0245,(fract((p.y+.112)/.0135+.5)-.5)*.0135)))*step(-.119,p.y)*step(p.y,-.038)*step(.1,up); c=mix(c,vec3(.03),eye);
   float col=smoothstep(.118,.121,p.z-.10*max(p.y-.02,0.)); c=mix(c,u2*.8+.03,col); if(col>.5){ float rb=.5+.5*sin(atan(p.y-.03,x)*70.); c*=1.-.22*rb*near; r=.9; }
   int bt=int(uCol[19].a+.5); if(bt>0){ vec2 q=vec2(p.y,p.z); float sd=step(.3,abs(vRN.x)), body=1.-col;
     if(bt==1){ float f=smoothstep(-.16,.08,p.y); vec3 k=mix(u2,u1,f); float bl=abs(fract((p.y*.9+p.z*1.6)*13.)-.5); k=mix(k,u1*.35,smoothstep(.10,.06,bl)*sd*step(-.06,p.y)); c=mix(c,k*(1.-.18*kn),body*(1.-ton)*(1.-eye)); r=mix(r,.24,body); }
     else if(bt==3){ float sp=line(p.y+.35*(p.z-.07),-.072,-.036)*step(.045,p.z); c=mix(c,u2*(.92+.10*sin(p.y*1900.)*near),sp); r=mix(r,.7,sp); DENT(sp*.0028,1.) c*=1.-.45*(line(p.y+.35*(p.z-.07),-.0735,-.0715)+line(p.y+.35*(p.z-.07),-.0365,-.0345))*step(.045,p.z); }
     else if(bt==4){ float lp=fract((p.y*.75+p.z*1.0+abs(x)*.6)*34.); float on=smoothstep(-.112,-.106,p.y+.15*(p.z-.05)); c=mix(c,vec3(.93)*(1.-.26*smoothstep(.14,.0,lp)*near)*(.94+.09*noise(p.xy*150.+p.z*90.)),on); r=mix(r,.75,on); }
     else if(bt==5){ float z2=noise(vec2(p.y*30.,p.z*30.)); float k=.5+.5*sin((p.z*1.3+p.y*.4+z2*.012)*620.); vec3 k1=mix(u1,u2,smoothstep(.45,.55,k)*smoothstep(-.10,.05,p.y)*.8); c=mix(c,k1*(1.-.25*kn),1.-.0*cap); r=.85; }
     else if(bt==6){ c=mix(c,mix(vec3(.86),u1,.22),body*(1.-ton)); m=.90*body*(1.-ton); r=mix(r,.14,body*(1.-ton)); c=mix(c,u2,sw*.8); }
     else if(bt>9){ float lr=r,lm=0.; vec3 k=lux(bt==10?1:bt==11?4:bt==12?3:6,vec2(p.y+x*.8,p.z*1.1),u1,u2,lr,lm); float on=body*(1.-ton)*(1.-eye); c=mix(c,k*(1.-.12*kn*near),on); r=mix(r,lr,on); m=mix(m,lm,on); c=mix(c,u2,sw*.75); }
     else if(bt==7){ vec2 fq=vec2(p.z*.9+x*.5,p.y+.165); c=mix(c,vec3(1.,.72,.08),print(3,fq-vec2(0.,.080),0.)); c=mix(c,vec3(.95,.12,.02),print(3,fq-vec2(0.,.062),0.)); c=mix(c,vec3(.40,.02,.02),print(3,fq-vec2(0.,.015),0.)); r=.3; }
     else if(bt==8){ float k=print(4,vec2(p.y+x,p.z*1.2)*1.3,0.); c=mix(c,u2,k*body); float k2=step(.77,noise(vec2(p.y*70.+11.,p.z*70.))); c=mix(c,vec3(.95),k2*body); }
     else if(bt==9){ vec3 lt=vec3(.90,.89,.85); float over=1.-smoothstep(-.002,.002,sw); c=mix(lt,u1,max(cap,0.)); c*=1.-.12*noise(p.xy*160.+p.z*120.)*near; for(int i=0;i<2;i++){ float b=line(p.y+.022*float(i)*2.-.012+.55*(p.z-.07),-.007,.007)*sd; c=mix(c,u2,b); } float st2=smoothstep(.0012,.0004,abs(cap-.5)*.01); c*=1.-.3*st2; c=mix(c,u1*.45,ton); r=.38; } }
   float dirt=smoothstep(.52,.80,noise(p.xy*38.+p.z*20.))*smoothstep(.070,.028,p.z); c=mix(c,vec3(.17,.20,.08),dirt*.42); }
 else if(vPart==24){ c=mix(uCol[19].rgb,vec3(.96),.75); float w=.5+.5*sin((p.x+p.y)*2400.)*sin((p.x-p.y)*2400.); c*=1.-.20*w*near; r=.85; }
 else if(vPart==25){ c=uCol[20].rgb*.9+.02; if(int(uCol[19].a+.5)==4) c=vec3(.92); float kn=knit(p,vRN,300.); c*=1.-.25*kn; r=.85; float ed=line(p.z,.1565,.1580); c*=1.-.35*ed; }
 else if(vPart==13){ c=mix(uCol[19].rgb,vec3(.95),.6); r=.5; float lp=line(p.z,.0238,.0262); c=mix(c,uCol[20].rgb,lp*step(.5,abs(vRN.x)+abs(vRN.y))); float rb=.5+.5*sin((abs(vRN.x)>.7?p.y:p.x)*900.); float toe=smoothstep(-.135,-.150,p.y); c*=1.-.20*rb*toe*near; DENT(rb*toe*.0010,near) float dt=smoothstep(.55,.85,noise(vec2((p.x+p.y)*55.,p.z*70.)))*smoothstep(.036,.020,p.z); c=mix(c,vec3(.17,.20,.08),dt*.30); } else if(vPart==14){ c=uCol[20].rgb; r=.28; vec2 q=p.xy*260.; float cf=mod(floor(q.x)+floor(q.y*.5),2.); c*=.78+.30*cf; float dt=smoothstep(.45,.75,noise(p.xy*60.)); c=mix(c,vec3(.16,.19,.08),dt*.35); r=mix(r,.8,dt); }
 else if(vPart==15){ c=uCol[10].rgb; r=.20; m=.0; vec3 base=c; float lum=dot(c,vec3(.3,.59,.11)); bool met=lum>.40&&uCol[10].r<.8&&max(c.r,max(c.g,c.b))-min(c.r,min(c.g,c.b))<.16;
   float st=line(ax,0.,.013); if(uCol[11].a>.5&&p.z>1.86) { c=mix(c,uCol[11].rgb,st); c*=1.-.35*line(ax,.0127,.0136)*near; }
   if(met){ m=.45; r=.30; } { vec3 q=floor(p*1500.); float fl=hash(q.xy+q.z*.37); tilt(n,(vec3(fl,hash(q.yz+3.1),hash(q.zx+5.7))-.5)*(met?.055:.02)*near); if(met) c*=.95+.10*fl*near; }
   vec2 u=vec2((-.045-p.y)/.118+.5,(p.z-1.868)/.118+.5); if(p.x>0.&&uFlip<.5) u.x=1.-u.x; if(ax>.055){ vec4 l=texture(uLogo,vec2(u.x,1.-u.y)); if(u.x>0.&&u.x<1.&&u.y>0.&&u.y<1.) { float ed=l.a*(1.-l.a)*4.; c=mix(c,l.rgb,l.a); c*=1.-.25*ed*near; m*=1.-l.a; r=mix(r,.30,l.a); } }
   // Pressed lines in the shell round the crown and behind the ears
   float cr=line(p.z-1.905-.10*(p.y+.05),-.0011,.0011)*step(.040,ax)*step(-.10,p.y); float er=line(length(vec2(p.y+.060,p.z-1.775))-.030,-.0012,.0012)*step(.09,ax); if(uShell>0) cr=0.; c*=1.-.55*max(cr,er)*near; if(length(vec2(p.y+.060,p.z-1.775))<.013&&ax>.09){ c=vec3(.012); r=.9; m=0.; }
   for(int i=0;i<3;i++){ vec2 h=vec2(p.x*s-.030-.012*float(i),p.y-.010-.022*float(i)); if(p.z>1.93&&uShell==0) c*=1.-.9*(1.-smoothstep(.0045,.0065,length(h))); }
   // On the back: his number, the flag, and the warning label
   if(vRN.y>.35&&p.z<1.845&&p.z>1.755){ vec2 q=vec2(-p.x,p.z-1.800); vec2 g=number((q-vec2(.040,0.))/.026,.72); if(uCol[11].a<.5||true){ c=mix(c,dot(base,vec3(.33))>.45?vec3(.05):vec3(.95),g.x); if(g.x>.5){ m=0.; } }
     vec2 f=(q-vec2(-.040,.002))/vec2(.0165,.0095); if(max(abs(f.x),abs(f.y))<1.){ bool blue=f.x<-.15&&f.y>-.05; c=blue?mix(vec3(.03,.08,.30),vec3(.95),step(.62,hash(floor(f*vec2(9.,7.))))):mix(vec3(.72,.03,.08),vec3(.95),step(.5,fract((f.y+1.)*3.25))); m=0.; }
     vec2 w=(q-vec2(0.,-.030))/vec2(.016,.0065); if(max(abs(w.x),abs(w.y))<1.){ c=mix(vec3(.93),vec3(.15),step(.45,fract((w.y+1.)*2.5))*step(.3,hash(floor(vec2(w.x*14.,(w.y+1.)*2.5))))*step(abs(w.x),.85)); m=0.; } }
   // Clear coat: a faint orange peel, fine scratches, two raised ribs over the crown, and vents with an edge
   DENT((noise(p.xz*170.+p.y*90.)+noise(p.yz*170.+p.x*60.))*.00022,near) if(uShell>0){ float l=vU.x*.25, a=(vU.y-.5)*.7; vec3 h0=shell(uShell,l,a); if(near>.02){ const float e=.0006; float hl=(shell(uShell,l+e,a).x-h0.x)/e, ha=(shell(uShell,l,a+e).x-h0.x)/e; vec3 a1=dFdx(vW),a2=dFdy(vW),c1=cross(a2,vN),c2=cross(vN,a1); float dt=dot(a1,c1); vec3 g=((c1*dFdx(l)+c2*dFdy(l))*hl+(c1*dFdx(a)+c2*dFdy(a))*ha)/(abs(dt)+1e-9)*sign(dt); n=normalize(n-g*min(1.,1.1/max(length(g),1e-4))*near); }
     c=mix(c,c*.22,h0.z*.9); m*=1.-h0.z; c=mix(c,vec3(.010),h0.y); r=mix(r,.9,h0.y); m*=1.-h0.y; } else { float rib=smoothstep(.0035,.0,abs(ax-.034))*step(1.885,p.z); DENT(rib*.0022,1.) c*=1.-.10*rib; }
   float scr=0.; for(int i=0;i<3;i++){ float an=.7+float(i)*1.9; vec2 q=p.yz*mat2(cos(an),-sin(an),sin(an),cos(an)); float id=floor(q.x*240.); scr+=step(.93,hash(vec2(id,float(i))))*smoothstep(.40,.05,abs(fract(q.x*240.)-.5))*smoothstep(.62,.80,noise(vec2(q.y*26.+id*3.1,id))); } c=mix(c,vec3(.72),min(scr,1.)*.32*near); r=mix(r,.45,min(scr,1.)*near);
   float hol=smoothstep(.60,.15,vA); c=mix(c,vec3(.012),hol); r=mix(r,.9,hol); m*=1.-hol;
   float lip=smoothstep(1.735,1.715,p.z-.10*max(p.y,0.)); c*=1.-.10*lip;
   // Rubber marks and scuffs from play
   float sc=smoothstep(.80,.90,noise(vec2(p.y*70.+p.x*22.,p.z*9.+p.x*60.)))*smoothstep(.45,.7,noise(p.yz*14.+p.x*9.)); c=mix(c,mix(c,vec3(.55),.35),sc*.6*near); r=mix(r,.5,sc*.7); }
 else if(vPart==16){ c=uCol[12].rgb; r=.34; DENT(noise(p.xz*420.+p.y*310.)*.0004,near) float chip=smoothstep(.80,.86,noise(p.xz*95.+p.y*60.)); c=mix(c,vec3(.32),chip*.55*near); } else if(vPart==17){ c=vec3(.055); r=.62; ao=.7; vec2 h=vec2(p.x*s+p.y,p.z)*vec2(120.,120.); h.x+=.5*step(.5,fract(h.y*.5)); c*=1.-.5*smoothstep(.36,.46,max(abs(fract(h.x)-.5),abs(fract(h.y)-.5)))*near; } else if(vPart==18){ c=vec3(.75); r=.25; m=.7; }
 else if(vPart==20||vPart==23){ c=uCol[22].rgb; r=uCol[22].a>.5?.18:.32; m=uCol[22].a<2.5?min(uCol[22].a,1.):0.; int mk=int(uCol[22].a+.5); vec2 lp=vPart==23?vec2(p.x-.038,p.z-1.6487):vec2(p.x,p.z-1.725); if(uCol[22].a>2.5&&uCol[22].a<3.5){ float w=.0125; vec2 q=vec2(lp.x/.0082,lp.y); float f=abs(fract(q.x)-.5); float tooth=step(abs(q.y),.0095-.013*f*step(.0,1.)); float gap=step(abs(q.y+0.*w),.0009); if(abs(lp.x)<.026) c=mix(vec3(.55,.03,.05),vec3(.97,.96,.90),tooth*(1.-gap)); } else if(uCol[22].a>3.5&&uCol[22].a<4.5){ c=mix(vec3(1.,.82,.10),vec3(.90,.10,.03),smoothstep(-.010,.012,lp.y+.006*sin(lp.x*420.))); } else if(mk==6){ vec2 g=lp*vec2(260.,260.); vec2 h=fract(g)-.5; float f=noise(floor(g)*3.1); float e=max(abs(h.x)+abs(h.y),.0); c=mix(vec3(.62,.80,.95),vec3(1.),f)*(.62+.62*smoothstep(.75,.10,e)); tilt(n,vec3(h.x,f-.5,h.y)*1.3); r=.05; m=.35; } else if(mk==7){ float tx=lp.x/.0068; float f=abs(fract(tx)-.5)*2.; float up=step(lp.y,.012-.020*f)*step(-.0005,lp.y), dn=step(-.012+.020*f,lp.y)*step(lp.y,.0005); c=mix(vec3(.10,.13,.17),vec3(.96,.97,.95),max(up,dn)); c=mix(c,vec3(.45,.03,.05),(1.-max(up,dn))*step(abs(lp.y),.0085)); } else if(mk==8||mk==9){ float lm=0.; c=lux(mk==8?1:5,lp*2.2+p.y,c,c,r,lm); r=.16; } else if(uCol[22].a>4.5){ c=mix(c,vec3(.04),step(.5,noise(lp*170.+p.y*60.))); } else if(uCol[22].a>1.5){ vec2 k=p.xz*420.; float f=noise(floor(k)); tilt(n,vec3(f-.5,noise(floor(k)+7.)-.5,noise(floor(k)+3.)-.5)*.55); c*=.80+.45*f; r=.16; m=.75; } if(vPart==23&&vRN.y>-.35&&p.z<1.634) c*=.80; if(vPart==23&&p.z>1.6632) { c=uCol[26].rgb; r=.5; m=0.; } }
 else if(vPart==26){ vec3 mt=uCol[34].rgb; c=mt; r=.16; m=.95; if(uCol[34].a>5.5){ vec2 g=vec2(p.x*900.,p.z*900.+p.y*500.); vec2 h=fract(g)-.5; float f=hash(floor(g)); c=mix(vec3(.70,.80,.92),vec3(1.),f); tilt(n,vec3(h.x,f-.5,h.y)*1.1); r=.06; m=.5; } if(vU.x>.001){ vec2 l=(vU-.5)*1.25+.5; vec4 g=texture(uLogo,vec2(l.x,1.-l.y)); if(l.x>0.&&l.x<1.&&l.y>0.&&l.y<1.){ c=mix(c*.8,g.rgb,g.a); m=mix(m,.1,g.a); } } }
 else if(vPart==21){ c=uCol[23].rgb; r=.95; c*=.92+.12*noise(p.xz*240.)*near; tilt(n,vec3((noise(vec2(p.x*60.,p.z*14.))-.5)*.5,0.,0.)); } else if(vPart>=40){ // Hair, by how it is worn
   float a=vU.x, l=vU.y*.5; float g=.5, fib=noise(vec2(a*30.,l*34.)); vec3 dp1=dFdx(vW),dp2=dFdy(vW); vec2 d1=dFdx(vU),d2=dFdy(vU); float det=d1.x*d2.y-d2.x*d1.y; fibre=vPart==43?vec3(0.):normalize((dp2*d1.x-dp1*d2.x)*sign(det)+1e-9);
   if(vPart==40){ float lump=noise(vec2(a*4.,l*150.)); float wr=.5+.5*sin(l*1500.+a*6.283+lump*3.); g=.45*lump+.30*wr+.35*noise(vec2(a*16.,l*330.)); g=mix(g,1.,.25*smoothstep(.12,.22,l)); }
   else if(vPart==41){ float x=abs(fract(a*2.+.25)-.5)*2.; float side=step(.5,fract(a*2.+.25)); float y=fract(l*92.+x*.62+side*.5); g=pow(sin(3.1416*clamp(y,0.,1.)),.55)*(.72+.45*noise(vec2(y*7.+x*5.,l*60.+a*22.))); }
   else if(vPart==44){ float y=fract(l*120.+a*2.); g=pow(sin(3.1416*y),.6)*(.75+.4*noise(vec2(y*8.,l*260.))); }
   else if(vPart==43){ g=.55*noise(p.xy*330.+p.z*210.)+.45*noise(p.yz*620.+p.x*540.); }
   else if(vPart==45){ c=vec3(.02); }
   else g=.35+.65*fib;
   if(vPart!=45){ c=uCol[24].rgb*(.40+.85*g); c*=.72+.28*smoothstep(0.,.05,l+(vPart==43?1.:0.)); r=.62; DENT(g*.0011,near) } else r=.6; }
 ao*=mix(1.,vA,.92); float sh=shade(vW,n);
 if(vPart==19){ vec3 v=normalize(uEye-vW); vec3 h=normalize(v+uSun); float f=.04+.96*pow(1.-abs(dot(n,v)),5.); vec3 rf=reflect(-v,n); vec3 e=around(rf,.004); float sp=pow(max(dot(n,h),0.),320.)*6.; c=uCol[21].rgb; float al=uCol[21].a; if(al>1.){ al-=1.; float k=dot(n,v)*3.2+p.x*9.+p.z*7.; c=.5+.5*cos(6.2832*(k*.35+vec3(0.,.33,.67))); } vec3 q=c*c*(uUp*.8+uSunC*.4*sh)+e*(.10+f)*mix(vec3(1.),c*1.6,al)+uSunC*sp; o=vec4(sqrt(aces(q)),clamp(al+f*.6+sp+max(e.r-.6,0.)*.25,0.,1.)); return; }
 vec3 q=lit(c,n,vW,r,m,sh,ao); vec3 v=normalize(uEye-vW); if(vPart==15&&r<.45){ vec3 nn=normalize(vN); float f=.04+.96*pow(1.-max(dot(nn,v),0.),5.); vec3 e=around(reflect(-v,nn),.0025); float sp=pow(max(dot(nn,normalize(v+uSun)),0.),900.)*9.*sh; q=q*(1.-f)+e*f*1.15*ao+uSunC*sp*.6; } if(vPart>=40&&vPart!=43&&vPart!=45){ vec3 hv=normalize(v+uSun); float th=dot(fibre,hv); float s1=pow(sqrt(max(1.-th*th,0.)),vPart==42?70.:26.); q+=(uCol[24].rgb*.55+.035)*uSunC*s1*max(dot(n,uSun)*.7+.3,0.)*sh*ao*(vPart==42?.55:.22); } if(vPart==0||vPart==2||vPart==3||vPart==21||vPart==8) q+=(uUp*.5+uRimC*.12*max(dot(n,uRim),0.))*pow(1.-max(dot(n,v),0.),3.)*(c*c*.8+.02)*ao; if((vPart==5||vPart==7)&&r<.47){ float w=dot(n,uSun); q+=c*c*vec3(.42,.12,.06)*uSunC*max(1.-abs(w-.05)*3.2,0.)*.35*(.4+.6*sh); }
 o=vec4(sqrt(aces(q)),1.); }";
const SUN_F: &str = "void main(){}";
const WORLD_V: &str = "
layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in vec3 aC; layout(location=3) in vec2 aU; layout(location=4) in float aK;
uniform mat4 uVP; out vec3 vW; out vec3 vN; out vec3 vC; out vec2 vU; flat out float vK;
void main(){ vW=aP; vN=aN; vC=aC; vU=aU; vK=aK; gl_Position=uVP*vec4(aP,1.); }";
const WORLD_F: &str = "
in vec3 vW; in vec3 vN; in vec3 vC; in vec2 vU; flat in float vK; out vec4 o;
uniform sampler2D uAtlas; uniform sampler2D uLogo; uniform vec3 uTeam[4]; uniform vec2 uLines; uniform float uLinesOn; uniform float uCheer; uniform int uEnd[24]; uniform int uEndLen; uniform int uScore[6]; uniform int uTag[6]; uniform float uSide; uniform ivec4 uField;
const float YD=.9144;
float hash(vec2 p){ p=fract(p*vec2(123.34,456.21)); p+=dot(p,p+45.32); return fract(p.x*p.y); }
uniform sampler2D uGrain; float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return textureLod(uGrain,(i+f+.5)/256.,0.).r; }
vec2 glyph(int g, vec2 q, vec2 dx, vec2 dy){ if(g<0||q.x<0.||q.x>1.||q.y<0.||q.y>1.) return vec2(0.); vec2 u=(vec2(float(g%8),float(g/8))+vec2(q.x,1.-q.y)*.984+.008)/vec2(8.,5.); return textureGrad(uAtlas,u,dx*vec2(.125,-.2),dy*vec2(.125,-.2)).rg; }
float line(float x, float h, float w){ return 1.-smoothstep(h-w*.5,h+w*.5+.001,abs(x)); }
float uOpenF=0.;
vec3 grass(vec3 w, float turf, out float paint){ vec2 p=w.xy; float d=distance(uEye,w); float px=max(fwidth(p.x),fwidth(p.y));
 float y=p.y/YD, x=p.x/YD; float band=uField.x==0?step(.5,fract(y/10.)):uField.x==1?step(.5,fract(y/20.)):uField.x==2?abs(step(.5,fract(y/20.))-step(.5,fract(x/21.333))):uField.x==3?step(.5,fract((y+x*.75)/20.)):.5; vec3 g=mix(mix(vec3(.365,.480,.255),vec3(.430,.550,.305),band),mix(vec3(.335,.480,.280),vec3(.385,.535,.320),band),turf);
 float n=noise(p*1.3)*.5+noise(p*5.)*.3; g*=.88+.24*n; float fine=1.-smoothstep(5.,26.,d); g*=1.+(hash(floor(p*vec2(90.,55.)))-.5)*.42*fine; g*=1.+(noise(p*28.)-.5)*.25*(1.-smoothstep(20.,60.,d));
 float hw=26.6667, hl=60.; paint=0.; vec3 c=g; float wx=max(fwidth(x),.001), wy=max(fwidth(y),.001); bool in1=abs(x)<hw&&abs(y)<hl;
 float wear=.90-.22*noise(p*9.)*(1.-turf*.6);
 if(abs(x)<hw&&abs(y)>50.&&abs(y)<hl){ vec3 e=uTeam[0]; float tint=.90; if(uField.y==1) e=mix(e,uTeam[1],abs(step(.5,fract(x/6.6667))-step(.5,fract(y/6.6667)))*.55); else if(uField.y==2) e=mix(e,uTeam[1],step(.62,fract((x+(abs(y)-50.)*sign(y))/8.))*.50); else if(uField.y==3) tint=.0; else if(uField.y==4){ float fr=max(abs(x)-hw+1.6,max(51.5-abs(y),abs(y)-58.5)); e=mix(e*.92,uTeam[1],step(0.,fr)); } c=mix(g,e*(.82+.25*n),tint); float s=sign(y); vec2 q=vec2(-x*s,(abs(y)-55.)); float w=min(4.6,44./float(uEndLen)); float X=q.x/w+float(uEndLen)*.5; q.y/=6.2; vec2 k=vec2(X,q.y+.5); vec2 dx=dFdx(k),dy=dFdy(k); if(X>0.&&X<float(uEndLen)){ vec2 a=glyph(uEnd[int(X)],vec2(fract(X)*.92+.04,1.-k.y),dx,dy); a=glyph(uEnd[int(X)],vec2(fract(X)*.92+.04,k.y),dx,dy); c=mix(c,uTeam[1],a.y*.92); c=mix(c,uTeam[2],a.x*.92);} }
 if(in1&&abs(y)<=50.){
  float yl=abs(fract(y/5.+.5)-.5)*5.; float w=0.; w=max(w,line(yl,.055,wy)); 
  float one=abs(fract(y+.5)-.5); float hash1=max(max(line(abs(x)-3.083,.33,wx),line(abs(x)-hw+.55,.33,wx)),0.); w=max(w,hash1*line(one,.055,wy));
  // numbers
  float t=floor(y/10.+.5); float ly=y-t*10.; float sd=sign(x); float yard=50.-abs(t*10.); if(yard>5.&&yard<55.){ vec2 q=vec2(-ly*-sd,(abs(x)-(hw-13.))); q.x=ly*sd*-1.; float up=-q.y; float gx=q.x/1.35; int dg=gx<0.?int(yard/10.):0; vec2 k=vec2(gx+1.-(gx<0.?0.:1.),up/2.+.5); vec2 dx=dFdx(vec2(q.x/1.35,up/2.)),dy=dFdy(vec2(q.x/1.35,up/2.)); if(abs(gx)<1.&&abs(up)<1.) { float gap=.13; vec2 u=vec2(gx<0.?(gx+1.)/(1.-gap):(gx-gap)/(1.-gap),k.y); w=max(w,glyph(dg,u,dx,dy).x); }
   if(yard<50.){ float dir=-sign(t)*0.+sign(t); float ay=ly*dir; float a=ay-1.75; float tri=smoothstep(0.,wy,a)*smoothstep(0.,wx,(.42*(1.-a/.8)-abs(up-.35))); w=max(w,step(a,.8)*tri); } }
  // logo at midfield
  vec2 l=vec2(y,-x)/float(max(uField.z,1))+.5; if(uField.z>0&&l.x>0.&&l.x<1.&&l.y>0.&&l.y<1.){ vec4 a=texture(uLogo,vec2(l.x,l.y)); c=mix(c,a.rgb,a.a*.93); w*=1.-a.a*.0; }
  c=mix(c,vec3(.94),w*wear); paint=w; }
 // edges
 float ex=abs(x)-hw, ey=abs(y)-hl; float bd=max(ex,ey); float b=smoothstep(0.,wx+.01,bd)*(1.-smoothstep(2.-wx,2.+wx,bd)); c=mix(c,vec3(.93),b*.95); if(in1) c=mix(c,vec3(.95),line(abs(y)-50.,.11,wy));
 if(bd>2.05) { vec3 a=mix(uField.w==1?vec3(.86):uField.w==2?uTeam[1]*.8:uTeam[0]*.75,g,step(4.5,bd)); c=bd<4.5?a*(.9+.2*n):g*.82; if(uOpenF>.5) c=mix(g,mix(vec3(.235,.345,.155),vec3(.30,.37,.17),noise(p*.02))*(.80+.25*noise(p*.35)),smoothstep(12.,26.,bd))*(.80+.12*noise(p*.05)); else if(bd>8.4) c=vec3(.18,.185,.2)*(.9+.2*n); }
 if(uLinesOn>.5&&abs(x)<hw){ c=mix(c,vec3(.10,.28,.95),line((p.y-uLines.y)/YD,.10,wy)*.85); if(abs(uLines.x)<50.*YD) c=mix(c,vec3(1.,.82,.05),line((p.y-uLines.x)/YD,.10,wy)*.92); }
 if(d<14.){ float bl=noise(vec2(p.x*230.+p.y*40.,p.y*70.))*.6+noise(vec2(p.x*90.-p.y*160.,p.y*120.))*.4; c*=mix(1.,.62+.76*bl,(1.-smoothstep(2.5,14.,d))*(1.-.35*turf)); }
 return c; }
// A crowd: every seat has someone in it, in colors around the home team's. Far away they melt into a grain instead of a flicker.
vec3 wear(float h, float g){ vec3 c=h<.44?uTeam[0]:h<.54?uTeam[3]:h<.66?uTeam[1]:h<.77?vec3(.80,.80,.79):h<.87?vec3(.10,.105,.125):h<.93?vec3(.34,.36,.40):h<.97?vec3(.16,.22,.36):vec3(.45,.12,.12); return c*(.55+.45*g)+.015; }
vec4 fans(vec2 u, float row, float dim){ float sw=.52; float id=floor(u.x/sw); vec2 q=vec2((fract(u.x/sw)-.5)*sw,u.y*1.32); float aisle=step(abs(fract(id/22.)-.5)*22.,.8); if(aisle>.5) return vec4(0.);
 float h=hash(vec2(id,row)), h2=hash(vec2(id+3.1,row*1.7)), h3=hash(vec2(row,id*.37)), h4=hash(vec2(id*.71,row+8.)); float fw=max(fwidth(u.x),fwidth(u.y)*1.3)/sw; float farb=smoothstep(.22,.85,fw);
 vec3 avg=uTeam[0]*.34+uTeam[3]*.12+uTeam[1]*.10+vec3(.17); vec3 shirt=wear(h3,h2); vec3 skin=mix(vec3(.74,.53,.40),vec3(.27,.16,.11),h2*h2); float gone=step(.955,h);
 vec3 grain=mix(mix(shirt,skin,.22)*(1.-gone*.7),avg*.62,.30+.45*smoothstep(.8,3.5,fw)); grain*=.55+.55*smoothstep(.15,1.,q.y); vec4 fa=vec4(grain,step(q.y,1.02+.12*h4+uCheer*.10*h2));
 if(farb>=1.) return vec4(fa.rgb*dim,fa.a); if(gone>.5) return vec4(fa.rgb*dim,fa.a*step(.5,farb));
 float stand=step(.72-uCheer*.7,h4)*.16; float up=uCheer*max(sin(uTime*(6.+4.*h2)+h*6.28),0.)*.18+.010*sin(uTime*(.8+h3)+h2*6.); q.y-=stand+up-.05*h2; q.x+=(h2-.5)*.09+.012*sin(uTime*(.5+h)+h3*9.);
 vec3 c=vec3(0.); float a=0.; float sh=.205-.055*smoothstep(.62,.80,q.y)-.10*smoothstep(.76,.86,q.y); float bx=abs(q.x);
 if(q.y<.86&&bx<sh){ a=1.; c=shirt*(.62+.42*smoothstep(.1,.8,q.y))*(1.-.30*smoothstep(.10,.20,bx)); float arm=smoothstep(.006,.0,abs(bx-.135)-.004)*step(q.y,.70); c*=1.-.35*arm; if(bx>.135&&q.y<.52) c=skin*.8; if(h3<.56&&h4>.45&&bx<.055&&q.y>.42&&q.y<.66){ float d=abs(q.x*step(.5,h)+.0)-.018; c=mix(c,uTeam[2],step(abs(d),.012)*.85); } if(q.y<.20) c*=.5; }
 if(h>.72-uCheer){ float sd=step(0.,q.x)*2.-1.; float w=sin(uTime*(5.+4.*h2)+h3*6.28+sd*1.2*step(.5,h4)); float ax=abs(bx-.17-(.06+.10*w*min(uCheer,1.))*(q.y-.7)*1.6); float top=1.10+.10*w; if(ax<.034&&q.y>.62&&q.y<top){ c=mix(shirt*.9,skin,step(.86,q.y)); a=1.; }
  if(uCheer>.62&&h4>.62&&sd>0.){ vec2 t=vec2(q.x-.19-.06*w,q.y-1.13); if(abs(t.x)<.085&&abs(t.y-.03*sin(t.x*30.+uTime*16.))<.06){ c=mix(uTeam[0],h2>.5?uTeam[3]:vec3(.92),.8); a=1.; } } }
 if(bx<.045&&q.y>.80&&q.y<.92){ c=skin*.62; a=1.; }
 float hd=length((q-vec2(0.,.985))*vec2(1.30,1.)); if(hd<.128){ a=1.; c=skin*(.80+.30*smoothstep(.88,1.06,q.y)); bool cap=h>.55; if(cap?q.y>1.02:(q.y>1.045||h2>.62&&bx>.066)) c=cap?(h4<.6?uTeam[3]*.9:vec3(.12)):mix(vec3(.05,.035,.03),vec3(.36,.24,.13),h4*h4); if(cap&&q.y>1.012&&q.y<1.03) c*=.45; c*=1.-.35*smoothstep(.07,.10,bx); }
 vec4 nr=vec4(c,a); vec4 v=mix(nr,fa,farb); v.a=a>.5?1.:fa.a*step(.6,farb); return vec4(v.rgb*dim,v.a); }
// A furnished room behind glass, seen by following the eye into it.
vec3 room(vec3 w, vec3 n, float x, float y, float tall, float wide, float deep, out float id){ vec3 d=normalize(w-uEye); vec3 t=normalize(vec3(-n.y,n.x,0.)); float sx=sign(dFdx(x)*dot(dFdx(w),t)+dFdy(x)*dot(dFdy(w),t)); vec3 r=vec3(dot(d,t)*sx,d.z,-dot(d,n)); id=floor(x/wide); vec3 o=vec3(fract(x/wide)*wide,y*tall,0.); r=mix(vec3(1e-4),r,step(1e-4,abs(r)));
 float kx=((r.x>0.?wide:0.)-o.x)/r.x, ky=((r.y>0.?tall:0.)-o.y)/r.y, kz=deep/max(r.z,1e-3); float k=min(kx,min(ky,kz)); vec3 q=o+r*k; float h=hash(vec2(id,3.)); vec3 wall=mix(vec3(.62,.52,.40),vec3(.50,.52,.55),step(.5,h)); vec3 c; float fall=1./(1.+q.z*.10);
 if(k==kz){ c=wall*.75; vec2 v=vec2(q.x/wide,q.y/tall); if(abs(v.x-.5)<.24&&abs(v.y-.62)<.15) c=mix(uTeam[3]*.5,vec3(.55,.7,.9),step(.6,hash(vec2(id,floor(v.x*9.))))); else if(v.y<.34) c=vec3(.22,.14,.09); } else if(k==ky) c=r.y>0.?mix(vec3(.70,.66,.60),vec3(3.2,2.9,2.4),step(abs(fract(q.z*.8)-.5),.12)*step(abs(q.x/wide-.5),.32)):vec3(.16,.14,.15); else c=wall*.55;
 for(int i=0;i<3;i++){ float z=.5+float(i)*.9; vec3 e=o+r*(z/max(r.z,1e-3)); if(z/max(r.z,1e-3)<k){ float g=hash(vec2(id*3.+float(i),7.)); float px=e.x-wide*(.15+.7*g); float bw=abs(px)-.20*smoothstep(1.50,1.28,e.y); if((e.y<1.45&&bw<0.&&e.y>0.)||length(vec2(px,(e.y-1.60)*.85))<.115){ c=e.y>1.47?vec3(.42,.28,.20):wear(g,.6)*.6; break; } } }
 return c*fall*mix(.22,.62,h*.5+.5)*mix(.55,1.,uNight); }
const int AD[70]=int[70](15,24,30,27,29,17,36,16,24,10,21,39,39,39, 11,21,18,29,35,39,14,23,14,27,16,34,39,39, 18,27,24,23,39,25,14,10,20,39,39,39,39,39, 28,23,10,25,39,32,18,27,14,21,14,28,28,39, 27,14,13,39,35,24,23,14,39,16,27,18,21,21);
const float ADN[5]=float[5](11.,12.,9.,13.,14.);
vec2 word(vec2 q, int l[6], int n){ float x=q.x*float(n); vec2 k=vec2(x,q.y); return x<0.||x>=float(n)?vec2(0.):glyph(l[int(x)],vec2(fract(x),q.y),dFdx(k),dFdy(k)); }
void main(){ int k=int(vK+.5); vec3 n=normalize(vN); vec3 V=normalize(uEye-vW); if(dot(n,V)<0.) n=-n; vec3 c=vC; float r=.85,m=0.,ao=1.,sh=1.; vec3 e=vec3(0.);
 if(k==1){ float pt; uOpenF=vC.x; c=grass(vW,vC.y,pt); sh=shade(vW,n); r=.92; }
 else if(k>=20){ vec4 f=fans(vU,vK,vC.x); if(f.a<.5) discard; c=f.rgb; n=normalize(mix(n,vec3(0.,0.,1.),.55)); r=.95; float bl=step(.99965-.0016*smoothstep(.5,1.2,uCheer),hash(vec2(floor(vU.x/.52)+floor(uTime*9.)*7.1,vK)))*step(.78,vU.y)*step(vU.y,.86); if(bl>.5&&uNight>.5){ o=vec4(1.); return; } }
 else if(k==10){ r=.16; }
 else if(k==11){ vec2 q=vec2(abs(vU.x-.5)*4.4,vU.y*3.1); float door=step(q.x,1.35)*step(q.y,2.25); float in2=smoothstep(2.3,.2,q.y); c=mix(vC,vec3(.05),door); r=.9; if(q.y>2.45&&q.y<2.85&&q.x<1.3){ c=mix(uTeam[3],vec3(.95),step(abs(fract(vU.x*9.)-.5),.2)*step(abs(q.y-2.65),.10)); } if(door>.5){ o=vec4(sqrt(aces(vec3(.30,.26,.20)*(.10+.5*smoothstep(1.3,2.2,q.y))*mix(.5,1.,uNight))),1.); return; } }
 else if(k==6){ float aisle=step(abs(fract(floor(vU.x/.52)/22.)-.5)*22.,.8); vec3 w; float fx=abs(fract(vU.x/.52)-.5); if(abs(vN.z)<.5){ float seat=smoothstep(.46,.42,fx)*smoothstep(.02,.10,vU.y); w=aisle>.5?vec3(.50):mix(vec3(.20),vC*(.55+.45*vU.y),seat); r=aisle>.5?.9:.45; } else { w=aisle>.5?vec3(.56):vC*.62; if(aisle>.5&&vU.y<.12) w=vec3(.85,.68,.10); w*=.90+.18*noise(vW.xy*1.7); } c=w; ao=.75; }
 else if(k==3){ o=vec4(vC*1.0,1.); return; }
 else if(k==4||k==8){ bool led=k==4; float cw=led?1.05:.92; float pan=led?uTeam[0].x*0.+34.:13.5; float X=-vU.x+(led?uTime*1.6:0.); float pid=floor(X/pan); int kind=int(mod(pid,led?3.:4.)); vec2 q=vec2(fract(X/pan)*pan,vU.y); float nn=float(uEndLen); int ad=int(mod(pid*7.+3.,5.)); bool own=led?kind!=1:(kind==0||kind==2); if(!own) nn=ADN[ad];
   vec3 bg=own?(kind==2?uTeam[1]:uTeam[3]):ad==0?vec3(.04,.045,.06):ad==1?vec3(.80,.90,.10):ad==2?vec3(.16,.20,.26):ad==3?vec3(.04,.30,.80):vec3(.72,.05,.07); vec3 fg=own?(kind==2?uTeam[3]:uTeam[2]):ad==1?vec3(.05):vec3(.96); if(dot(abs(bg-fg),vec3(1.))<.5) fg=dot(bg,vec3(.33))>.5?vec3(.05):vec3(.95);
   float x=(q.x-pan*.5)/cw+nn*.5; vec2 dx=vec2(-dFdx(vU.x)/cw,dFdx(vU.y)*1.45),dy=vec2(-dFdy(vU.x)/cw,dFdy(vU.y)*1.45); vec2 a=vec2(0.); if(x>0.&&x<nn){ int i=int(x); a=glyph(own?uEnd[i]:AD[ad*14+i],vec2(fract(x),q.y*1.45-.22),dx,dy); } vec3 b=mix(bg,fg,a.x);
   if(led){ vec2 g=fract(vec2(vU.x*28.,vU.y*34.))-.5; float px=1.-smoothstep(.2,.7,fwidth(vU.x)*28.); b*=mix(.85,1.25-1.9*dot(g,g),px); b*=.80+.20*smoothstep(0.,.06,min(vU.y,1.-vU.y)); e=b*b*mix(1.5,1.15,uNight); o=vec4(sqrt(aces(e)),1.); return; }
   float seam=1.-smoothstep(.0,.03,min(q.x,pan-q.x)); float pad=abs(fract(vU.x/2.25)-.5); c=b*(1.-.5*seam)*(1.-.22*smoothstep(.485,.5,pad)); r=.42; n=normalize(n+vec3(0.,0.,(vU.y-.5)*.55)); if(vU.y>.955) c=vec3(.10); ao=.55+.45*smoothstep(0.,.35,vU.y); }
 else if(k==9){ float x=vU.x, y=vU.y; float id; float fr=max(step(fract(x/1.7),.035),max(step(.965,y),step(y,.03))); vec3 rm=room(vW,n,x,y,3.8,5.1,4.2,id); vec3 rf=around(reflect(-V,n),.02)*(.04+.5*pow(1.-max(dot(n,V),0.),5.)); vec3 b=mix(rm*rm*1.5+rf,vec3(.02),fr); o=vec4(sqrt(aces(b)),1.); return; }
 else if(k==5){ vec2 u=vU; u.x=fract(u.x); vec3 b=mix(uTeam[0]*.55,uTeam[0]*.18,u.y); b+=uTeam[1]*.18*smoothstep(.02,.0,abs(fract(u.x*3.+u.y*.6-uTime*.05)-.5)-.12);
   vec2 l=(u-vec2(.5,.60))*vec2(3.2,1.)/.62+.5; if(l.x>0.&&l.x<1.&&l.y>0.&&l.y<1.){ vec4 a=texture(uLogo,vec2(l.x,1.-l.y)); b=mix(b,a.rgb,a.a); }
   for(int s=0;s<2;s++){ float cx=s==0?.17:.83; vec2 q=vec2((u.x-cx)/.22+.5,(u.y-.62)/.52+.5); int v=uScore[s]; vec2 z=vec2(q.x*2.,q.y); vec2 a=vec2(0.); if(v>9){ if(z.x>0.&&z.x<2.) a=glyph(z.x<1.?v/10:v%10,vec2(fract(z.x),z.y),dFdx(z),dFdy(z)); } else a=glyph(v,vec2(z.x-.5,z.y),dFdx(z),dFdy(z)); b=mix(b,vec3(1.),a.x); vec2 y=vec2((u.x-cx)/.20+.5,(u.y-.19)/.20+.5); float X=y.x*3.; if(X>0.&&X<3.){ int g=uTag[s*3+int(X)]; vec2 p=vec2(X,y.y); vec2 a=glyph(g,vec2(fract(X),y.y),dFdx(p),dFdy(p)); b=mix(b,uTeam[2],a.x); } }
   vec2 px=fract(u*vec2(420.,130.))-.5; b*=1.15-.5*dot(px,px); o=vec4(sqrt(aces(b*b*2.4)),1.); return; }
 else if(k==7){ vec3 s=mix(vec3(.40,.60,.88),vec3(.03,.05,.11),uNight); o=vec4(s+.10*step(.95,fract(vU.x)),1.); return; }
 vec3 q=lit(c,n,vW,r,m,sh,ao); float fog=1.-exp(-distance(uEye,vW)*.0011); q=mix(q,mix(vec3(.45,.55,.70),vec3(.03,.045,.08),uNight),fog*.7); o=vec4(sqrt(aces(q)),1.); }";
const FULL_V: &str = "out vec2 vU; void main(){ vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2)); vU=p; gl_Position=vec4(p*2.-1.,.99999,1.); }";
const SKY_F: &str = "
in vec2 vU; out vec4 o; uniform mat4 uInv;
float hash(vec2 p){ p=fract(p*vec2(123.34,456.21)); p+=dot(p,p+45.32); return fract(p.x*p.y); }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
void main(){ vec4 a=uInv*vec4(vU*2.-1.,1.,1.),b=uInv*vec4(vU*2.-1.,-1.,1.); vec3 d=normalize(a.xyz/a.w-b.xyz/b.w); float z=max(d.z,0.); vec3 day=mix(vec3(.74,.84,.95),vec3(.20,.42,.78),pow(z,.6)); vec3 nt=mix(vec3(.085,.11,.19),vec3(.012,.018,.045),pow(z,.45));
 vec2 q=d.xy/(z+.12)*1.4+uTime*.004; float c=noise(q)*.5+noise(q*2.1)*.27+noise(q*4.3)*.15+noise(q*9.)*.08; c=smoothstep(.50,.78,c)*smoothstep(.0,.25,z); day=mix(day,vec3(.97),c*.8); nt+=c*vec3(.03,.035,.05); nt+=step(.9975,hash(floor(d.xz/abs(d.y+.001)*160.)))*.35*z*(1.-c); day+=vec3(1.,.9,.7)*pow(max(dot(d,uSun),0.),400.); o=vec4(mix(day,nt,uNight),1.); }";
const BALL_V: &str = "layout(location=0) in vec3 aP; uniform mat4 uVP; uniform mat4 uM; out vec3 vR; out vec3 vW; out vec3 vN; void main(){ vR=aP; vec4 w=uM*vec4(aP,1.); vW=w.xyz; vN=mat3(uM)*normalize(aP/vec3(.0074,.0074,.0202)); gl_Position=uVP*w; }";
const BALL_F: &str = "in vec3 vR; in vec3 vW; in vec3 vN; out vec4 o; void main(){ vec3 n=normalize(vN); vec3 c=vec3(.36,.165,.085); float z=abs(vR.z); c=mix(c,vec3(.93),smoothstep(.080,.082,z)*(1.-smoothstep(.092,.094,z))*step(-.02,vR.y));
 float peb=sin(vR.z*900.)*sin(atan(vR.y,vR.x)*70.); n=normalize(n+vec3(peb*.05)); if(vR.y>0.){ if(abs(vR.x)<.0032&&z<.052) c=vec3(.95); if(abs(vR.x)<.014&&z<.048&&abs(fract(vR.z/.0125+.5)-.5)<.17) c=vec3(.95); } float seam=min(abs(vR.x),abs(vR.y)); c*=1.-.35*(1.-smoothstep(.0004,.0011,seam)); o=vec4(sqrt(aces(lit(c,n,vW,.55,0.,shade(vW,n),1.))),1.); }";
const RING_V: &str = "uniform mat4 uVP; uniform vec4 uAt; out vec2 vU; void main(){ vec2 p=vec2(float(gl_VertexID&1),float(gl_VertexID>>1))*2.-1.; vU=p; gl_Position=uVP*vec4(uAt.xyz+vec3(p*uAt.w,.03),1.); }";
const RING_F: &str = "in vec2 vU; out vec4 o; uniform vec4 uC; void main(){ float r=length(vU); float w=fwidth(r); float a=smoothstep(.76-w,.76+w,r)*(1.-smoothstep(.95-w,.95+w,r)); a+=.22*(1.-smoothstep(.0,.8,r)); o=vec4(uC.rgb,uC.a*a); }";
const DARK_V: &str = "uniform mat4 uVP; uniform vec4 uFeet[64]; out vec2 vD; flat out vec2 vF; void main(){ vec4 f=uFeet[gl_VertexID/6]; int k=gl_VertexID%6; vec2 q=vec2(k==1||k==2||k==4?1.:-1.,k==2||k==4||k==5?1.:-1.); float hh=1.+f.z*5.; float a=(f.w<.5?7.:75.)/(hh*hh); vec2 d=q*2.1/sqrt(a); vD=d*sqrt(a); vF=vec2(f.w/hh,0.); gl_Position=uVP*vec4(f.xy+d,.012,1.); }";
const DARK_F: &str = "in vec2 vD; flat in vec2 vF; out vec4 o; void main(){ float k=1.-vF.x*max(exp(-dot(vD,vD))-.012,0.); o=vec4(vec3(mix(1.,sqrt(max(k,.02)),.80)),1.); }";
const BLIT_F: &str = "in vec2 vU; out vec4 o; uniform sampler2D uT; uniform sampler2D uD; uniform sampler2D uB; uniform float uBk; uniform int uDots; uniform vec4 uLens; uniform vec2 uPx; uniform float uSharp;
float far(vec2 u){ float z=textureLod(uD,u,0.).r*2.-1.; return 2.*uLens.z*uLens.w/(uLens.w+uLens.z-z*(uLens.w-uLens.z)); }
float coc(float d){ return uLens.y*clamp((d-uLens.x*1.22)/d,0.,1.); }
void main(){ vec3 c=textureLod(uT,vU,0.).rgb;
 // Drawn smaller than the screen: the edges are brought back, but nothing gets brighter or darker than what is beside it.
 if(uSharp>0.){ vec3 a=textureLod(uT,vU+vec2(uPx.x,0.),0.).rgb,b=textureLod(uT,vU-vec2(uPx.x,0.),0.).rgb,e=textureLod(uT,vU+vec2(0.,uPx.y),0.).rgb,g=textureLod(uT,vU-vec2(0.,uPx.y),0.).rgb; c=clamp(c+(c-(a+b+e+g)*.25)*uSharp,min(c,min(min(a,b),min(e,g))),max(c,max(max(a,b),max(e,g)))); }
 if(uLens.y>0.){ float d=far(vU); float k=coc(d); if(k>.0006){ vec3 s=c*c*c; float w=1.; float t=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.2832; float lod=max(log2(k/uPx.y*2.66/sqrt(float(uDots))),0.);
   for(int i=0;i<uDots;i++){ float j=float(i)+.5; float a=j*2.39996+t; float r=sqrt(j/float(uDots)); vec2 u=vU+vec2(cos(a)*uPx.x/uPx.y,sin(a))*r*k; float q=coc(far(u)); float g=smoothstep(r*k*.7,r*k+.0006,q); vec3 x=textureLod(uT,u,lod*.8).rgb; x=x*x*x; s+=x*g; w+=g; } c=pow(s/w,vec3(.3333)); } }
 vec3 b=vec3(0.); for(int i=0;i<4;i++){ vec3 x=textureLod(uB,vU,uBk+float(i)).rgb; b+=pow(x,vec3(5.)); } c+=b*.10;
 c=mix(c,c*c*(3.-2.*c),.35); float l=dot(c,vec3(.3,.59,.11)); c=mix(c,c*vec3(.95,.99,1.07),(1.-l)*.55); c=mix(vec3(l),c,1.06); vec2 d=vU-.5; c*=1.-.55*dot(d,d); c+=(fract(sin(dot(gl_FragCoord.xy,vec2(12.9898,78.233)))*43758.5453)-.5)*.012; o=vec4(clamp(c,0.,1.),1.); }";

/// FG_SMALL is set where there is no graphics chip, and long drawing programs take minutes to prepare there.
fn plain() -> bool { static P: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *P.get_or_init(|| std::env::var("FG_SMALL").is_ok()) }
/// The same picture without the fine grain: no bumps in the cloth, one look at the shadow, a flat blur.
fn trim(s: &str) -> String {
    s.lines().map(|l| if l.contains("#define BUMP(F)") { "#define BUMP(F) { cav=0.; }".into() } else if l.contains("#define DENT(H,K)") { "#define DENT(H,K) { }".into() } else { l }).collect::<Vec<_>>().join("\n")
}
unsafe fn prog(gl: &glow::Context, v: &str, f: &str) -> Result<Prog, String> {
    let head = if gl.version().is_embedded { "#version 300 es\nprecision highp float;precision highp int;precision highp sampler2D;precision highp sampler2DShadow;\n" } else { "#version 330 core\n" };
    let p = gl.create_program()?;
    for (k, s) in [(glow::VERTEX_SHADER, v), (glow::FRAGMENT_SHADER, f)] {
        let h = gl.create_shader(k)?; let lit = if k == glow::FRAGMENT_SHADER && s.len() > 40 { LIGHT } else { "" }; let src = format!("{head}{lit}{s}"); let src = if plain() { trim(&src) } else { src }; gl.shader_source(h, &src); gl.compile_shader(h);
        if !gl.get_shader_compile_status(h) { return Err(format!("{}\n{}", gl.get_shader_info_log(h), src.lines().enumerate().map(|(i, l)| format!("{}: {}", i + 1, &l[..l.len().min(140)])).collect::<Vec<_>>().join("\n"))); }
        gl.attach_shader(p, h); crate::mobile::step_done(gl, "shader compiled");
    }
    gl.link_program(p); if !gl.get_program_link_status(p) { return Err(gl.get_program_info_log(p)); } crate::mobile::step_done(gl, "shader linked"); Ok(p)
}
unsafe fn image(gl: &glow::Context, b: &[u8]) -> Option<glow::Texture> {
    let i = image::load_from_memory(b).ok()?.to_rgba8(); let t = gl.create_texture().ok()?; gl.bind_texture(glow::TEXTURE_2D, Some(t));
    gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, i.width() as i32, i.height() as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, Slice(Some(&i))); gl.generate_mipmap(glow::TEXTURE_2D);
    for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); } Some(t)
}
fn raw<T>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) } }
/// Sorts the triangles by where they stand, so what is behind the camera can be left out.
fn blocks(s: &mut Shape) -> Vec<Block> {
    let p = |i: u32| Vec3::from(s.v[i as usize].p); const C: f32 = 26.0; let mut l: Vec<((i32, i32, i32), [u32; 3])> = s.i.chunks_exact(3).map(|t| { let m = (p(t[0]) + p(t[1]) + p(t[2])) / 3.0; let big = (p(t[0]) - m).length().max((p(t[1]) - m).length()).max((p(t[2]) - m).length()) > 40.0; (if big { (999, s.v[t[0] as usize].k as i32, 0) } else { ((m.x / C).floor() as i32, (m.y / C).floor() as i32, (m.z / 40.0).floor() as i32) }, [t[0], t[1], t[2]]) }).collect();
    l.sort_by_key(|x| x.0); let mut out: Vec<Block> = vec![]; let mut last = None; let mut idx = Vec::with_capacity(s.i.len());
    for (c, t) in l { if last != Some(c) { last = Some(c); out.push(Block { at: idx.len() as i32, n: 0, lo: Vec3::MAX, hi: Vec3::MIN }); } let b = out.last_mut().unwrap(); b.n += 3; for i in t { b.lo = b.lo.min(p(i)); b.hi = b.hi.max(p(i)); idx.push(i); } }
    s.i = idx; out
}
/// The six sides of what the camera sees.
fn sides(m: &Mat4) -> [Vec4; 6] { let (x, y, z, w) = (m.row(0), m.row(1), m.row(2), m.row(3)); [w + x, w - x, w + y, w - y, w + z, w - z] }
fn seen(s: &[Vec4; 6], lo: Vec3, hi: Vec3) -> bool { s.iter().all(|p| p.x * if p.x > 0.0 { hi.x } else { lo.x } + p.y * if p.y > 0.0 { hi.y } else { lo.y } + p.z * if p.z > 0.0 { hi.z } else { lo.z } + p.w >= 0.0) }
/// For weight and for muscle: which way the surface tips, and how far it moves out.
fn fill(verts: &[u8]) -> Vec<[f32; 8]> {
    verts.chunks_exact(32).map(|v| { let part = v[15] as i8 as i32; if !matches!(part, 0..=3 | 5 | 6 | 8 | 10 | 11 | 21) { return [0.0; 8]; } let f = |k: usize| f32::from_le_bytes(v[k..k + 4].try_into().unwrap()); let p = vec3(f(0), f(4), f(8)); let n = vec3(v[12] as i8 as f32, v[13] as i8 as f32, v[14] as i8 as f32).normalize_or(Vec3::Z);
        let g = bulk(p, part); let t = n.cross(if n.z.abs() < 0.9 { Vec3::Z } else { Vec3::X }).normalize_or(Vec3::X); let b = n.cross(t); const E: f32 = 0.012; let (x, y) = (bulk(p + t * E, part), bulk(p + b * E, part)); let k = |i: usize| (t * (x[i] - g[i]) + b * (y[i] - g[i])) / E; let (h, m) = (k(0), k(1)); [h.x, h.y, h.z, g[0], m.x, m.y, m.z, g[1]] }).collect()
}
fn bulk(p: Vec3, part: i32) -> [f32; 2] {
    let ss = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }; let hump = |x: f32, c: f32, w: f32| { let x = (x - c) / w; (-x * x).exp() }; let ax = p.x.abs(); let body = 1.0 - ss(0.20, 0.30, ax); let mut g = 0.0;
    g += body * (0.050 * hump(p.z, 1.16, 0.17) * (1.0 - 0.65 * ss(-0.02, 0.05, p.y) * ss(1.22, 1.08, p.z)) * (1.0 + 0.75 * ss(0.02, -0.14, p.y)) + 0.016 * hump(p.z, 1.44, 0.16));
    g += (0.020 * hump(p.z, 0.90, 0.20) + 0.012 * hump(p.z, 0.38, 0.16)) * ss(1.30, 1.02, p.z); g += ss(0.20, 0.32, ax) * (1.0 - ss(0.52, 0.66, ax)) * 0.016;
    let mut m = 0.0; let fr = ss(0.035, -0.045, p.y); let bk = 1.0 - fr;
    if p.z > 1.12 { let arm = ss(0.150, 0.21, ax); let t = (ax - 0.18) * 0.838 - (p.z - 1.58) * 0.546; let up = (p.z - 1.58) * 0.838 + (ax - 0.18) * 0.546;
        m += arm * if part == 0 || part == 8 { 0.30 } else { 0.72 } * (0.0215 * hump(t, 0.165, 0.070) * fr + 0.0190 * hump(t, 0.135, 0.080) * bk + 0.0125 * hump(t, 0.03, 0.055) + 0.0130 * hump(t, 0.345, 0.075) * (0.65 + 0.35 * ss(-0.03, 0.03, up)) + 0.0035 * hump(t, 0.45, 0.08) - 0.0045 * hump(t, 0.262, 0.030));
        m += (1.0 - arm) * (if part == 0 { 0.0 } else { 0.0170 } * hump(p.z, 1.455, 0.060) * hump(ax, 0.085, 0.065) * fr + 0.0150 * hump(p.z, 1.36, 0.11) * ss(0.08, 0.16, ax) + 0.0120 * hump(p.z, 1.54, 0.06) * bk - 0.0060 * hump(p.z, 1.16, 0.10)); }
    if p.z < 1.10 && part != 0 { let lx = ax - (0.150 + (0.120 - 0.150) * ss(0.6, 1.05, p.z)); let ot = ss(-0.03, 0.06, lx);
        m += 0.0055 * hump(p.z, 0.820, 0.110) * (0.45 + 0.55 * fr) + 0.0085 * hump(p.z, 0.685, 0.040) * fr * (1.0 - ot) + 0.0070 * hump(p.z, 0.760, 0.055) * fr * ot + 0.0055 * hump(p.z, 0.740, 0.060) * bk + 0.0030 * hump(p.z, 0.830, 0.140) * bk + 0.0105 * hump(p.z, 0.455, 0.085) * ss(-0.02, 0.06, p.y); }
    let k = ss(1.66, 1.58, p.z) * ss(0.10, 0.22, p.z); [g * k, m * k]
}
unsafe fn world_mesh(gl: &glow::Context, s: &Shape) -> Result<Mesh, String> {
    let (vao, vb, ib) = (gl.create_vertex_array()?, gl.create_buffer()?, gl.create_buffer()?); gl.bind_vertex_array(Some(vao)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb)); gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, raw(&s.v), glow::STATIC_DRAW);
    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib)); gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, raw(&s.i), glow::STATIC_DRAW);
    let st = std::mem::size_of::<Vert>() as i32; for (i, n, o) in [(0, 3, 0), (1, 3, 12), (2, 3, 24), (3, 2, 36), (4, 1, 44)] { gl.enable_vertex_attrib_array(i); gl.vertex_attrib_pointer_f32(i, n, glow::FLOAT, false, st, o); } gl.bind_vertex_array(None); Ok(Mesh { vao, n: s.i.len() as i32 })
}
impl Gfx {
    pub fn new(gl: &glow::Context, rig: std::sync::Arc<Rig>) -> Result<Gfx, String> { unsafe {
        crate::mobile::step_done(gl, "start"); 
        let mut lods = vec![];
        let mut men_mesh = |verts: &[u8], index: &[u8], n: usize| -> Result<Mesh, String> {
            let (vao, vb, ib) = (gl.create_vertex_array()?, gl.create_buffer()?, gl.create_buffer()?); gl.bind_vertex_array(Some(vao)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb)); gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, verts, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib)); gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, index, glow::STATIC_DRAW);
            for i in 0..6 { gl.enable_vertex_attrib_array(i); } gl.vertex_attrib_pointer_f32(5, 4, glow::UNSIGNED_BYTE, true, 32, 28); gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, 32, 0); gl.vertex_attrib_pointer_f32(1, 4, glow::BYTE, true, 32, 12); gl.vertex_attrib_pointer_f32(2, 2, glow::UNSIGNED_SHORT, true, 32, 16); gl.vertex_attrib_pointer_i32(3, 4, glow::UNSIGNED_BYTE, 32, 20); gl.vertex_attrib_pointer_f32(4, 4, glow::UNSIGNED_BYTE, true, 32, 24);
            // How weight and muscle fill each point out, worked out here once instead of three times over for every point of every man in every picture.
            let fill = fill(verts); let mb = gl.create_buffer()?; gl.bind_buffer(glow::ARRAY_BUFFER, Some(mb)); gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, raw(&fill), glow::STATIC_DRAW); for i in 6..8 { gl.enable_vertex_attrib_array(i); gl.vertex_attrib_pointer_f32(i, 4, glow::FLOAT, false, 32, (i as i32 - 6) * 16); }
            gl.bind_vertex_array(None); Ok(Mesh { vao, n: n as i32 }) };
        for l in &rig.lods { lods.push(men_mesh(&l.verts, raw(&l.index), l.index.len())?); }
        let h = crate::helm::make(&rig); let helms = (men_mesh(&h.verts, raw(&h.index), h.index.len())?, h.shells, h.masks, h.chain); let h = crate::hair::make(&rig); let hair = (men_mesh(&h.verts, raw(&h.index), h.index.len())?, h.at);
        crate::mobile::step_done(gl, "bodies"); 
        // The ball: a pointed egg.
        let mut b = Shape::default(); let (nu, nv) = (20, 14); let q = |u: usize, v: usize| { let t = u as f32 / nu as f32 * std::f32::consts::TAU; let z = -(v as f32 / nv as f32 * std::f32::consts::PI).cos(); let r = 0.086 * (1.0 - z.abs().powf(1.75)).max(0.0).powf(0.82); vec3(t.cos() * r, t.sin() * r, z * 0.142) };
        for u in 0..nu { for v in 0..nv { b.quad([q(u, v), q(u + 1, v), q(u + 1, v + 1), q(u, v + 1)], [1.0; 3], [[0.0; 2]; 4], 0.0); } }
        let tex = |w: i32, h: i32, i: u32, f: u32, t: u32, k: u32| -> Result<glow::Texture, String> { let x = gl.create_texture()?; gl.bind_texture(glow::TEXTURE_2D, Some(x)); gl.tex_image_2d(glow::TEXTURE_2D, 0, i as i32, w, h, 0, f, t, Slice(None)); for (a, v) in [(glow::TEXTURE_MIN_FILTER, k), (glow::TEXTURE_MAG_FILTER, k), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, a, v as i32); } Ok(x) };
        let bones = tex(NB as i32 * 3, MOST, glow::RGBA32F, glow::RGBA, glow::FLOAT, glow::NEAREST)?;
        let st = tex(SH, SH, glow::DEPTH_COMPONENT24, glow::DEPTH_COMPONENT, glow::UNSIGNED_INT, glow::LINEAR)?; gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE as i32); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32);
        let was = crate::gfx::screen(gl);
        let sf = gl.create_framebuffer()?; gl.bind_framebuffer(glow::FRAMEBUFFER, Some(sf)); gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(st), 0); gl.draw_buffers(&[glow::NONE]); gl.read_buffer(glow::NONE); gl.bind_framebuffer(glow::FRAMEBUFFER, was);
        let grain = tex(256, 256, glow::R8, glow::RED, glow::UNSIGNED_BYTE, glow::LINEAR)?; { let mut x = 0x2545_f491u32; let l: Vec<u8> = (0..65536).map(|_| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; (x >> 11) as u8 }).collect(); gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1); gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 256, 256, glow::RED, glow::UNSIGNED_BYTE, Slice(Some(&l))); gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4); for a in [glow::TEXTURE_WRAP_S, glow::TEXTURE_WRAP_T] { gl.tex_parameter_i32(glow::TEXTURE_2D, a, glow::REPEAT as i32); } }
        let g = Gfx { men: prog(gl, MAN_V, if std::env::var("FG_PLAIN").is_ok() { MAN_PLAIN } else { MAN_F })?, sun: prog(gl, MAN_V, SUN_F)?, world: prog(gl, WORLD_V, WORLD_F)?, sky: prog(gl, FULL_V, SKY_F)?, ball: prog(gl, BALL_V, BALL_F)?, blit: prog(gl, FULL_V, BLIT_F)?, ring: prog(gl, RING_V, RING_F)?, dark: prog(gl, DARK_V, DARK_F)?, grain, lods, helms, hair, at: Default::default(), bones, atlas: image(gl, include_bytes!("../assets/atlas.png")).ok_or("atlas")?, head: image(gl, include_bytes!("../assets/head.jpg")).ok_or("head")?, cloth: [image(gl, include_bytes!("../assets/letters.png")).ok_or("letters")?, image(gl, include_bytes!("../assets/creases.jpg")).ok_or("creases")?], turn: 0, logos: vec![None; all().len() * 3], place: None, other: None, balls: world_mesh(gl, &b)?, empty: gl.create_vertex_array()?, shadow: (sf, st), target: None, spare: None, rig };
        gl.bind_vertex_array(None); Ok(g)
    } }
    unsafe fn size(&mut self, gl: &glow::Context, w: i32, h: i32, most: i32) -> Result<(), String> {
        if self.target.as_ref().is_some_and(|t| t.w == w && t.h == h && t.n == most) { return Ok(()); }
        if let Some(t) = self.target.take() { gl.delete_framebuffer(t.fb); gl.delete_framebuffer(t.out); gl.delete_renderbuffer(t.col); gl.delete_renderbuffer(t.dep); gl.delete_texture(t.tex); gl.delete_texture(t.deep); gl.delete_framebuffer(t.tiny.0); gl.delete_texture(t.tiny.1); }
        let n = gl.get_parameter_i32(glow::MAX_SAMPLES).min(most);
        let (fb, out, col, dep, tex) = (gl.create_framebuffer()?, gl.create_framebuffer()?, gl.create_renderbuffer()?, gl.create_renderbuffer()?, gl.create_texture()?);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        for (r, f, a) in [(col, glow::RGBA8, glow::COLOR_ATTACHMENT0), (dep, glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT)] { gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r)); gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, n, f, w, h); gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, a, glow::RENDERBUFFER, Some(r)); }
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(out)); gl.bind_texture(glow::TEXTURE_2D, Some(tex)); gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, Slice(None));
        for (a, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, a, v as i32); }
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0); gl.generate_mipmap(glow::TEXTURE_2D);
        let deep = gl.create_texture()?; gl.bind_texture(glow::TEXTURE_2D, Some(deep)); gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::DEPTH_COMPONENT24 as i32, w, h, 0, glow::DEPTH_COMPONENT, glow::UNSIGNED_INT, Slice(None)); for (a, v) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, a, v as i32); } gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(deep), 0);
        // A small copy for the glow round bright lights.
        let (tf, tt) = (gl.create_framebuffer()?, gl.create_texture()?); gl.bind_framebuffer(glow::FRAMEBUFFER, Some(tf)); gl.bind_texture(glow::TEXTURE_2D, Some(tt)); gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, (w / 4).max(1), (h / 4).max(1), 0, glow::RGBA, glow::UNSIGNED_BYTE, Slice(None));
        for (a, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, a, v as i32); } gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tt), 0);
        self.target = Some(Target { n: most, tiny: (tf, tt), w, h, fb, col, dep, out, tex, deep }); Ok(())
    }
    /// A clip is finished: gives back the room it was drawn in.
    pub unsafe fn cleared(&mut self, gl: &glow::Context) { if let Some((_, o, _)) = self.other.take() { gl.delete_vertex_array(o.vao); } if let Some(t) = self.spare.take() { gl.delete_framebuffer(t.fb); gl.delete_framebuffer(t.out); gl.delete_renderbuffer(t.col); gl.delete_renderbuffer(t.dep); gl.delete_texture(t.tex); gl.delete_texture(t.deep); gl.delete_framebuffer(t.tiny.0); gl.delete_texture(t.tiny.1); } }
    /// Draws only the parts he is wearing.
    /// His hair, as finely as he is drawn.
    unsafe fn locks(&self, gl: &glow::Context, m: &Man, lod: usize) { if m.dress.hair < 0 { return; } let (at, n) = self.hair.1[m.dress.hair as usize][!m.dress.open as usize][lod.min(2)]; if n > 0 { gl.bind_vertex_array(Some(self.hair.0.vao)); gl.draw_elements(glow::TRIANGLES, n, glow::UNSIGNED_INT, at * 4); } }
    unsafe fn runs(&self, gl: &glow::Context, lod: usize, hide: i32) { /* Far off, and for shadows, all of him goes in one piece: what he isn't wearing folds away by itself. */ if lod >= 2 { gl.draw_elements(glow::TRIANGLES, self.rig.lods[lod].index.len() as i32, glow::UNSIGNED_SHORT, 0); return; } let mut a: Option<(i32, i32)> = None; for &(p, at, n) in &self.rig.lods[lod].runs { let on = p < 40 && hide >> p & 1 == 0; if !on { continue; } a = match a { Some((x, m)) if x + m == at => Some((x, m + n)), Some((x, m)) => { gl.draw_elements(glow::TRIANGLES, m, glow::UNSIGNED_SHORT, x * 2); Some((at, n)) } None => Some((at, n)) }; } if let Some((x, m)) = a { gl.draw_elements(glow::TRIANGLES, m, glow::UNSIGNED_SHORT, x * 2); } }
    /// Paints into the part of the screen given in pixels: left, bottom, width, height.
    pub fn paint(&mut self, gl: &glow::Context, s: &Shot, at: [i32; 4], fbo: Option<glow::Framebuffer>) { let bench = std::env::var("FG_BENCH").is_ok(); if bench { unsafe { gl.finish(); } } let t0 = web_time::Instant::now(); let apart = s.film && self.place.as_ref().is_some_and(|p| p.0 != s.home * 2 + s.open as usize); /* A clip has its own room to be drawn in, so neither has to be made again for the other. */ if s.film { std::mem::swap(&mut self.target, &mut self.spare); } if apart { std::mem::swap(&mut self.place, &mut self.other); } if let Err(e) = unsafe { self.draw(gl, s, at, fbo) } { eprintln!("Drawing failed: {e}"); } if s.film { std::mem::swap(&mut self.target, &mut self.spare); } if apart { std::mem::swap(&mut self.place, &mut self.other); } if bench { unsafe { gl.finish(); } eprintln!("drawn in {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0); } }
    unsafe fn draw(&mut self, gl: &glow::Context, s: &Shot, at: [i32; 4], fbo: Option<glow::Framebuffer>) -> Result<(), String> {
        static PART: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); let k = s.scale * *PART.get_or_init(|| std::env::var("FG_SMALL").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0) * std::env::var("FG_PART").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0));
        let k = if s.film { s.scale } else { k * (ROWS[s.fine] / (at[3] as f32).max(1.0)).min(1.0) }; let (w, h) = (((at[2] as f32 * k) as i32).max(16), ((at[3] as f32 * k) as i32).max(16));
        if self.turn != teams::turn() { self.turn = teams::turn(); for l in &mut self.logos { if let Some(l) = l.take() { gl.delete_texture(l); } } self.logos = vec![None; all().len() * 3]; for x in [self.place.take(), self.other.take()] { if let Some((_, o, _)) = x { gl.delete_vertex_array(o.vao); } } }
        let nt = self.logos.len() / 3; for i in s.men.iter().map(|m| m.dress.logo).map(|i| i + nt).chain([s.home + nt * 2]) { if self.logos[i].is_none() { self.logos[i] = image(gl, teams::logo(i % nt, i / nt)); } }
        if self.place.as_ref().is_none_or(|p| p.0 != s.home * 2 + s.open as usize) { let mut sh = if s.open { stadium::open() } else { stadium::build(&all()[s.home]) }; let bl = blocks(&mut sh); let m = world_mesh(gl, &sh)?; if let Some((_, o, _)) = self.place.take() { gl.delete_vertex_array(o.vao); } self.place = Some((s.home * 2 + s.open as usize, m, bl)); }
        crate::mobile::step_done(gl, "stadium built"); self.size(gl, w, h, if s.fine == 0 { 0 } else if s.fine == 2 { 4 } else { 2 })?;
        let t = &all()[s.home]; let closed = matches!(t.roof, teams::Roof::Dome);
        let night = if !s.open && (s.night || closed) { 1.0 } else { 0.0 };
        let sun = if night > 0.5 { vec3(0.52, -0.80, 0.60) } else { vec3(0.55, -0.45, 0.62) }.normalize();
        let (sc, up, down) = if night > 0.5 { (vec3(1.78, 1.74, 1.66), vec3(0.50, 0.53, 0.60), vec3(0.20, 0.24, 0.17)) } else { (vec3(2.15, 1.98, 1.66), vec3(0.50, 0.58, 0.72), vec3(0.24, 0.29, 0.18)) };
        let rim = { let d = (s.at - s.eye).normalize_or(Vec3::Y); if s.stage { vec3(d.x - 0.75 * d.y, d.y + 0.75 * d.x, 0.55).normalize() } else { vec3(-0.45, 0.6, 0.62).normalize() } }; let rimc = if night > 0.5 { vec3(1.25, 1.32, 1.5) } else { vec3(0.35, 0.42, 0.55) };
        let mid = s.at; let far = if s.stage { 3.2 } else { 24.0 }; let mid = if s.stage { mid } else { let d = (s.at - s.eye).normalize_or(Vec3::Y); let f = vec3(d.x, d.y, 0.0).normalize_or(Vec3::Y); vec3(s.at.x, s.at.y, 0.0) + f * 6.0 };
        let shade = Mat4::orthographic_rh_gl(-far, far, -far, far, -60.0, 60.0) * Mat4::look_at_rh(mid + sun, mid, Vec3::Y);
        let near = if s.stage { 0.25 } else { 0.35 }; let vp = Mat4::perspective_rh_gl(s.fov.to_radians(), w as f32 / h as f32, near, 520.0) * Mat4::look_at_rh(s.eye, s.at, Vec3::Z);
        // Who can be seen, and how finely he has to be drawn: by how tall he stands in the picture.
        let cut = sides(&vp); let shut = sides(&shade); let hip = self.rig.id.pelvis; let near_to = |m: &Man, r: f32, s: &[Vec4; 6]| { let p = m.pose.at[hip]; seen(s, p - Vec3::splat(r), p + Vec3::splat(r)) };
        let tall = |m: &Man| h as f32 * 2.0 / (2.0 * (m.pose.at[hip] - s.eye).length().max(0.5) * (s.fov.to_radians() * 0.5).tan());
        let grade = |m: &Man| { let t = tall(m) * [0.6, 0.9, 1.25][s.fine]; if t > if SMALL && (!s.film || s.fine < 2) { 900.0 } else { 560.0 } && s.fine > 0 { 0 } else if t > 135.0 { 1 } else if t > 62.0 { 2 } else { 3 } };
        let mut show: Vec<Option<usize>> = s.men.iter().take(MOST as usize).map(|m| near_to(m, 1.5, &cut).then(|| grade(m))).collect();
        // On High the nearest are drawn from the finest model, so no edge of his uniform looks cut out: everyone close by, or on a phone the six closest.
        if s.fine == 2 && !s.stage { let mut l: Vec<(f32, usize)> = s.men.iter().take(MOST as usize).enumerate().filter(|(k, m)| show[*k] == Some(1) && tall(m) > if SMALL && !s.film { 300.0 } else { 150.0 }).map(|(k, m)| (tall(m), k)).collect(); l.sort_by(|a, b| b.0.total_cmp(&a.0)); for (_, k) in l.into_iter().take(if SMALL && (!s.film || s.fine < 2) { 6 } else { 22 }) { show[k] = Some(0); } }
        // Where every bone has gone.
        let mut b = vec![[0.0f32; 4]; NB * 3 * s.men.len().min(MOST as usize)];
        for (k, m) in s.men.iter().take(MOST as usize).enumerate() { let cups = self.rig.cups(&m.pose); for i in 0..NB { let (q, at, rest) = match cups.iter().find(|c| c.0 == i) { Some(c) => (c.1, c.2, c.3), None => (m.pose.rot[i], m.pose.at[i], self.rig.bones[i].at) }; let r = glam::Mat3::from_quat(q) * m.tall; let x = at - r * rest; for j in 0..3 { b[(k * NB + i) * 3 + j] = [r.x_axis[j], r.y_axis[j], r.z_axis[j], x[j]]; } } }
        gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, Some(self.bones)); gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        if !b.is_empty() { gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, NB as i32 * 3, s.men.len().min(MOST as usize) as i32, glow::RGBA, glow::FLOAT, Slice(Some(raw(&b)))); }
        let u = |p: Prog, n: &'static str| self.at.borrow_mut().entry((p, n.as_ptr() as usize, n.len())).or_insert_with(|| gl.get_uniform_location(p, n)).clone(); let mat = |p: Prog, n: &'static str, m: &Mat4| gl.uniform_matrix_4_f32_slice(u(p, n).as_ref(), false, &m.to_cols_array()); let f3 = |p: Prog, n: &'static str, v: Vec3| gl.uniform_3_f32(u(p, n).as_ref(), v.x, v.y, v.z); let f1 = |p: Prog, n: &'static str, v: f32| gl.uniform_1_f32(u(p, n).as_ref(), v); let i1 = |p: Prog, n: &'static str, v: i32| gl.uniform_1_i32(u(p, n).as_ref(), v);
        gl.disable(glow::SCISSOR_TEST); gl.disable(glow::BLEND); gl.disable(glow::CULL_FACE); gl.disable(glow::STENCIL_TEST); gl.color_mask(true, true, true, true); gl.enable(glow::DEPTH_TEST); gl.depth_func(glow::LEQUAL); gl.depth_mask(true); if !gl.version().is_embedded { gl.disable(glow::FRAMEBUFFER_SRGB); }
        crate::mobile::step_done(gl, "ready to draw"); 
        // Shadows
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shadow.0)); gl.viewport(0, 0, SH, SH); gl.clear_depth_f32(1.0); gl.clear(glow::DEPTH_BUFFER_BIT); gl.use_program(Some(self.sun)); mat(self.sun, "uVP", &shade); i1(self.sun, "uBones", 0);
        for (k, m) in s.men.iter().take(MOST as usize).enumerate().filter(|(_, m)| near_to(m, 1.3, &shut)) { i1(self.sun, "uWho", k as i32); i1(self.sun, "uHide", m.dress.hide | 1 << 19); f1(self.sun, "uHeft", m.heft); f1(self.sun, "uBuff", m.dress.buff); let l = if s.stage { if SMALL { 2 } else { 1 } } else { (grade(m) + 1).clamp(2, 3) }; gl.bind_vertex_array(Some(self.lods[l].vao)); self.runs(gl, l, m.dress.hide | 1 << 19); self.locks(gl, m, l); }
        gl.use_program(Some(self.sun));
        let g = self.target.as_ref().unwrap(); gl.bind_framebuffer(glow::FRAMEBUFFER, Some(g.fb)); gl.viewport(0, 0, w, h); gl.clear_color(0.0, 0.0, 0.03, 1.0); gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        gl.active_texture(glow::TEXTURE4); gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow.1)); gl.active_texture(glow::TEXTURE1); gl.bind_texture(glow::TEXTURE_2D, Some(self.atlas)); gl.active_texture(glow::TEXTURE2); gl.bind_texture(glow::TEXTURE_2D, Some(self.head)); for (k, t) in self.cloth.iter().enumerate() { gl.active_texture(glow::TEXTURE6 + k as u32); gl.bind_texture(glow::TEXTURE_2D, Some(*t)); }
        let light = |p: Prog| { gl.use_program(Some(p)); mat(p, "uVP", &vp); mat(p, "uShade", &shade); f3(p, "uEye", s.eye); f3(p, "uSun", sun); f3(p, "uSunC", sc); f3(p, "uUp", up); f3(p, "uDown", down); f1(p, "uTime", s.time); f1(p, "uShadeOn", 1.0); i1(p, "uMap", 4); i1(p, "uAtlas", 1); i1(p, "uHead", 2); i1(p, "uLogo", 3); i1(p, "uLetters", 6); i1(p, "uCrease", 7); i1(p, "uBones", 0); f1(p, "uNight", night); f3(p, "uRim", rim); f3(p, "uRimC", if p == self.world { Vec3::ZERO } else { rimc }); f1(p, "uSoft", if s.stage { 7.0 } else { 1.6 }); i1(p, "uTaps", if plain() { 1 } else if s.stage { 10 } else { [3, 4, 8][s.fine] }); };
        crate::mobile::step_done(gl, "shadows"); 
        // Players
        light(self.men); f1(self.men, "uFine", 1.0);
        let one = |k: usize, m: &Man, lod: usize, hide: i32| { let p = self.men; i1(p, "uWho", k as i32); i1(p, "uHide", hide); i1(p, "uShell", 0); i1(p, "uUnder", (m.dress.helm[0] > 0 && lod < 3) as i32); i1(p, "uOpen", m.dress.open as i32); f1(p, "uHeft", m.heft); f1(p, "uBuff", m.dress.buff); i1(p, "uBrace", m.dress.brace); f1(p, "uBuffF", m.dress.buff); gl.uniform_4_f32_slice(u(p, "uCol").as_ref(), m.dress.col.as_flattened()); i1(p, "uNum", m.dress.num as i32); gl.uniform_1_i32_slice(u(p, "uName").as_ref(), &m.dress.name); i1(p, "uLen", m.dress.name.iter().rposition(|c| *c != 39).map_or(0, |x| x as i32 + 1)); f1(p, "uFlip", if m.dress.flip { 1.0 } else { 0.0 }); gl.active_texture(glow::TEXTURE3); gl.bind_texture(glow::TEXTURE_2D, self.logos[m.dress.logo + nt]); gl.bind_vertex_array(Some(self.lods[lod].vao)); self.runs(gl, lod, hide); if hide & 1 == 0 { self.locks(gl, m, lod); } if hide & 1 == 0 && lod < 3 && m.dress.col[34][3] > 4.5 { gl.bind_vertex_array(Some(self.helms.0.vao)); i1(p, "uHide", 0); let (at, n) = self.helms.3[(lod > 0) as usize]; gl.draw_elements(glow::TRIANGLES, n, glow::UNSIGNED_INT, at * 4); i1(p, "uHide", hide); } if lod < 3 && hide >> 15 & 1 == 0 && m.dress.helm != [0; 2] { let h = &self.helms; gl.bind_vertex_array(Some(h.0.vao)); i1(p, "uHide", 0); i1(p, "uUnder", 0); i1(p, "uShell", m.dress.helm[0] as i32); let f = (lod > 0) as usize; for (at, n) in [h.1[m.dress.helm[0]][f], h.2[m.dress.helm[1]][f]] { if n > 0 { gl.draw_elements(glow::TRIANGLES, n, glow::UNSIGNED_INT, at * 4); } } } };
        for (k, m) in s.men.iter().take(MOST as usize).enumerate() { let Some(l) = show[k] else { continue }; f1(self.men, "uBump", if tall(m) > if s.fine == 2 { 100.0 } else { 150.0 } && s.fine > 0 { if s.stage && !SMALL { 2.0 } else { 1.0 } } else { 0.0 }); one(k, m, l, m.dress.hide | 1 << 19); }
        crate::mobile::step_done(gl, "players"); 
        // Balls
        if !s.balls.is_empty() { light(self.ball); gl.bind_vertex_array(Some(self.balls.vao)); for (p, q) in &s.balls { mat(self.ball, "uM", &Mat4::from_rotation_translation(*q, *p)); gl.draw_elements(glow::TRIANGLES, self.balls.n, glow::UNSIGNED_INT, 0); } }
        crate::mobile::step_done(gl, "balls"); 
        // Stadium
        let mut feet: Vec<[f32; 4]> = vec![];
        { let p = self.world; light(p); gl.active_texture(glow::TEXTURE5); gl.bind_texture(glow::TEXTURE_2D, Some(self.grain)); i1(p, "uGrain", 5); let c = [t.home.jersey, t.second(), t.home.num, t.main()]; gl.uniform_3_f32_slice(u(p, "uTeam").as_ref(), c.as_flattened()); let l = s.lines.unwrap_or_default(); gl.uniform_2_f32(u(p, "uLines").as_ref(), l.0, l.1); f1(p, "uLinesOn", if s.lines.is_some() { 1.0 } else { 0.0 }); f1(p, "uCheer", s.cheer); { let f = crate::places::plan(&t.site); gl.uniform_4_i32(u(p, "uField").as_ref(), f.mow, f.end, f.logo, f.border); } let mut ft = vec![]; for m in s.men.iter().filter(|m| m.lod < 2) { for i in [self.rig.id.foot[0], self.rig.id.foot[1], self.rig.id.pelvis] { let x = m.pose.at[i]; let body = i == self.rig.id.pelvis; let toe = if body { x } else { (x + m.pose.at[if i == self.rig.id.foot[0] { self.rig.id.toes[0] } else { self.rig.id.toes[1] }]) * 0.5 }; ft.push([toe.x, toe.y, if body { (x.z - 0.95).max(0.0) } else { (x.z - 0.11).max(0.0) }, if body { 0.42 } else { 0.72 }]); } } feet = ft;
          let mut e = [39i32; 24]; let nm: Vec<char> = t.name.chars().collect(); for (i, c) in nm.iter().take(24).enumerate() { e[i] = crate::look::letter(*c); } gl.uniform_1_i32_slice(u(p, "uEnd").as_ref(), &e); i1(p, "uEndLen", nm.len().min(24) as i32); gl.uniform_1_i32_slice(u(p, "uScore").as_ref(), &[s.score[0], s.score[1], 0, 0, 0, 0]);
          let mut tag = [39i32; 6]; for k in 0..2 { let a = &all()[s.score[2 + k].clamp(0, all().len() as i32 - 1) as usize].ab; for (i, c) in a.chars().take(3).enumerate() { tag[k * 3 + i] = crate::look::letter(c); } } gl.uniform_1_i32_slice(u(p, "uTag").as_ref(), &tag);
          gl.active_texture(glow::TEXTURE3); gl.bind_texture(glow::TEXTURE_2D, self.logos[s.home + nt * 2]); let (_, m, bl) = self.place.as_ref().unwrap(); gl.bind_vertex_array(Some(m.vao));
          // Near first, so what stands behind is never lit.
          let mut see: Vec<(f32, i32, i32)> = bl.iter().filter(|b| seen(&cut, b.lo, b.hi)).map(|b| ((s.eye.clamp(b.lo, b.hi) - s.eye).length(), b.at, b.n)).collect(); see.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut run: Option<(i32, i32)> = None;
          for (_, a, n) in see { run = match run { Some((x, m)) if x + m == a => Some((x, m + n)), Some((x, m)) => { gl.draw_elements(glow::TRIANGLES, m, glow::UNSIGNED_INT, x * 4); Some((a, n)) } None => Some((a, n)) }; } if let Some((x, m)) = run { gl.draw_elements(glow::TRIANGLES, m, glow::UNSIGNED_INT, x * 4); } }
        // The dark under every foot and every man lying down. Each is a small patch of its own, so no blade of grass has to ask after all of them.
        if !feet.is_empty() { feet.sort_by(|a, b| b[3].total_cmp(&a[3])); feet.truncate(64); let p = self.dark; gl.use_program(Some(p)); mat(p, "uVP", &vp); gl.uniform_4_f32_slice(u(p, "uFeet").as_ref(), feet.as_flattened()); gl.bind_vertex_array(Some(self.empty)); gl.enable(glow::BLEND); gl.blend_func(glow::ZERO, glow::SRC_COLOR); gl.depth_mask(false); gl.draw_arrays(glow::TRIANGLES, 0, feet.len() as i32 * 6); gl.depth_mask(true); gl.disable(glow::BLEND); }
        { let p = self.sky; gl.use_program(Some(p)); mat(p, "uInv", &vp.inverse()); f1(p, "uNight", night); f1(p, "uTime", s.time); f3(p, "uSun", sun); gl.bind_vertex_array(Some(self.empty)); gl.draw_arrays(glow::TRIANGLES, 0, 3); }
        crate::mobile::step_done(gl, "stadium and sky"); 
        // See-through things
        gl.enable(glow::BLEND); gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA); gl.depth_mask(false);
        gl.use_program(Some(self.ring)); mat(self.ring, "uVP", &vp); gl.bind_vertex_array(Some(self.empty));
        for (p, r, c) in s.rings.iter().copied().chain(s.men.iter().filter_map(|m| m.mark.map(|c| { let p = (m.pose.at[self.rig.id.foot[0]] + m.pose.at[self.rig.id.foot[1]]) * 0.5; (vec3(p.x, p.y, 0.0), 0.75, c) }))) { gl.uniform_4_f32(u(self.ring, "uAt").as_ref(), p.x, p.y, p.z, r); gl.uniform_4_f32(u(self.ring, "uC").as_ref(), c[0], c[1], c[2], c[3]); gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4); }
        light(self.men); f1(self.men, "uFine", 1.0);
        for (k, m) in s.men.iter().take(MOST as usize).enumerate() { if let (0, Some(l @ 0..=2)) = (m.dress.hide >> 19 & 1, show[k]) { one(k, m, l, !(1 << 19) & 0xffffff); } }
        gl.depth_mask(true); gl.disable(glow::BLEND);
        crate::mobile::step_done(gl, "see-through"); 
        // Out to the screen
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(g.fb)); gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(g.out)); if gl.version().is_embedded { gl.invalidate_framebuffer(glow::DRAW_FRAMEBUFFER, &[glow::COLOR_ATTACHMENT0, glow::DEPTH_ATTACHMENT]); } gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST); let soft = s.blur > 0.0; if soft { gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::DEPTH_BUFFER_BIT, glow::NEAREST); }
        // A phone would otherwise carry all of this out to memory and back for nothing.
        if gl.version().is_embedded { gl.invalidate_framebuffer(glow::READ_FRAMEBUFFER, &[glow::COLOR_ATTACHMENT0, glow::DEPTH_ATTACHMENT]); }
        if !soft { gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(g.out)); gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(g.tiny.0)); gl.blit_framebuffer(0, 0, w, h, 0, 0, (w / 4).max(1), (h / 4).max(1), glow::COLOR_BUFFER_BIT, glow::LINEAR); }
        gl.bind_framebuffer(glow::FRAMEBUFFER, fbo); gl.viewport(at[0], at[1], at[2], at[3]); gl.disable(glow::DEPTH_TEST); gl.use_program(Some(self.blit)); gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, Some(g.tex)); if soft { gl.generate_mipmap(glow::TEXTURE_2D); } i1(self.blit, "uT", 0); gl.active_texture(glow::TEXTURE2); gl.bind_texture(glow::TEXTURE_2D, Some(if soft { g.tex } else { g.tiny.1 })); if !soft { gl.generate_mipmap(glow::TEXTURE_2D); } i1(self.blit, "uB", 2); i1(self.blit, "uDots", if plain() { 4 } else if SMALL { 12 } else { [12, 22, 36][s.fine] }); f1(self.blit, "uBk", if soft { 3.0 } else { 1.0 }); gl.active_texture(glow::TEXTURE1); gl.bind_texture(glow::TEXTURE_2D, Some(g.deep)); i1(self.blit, "uD", 1); gl.uniform_4_f32(u(self.blit, "uLens").as_ref(), s.eye.distance(s.at), s.blur, near, 520.0); f1(self.blit, "uSharp", if h < at[3] * 98 / 100 { 0.9 } else { 0.0 }); gl.uniform_2_f32(u(self.blit, "uPx").as_ref(), 1.0 / w as f32, 1.0 / h as f32); gl.bind_vertex_array(Some(self.empty)); gl.draw_arrays(glow::TRIANGLES, 0, 3); gl.bind_vertex_array(None);
        for i in 0..6 { gl.active_texture(glow::TEXTURE0 + i); gl.bind_texture(glow::TEXTURE_2D, None); } gl.active_texture(glow::TEXTURE0); crate::mobile::step_done(gl, "out"); 
        Ok(())
    }
}
/// What is being drawn on now. A page only ever has the one screen, and can't be asked.
pub unsafe fn screen(gl: &glow::Context) -> Option<glow::Framebuffer> { if cfg!(target_arch = "wasm32") { None } else { gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING) } }
