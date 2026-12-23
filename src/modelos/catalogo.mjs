import {patamon} from './patamon.mjs'
import {bebe} from './bebes.mjs'
import {acabamento} from './acabamento.mjs'
import {perfilDe} from './materiais.mjs'
import {esculpir} from './nise.mjs'
import {refinar,empacotar} from './malha.mjs'
export function criar(id,m,nivel){
  if([31,96,151].includes(id))return {objetos:patamon(id,m,nivel),modo:1,nome:'Asas e pelagem'}
  if([1,2,15,16,29,30,43,44].includes(id))return {objetos:bebe(id,m,nivel),modo:1,nome:'Escultura 3D'}
  if([3,71].includes(id)){
    // Subdivide os triângulos preservando todos os pontos da primeira versão.
    const objetos=refinar(m.objetos,nivel+1).map(faces=>{
      const obj=empacotar(faces)
      obj.cores=new Float32Array(obj.dados.length/2)
      for(let j=0;j<obj.cores.length;j+=4)obj.cores.set([id===3?20:21,1,6,.085],j)
      return obj
    })
    objetos.expressao=eventos=>{
      const src=eventos.filter(q=>q[2]===32).at(-1)?.[0]??8224
      const estado=src===4128?.5:src===6176?0:src===2080?.72:1
      const c=objetos[1].cores
      for(let i=1;i<c.length;i+=4)c[i]=estado
    }
    return {objetos,modo:2,nome:'Pintura cartoon · Malha original refinada'}
  }
  if([38,79,158].includes(id))return {objetos:esculpir(nivel,id===79),modo:1,nome:'Pelagem e brocas'}
  if(perfilDe(id)&& ![3,71,118].includes(id))return acabamento(id,m,nivel)
  return {objetos:refinar(m.objetos,nivel).map(empacotar),modo:0,nome:'Cel shading'}
}
