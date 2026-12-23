import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import { empacotar } from './malha.mjs'

export function montar(ossos, objetos, material, tracos = null) {
  const grupo = new T.Group(), juntas = []
  grupo.rotation.x = Math.PI
  let triangulos = 0
  for (const [obj, pai] of ossos) {
    const junta = new T.Group()
    juntas.push(junta)
    ;(pai < 0 ? grupo : juntas[pai]).add(junta)
    if (obj < 0) continue
    const { dados, indices, cores } = objetos[obj].dados ? objetos[obj] : empacotar(objetos[obj])
    const geo = new T.BufferGeometry()
    const buf = new T.InterleavedBuffer(dados, 8)
    geo.setAttribute('position', new T.InterleavedBufferAttribute(buf, 3, 0))
    geo.setAttribute('normal', new T.InterleavedBufferAttribute(buf, 3, 3))
    geo.setAttribute('uv', new T.InterleavedBufferAttribute(buf, 2, 6))
    if(cores) geo.setAttribute('pigment', new T.BufferAttribute(cores,4))
    geo.setIndex(new T.BufferAttribute(indices, 1))
    junta.add(new T.Mesh(geo, material))
    if (tracos) junta.add(new T.Mesh(geo, tracos))
    triangulos += indices.length / 3
  }
  const rad = Math.PI / 2048
  // A malha das costas passa por várias juntas do disco. Aplique pesos
  // graduais para que a pelagem fique contínua quando o focinho se inclina.
  // Na pose quadrúpede, guarde a rotação de repouso de cada osso e
  // recalcule apenas o comprimento de ligação até a nova articulação.
  const ajustes=[]
  let frente,olhos
  function vincular() {
    grupo.updateMatrixWorld(true)
    const v=new T.Vector3(),normal=new T.Vector3()
    const rest=juntas.map((j,i)=>{
      const m=j.matrixWorld.clone(),p=objetos.pivos[i]
      if(p) m.setPosition(p[1],p[2],p[0])
      return m
    })
    for(let i=0;i<juntas.length;i++){
      const [obj,pai]=ossos[i], j=juntas[i]
      if(pai<0)continue
      const coord=new T.Vector3().setFromMatrixPosition(rest[i]).applyMatrix4(rest[pai].clone().invert())
      ajustes[i]=coord.clone().sub(j.position)
      j.position.copy(coord)
      if(obj<0)continue
      const inv=rest[i].clone().invert(),b=objetos[obj].dados
      if(obj===1){
        frente=Float32Array.from({length:objetos[obj].skin},(_,k)=>b[8*k])
        olhos=objetos[obj].blink.map(i=>{
          const [x,y,z]=b.slice(i*8,i*8+3)
          const sinal=Math.sign(y)
          const alvo=new T.Vector3(y-sinal*5,204+(z-204)*.035-.06*(x-155),x).applyMatrix4(inv)
          return [i,new T.Vector3(y,z,x).applyMatrix4(inv),alvo]
        })
      }
      for(let k=0;k<b.length;k+=8){
        v.set(b[k+1],b[k+2],b[k]).applyMatrix4(inv).toArray(b,k)
        normal.set(b[k+4],b[k+5],b[k+3]).transformDirection(inv).toArray(b,k+3)
      }
      j.children[0].geometry.getAttribute('position').data.needsUpdate=true
    }
  }
  const pele=objetos[1]?.skin
  let base,bind,blend,buf
  const weights=pele?new Float32Array(pele*5):null
  const point=new T.Vector3(),normal=new T.Vector3(),m=new T.Matrix4(),q=new T.Matrix3()
  function deformar(){
    grupo.updateMatrixWorld(true)
    const skull=juntas[3].matrixWorld
    const bones=[3,2,18,19,5].map(i=>juntas[i].matrixWorld)
    if(!bind) {
      buf=juntas[3].children[0].geometry.attributes.position.data
      base=buf.array.slice(0,pele*8)
      bind=bones.map(b=>b.clone().invert().multiply(skull))
      blend=bind.map(()=>new T.Matrix4())
      for(let i=0;i<pele;i++){
        const u=frente[i]
        const amount=(x,l,h)=>{ const k=Math.max(0,Math.min(1,(x-l)/(h-l)));return k*k*(3-2*k) }
        const a=amount(u,12,93),b=amount(u,-133,-20),c=amount(u,-200,-127)
        const jaw=objetos[1].jaw[i]||0
        weights.set([a-jaw,b-a,c-b,1-c,jaw],i*5)
      }
    }
    const inv=skull.clone().invert()
    bones.forEach((b,j)=>blend[j].multiplyMatrices(inv,b).multiply(bind[j]))
    for(let i=0;i<pele;i++){
      if(weights[i*5]===1) continue
      const j=i*8
      m.elements.fill(0)
      for(let k=0;k<5;k++){
        const weight=weights[i*5+k]
        if(!weight) continue
        const tr=blend[k].elements
        for(let l=0;l<16;l++)m.elements[l]+=tr[l]*weight
      }
      m.elements[15]=1
      point.fromArray(base,j).applyMatrix4(m).toArray(buf.array,j)
      normal.fromArray(base,j+3).applyMatrix3(q.setFromMatrix4(m)).normalize().toArray(buf.array,j+3)
    }
    buf.needsUpdate=true
  }
  function posar(a, b = a, peso = 0) {
    juntas.forEach((junta, i) => {
      const ler = k => a[i * 9 + k] * (1 - peso) + b[i * 9 + k] * peso
      junta.scale.set(ler(0) / 4096, ler(1) / 4096, ler(2) / 4096)
      junta.rotation.set(ler(3) * rad, ler(4) * rad, ler(5) * rad, 'XYZ')
      if(objetos.cauda&&ossos[i][0]===17)junta.rotateZ(-.415)
      if (i) junta.position.set(ler(6), ler(7), ler(8))
      if(ajustes[i])junta.position.add(ajustes[i])
    })
    if(objetos.pivos && !ajustes.length)vincular()
    if(pele)deformar()
    if(objetos.costurar){ grupo.updateMatrixWorld(true); objetos.costurar(juntas) }
  }
  function liberar() {
    const geos = new Set()
    grupo.traverse(no => { if (no.isMesh) geos.add(no.geometry) })
    geos.forEach(g => g.dispose())
    grupo.removeFromParent()
  }
  const cabeca=objetos[1]
  let anterior=1
  function piscar(estado){
    if(!cabeca?.blink?.length || anterior===estado) return
    const attr=juntas[ossos.findIndex(o=>o[0]===1)].children[0].geometry.getAttribute('position')
    const v=new T.Vector3()
    for(const [i,aberto,fechado] of olhos??[]) {
      v.lerpVectors(fechado,aberto,estado)
      attr.setXYZ(i,v.x,v.y,v.z)
    }
    attr.data.needsUpdate=true
    anterior=estado
  }
  return { grupo, posar, liberar, triangulos, piscar }
}
