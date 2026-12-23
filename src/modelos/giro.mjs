// node src/modelos/giro.mjs [arquivo.mp4] [quadros] [meia-altura]
// Os shaders, a escultura e a animação são os mesmos do visor offline.
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {resolve,basename} from 'node:path'
import {mkdirSync} from 'node:fs'
import {endianness} from 'node:os'
import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {lerDisco,base} from './disco.mjs'
import {abrir,animacao} from './malha.mjs'
import {montar} from './cena.mjs'
import {esculpir} from './nise.mjs'
import {vertexShader,fragmentShader} from './cartoon.mjs'

const nome=process.argv[2]||'Drimogemon.mp4'
const total=Number(process.argv[3]||192), span=Number(process.argv[4]||255)
const width=1280,height=800,fps=24
if (nome!==basename(nome) || !/^.+\.mp4$/i.test(nome) || !Number.isSafeInteger(total) ||
    total<1 || !(span>0 && Number.isFinite(span))) {
  throw Error('Uso: node src/modelos/giro.mjs [nome.mp4] [quadros] [meia-altura]')
}
if (endianness()!=='LE') throw Error('O fluxo binário usa little-endian.')
const local=resolve(base,'local/modelos/giro')
mkdirSync(local,{recursive:true})
const destino=resolve(local,nome)
const modelo=abrir(lerDisco().find(q=>q.id===38))
const clip=animacao(modelo,modelo.clipes[0])
const rig=montar(modelo.ossos,esculpir(2,false),null)
rig.posar(clip.quadros[0]) // vincula os pivôs à pose de repouso
const partes=[]
rig.grupo.traverse(o=>{ if(o.isMesh && o.geometry.index.count) partes.push(o) })
const centro=new T.Vector3(0,136,75)
const lateral=span*width/height
const camera=new T.OrthographicCamera(-lateral,lateral,span,-span,.1,50000)
const {w,altura:h,rgba}=modelo.tex
const bytes=a=>Buffer.from(a.buffer,a.byteOffset,a.byteLength)
const matriz=m=>bytes(Float32Array.from(m.elements))
const geo=partes.map(o=>{
  const g=o.geometry, atr=g.attributes
  return {vert:atr.position.data, cor:atr.pigment.array, ind:g.index.array}
})
const meta=Buffer.from(JSON.stringify({width,height,fps,total,vertexShader,fragmentShader,w,h,
  partes:geo.map(g=>[g.vert.array.byteLength,g.cor.byteLength,g.ind.byteLength])}))
const tamanho=Buffer.alloc(4)
tamanho.writeUInt32LE(meta.length)
const py=spawn('python',['-B',resolve(base,'src/modelos/giro.py'),destino],{
  cwd:local,windowsHide:true,stdio:['pipe','inherit','inherit'],
  env:{...process.env,PYTHONPATH:resolve(base,'local/modelos/gl')}
})
const fim=once(py,'close')
let erro
py.stdin.on('error',e=>{erro=e})
async function enviar(blocos) {
  if(erro)throw erro
  // Uma cópia por quadro isola as poses do próximo passo de animação.
  if(!py.stdin.write(Buffer.concat(blocos))) await once(py.stdin,'drain')
}

try {
  await enviar([tamanho,meta,matriz(camera.projectionMatrix),bytes(rgba),
    ...geo.flatMap(g=>[bytes(g.vert.array),bytes(g.cor),bytes(g.ind)])])
  const versoes=geo.map(g=>g.vert.version)
  // Ajusta a taxa nominal (20 Hz) para um número inteiro de ciclos, sem
  // duplicar o último quadro da órbita nem cortar o último piscar.
  const n=clip.quadros.length
  const ciclos=Math.max(1,Math.round(total*20/(fps*n)))
  let eventosAnteriores=-1
  for(let k=0;k<total;k++){
    const fase=k/total, angulo=fase*2*Math.PI
    const f=(fase*ciclos*n)%n, i=Math.floor(f)
    const eventos=clip.copias.filter(e=>e[0]<=i)
    const trocar=eventosAnteriores!==eventos.length
    if(trocar){
      modelo.tex.atualizar(eventos.map(e=>e.slice(1)))
      const olho=eventos.filter(v=>v[3]===0).at(-1)?.[1]
      rig.piscar(olho===8264 ? .055 : olho===6216 ? .58 : 1)
      eventosAnteriores=eventos.length
    }
    rig.posar(clip.quadros[i],clip.quadros[(i+1)%n],f-i)
    rig.grupo.updateMatrixWorld(true)
    const giro=angulo-1.15, elevacao=.205+.085*Math.sin(angulo-.7)
    camera.position.setFromSphericalCoords(10000,Math.PI/2-elevacao,giro).add(centro)
    camera.lookAt(centro)
    camera.updateMatrixWorld()
    const flags=Buffer.alloc(1+partes.length)
    flags[0]=Number(trocar)
    const blocos=[flags,matriz(camera.matrixWorldInverse)]
    if(trocar) blocos.push(bytes(rgba))
    for(const [j,parte] of partes.entries()){
      const mv=camera.matrixWorldInverse.clone().multiply(parte.matrixWorld)
      blocos.push(matriz(mv),matriz(new T.Matrix3().getNormalMatrix(mv)))
      const v=geo[j].vert
      if(v.version!==versoes[j]){
        flags[j+1]=1
        versoes[j]=v.version
        blocos.push(bytes(v.array))
      }
    }
    await enviar(blocos)
  }
} finally {
  py.stdin.end()
  rig.liberar()
}
const [status]=await fim
if(status!==0)throw Error('Falha no renderizador OpenGL: '+status)
console.log(destino)
