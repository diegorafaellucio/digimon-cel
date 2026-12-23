import {lerDisco} from '../modelos/disco.mjs'
import {abrir,animacao} from '../modelos/malha.mjs'
import {criar} from './geometria.mjs'
import {criar as cel3} from '../modelos/catalogo.mjs'
import assert from 'node:assert/strict'
const lista=lerDisco()
for(const id of process.argv[2].split(',').map(Number)){
 const r=lista.find(e=>e.id===id),m=abrir(r)
 const clipes=m.clipes.map(c=>animacao(m,c))
 const quadros=clipes.flatMap(c=>c.copias.filter(v=>v.length).map((_,i)=>c.copias.slice(0,i+1).map(v=>v.slice(1))))
 for(let nivel=0;nivel<3;nivel++){
   const {objetos}=criar(id,m,nivel)
   const anterior=cel3(id,m,nivel)
   let mudou=false
   for(const [i,t] of objetos.entries()){
    assert(t.dados.length/8<65536&&t.indices.every(k=>k*8<t.dados.length))
    assert(t.dados.every(Number.isFinite)&&t.cores.every(Number.isFinite))
    if(t.dados.length!==anterior.objetos[i].dados.length||t.dados.some((x,j)=>j%8<3&&x!==anterior.objetos[i].dados[j]))mudou=true
   }
   assert(mudou,'Sem mudança em '+id)
   if(objetos.expressao){
     const estaveis=objetos.map(t=>[t.dados.length,t.cores.length,t.indices.length])
     for(const eventos of [[],...quadros])objetos.expressao(eventos)
     assert.deepEqual(objetos.map(t=>[t.dados.length,t.cores.length,t.indices.length]),estaveis)
     for(const t of objetos)assert(t.dados.every(Number.isFinite)&&t.cores.every(Number.isFinite))
   }
 }
 console.log(id,r.nome,clipes.length+' clipes',quadros.length+' eventos')
}
