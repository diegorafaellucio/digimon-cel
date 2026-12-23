// SLUS USA. O treinador oferece com #5. O parceiro mastiga com #8,
// alivia-se com #10 e assume as poses de fome #15 e urgência #16.
// node pc/exportar-cuidados.mjs [--verificar]
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const raiz = ['../','../../../','../../../../'].map(x=>new URL(x,aqui)).find(x=>existsSync(new URL("src/modelos/disco.mjs",x)))
const destino = new URL('recursos/dados/poses-cuidados.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')
const assinatura=Buffer.from('CUI1')
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const ints = (...v) => Buffer.from(Uint32Array.from(v).buffer)
const limite = 24_000_000

function abrirAtc(id, m, malhas) {
  const atc = readFileSync(resolve(pasta, 'atores', id+'.atc'))
  assert.equal(atc.toString('ascii',0,4), 'ATC1')
  const [ator,w,h,nt,na,np,n0,n1,n2] = Array.from({length:9}, (_,i) => atc.readUInt32LE(4+4*i))
  assert.deepEqual([ator,w,h,np], [id,m.tex.w,m.tex.altura,malhas.length])
  const paleta = new Map(Array.from({length:nt}, (_,i) => [atc.readUInt32LE(40+4*i), i]))
  const inicio = 40+4*nt
  const repouso = atc.subarray(inicio, inicio+w*h)
  let p = inicio + na*w*h + n0+n1+n2
  const pele = malhas.map(no => {
    const nv = atc.readUInt32LE(p), ni = atc.readUInt32LE(p+4), nf = atc.readUInt32LE(p+8)
    assert.deepEqual([nv,ni], [no.geometry.attributes.position.count,no.geometry.index.count])
    p += 12 + 40*nv + 2*ni
    const indices = Array.from({length:nf}, (_,i) => atc.readUInt16LE(p+2*i))
    p += nf*2
    // Evitar aplicar os movimentos a uma versão com partes trocadas.
    for (let i=0; i<12; i++)
      assert.equal(Math.fround(no.matrixWorld.elements[ordem[i]]), atc.readFloatLE(p+4*i))
    p += (48+12*nf)*(n0+n1+n2)
    return indices
  })
  assert.equal(p, atc.length)
  return {paleta, repouso, pele}
}

function expressao(tex, eventos, paleta, atlas) {
  tex.atualizar(eventos)
  const rgba = Buffer.from(tex.rgba.buffer)
  const mapa = Buffer.alloc(rgba.length/4)
  for (let i=0; i<mapa.length; i++) {
    const indice = paleta.get(rgba.readUInt32LE(i*4))
    assert.notEqual(indice, undefined, 'Cor ausente no ATC')
    mapa[i] = indice
  }
  const anterior = atlas.findIndex(a => a.equals(mapa))
  if (anterior >= 0) return anterior
  atlas.push(mapa)
  return atlas.length-1
}

function diferencas(mapa, repouso) {
  const trechos = []
  for (let i=0; i<mapa.length;) {
    if (mapa[i] === repouso[i]) { i++; continue }
    const pos = i++
    while (i<mapa.length && mapa[i] !== repouso[i]) i++
    trechos.push(ints(pos,i-pos), mapa.subarray(pos,i))
  }
  return Buffer.concat([ints(trechos.length/2), ...trechos])
}

function pose(no, indices) {
  const mat = Float32Array.from(ordem, i => no.matrixWorld.elements[i])
  assert(mat.every(Number.isFinite))
  if (!indices.length) return Buffer.from(mat.buffer)
  const dados = no.geometry.attributes.position.data.array
  const flex = new Int16Array(indices.length*6)
  for (const [j,v] of indices.entries()) {
    for (let i=0; i<6; i++) {
      const a = Math.round(dados[v*8+i] * (i<3 ? 32 : 32767))
      assert(Number.isFinite(a) && Math.abs(a)<=32768)
      flex[j*6+i] = Math.max(-32767, Math.min(32767,a))
    }
  }
  return Buffer.concat([Buffer.from(mat.buffer), Buffer.from(flex.buffer)])
}

function exportar(id, m, faixas) {
  const tamanhos=faixas.map(f=>f?.quadros.length||0)
  const {objetos,modo} = criar(id,m,id===0?2:1)
  const rig = montar(m.ossos, objetos, null)
  const inicial = animacao(m, m.clipes.find(c => c.id===0)).quadros[0]
  rig.posar(inicial)
  rig.grupo.updateMatrixWorld(true)
  const malhas = []
  rig.grupo.traverse(no => {
    if (no.isMesh && no.geometry.index.count) malhas.push(no)
  })
  const {paleta, repouso, pele} = abrirAtc(id,m,malhas)
  const atlas = [], expressoes = [], poses = []
  for (const {quadros,copias,marcas} of faixas.filter(Boolean)) {
    let rosto = 0
    for (const [t,q] of quadros.entries()) {
      if (marcas.includes(t) || copias.some(c => c[0]===t)) {
        const marco=marcas.findLast(n=>n<=t)
        const eventos = copias.filter(c => c[0]<=t && c[0]>=marco).map(c => c.slice(1))
        if (objetos.palpebras) objetos.expressao(eventos)
        if (modo !== 1) rosto = expressao(m.tex,eventos,paleta,atlas)
      }
      expressoes.push(rosto)
      // A origem do rig é a mesma do ATC, sem empurrar os pés no mapa.
      rig.grupo.position.set(q[6],-q[7],-q[8])
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      for (const [k,no] of malhas.entries()) poses.push(pose(no, pele[k]))
    }
  }
  rig.liberar()
  assert(atlas.length<=16)
  assert.equal(expressoes.length, tamanhos.reduce((s,x) => s+x, 0))
  const texturas = atlas.map(mapa => diferencas(mapa,repouso))
  const bloco = Buffer.concat([
    ints(id,malhas.length,...tamanhos,atlas.length),
    ...texturas, Buffer.from(expressoes), ...poses
  ])
  const porQuadro = pele.reduce((n,p) => n+48+12*p.length, 0)
  assert.equal(bloco.length,24+texturas.reduce((n,t)=>n+t.length,0)+expressoes.length*(1+porQuadro))
  assert(bloco.length <= limite)
  return bloco
}

