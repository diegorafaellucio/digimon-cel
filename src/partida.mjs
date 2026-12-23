// Compila a malha local do visor para o renderizador da partida. A animação,
// a câmera e os texels continuam vindo do console durante cada quadro.
import { lerDisco, base } from './modelos/disco.mjs'
import { abrir, animacao } from './modelos/malha.mjs'
import { montar } from './modelos/cena.mjs'
import { resolve } from 'node:path'
import { mkdirSync, writeFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const previa = process.argv.includes('--estudo')
const {criar}=await import(previa?'./estudo/geometria.mjs':'./modelos/catalogo.mjs')
const pasta = resolve(base, previa?'local/cel4':'local/partida')
mkdirSync(pasta, {recursive:true})
const partes=[Buffer.from('DWA2')]
function ints(...valores){partes.push(Buffer.from(Uint32Array.from(valores).buffer))}
function reais(...valores){partes.push(Buffer.from(Float32Array.from(valores).buffer))}
const byte = x => Math.round(Math.min(1,Math.max(0,x))*255)
const modelos=lerDisco()
ints(modelos.length)
const modos=[0,0,0]
for(const registro of modelos){
  const m=abrir(registro),id=registro.id
  const {objetos,modo}=criar(id,m,1)
  modos[modo]++
  const pivos=!!objetos.pivos
  const basePose=animacao(m,m.clipes[0]).quadros[0]
  const frente=pivos?Float32Array.from({length:objetos[1].skin},(_,i)=>objetos[1].dados[i*8]):[]
  // montar aplica o mesmo ajuste de pivôs da escultura usado no visor.
  const rig=pivos?montar(m.ossos,objetos,null):null
  rig?.posar(basePose)
  rig?.grupo.updateMatrixWorld(true)
  const juntas=[],filhos=new Map()
  if(pivos) for(const [,pai] of m.ossos){
    const p=pai<0?rig.grupo:juntas[pai]
    const n=filhos.get(pai)||0
    juntas.push(p.children.filter(o=>o.isGroup)[n])
    filhos.set(pai,n+1)
  }
  ints(id,modo,m.ossos.length,frente.length)
  if(frente.length){
    for(const n of [3,2,18,19,5]){
      const b=juntas[n].matrixWorld.clone().invert().multiply(juntas[3].matrixWorld).elements
      reais(...[0,4,8,1,5,9,2,6,10,12,13,14].map(i=>b[i]))
    }
    const suavizar=(u,l,h)=>{const k=Math.min(1,Math.max(0,(u-l)/(h-l)));return k*k*(3-2*k)}
    const pesos=new Float32Array(frente.length*5)
    frente.forEach((u,i)=>{
      const a=suavizar(u,12,93), b=suavizar(u,-133,-20), c=suavizar(u,-200,-127)
      const boca=objetos[1].jaw[i]||0
      pesos.set([a-boca,b-a,c-b,1-c,boca],i*5)
    })
    partes.push(Buffer.from(pesos.buffer))
  }
  for(const [osso,[obj,pai]] of m.ossos.entries()){
    const {dados=[],cores,indices=[]}=objetos[obj]??{}
    const n=dados.length/8
    assert(n<65536 && indices.length%3===0 && indices.every(i=>i<n))
    const pontos=new Map()
    for(const face of m.objetos[obj]??[])for(const p of face){
      const v=p.slice(0,3)
      pontos.set(v.join(','),v)
    }
    ints(pai+1,n,indices.length,pontos.size)
    reais(...(pivos?juntas[osso].position.toArray().map((x,i)=>x-basePose[9*osso+6+i]):[0,0,0]))
    for(const p of pontos.values())reais(...p)
    const buf=Buffer.alloc(n*24)
    for(let i=0;i<n;i++){
      const o=24*i,q=8*i,k=4*i
      for(let j=0;j<3;j++){
        const x=dados[q+j], nx=dados[q+j+3]
        assert(Number.isFinite(x) && Number.isFinite(nx))
        buf.writeFloatLE(x,o+4*j)
        buf.writeInt8(Math.round(Math.min(1,Math.max(-1,nx))*127),o+12+j)
      }
      const u=dados[q+6]*m.tex.w-.5,v=dados[q+7]*m.tex.altura-.5
      const paleta=Math.floor((v+.001)/128)
      const solido=modo===1 || (modo===2 && cores?.[k+3]<0) || paleta>=m.tex.n
      buf[o+15]=solido?255:paleta
      buf.writeUInt16LE(solido?0:Math.max(0,Math.round(128*u)),o+16)
      buf.writeUInt16LE(solido?0:Math.max(0,Math.round(128*(v-128*paleta))),o+18)
      for(let j=0;j<4;j++)buf[o+20+j]=byte(Math.abs(cores?.[k+j]??(j===3?.18:1)))
      if(modo===2 && !solido) buf[o+20]=Math.round(cores[k])
      // Em DWA2 o terceiro canal de uma face com TIM não é uma cor.
      // Guardar a família para distinguir as tintas da versão 4 em jogo.
      if(previa && modo===2 && !solido)buf[o+22]=id
    }
    partes.push(buf,Buffer.from(Uint16Array.from(indices).buffer))
  }
  rig?.liberar()
}
const saida=Buffer.concat(partes)
writeFileSync(resolve(pasta,previa?'atores4.bin':'atores.bin'),saida)
console.log({total:modelos.length,modos,bytes:saida.byteLength})
