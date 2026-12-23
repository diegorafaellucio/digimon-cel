import {fragmentShader as estudo,vertexShader} from '../modelos/cartoon.mjs'
export {vertexShader}
export const fragmentShader=estudo
 .replace('vec3(.89,.45,.07)','vec3(.815,.35,.044)').replace('vec3(1.,.788,.212)','vec3(1.,.737,.164)')
 .replace('vec2(8.65,8.15)','vec2(7.35,8.65)')
 .replace('vec3(.647,.938,.159)','vec3(.09,.865,.372)')
 .replace('vec2(.204,.226)','vec2(.182,.185)')
 .replace('vec2(.484,.632)','vec2(.462,.588)')
 .replace('line*(1.-smoothstep(1.21,1.55,abs(p.x)))','line*(1.-smoothstep(.86,1.19,abs(p.x)))*(1.-step(.8,estado))')
 .replace('uniform float sculpt;', 'uniform float sculpt; uniform float inspecao;')
 .replace('if(id==5.){',`if(id==12.){
        if(mat==2.) result=mix(vec3(.035,.029,.102),vec3(.325,.364,.602),smoothstep(.12,.91,l));
        if(mat==16.) result=mix(vec3(.078,.036,.115),vec3(.39,.19,.45),smoothstep(.11,.94,l));
        if(mat==3.) result=mix(c,vec3(.095,.102,.137)+l*vec3(.57,.568,.55),.68*(1.-pigment));
    }else if(id==5.){`)
 .replace('vec3(.90,.433,.081),warm','vec3(.74,.293,.055),vec3(1.,.609,.145)')
 .replace('vec3(.34,.215,.176)+l*vec3(.37,.31,.224)','vec3(.145,.078,.067)+l*vec3(.36,.248,.187)')
 .replace('smoothstep(.095,.27,l)*.66);','smoothstep(.08,.22,l)*.87);\n        else result=mix(result,vec3(.046,.185,.245)+l*vec3(.135,.31,.285),.91*smoothstep(.056,.22,b-r));')
 .replace('    gl_FragColor=vec4(c,1.);',`
    if(inspecao<.5 && sculpt>1.5 && tint.a>=0. && tipo<20.){
        float y=dot(c,vec3(.27,.56,.17));
        float dist=length(fwidth(atlas*sizeTex));
        float mascara=(1.-smoothstep(1.5,3.5,dist))*smoothstep(.18,.55,y);
        float l=dot(albedo,vec3(.27,.56,.17));
        float tom=0.125*(floor(l*8.)+smoothstep(.20,.80,fract(l*8.)));
        c+=.32*mascara*(tom-l);
        c*=vec3(1.,.998,.99)*(.97+.03*smoothstep(-.62,.36,diff));
    }
    if(inspecao>.5 && inspecao<1.5)c=albedo;
    if(inspecao>1.5&&inspecao<2.5)c=N*.5+.5;
    if(inspecao>2.5&&inspecao<3.5)c=vec3(.68,.75,.81)*(.6+.4*diff);
    if(inspecao>3.5){
      vec2 grade=atlas*sizeTex/8.;
      float celula=mod(floor(grade.x)+floor(grade.y),2.);
      c=tint.a<0.||sculpt<1.5?vec3(.53,.46,.66):mix(vec3(.11,.34,.38),vec3(.62,.93,.82),celula);
    }
    gl_FragColor=vec4(c,1.);`)
export function tinta(T){
 return new T.ShaderMaterial({uniforms:{skin:{value:null},sizeTex:{value:new T.Vector2(1,1)},sculpt:{value:0},inspecao:{value:0}},vertexShader,fragmentShader,
    polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1,defaultAttributeValues:{pigment:[1,1,1,0]}})
}
