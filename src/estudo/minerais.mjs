// Cristais com bisel, face frontal larga e veios laterais. As peças são
// descritas na pose de referência, cada uma no osso que a transporta.
import {repouso} from '../modelos/acabamento.mjs'
import {peca} from './escultura.mjs'
import {Vector3 as V} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const granito=[0x423f52,0x6a6574,0x928d9d,0xb8b5bb,0xe4dfd9]
const gelo=[0x354d87,0x578ec5,0x93ceef,0xc9efff,0xf9ffff]
const meteoro=[0x382932,0x69524c,0x9c8374,0xcfb9a1,0xf7dfbf]
function facetador(o,pose,pal,brilho){
 const inv=pose.clone().invert()
 function face(pts,cor){
   const [a,b,c]=pts,p0=o.d.length/8
   const n=b.clone().sub(a).cross(c.clone().sub(a)).normalize().transformDirection(inv)
   for(const p of pts){
      o.d.push(...p.clone().applyMatrix4(inv).toArray(),...n.toArray(),0,0)
      o.c.push((cor>>16)/255,(cor>>8&255)/255,(cor&255)/255,-brilho)
   }
   o.ix.push(p0,p0+1,p0+2)
   if(pts.length===4)o.ix.push(p0,p0+2,p0+3)
 }
 return function pedra(s,x,y,z,w,h,d,dir=[0,0,1],ang=0,shade=0){
   const centro=new V(x*s,y,z),eixo=new V(dir[0]*s,dir[1],dir[2]).normalize()
   const u=new V(0,1,0).cross(eixo).normalize().applyAxisAngle(eixo,s*ang)
   const v=eixo.clone().cross(u)
   const faixa=(r,q)=>[[.81,.72],[.30,1],[-.61,.81],[-.97,.26],[-.8,-.65],[-.23,-.98],[.68,-.83],[1,-.21]].map(([a,b])=>centro.clone().addScaledVector(u,a*w*r).addScaledVector(v,b*h*r).addScaledVector(eixo,q*d))
   const fundo=faixa(.68,-.71),base=faixa(1,.10),topo=faixa(.72,.88)
   const meio=centro.clone().addScaledVector(eixo,d)
   const cor=i=>pal[Math.max(0,Math.min(4,i+shade))]
   for(let i=0;i<8;i++){
     const j=(i+1)%8
     face([fundo[i],fundo[j],base[j],base[i]],cor(1))
     face([base[i],base[j],topo[j],topo[i]],cor([4,4,3,2,1,1,2,3][i]))
     face([topo[i],topo[j],meio],cor(i<2?3:2))
   }
 }
}
export function minerais(id,m,nivel,objetos){
 const pose=repouso(m), pal=id===68?granito:id===94?gelo:meteoro
 const ob=objetos.map((o,i)=>peca(o,pose[i],nivel))
 const p=ob.map((o,i)=>facetador(o,pose[i],pal,id===94?.36:.14))
 for(const s of [1,-1]){
    const a=s===1?3:6,f=s===1?12:15
    p[1](s,32,222,69,32,11,12,[.45,.24,1],.08)
    p[1](s,55,162,49,13,12,10,[.56,0,1],-.17)
    p[1](s,45,260,24,19,21,11,[.34,.21,1],-.29)
    p[2](s,36,147,57,13,13,10,[.55,-.2,1],.09,-1)
    p[0](s,21,125,28,21,23,13,[.38,.19,1],-.14)
    p[a](s,58,129,2,19,16,15,[.33,.46,1],.28)
    for(let k=-1;k<=1;k++){
       p[a+2](s,98+17*k,97-9*k,43-Math.abs(k)*4,11,19,12,[.18*k,.11,1],-.45)
       p[f](s,41+19*k,10,70-8*Math.abs(k)-4*k,12,10,11,[.39*k,.18,1],-.14*k)
    }
    p[a+2](s,74,89,32,12,16,11,[-.57,.15,1],.41)
    p[f-1](s,32,34,18,16,11,7,[.15,.1,1],.1)
    // Arestas finas ao longo dos chifres.
    ob[1].tubo([[30,247,25,.5],[37,258,29,2.8],[42,271,29,1.7],[45,277,25,.3]],
       [pal[1],pal[4],pal[3]],{s,eixo:[1,0,0],lados:5,andares:4})
 }
 p[1](1,0,193,72,11,17,10,[0,.1,1],0,-1)
 ob.forEach(o=>o.finalizar())
}

