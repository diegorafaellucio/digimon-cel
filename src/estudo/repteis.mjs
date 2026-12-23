import {peca} from './escultura.mjs'
import {repouso} from '../modelos/acabamento.mjs'
import {tirano,poseMestre} from './tirano.mjs'
import {ciborgue} from './ciborgue.mjs'
const esmalte=[0x864133,0xd89971,0xffe1b8,0xfff3da,0xfff7ea]
const gengiva=[0x48202d,0x531a22,0x391528]
const marfim=[0xae725d,0xdcb397,0xf6dfbd,0xfff2d8,0xfffbef]
const gelo=[0x6276a9,0xbad0ea,0xe4f4ff,0xf4ffff]
const mel=[0xb25619,0xffab23,0xffbc26,0xf8a019,0xce6515]
const S=[1,-1]
function agu(id,pe){
 const cranio=pe(1),frio=id===71
 const cor=frio?gelo:mel
 // Manter cada vértice do rosto e da barriga. A porção final das garras
 // antigas fica dentro das novas bases arredondadas.
 for(const s of S){
  cranio.tubo([[0,175,136,1.1],[24,175,136,1.6],[37,173,119,1.55],[43,172,103,1.6],[42,173,78,1.5],[40,176,66,1.5],[44,178,57,1],[45,181,53,.25]],gengiva,{s,eixo:[0,1,0],brilho:.01})
  cranio.tubo([[25,221,131,.01],[26,224,131,1.7],[27,226,129,1.95],[28,229,126,.01]],frio?[0x44628a,0x1d2347]:[0x7c3411,0x532011],{s,achatado:.73})
  for(const [x,y,z,h,r] of [[16,177,135,8,4.1],[32,177,128,7,3.8],[42,174,105,8,4.25],[41,176,79,7.6,3.8]]){
   cranio.tubo([[x,y+1,z,r*.82],[x,y-1,z,r],[x+.8,y-h*.5,z,r*.74],[x+1.4,y-h,z-.8,.02]],esmalte,{s,brilho:.095})
  }
  const mao=pe(s>0?6:9)
  const tinta=frio?[.895,.94,1,-.06]:[1,.695,.123,-.06]
  mao.molde((p,i)=>{if(p.z>73)p.z=73+(p.z-73)*.19; mao.c.splice(i*4,4,...tinta)})
  for(const [x,y,z,dx,dy,dz] of [[78,80,94,-10,-3,37],[87,60,96,0,-7,40],[79,41,87,-7,-13,36]]){
   mao.tubo([[x,64+(y-60)*.70,z-39,5],[x,63+(y-60)*.86,z-23,12.4],[x,y+2,z-6,11.1],[x,y,z+1,10.8],[x,y,z+2,8]],cor,{s,brilho:.06,achatado:.91})
   mao.tubo([[x,y,z-2,9],[x,y,z+1,9.5],[x+dx*.24,y+dy*.19,z+dz*.37,7.9],[x+dx*.62,y+dy*.5,z+dz*.73,4.5],[x+dx,y+dy,z+dz,.05]],frio?gelo:marfim,{s,brilho:.15})
  }
  const pata=pe(s>0?12:15)
  pata.molde((p,i)=>{const v=31+(78-Math.abs(p.x))*.55;if(p.z>v)p.z=v+(p.z-v)*.32; pata.c.splice(i*4,4,...tinta)})
  for(const [x,z,dx,dz] of [[35,54,12,44],[60,49,23,44],[81,33,28,39]]){
   pata.tubo([[x-dx*.6,17,z-22,6],[x-dx*.26,16,z-9,16],[x,15,z,16],[x+dx*.12,14,z+6,15],[x+dx*.17,12,z+9,11]],cor,{s,base:.1,brilho:.07})
   pata.tubo([[x,13,z,11],[x+dx*.22,13,z+dz*.21,14.2],[x+dx*.5,12,z+dz*.5,12.5],[x+dx*.80,8,z+dz*.80,7.8],[x+dx,1.2,z+dz,.1]],marfim,{s,base:.1,brilho:.13})
  }
 }
 const expressao=pe.objetos.expressao,antigos=pe.objetos[1].cores.length
 pe.objetos.expressao=eventos=>{
   const nova=pe.objetos[1].cores
   pe.objetos[1].cores=nova.subarray(0,antigos)
   try{expressao(eventos)}finally{pe.objetos[1].cores=nova}
 }
}
export function repteis(id,m,nivel,objetos){
 const pose=id===124?poseMestre():repouso(m)
 const peças=new Map()
 function pe(i){
    if(!peças.has(i))peças.set(i,peca(objetos[i],pose[i],nivel))
    return peças.get(i)
 }
 pe.objetos=objetos
 if([3,71].includes(id))agu(id,pe)
 if([8,132,124].includes(id))tirano(id,pe)
 if([12,136,179].includes(id))ciborgue(pe)
 for(const t of peças.values())t.finalizar()
}
