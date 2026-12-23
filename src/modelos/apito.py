"""Gera o ícone do apito de árbitro em 3D com OpenGL. Geometria em milímetros."""
from pathlib import Path
import sys
base = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(base / 'local/modelos/gl'))
import moderngl as gl

vert = """#version 330
void main() {
    vec2 corner=vec2((gl_VertexID << 1) & 2,gl_VertexID & 2);
    gl_Position=vec4(2.*corner-1.,0.,1.);
}"""
frag = """#version 330
out vec4 target;
uniform vec4 camera;
uniform vec2 offset;

float box(vec3 p, vec3 size, float r) {
    vec3 q=abs(p)-size+r;
    return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.)-r;
}
float drum(vec3 p,float r,float h,float bevel) {
    vec2 d=vec2(length(p.xy)-r,abs(p.z)-h)+bevel;
    return min(max(d.x,d.y),0.)+length(max(d,0.))-bevel;
}
float torus(vec3 p,float r,float t){
    return length(vec2(length(p.xy)-r,p.z))-t;
}
float smoothMin(float a,float b,float r) {
    float u=clamp(.5+.5*(a-b)/r,0.,1.);
    return mix(a,b,u)-r*u*(1.-u);
}
vec2 scene(vec3 p) {
    vec3 q=p-vec3(10.,7.71,0.);
    q.y+=.058*(p.x-11.);
    float chamber=drum(p,11.,8.55,.53);
    float mouth=box(q,vec3(12.75,3.22-.034*q.x,8.25-.043*max(q.x,0.)),.74);
    float outside=mix(smoothMin(chamber,mouth,.55),min(chamber,mouth),smoothstep(7.2,8.4,abs(p.z)));
    float bore=box(q-vec3(1.6,.07,0.),vec3(14.1,1.55,6.23),.39);
    float hollow=drum(p,9.98,7.09,.35);
    // The sounding port cuts into the chamber with a ramp on the lip.
    vec3 win=p-vec3(1.9,10.,0.);
    win.x-=.24*win.y;
    float opening=box(win,vec3(3.88,4.35,5.45),.2);
    float cut=min(hollow,min(bore,opening));
    float shape=-smoothMin(-outside,cut,.135);
    float id=-cut>outside ? 2. : 0.;
    vec3 z=vec3(p.xy,abs(p.z)-8.49);
    float rim=torus(z,10.42,.58);
    if (rim<shape) {shape=rim;id=1.;}
    float plate=drum(z,9.68,.86-.005*dot(p.xy,p.xy),.24);
    if(plate<shape) {shape=plate;id=3.;}
    float lip=box(q-vec3(11.95,0.,0.),vec3(.79,3.03,8.02),.66);
    lip=max(lip,-bore);
    if(lip<shape) {shape=lip;id=1.;}
    // Rear lug, punched eye and freely angled steel ring.
    vec3 hook=p-vec3(-11.75,1.12,0.);
    float lug=max(box(hook,vec3(2.8,2.5,1.36),1.21),-drum(hook+vec3(.82,0,0),1.28,2.5,.2));
    vec3 key=p-vec3(-16.65,1.1,0.);
    key.yz=mat2(.866,.5,-.5,.866)*key.yz;
    key.z+=.42*key.x;
    float ring=torus(key,4.52,.91)*.77;
    if(min(lug,ring)<shape) {shape=min(lug,ring);id=1.;}
    return vec2(shape,id);
}

vec3 normal(vec3 p) {
    vec2 e=vec2(.025,0.);
    return normalize(vec3(scene(p+e.xyy).x-scene(p-e.xyy).x,scene(p+e.yxy).x-scene(p-e.yxy).x,scene(p+e.yyx).x-scene(p-e.yyx).x));
}
float lobe(vec3 d,vec3 dir,float power){
    return pow(max(dot(d,normalize(dir)),0.),power);
}
vec3 studio(vec3 d,float f) {
    float y=d.y+d.x*.31;
    vec3 col=mix(vec3(.4,.49,.62),vec3(.81,.88,.95),smoothstep(-.9,.16,y));
    col=mix(col,vec3(.09,.15,.23),smoothstep(-.13-f,-.08+f,y));
    col=mix(col,vec3(.83,.87,.96),smoothstep(-.02-f,.12+f,y));
    col=mix(col,vec3(.50,.63,.76),smoothstep(.38,.82,y));
    col+=vec3(.92,.81,.65)*lobe(d,vec3(-.42,.62,.6),6.);
    col+=vec3(.49,.65,.84)*lobe(d,vec3(-.75,.32,-.49),7.);
    col+=vec3(.7,.45,.28)*lobe(d,vec3(.85,-.36,.41),11.);
    col-=vec3(.21,.23,.26)*lobe(d,vec3(.15,.7,-.44),7.);
    float strip=abs(d.x+.34*d.y+.1);
    col+=vec3(.59,.58,.53)*(1.-smoothstep(.06,.09+f,strip))*smoothstep(.1,.61,d.z);
    return clamp(col,0.,1.);
}
vec4 trace(vec2 uv) {
    float a=camera.x,e=camera.y,t=camera.z;
    vec3 front=vec3(sin(a)*cos(e),sin(e),cos(a)*cos(e));
    vec3 side=vec3(cos(a),0.,-sin(a));
    vec3 up=cross(front,side);
    vec3 right=side*cos(t)-up*sin(t);
    vec3 vertical=up*cos(t)+side*sin(t);
    vec3 at=vec3(2.4,2.7,0.);
    vec3 ro=at+front*148.;
    vec2 v=uv*camera.w+offset;
    vec3 rd=normalize(at+right*v.x+vertical*v.y-ro);
    float dist=112.;
    vec2 hit;
    vec3 p;
    for(int i=0;i<96;i++) {
        p=ro+rd*dist;
        hit=scene(p);
        if(hit.x<.003)break;
        dist+=max(hit.x*.89,.002);
        if(dist>186.)return vec4(0.);
    }
    if(hit.x>.015)return vec4(0.);
    vec3 n=normal(p);
    vec3 R=reflect(rd,n);
    float roughness=(hit.y==3.)?.23:.023;
    vec3 local=vec3(dot(R,right),dot(R,vertical),dot(R,front));
    vec3 c=studio(local,roughness);
    float h=(p.x*.84-p.z*.21+p.y*.04)/22.;
    if(hit.y!=3. && (n.y>.86 || abs(n.z)>.89)) {
        float b=.24*smoothstep(.17,.2,h)-.32*smoothstep(.32,.41,h);
        b+=.32*smoothstep(.59,.67,h)-.29*smoothstep(.70,.72,h);
        c=mix(c,vec3(.54,.65,.76),.46)+vec3(b);
    }
    if(hit.y==3.) {
        // Mild longitudinal falloff of the brushed side plate.
        
        float u=clamp((p.y-.45*p.x)/20.+.51,0.,1.);
        vec3 chrome=mix(vec3(.55,.64,.76),vec3(.96,.98,1.),u);
        chrome=mix(chrome,vec3(.23,.32,.42),smoothstep(.34,.445,u));
        chrome=mix(chrome,vec3(.8,.88,.97),smoothstep(.47,.68,u));
        chrome=mix(chrome,vec3(1.,.94,.80),smoothstep(.89,.96,u));
        chrome+=vec3(.13)*lobe(normalize(vec3(p.xy,6.)),vec3(-.4,.5,.91),19.);
        c=mix(c,chrome,.9);
    }
    if(hit.y==2.) c=mix(vec3(.045,.063,.10),c,.065+.12*smoothstep(22.,22.75,p.x));
    else {
        float ao=0.;
        for(int k=1;k<=4;k++) {
            float r=.22*float(k*k);
            ao+=clamp(1.-scene(p+n*r).x/r,0.,1.)*.15;
        }
        c*=1.-ao;
        c*=.88+.12*max(0.,dot(n,normalize(vec3(-.4,1.,.9))));
        c+=vec3(.16,.19,.22)*pow(max(1.+dot(rd,n),0.),4.);
    }
    return vec4(c,1.);
}
void main(){
    vec4 accum=vec4(0.);
    for(int j=0;j<4;j++)for(int i=0;i<4;i++){
        vec2 p=(gl_FragCoord.xy+(vec2(i,j)-1.5)/4.)/256.-.5;
        accum+=trace(vec2(p.x,-p.y));
    }
    target=vec4(accum.rgb/max(accum.a,1.),accum.a/16.);
}"""

context=gl.create_standalone_context()
program=context.program(vertex_shader=vert,fragment_shader=frag)
frame=context.simple_framebuffer((256,256),components=4)
frame.use()
vao=context.vertex_array(program,[])
def render(yaw,elev,roll,span,u,v):
    program['camera'].value=yaw,elev,roll,span
    program['offset'].value=u,v
    vao.render(vertices=3)
    return frame.read(components=4)

if len(sys.argv)>1:
    # Perspectivas de teste, escritas diretamente pelo OpenGL.
    for i,config in enumerate(sys.argv[1:]):
        (base/f'local/modelos/apito{i}.rgba').write_bytes(render(*map(float,config.split(','))))
else:
    pixels=render(.54,.36,.717,43.4,-1.10,-.83)
    for folder in ['cenarios','local/engine/crates/dwrc-psx/assets']:
        (base/folder/'apito.rgba').write_bytes(pixels)


