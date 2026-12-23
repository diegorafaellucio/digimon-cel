// Estúdio em espaço de câmera. Os pigmentos de origem são lidos em sRGB
// e a rampa de tinta é definida diretamente no espaço de exibição.
export const vertexShader = `
attribute vec4 pigment;
varying vec2 atlas;
varying vec4 tint;
varying vec3 norm;
varying vec3 localP;
void main(){
    localP=position;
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
varying vec3 localP;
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
// Pinceladas em coordenadas da malha em repouso. Cada grupo varia na
// largura e no sentido. A filtragem por derivadas evita cintilar à distância.
float seedCoat(vec2 cell){
    vec3 t=fract(vec3(cell.xyx)*vec3(.1331,.1433,.1379));
    t+=dot(t,t.yzx+19.19);
    return fract((t.x+t.y)*t.z);
}
float filaments(vec2 p,vec2 scale,float aa){
    vec2 cell=floor(p/scale);
    vec2 uv=fract(p/scale);
    float r=seedCoat(cell);
    float k=seedCoat(cell+71.);
    float x=uv.x;
    float y=uv.y-.5+(x-.5)*(.18+.23*k)+.125*sin(x*3.14)+.38*(r-.5)+.25*(k-.5)*(x-.5);
    float width=smoothstep(.05,.59,x)*(1.-smoothstep(.59,.97,x));
    float stroke=(1.-smoothstep(.01,.12+aa,abs(y)))*width;
    float light=(1.-smoothstep(.02,.16+aa,abs(y-.135)))*width;
    return (.58*light-stroke)*(.08+.92*smoothstep(.20,.66,k));
}
float cluster(vec2 p){return exp(-dot(p,p));}
vec3 coat(vec3 color,vec2 p,float aa){
    float fade=1.-smoothstep(1.4,4.5,aa);
    if(p.y>290.&&p.y<410.){
        float rim=p.y-300.;
        vec2 q=vec2(p.x,1.3*rim);
        q.y+=3.*sin(p.x*.055)+2.*sin(p.x*.023+1.);
        q.x+=.28*q.y+2.*sin(q.y*.45);
        q.y+=1.86*sin(q.x*.162+q.y*.09)+.85*cos(q.y*.16);
        float tufts=filaments(q,vec2(20.,7.),aa*.055)
                 +.65*filaments(q*vec2(.98,1.)+14.,vec2(13.,5.),aa*.084);
        float fringe=smoothstep(61.,95.,rim);
        float volume=cluster((p-vec2(81.,326.))/vec2(29.,18.));
        float hairs=tufts*fade*(.009+.29*fringe+.135*volume);
        color+=vec3(.97,.91,1.)*hairs;
        color+=vec3(.048,.04,.052)*(1.-smoothstep(19.,95.,rim));
    }else if(p.y>595.){
        p.y-=600.;
        float armpit=cluster((p-vec2(9.,96.))/vec2(66.,47.));
        float cheek=cluster((p-vec2(108.,104.))/vec2(26.,30.));
        float haunch=cluster((p-vec2(-121.,88.))/vec2(45.,29.));
        color*=1.-.21*armpit-.16*cheek-.145*haunch;
        vec2 q=vec2(p.y,p.x+.29*p.y+3.*sin(.12*p.x+.045*p.y));
        float tufts=filaments(q,vec2(16.,6.),aa*.09)
                  +.76*filaments(q*vec2(1.,-1.)-3.,vec2(12.,5.),aa*.12);
        float flank=cluster((p-vec2(-48.,114.))/vec2(25.,14.));
        float chest=cluster((p-vec2(68.,122.))/vec2(29.,22.));
        color+=tufts*fade*(.32*flank+.16*chest+.25*cheek+.095*haunch);
    }
    return color;
}
// Materiais locais das peças MMD. O padrão é projetado em coordenadas
// do osso para permanecer preso à superfície durante as animações.
// Remapeia as rampas antigas de sombra em cores locais mais estáveis.
// A cor vem do disco e preserva as diferenças entre espécies e variantes.
vec3 pigmento(vec3 c,float id,float mat){
    float r=c.r,g=c.g,b=c.b,l=dot(vec3(.30,.58,.12),c);
    float sat=max(r,max(g,b))-min(r,min(g,b));
    float pigment=smoothstep(.08,.26,sat);
    vec3 warm=vec3(1.,.78,.205);
    vec3 berry=vec3(.90,.204,.258);
    vec3 paper=vec3(.937,.917,.991);
    vec3 result=c;
    if(id==5.){
        float mel=smoothstep(.14,.37,g-b)*smoothstep(.16,.52,r);
        result=mix(c,mix(vec3(.90,.433,.081),warm,smoothstep(.23,.85,l)),mel);
        if(mat==16.)result=mix(c,vec3(.34,.215,.176)+l*vec3(.37,.31,.224),smoothstep(.095,.27,l)*.66);
    }else if(id==17.||id==82.||id==22.||id==105.){
        float franja=smoothstep(.055,.22,b-g);
        vec3 tinta=mix(vec3(.248,.153,.472),vec3(.46,.31,.68),l);
        if(id==17.||id==82.)tinta=vec3(.425,.225,.47)+.22*l;
        result=mix(c,tinta,franja*.61);
        result=mix(result,paper,.56*smoothstep(.46,.83,l)*(1.-pigment));
        if(id==17.||id==82.)result=mix(result,mix(vec3(.854,.519,.123),warm,l),.85*smoothstep(.18,.45,g-b)*step(g,r));
    }else if(id==8.||id==18.||id==45.||id==50.||id==95.||id==93.){
        vec3 rojo=mix(berry,vec3(1.,.48,.39),smoothstep(.3,.78,l));
        if(id==45.)rojo=mix(vec3(.86,.32,.486),vec3(1.,.678,.811),smoothstep(.26,.92,l));
        result=mix(c,rojo,.71*smoothstep(.125,.33,r-g)*smoothstep(.15,.48,l)*(1.-smoothstep(.0,.19,g-b)));
    }else if(id==4.||id==46.||id==86.||id==83.||id==25.||id==110.){
        vec3 verde=mix(vec3(.258,.632,.295),vec3(.843,.921,.294),smoothstep(.27,.87,l));
        result=mix(c,verde,.66*smoothstep(.1,.45,g-b));
    }
    return result;
}
vec3 acabamento(vec3 cor,float m,vec3 p,float aa) {
    vec2 q=vec2(p.z+.41*p.x,p.y-.31*p.x);
    cor=pigmento(cor,floor((tint.x-m)*512.+.5),m);
    float fade=1.-smoothstep(.21,.7,aa);
    float l=dot(cor,vec3(.27,.57,.16));
    vec3 base=mix(vec3(l),cor,1.085);
    // Atenua a sombra já pintada no disco antes de aplicar a luz do visor.
    float sat=max(cor.r,max(cor.g,cor.b))-min(cor.r,min(cor.g,cor.b));
    float claro=smoothstep(.22,.63,l);
    float tom=mix(.23+.54*l,.34+.65*l,claro);
    float a=smoothstep(.09,.37,l)*(1.-smoothstep(.91,1.,l));
    base+=vec3(tom-l)*(.68-.42*sat)*a;
    base=mix(base,smoothstep(-.21,1.21,base),.25);
    base=base*vec3(.946,.938,.951)+vec3(.042,.036,.066);
    float brilho=0.;
    if(m==1.||m==19.||m==4.){
        vec2 v=vec2(q.x+.46*q.y,q.y-.42*q.x)+.11*sin(q.yx*2.);
        brilho=filaments(v,vec2(1.74,.52),aa)*.18+filaments(v+vec2(.6,-.2),vec2(.93,.27),aa)*.094;
        if(m==19.)brilho*=.38;
    }else if(m==2.||m==7.){
        vec2 v=q*vec2(.89,1.42);
        v.x+=.5*mod(floor(v.y),2.);
        vec2 cell=fract(v)-.5;
        float borda=cell.y+.33-.75*cell.x*cell.x;
        brilho=.055*exp(-110.*pow(abs(borda-.075),2.))-.088*exp(-160.*borda*borda);
        brilho*=1.-smoothstep(.31,.49,abs(cell.x));
    }else if(m==3.||m==12.||m==18.){
        brilho=.021*sin(p.y*19.+sin(p.z*11.))+.018*cos(p.x*8.);
    }else if(m==5.||m==13.){
        float fibra=sin(q.x*17.+sin(q.y*1.5)+.4*sin(q.y*2.));
        brilho=.037*fibra-.043*smoothstep(.64,.9,fibra);
    }else if(m==6.||m==15.){
        float v=.5+.5*sin(q.x*5.+sin(1.7*q.y+sin(q.x*3.))+.32*q.y);
        brilho=.13*smoothstep(.52,.72,v)*l;
    }else if(m==8.||m==17.||m==9.){
        brilho=.055*(seedCoat(floor(q*2.+.28*sin(q.yx*3.)))-.5);
    }else if(m==10.||m==16.){
        brilho=.021*sin(27.*q.x)*sin(25.*q.y);
    }
    return clamp((base+brilho*fade*.56*smoothstep(.12,.31,l))*tint.y,.015,1.);
}
float disco(vec2 p,vec2 r,float aa){return 1.-smoothstep(1.-aa,1.+aa,length(p/r));}
vec3 agumon(vec3 col,float tipo,vec2 pix,float estado,float aa){
    bool gelo=tipo>20.5;
    float l=dot(col,vec3(.30,.60,.10));
    vec3 escuro=gelo?vec3(.43,.70,.89):vec3(.89,.45,.07);
    vec3 claro=gelo?vec3(.934,.98,1.):vec3(1.,.788,.212);
    vec3 pele=mix(escuro,claro,smoothstep(.2,.89,l));
    vec3 marfim=mix(vec3(.67,.58,.62),vec3(1.,.963,.819),smoothstep(.31,.96,l));
    vec3 tinta=pele;
    if(pix.y>256.)tinta=mix(pele,marfim,gelo?smoothstep(-.07,.01,col.r-col.b):smoothstep(.40,.71,col.b));
    else if(pix.y>128.&&col.r-col.g>.32)tinta=col;
    if(pix.y>128.&&l<.5)tinta=mix(col,pele,smoothstep(.16,.50,l));
    if(pix.y<128. && l<.27)tinta=mix(col,pele,smoothstep(.06,.27,l));
    if(pix.x>=0.&&pix.x<32.&&pix.y>=32.&&pix.y<=56.){
        vec2 p=(pix-vec2(15.,43.55))/vec2(8.65,8.15);
        vec3 ink=vec3(.094,.061,.115);
        float d=clamp(aa*.071,.018,.16);
        vec3 skin=mix(claro,escuro,.09+.10*smoothstep(.6,1.2,length(p))*(1.-smoothstep(1.2,1.6,length(p))));
        float lid=estado>.69&&estado<.8?.32*p.x:0.;
        float edge=abs(p.y-lid-.03*p.x);
        float line=1.-smoothstep(.02,.11+d,edge-.10*(1.-abs(p.x)));
        tinta=mix(skin,ink,line*(1.-smoothstep(1.21,1.55,abs(p.x))));
        if(estado>.1){
            float open=smoothstep(.84-estado*1.85-d,.84-estado*1.85+d,p.y-lid);
            float border=disco(p,vec2(1.06,1.04),d);
            vec3 iris=mix(vec3(.035,.13,.155),gelo?vec3(.20,.87,1.):vec3(.647,.938,.159),smoothstep(-.72,.84,p.y));
            vec3 eye=mix(ink,vec3(1.,.951,.834),disco(p,vec2(.925,.9),d));
            eye=mix(eye,ink,disco(p,vec2(.829,.925),d));
            eye=mix(eye,iris,disco(p,vec2(.762,.88),d));
            eye=mix(eye,vec3(.044,.039,.106),disco(p-vec2(.027,-.10),vec2(.484,.632),d));
            eye=mix(eye,vec3(1.,1.,.967),disco(p-vec2(.29,-.42),vec2(.204,.226),d));
            eye=mix(eye,vec3(.996,1.,.92),disco(p+vec2(.32,-.37),vec2(.090),d));
            tinta=mix(tinta,eye,open*border);
        }
    }
    return tinta;
}
void main(){
    vec3 albedo;
    float aa=max(fwidth(atlas).x,fwidth(atlas).y);
    float glaze;
    float tipo=floor(tint.x+.5);
    if(sculpt>1.5 && tint.a>=0.){
        vec4 texel=ink(atlas);
        if(texel.a<.45)discard;
        vec3 p=localP/max(.1,tint.z);
        albedo=acabamento(texel.rgb,tipo,p,length(fwidth(p)));
        if(tipo>=20.)albedo=agumon(texel.rgb,tipo,atlas*sizeTex,tint.y,length(fwidth(atlas*sizeTex)));
        glaze=tint.a;
    }else if(sculpt>0.5){
        albedo=coat(tint.rgb,atlas,aa);
        glaze=abs(tint.a);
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
    if(sculpt>.5 && glaze>.0001 && glaze<.05){
        vec3 shadow=albedo*vec3(.775,.75,.84)+vec3(.04,.025,.045);
        vec3 lit=albedo*vec3(1.02,1.01,1.)*(.94+.078*diff);
        c=mix(shadow,lit,.63*smoothstep(-.17,.35,diff)+.37*smoothstep(-.035,.095,diff));
    }
    if(sculpt>1.5 && tint.a>=0.){
        vec3 shade=albedo*vec3(.748,.72,.83)+vec3(.048,.036,.096);
        vec3 key=albedo*vec3(1.015,1.00,.99)*(.96+.058*diff);
        c=mix(shade,key,.55*smoothstep(-.17,.32,diff)+.45*smoothstep(-.04,.08,diff));
    }
    c+=smoothstep(.64,.72,diff)*vec3(.035,.028,.015);
    c+=pow(1.-ndv,2.45)*smoothstep(.02,.48,N.y-N.x*.64)*vec3(.44,.41,.38);
    c+=pow(1.-ndv,2.9)*smoothstep(.05,.60,N.x-N.y*.37)*vec3(.19,.31,.38);
    float spec=max(0.,dot(N,normalize(sun+vec3(0.,0.,1.))));
    c+=glaze*(.12*pow(spec,12.)+.28*smoothstep(.969,.98,spec)+.24*pow(spec,136.))*vec3(1.,.94,.84);
    float outline=(1.-smoothstep(.035,.153,ndv))*.68;
    c=mix(c,vec3(.08,.045,.155)+albedo*.20,outline);
    if(sculpt>1.5 && tint.a<0.)c=mix(albedo,c,.57);
    if(sculpt>1.5 && tint.a>=0.){
        if(tipo==3.||tipo==18.||tipo==9.) {
            float h=N.y+.32*N.x-.08;
            float reflexo=1.-smoothstep(.035,.142,abs(h));
            float sombra=1.-smoothstep(.046,.20,abs(h+.19));
            float fio=1.-smoothstep(.008,.043,abs(h-.15));
            float verniz=.27+.73*smoothstep(.10,.51,dot(albedo,vec3(.27,.58,.15)));
            c+=verniz*(vec3(.11,.16,.23)*reflexo+vec3(.16,.146,.103)*fio
                       -vec3(.094,.066,.035)*sombra)*smoothstep(.04,.35,ndv);
            if(tipo!=3.)c+=vec3(.04,.13,.17)*pow(1.-ndv,1.8);
        }
        if(tipo==11.||tipo==12.||tipo==7.){
            float vidro=smoothstep(.83,.872,spec)*(1.-smoothstep(.889,.939,spec));
            float retorno=smoothstep(.81,.92,dot(N,vec3(.54,-.68,.49)));
            c+=(vec3(.073,.045,.050)*vidro+vec3(.058,.091,.105)*retorno)
              *(tipo==7.?.39:.84)*smoothstep(.15,.56,ndv);
        }
        if(tipo==1.||tipo==4.||tipo==19.){
            float contraluz=pow(1.-ndv,1.58)*smoothstep(.06,.87,N.y-N.x*.59);
            c+=vec3(.105,.076,.044)*contraluz;
        }
        if(tipo==6.||tipo==15.)c=mix(c,albedo*1.18,.42);
    }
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
