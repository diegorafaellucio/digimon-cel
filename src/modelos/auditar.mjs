import {lerDisco,base} from './disco.mjs'
import {abrir,animacao} from './malha.mjs'
import {criar} from './catalogo.mjs'
import {montar} from './cena.mjs'
import {writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const tabela=[]
for(const r of lerDisco()){
  const m=abrir(r),basePose=animacao(m,m.clipes[0]).quadros[0]
  const row={id:r.id,nome:r.id===149?'MetalMamemon':r.nome,clipes:m.clipes.length}
  for(const nivel of [0,1,2]){
    const {objetos,modo,nome}=criar(r.id,m,nivel)
    const rig=montar(m.ossos,objetos,null)
    rig.posar(basePose)
    let poses=0
    for(const c of nivel===1?m.clipes:[m.clipes[0]]){
      const {quadros,copias}=animacao(m,c)
      for(const k of new Set([0,Math.floor(quadros.length/2),quadros.length-1])){
        const ev=copias.filter(e=>e[0]<=k).map(e=>e.slice(1))
        objetos.expressao?.(ev)
        rig.posar(quadros[k])
        rig.grupo.updateMatrixWorld(true)
        rig.grupo.traverse(n=>{if(n.isMesh)assert(n.matrixWorld.elements.every(Number.isFinite))})
        poses++
      }
    }

    for (const o of objetos){
      assert(o.dados.every(Number.isFinite)&&o.indices.every(k=>k>=0&&k*8<o.dados.length),r.nome)
      if(modo)assert(o.cores.length===o.dados.length/2&&o.cores.every(Number.isFinite))
    }
    row['nivel'+(nivel+1)]=rig.triangulos
    if(nivel===1)row.amostras=poses
    row.modo=modo
    row.material=nome
    row.olhos=!!objetos.olhos
    rig.liberar()
  }
  tabela.push(row)
}
const digis=tabela.filter(e=>e.modo)
assert.equal(digis.length,175)
const soma=k=>tabela.reduce((s,r)=>s+r[k],0)
console.log({total:tabela.length, digis:digis.length,esculturas:digis.filter(e=>e.modo===1).length,olhos3D:digis.filter(e=>e.olhos).length,quadros:soma('amostras'),clipes:soma('clipes')})
writeFileSync(resolve(base,'local/modelos/validacao.json'),JSON.stringify(tabela,null,2))