// Conferir o conteúdo decodificado: duas versões da zlib podem gerar
// representações comprimidas diferentes do mesmo conjunto de poses.
const salvo = process.argv.includes('--verificar') ? readFileSync(destino) : null
const saida = [assinatura], grupos=[]
let pos = 4, atores = 0, bytes = 0, maior = 0
const total = new Map()

function repeticao({mmd,ossos},{inicio}){
  let p=inicio
  const ler=()=>{const x=mmd.readUInt16LE(p);p+=2;return x}
  const cab=ler(), n=cab&0x7fff
  p+=(ossos.length-1)*(cab&32768?18:12)
  let contador
  while(p<mmd.length){
    const op=ler(),tipo=op>>>12,q=op&4095
    if(tipo===1){contador=q&255;continue}
    if(!q||q>n)break
    if(tipo===0){
      while(mmd.readInt16LE(p)<0){
        const mask=ler()
        p+=2
        for(let b=0x4000;b>=64;b>>=1)if(mask&b)p+=2
      }
    }else if(tipo===2){
      const volta=ler()
      if(contador!==255&&contador!==0) return [0,0]
      assert(volta>=1&&volta<q&&q<=255)
      return [volta-1,q-1]
    }else if(tipo===3)p+=6
    else if(tipo===4)p+=2
    else throw Error('Comando de animação desconhecido')
  }
  return [0,0]
}


// Os gestos 11 e 12 já fazem parte dos bancos Kokatorimon e berço.
// A recusa 13 reutiliza OMOC02, exceto para Numemon e Monzaemon.
const ciclos=Buffer.alloc(66*18*6)
if (salvo) assert(salvo.subarray(0,4).equals(assinatura))
for (const reg of lerDisco()) {
  const {id}=reg
  if(id>65||id===62)continue
  const m=abrir(reg)
  const faixas=Array.from({length:3},()=>({quadros:[],copias:[],marcas:[]}))
  for(const num of (id===0?[5]:[8,10,11,12,13,15,16])){
    const clipe=m.clipes.find(c=>c.id===num)
    assert.ok(clipe)
    const f=animacao(m,clipe),l=repeticao(m,clipe)
    const reaproveitar=id!==0&&(num===11||num===12||num===13&&id!==11&&id!==14)
    const canal=num===8?0:num===10?1:2
    const {quadros,copias,marcas}=faixas[canal]
    const n=quadros.length
    assert(f.quadros.length>1&&f.quadros.length<256)
    const i=6*(18*id+num)
    ciclos.set([reaproveitar?255:201+canal,...l,f.quadros.length],i)
    if(reaproveitar)continue
    ciclos.writeUInt16LE(n,i+4)
    marcas.push(n)
    quadros.push(...f.quadros)
    copias.push(...f.copias.map(([q,...x])=>[n+q,...x]))
    assert(quadros.length<=512)
    total.set(num,(total.get(num)||0)+1)
  }
  try {
    const bloco = exportar(id,m,faixas)
    maior = Math.max(maior,bloco.length)
    // O mesmo movimento só ocupa um bloco se as poses, as expressões,
    // os índices de pele e os quadros codificados forem idênticos.
    const payload=bloco.subarray(4)
    const anterior=grupos.find(g=>g.payload.equals(payload))
    if(anterior) anterior.ids.push(id)
    else grupos.push({ids:[id],payload})
    bytes+=bloco.length
    atores++
  } catch (erro) {
    console.error('MMD',id,reg.codigo)
    throw erro
  }
}
assert.equal(atores,65)
assert.deepEqual([5,8,10,13,15,16].map(n=>total.get(n)),[1,64,64,2,64,64])
const ritmo=new URL('ciclos-cuidados.dat', destino)
if (salvo) assert(readFileSync(ritmo).equals(ciclos))
for (const {ids,payload} of grupos){
  const n=salvo?.readUInt32LE(pos)
  const cab=ints(ids.length,...ids)
  if(salvo)assert(salvo.subarray(pos+4,pos+4+cab.length).equals(cab))
  pos+=4+cab.length
  const comprimido=salvo?salvo.subarray(pos,pos+n):deflateSync(payload,{level:6})
  assert(inflateSync(comprimido,{maxOutputLength:limite}).equals(payload))
  if(!salvo)saida.push(ints(comprimido.length),cab,comprimido)
  pos+=comprimido.length
}
console.log('blocos distintos',grupos.length)
if (salvo) assert.equal(pos,salvo.length)
else {writeFileSync(destino,Buffer.concat(saida)); writeFileSync(ritmo,ciclos)}
console.log('poses-cuidados.dat',atores,'atores · cuidados',Object.fromEntries(total),
  '· maior bloco',maior,'· bytes',bytes,'→',pos)
