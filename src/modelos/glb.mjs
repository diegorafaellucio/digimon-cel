// glTF 2.0 com os objetos rígidos nas articulações originais e textura RGBA interna.
import { deflateSync, crc32 } from 'node:zlib'
import { Euler, Quaternion } from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import { empacotar } from './malha.mjs'

function inteiro(n, be = false) {
  const b = Buffer.alloc(4)
  if (be) b.writeUInt32BE(n)
  else b.writeUInt32LE(n)
  return b
}
export function png({ w, altura, rgba }) {
  const bloco = (nome, dados) => {
    const b = Buffer.concat([Buffer.from(nome), dados])
    return Buffer.concat([inteiro(dados.length, true), b, inteiro(crc32(b), true)])
  }
  const cab = Buffer.concat([inteiro(w,true), inteiro(altura,true), Buffer.from([8,6,0,0,0])])
  const passo = w * 4, pixels = Buffer.alloc((passo + 1) * altura)
  for (let i = 0; i < altura; i++) {
    pixels.set(rgba.subarray(i * passo, i * passo + passo), i * (passo + 1) + 1)
  }
  return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]), bloco('IHDR',cab),
                        bloco('IDAT',deflateSync(pixels)), bloco('IEND',Buffer.alloc(0))])
}
function alinhar(b, c = 0) {
  return Buffer.concat([b, Buffer.alloc((4 - b.length % 4) % 4, c)])
}
export function exportar(nome, modelo, objetos, { quadros, copias }, modo = 0) {
  const partes = [], bufferViews = [], accessors = []
  let byteLength = 0
  function incluir(bytes, extras = {}) {
    const id = bufferViews.length
    bufferViews.push({buffer:0, byteOffset:byteLength, byteLength:bytes.byteLength, ...extras})
    const b = alinhar(Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength))
    partes.push(b)
    byteLength += b.length
    return id
  }
  function atributo(bufferView, byteOffset, type, count, extras={}) {
    return accessors.push({bufferView,byteOffset,componentType:5126,count,type,...extras})-1
  }
  const meshes = objetos.map((faces, id) => {
    const { dados, indices, cores } = faces.dados ? faces : empacotar(faces)
    const min = [Infinity,Infinity,Infinity], max = [-Infinity,-Infinity,-Infinity]
    for(let i=0;i<dados.length;i+=8) for(let k=0;k<3;k++) {
      min[k]=Math.min(min[k],dados[i+k])
      max[k]=Math.max(max[k],dados[i+k])
    }
    const view = incluir(dados, {byteStride:32,target:34962})
    const vertices = dados.length / 8
    const attributes = {
      POSITION:atributo(view,0,'VEC3',vertices,{min,max}),
      NORMAL:atributo(view,12,'VEC3',vertices),
      TEXCOORD_0:atributo(view,24,'VEC2',vertices)
    }
    const primitives=[]
    function triangulos(lista,material,attrs){
      if(!lista.length)return
      const idx=atributo(incluir(lista,{target:34963}),0,'SCALAR',lista.length,{componentType:5123})
      primitives.push({attributes:attrs,indices:idx,material})
    }
    if(!modo||!cores)triangulos(indices,0,attributes)
    else {
      // glTF espera COLOR_0 linear. O quarto canal da escultura controla
      // o brilho no visor e nunca deve ser interpretado como transparência.
      const linear=v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4
      const atlas=[],solido=[]
      for(let i=0;i<indices.length;i+=3){
        const lista=modo===1||cores[4*indices[i]+3]<0?solido:atlas
        lista.push(indices[i],indices[i+1],indices[i+2])
      }
      triangulos(new Uint16Array(atlas),0,attributes)
      if(solido.length){
        const cor=new Float32Array(vertices*3)
        for(let i=0;i<vertices;i++)if(modo===1||cores[4*i+3]<0){
          for(let j=0;j<3;j++)cor[3*i+j]=linear(Math.max(0,Math.min(1,cores[4*i+j])))
        }
        const COLOR_0=atributo(incluir(cor,{target:34962}),0,'VEC3',vertices)
        triangulos(new Uint16Array(solido),1,{...attributes,COLOR_0})
      }
    }
    return {name:nome+'_'+id,primitives}
  })
  const nodes = [{name:nome, rotation:[1,0,0,0], scale:[.01,.01,.01]}]
  const anim = {name:'Animação 00', channels:[], samplers:[]}
  const tempos = Float32Array.from(quadros, (_,i)=>i/20)
  const input = atributo(incluir(tempos),0,'SCALAR',tempos.length,{min:[0],max:[tempos.at(-1)]})
  const rad = Math.PI/2048
  modelo.ossos.forEach(([obj, pai], i) => {
    const node = nodes.length
    const novo = {name:'Bone_' + i}
    if(obj>=0) novo.mesh = obj
    nodes.push(novo)
    ;(nodes[pai+1].children ??= []).push(node)
    const tracks={translation:[],rotation:[],scale:[]}
    for(const q of quadros) {
      const k = i*9
      const rot = new Quaternion().setFromEuler(new Euler(q[k+3]*rad,q[k+4]*rad,q[k+5]*rad,'XYZ'))
      tracks.rotation.push(rot.toArray())
      tracks.translation.push(i ? [q[k+6],q[k+7],q[k+8]] : [0,0,0])
      tracks.scale.push([q[k]/4096,q[k+1]/4096,q[k+2]/4096])
    }
    for(const [path, values] of Object.entries(tracks)) {
      novo[path] = values[0]
      if(!values.some(v=>v.some((x,j)=>x!==values[0][j]))) continue
      const fmt = path==='rotation'?'VEC4':'VEC3'
      const output = atributo(incluir(new Float32Array(values.flat())),0,fmt,values.length)
      const sampler = anim.samplers.push({input,output,interpolation:'LINEAR'})-1
      anim.channels.push({sampler,target:{node,path}})
    }
  })
  modelo.tex.atualizar(copias.filter(v=>v[0]===0).map(v=>v.slice(1)))
  const img = incluir(png(modelo.tex))
  const gltf = {
    asset:{version:'2.0',generator:'Digimon World Cel'}, scene:0, scenes:[{nodes:[0]}],
    nodes, meshes, animations:[anim], accessors, bufferViews, buffers:[{byteLength}],
    images:[{mimeType:'image/png', bufferView:img}],
    textures:[{source:0,sampler:0}], samplers:[{magFilter:9728,minFilter:9728,wrapS:33071,wrapT:33071}],
    materials:[{alphaMode:'MASK',alphaCutoff:.45,pbrMetallicRoughness:{
      baseColorTexture:{index:0},metallicFactor:0,roughnessFactor:1
    }}]
  }
  if(modo)gltf.materials.push({
    name:'Pigmentos',pbrMetallicRoughness:{metallicFactor:0,roughnessFactor:.61}
  })
  const cab = alinhar(Buffer.from(JSON.stringify(gltf)), 32)
  return Buffer.concat([Buffer.from('glTF'),inteiro(2),inteiro(28+cab.length+byteLength),
    inteiro(cab.length),Buffer.from('JSON'),cab,inteiro(byteLength),inteiro(0x004e4942),...partes])
}

