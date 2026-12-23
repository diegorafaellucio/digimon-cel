// Estúdio em espaço de câmera. Os pigmentos de origem são lidos em sRGB
// e a rampa de tinta é definida diretamente no espaço de exibição.
export const vertexShader = `
attribute vec4 pigment;
varying vec2 atlas;
varying vec4 tint;
varying vec3 norm;
void main(){
    tint=pigment;
    atlas=uv;
    norm=normalMatrix*normal;
    gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}
`
export const fragmentShader = `
uniform sampler2D skin;
uniform vec2 sizeTex;
uniform float sculpt;
varying vec2 atlas;
varying vec4 tint;
varying vec3 norm;
vec4 dye(vec2 p) { return texture2D(skin,p); }
float delta(vec4 a,vec4 b){ vec4 v=a-b; return dot(v,v); }
// Reconstroi transições de pigmento seguindo as bordas das manchas.
// Os vizinhos na direção da linha recebem prioridade nos contornos finos.
vec4 ink(vec2 p){
    vec2 d=0.58/sizeTex;
    vec4 c=dye(p), nw=dye(p-d), se=dye(p+d);
    vec4 sw=dye(p+vec2(-d.x,d.y)), ne=dye(p+vec2(d.x,-d.y));
    vec4 a=dye(p-vec2(d.x,0.)), b=dye(p+vec2(d.x,0.));
    vec4 m=dye(p-vec2(0.,d.y)), n=dye(p+vec2(0.,d.y));
    vec4 w=1./(vec4(0.045)+vec4(delta(a,b),delta(m,n),delta(nw,se),delta(sw,ne)));
    vec4 around=(w.x*(a+b)+w.y*(m+n)+w.z*(nw+se)+w.w*(sw+ne))/(2.*dot(w,vec4(1.)));
    vec4 v=mix(c,around,0.34);
    vec4 lo=min(min(a,b),min(m,n)), hi=max(max(a,b),max(m,n));
    vec4 k=smoothstep(lo-0.025,hi+0.025,v);
    vec4 edge=mix(lo,hi,k);
    return mix(v,edge,0.66*smoothstep(0.045,0.46,length(hi-lo)));
}
void main(){
    vec3 albedo;
    float glaze;
    if(sculpt>0.5){
        albedo=tint.rgb;
        glaze=tint.a;
    }else{
        vec4 col=ink(atlas);
        if(col.a<.42)discard;
        albedo=col.rgb;
        float val=dot(albedo,vec3(0.27,0.58,0.15));
        albedo=mix(vec3(val),albedo,1.13);
        albedo=clamp(albedo*1.04+vec3(.036,.025,.049),.018,1.);
        glaze=0.28;
    }
    vec3 N=normalize(norm);
    vec3 sun=normalize(vec3(-.53,.72,.54));
    float diff=dot(N,sun);
    float ndv=clamp(N.z,0.,1.);
    float sky=clamp(.5+.5*N.y,0.,1.);
    float power=.69+.15*sky+.08*diff;
    vec3 cold=albedo*vec3(.91,.89,1.08)*power+vec3(.035,.027,.075);
    vec3 day=albedo*vec3(1.04,1.01,.98)*(.94+diff*.078);
    vec3 c=mix(cold,day,smoothstep(.044,.118,diff));
    c+=smoothstep(.64,.72,diff)*vec3(.035,.028,.015);
    c+=pow(1.-ndv,2.45)*smoothstep(.02,.48,N.y-N.x*.64)*vec3(.44,.41,.38);
    c+=pow(1.-ndv,2.9)*smoothstep(.05,.60,N.x-N.y*.37)*vec3(.19,.31,.38);
    float spec=max(0.,dot(N,normalize(sun+vec3(0.,0.,1.))));
    c+=glaze*(.12*pow(spec,12.)+.28*smoothstep(.969,.98,spec)+.24*pow(spec,136.))*vec3(1.,.94,.84);
    float outline=(1.-smoothstep(.035,.153,ndv))*.68;
    c=mix(c,vec3(.08,.045,.155)+albedo*.20,outline);
    gl_FragColor=vec4(c,1.);
}
`
export function tinta(T) {
  return new T.ShaderMaterial({
    uniforms:{skin:{value:null},sizeTex:{value:new T.Vector2(1,1)},sculpt:{value:0}},
    vertexShader,fragmentShader,polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1,
    defaultAttributeValues:{pigment:[1,1,1,0]}
  })
}
