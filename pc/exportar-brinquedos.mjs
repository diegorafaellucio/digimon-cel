// OMOC02, OMOC03 e OMOC08 da edição USA. Despedida da fantasia, coral e brincadeiras.
// node pc/exportar-brinquedos.mjs [--verificar]
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-brinquedos.dat' : 'poses-brinquedos.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')
function gestos(id){
  if(id===0)return []
  if(id===70)return [46,47,48,49]
  if(id===122)return [29,30]
  if(id===123)return [29]
  if(id===138)return [28,31]
  if(id>=1&&id<=65&&![11,14,62].includes(id))return [25,13]
  return []
}
const assinatura=Buffer.from('BRQ1')
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const ints = (...v) => Buffer.from(Uint32Array.from(v).buffer)
const limite = 20_000_000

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
  for (const {quadros,copias,marco=999} of faixas.filter(Boolean)) {
    let rosto = 0
    for (const [t,q] of quadros.entries()) {
      if (!t || t===marco || copias.some(c => c[0]===t)) {
        const eventos = copias.filter(c => c[0]<=t && (t<marco||c[0]>=marco)).map(c => c.slice(1))
        if (objetos.palpebras) objetos.expressao(eventos)
        if (modo !== 1) rosto = expressao(m.tex,eventos,paleta,atlas)
      }
      expressoes.push(rosto)
      // Preservar o gesto. Só o deslocamento da arena é controlado à parte.
      
      rig.grupo.position.set(id===70||id===138?0:q[6],-q[7],id===70||id===138?0:-q[8])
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
const total = [0,0,0]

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
      if(contador!==255&&contador!==0)assert.deepEqual([contador,volta,q],[2,9,21]) // Andromon #13 repete duas vezes, mais do que a pausa de 30.
      
      assert(volta>=1&&volta<q&&q<=255)
      return [volta-1,q-1]
    }else if(tipo===3)p+=6
    else if(tipo===4)p+=2
    else throw Error('Comando de animação desconhecido')
  }
  return [0,0]
}

// Os índices dos atores não mudam, e cada ATC só carrega as suas faixas.
// Atores fora da condição do zíper não recebem animações de recusa.
const ciclos=Buffer.alloc(6*139), passos=Buffer.alloc(260*139)
if (salvo) assert(salvo.subarray(0,4).equals(assinatura))
for (const reg of lerDisco()) {
  const {id} = reg
  const canais=gestos(id)
  if(id>65&&!canais.length)continue
  const m = abrir(reg)
  const acao=m.clipes.find(c=>c.id===(id===138?28:2))
  if(acao) {
      const q=animacao(m,acao).quadros
      const l=repeticao(m,acao)
      const b=id*260
      assert(q.length<=64)
      passos.set([...l,q.length,0],b)
      for(const [i,u]of q.entries()){
          passos.writeInt16LE(Math.round(-u[8]*8),b+i*4+4)
          passos.writeInt16LE(Math.round(u[6]*8),b+i*4+6)
      }
  }
  if(!canais.length)continue
  const faixas=canais.map((num,i)=>{
    const c=m.clipes.find(c=>c.id===num)
    assert.ok(c)
    const f=animacao(m,c),l=repeticao(m,c)
    if(i<2)ciclos.set([l[0],l[1],f.quadros.length],id*6+3*i)
    total[Math.min(i,2)]++
    return f
  })
  if(id===70){
    const ultimo=faixas.pop(), a=faixas[2]
    const n=a.quadros.length; a.marco=n
    a.quadros.push(...ultimo.quadros)
    a.copias.push(...ultimo.copias.map(([q,...x])=>[n+q,...x]))
    assert.deepEqual(faixas.map(f=>f.quadros.length),[21,35,96])
  }
  while(faixas.length<3)faixas.push(null)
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
assert.deepEqual(total,[66,65,2]);assert.equal(atores,66)
const ritmo=new URL('ciclos-brinquedos.dat', destino)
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
console.log('poses-brinquedos.dat',atores,'atores · OMOC',total.join('/'),
  '· maior bloco',maior,'· bytes',bytes,'→',pos)



const caminho=new URL('passos-brinquedos.dat',destino)
if(salvo)assert(readFileSync(caminho).equals(passos))
else writeFileSync(caminho,passos)
