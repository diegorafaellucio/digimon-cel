import {Matrix4} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const vermelho=[0x78192e,0xc82534,0xe23838,0xd12731,0x94172a]
const marfim=[0x8c5450,0xd5a68d,0xffe1be,0xfff1d9,0xfff9eb]
const linha=[0x481627,0x260f24,0x572034]
import repouso8 from './repouso8.json' with {type:'json'}
export function poseMestre(){
 // A animação do mestre é diferente, mas as peças locais são 1,5 ×.
 // Transformar a escultura de volta às coordenadas locais de cada peça.
 return repouso8.map(p=>new Matrix4().fromArray(p).multiply(new Matrix4().makeScale(2/3,2/3,2/3)))
}
export function tirano(id,pe){
 const pele=id===124?[0x191729,0x34303a,0x484452,0x25232c]:vermelho
 const verde=id===124?[0x0d3629,0x115232,0x287044,0x54a050,0x82c565]:[0x1d3725,0x34592f,0x55833c,0x7aac53,0xb3df76]
 const cranio=pe(2),boca=pe(3)
 for(const s of [-1,1]){
   // Os dois arcos são independentes. As pontas inferiores acompanham a
   // articulação da mandíbula de baixo em todos os ataques.
   cranio.tubo([[0,255,246,4],[18,254,245,5],[48,254,226,5],[60,254,205,5],[64,271,176,5],[69,281,149,3],[68,283,130,.2]],linha,{s,eixo:[0,1,0],brilho:.01})
   for(const [x,y,z,r,h] of [[8,255,246,6,14],[21,255,244,6,17],[34,255,238,6,16],[46,256,229,7,19],[56,256,216,8,26],[61,258,202,7,21],[64,265,189,6,18],[67,272,175,6,17],[68,279,161,5,14],[69,282,149,4,12]]){
     cranio.tubo([[x,y+5,z,r*.6],[x,y,z,r],[x+1,y-h*.48,z-1,r*.75],[x+1,y-h,z-5,.01]],marfim,{s})
   }
   for(const [x,y,z] of [[10,209,207],[23,208,206],[34,218,195],[44,226,182],[52,235,170],[60,246,155],[65,252,143],[68,258,131]]){
     boca.tubo([[x,y-6,z,3],[x,y-1,z,5],[x,y+5,z-1,3.8],[x+1,y+12,z-4,.01]],marfim,{s})
   }
   cranio.tubo([[28,310,248,.1],[31,317,247,3.6],[34,324,246,4.9],[38,328,244,.1]],linha,{s,brilho:.03})
   const peD=pe(s===1?15:24)
   peD.molde((p,k)=>{
     const t=68-(Math.abs(p.x)-100)*.50
     if(p.z>t)p.z=t+.085*(p.z-t)
     if(Math.abs(p.x)>158)p.x=s*(158+(Math.abs(p.x)-158)*.16)
     peD.c.splice(k*4,4,...(id===124?[.21,.19,.235]:[.774,.133,.17]),-.065)
   })
   for(const [x,z,dx,dz] of [[92,71,26,90],[128,58,47,87],[159,37,57,70]]){
     peD.tubo([[x-dx*.34,18,z-37,10],[x-dx*.13,19,z-18,23],[x,19,z+2,22],[x+dx*.14,17,z+10,16]],pele,{s,base:.1})
     peD.tubo([[x,18,z-6,14],[x,19,z+4,21],[x+dx*.24,16,z+dz*.32,19],[x+dx*.64,11,z+dz*.67,12],[x+dx,1,z+dz,.03]],marfim,{s,base:.1,achatado:.91})
   }
   for(const [i,x,y,z,dx,dy,dz] of [[10,80,132,99,-4,-35,44],[11,128,160,124,-4,-35,49],[12,165,120,97,-6,-39,48]]){
     const digit=pe(i+(s===1?0:9))
     digit.ix.length=0
     digit.tubo([[126,171,37,8],[(x+123)*.5,(y+170)*.5,(z+37)*.5,21],[x,y,z,18],[x+dx*.2,y-3,z+6,15]],pele,{s})
     digit.tubo([[x,y,z-6,12],[x,y,z+3,16],[x+dx*.4,y+dy*.23,z+dz*.58,12],[x+dx*.8,y+dy*.58,z+dz*.85,7],[x+dx,y+dy,z+dz,.04]],marfim,{s})
   }
 }
 const pontos=[[2,390,86,466,78,31],[2,383,20,448,-17,33],[2,353,-2,389,-78,32],[1,267,-33,326,-89,27],[0,216,-81,285,-127,30],[4,181,-149,259,-168,28],[5,203,-212,282,-219,26],[5,222,-256,277,-267,19],[6,257,-283,301,-302,14]]
 for(const i of new Set(pontos.map(v=>v[0]))){
   const obj=pe(i)
   // Retirar apenas os planos da crista no eixo de simetria.
   let n=0
   for(let k=0;k<obj.ix.length;k+=3){
      if(obj.ix.slice(k,k+3).every(j=>Math.abs(obj.ler(j).x)<1.25))continue
      for(let l=0;l<3;l++)obj.ix[n++]=obj.ix[k+l]
   }
   obj.ix.length=n
 }
 for(const [i,y,z,Y,Z,r] of pontos){
   const t=pe(i)
   const v=(f,a,h)=>[0,y+(Y-y)*f,z+(Z-z)*f,a,h]
   t.tubo([v(-.12,5,.55*r),v(.27,9,.77*r),v(.62,8,r),v(.70,6,.9*r),v(1,.1,.1)],verde,{lados:6,brilho:.09,andares:10})
   for(const s of [-1,1]){
     const nervura=(f,x,a)=>[x,y+(Y-y)*f,z+(Z-z)*f,a]
     t.tubo([nervura(.01,6,.2),nervura(.28,8.5,1.85),nervura(.60,8,1.55),nervura(.91,2,.07)],verde,{s,brilho:.06})
   }
 }
}
