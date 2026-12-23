// Dynamite Kick (44 e 48). Cada espécie usa uma única versão do chute.
// node pc/exportar-chute.mjs [--verificar]
// Lê o disco USA local, nunca durante a partida. O canal de combate é
// 46 + posição sem compactar os 16 campos. Não deduzir do nome do modelo.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {pathToFileURL} from 'node:url'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../../'].map(s=>new URL(s,aqui))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const destino=new URL('recursos/dados/poses-chute.dat',aqui)
const ler=nome=>JSON.parse(readFileSync(new URL('recursos/dados/'+nome,aqui),'utf8'))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {montar}=await import(new URL('src/modelos/cena.mjs',raiz))
const {criar}=await import(new URL('src/estudo/geometria.mjs',raiz))
const assinatura=Buffer.from('KCK1')
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const ints = (...v) => Buffer.from(Uint32Array.from(v).buffer)
const limite = 20_000_000

function abrirAtc(id, m, malhas) {
  const atc = readFileSync(new URL('recursos/atores/'+id+'.atc',aqui))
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

export function exportar(id, m, faixa) {
  const faixas = [null,null,faixa]
  const tamanhos=faixas.map(f=>f?.quadros.length||0)
  const {objetos,modo} = criar(id,m,1)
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
  const {quadros,copias}=faixa
  let rosto=0
  for (const [t,q] of quadros.entries()) {
    if (t===0 || copias.some(c=>c[0]===t)) {
      const eventos=copias.filter(c=>c[0]<=t).map(c=>c.slice(1))
      if (objetos.palpebras) objetos.expressao(eventos)
      if (modo !== 1) rosto=expressao(m.tex,eventos,paleta,atlas)
    }
    expressoes.push(rosto)
    // O avanço da raiz é responsabilidade da física em combate.
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    for (const [k,no] of malhas.entries()) poses.push(pose(no,pele[k]))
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

// Só compartilhar se todas as matrizes, peles e expressões baterem.
export function agrupar(grupos,id,bloco) {
  assert.equal(bloco.readUInt32LE(0),id)
  const payload=bloco.subarray(4)
  const anterior=grupos.find(g=>g.payload.equals(payload))
  if(anterior) anterior.ids.push(id)
  else grupos.push({ids:[id],payload})
}

// Conferir o conteúdo decodificado. A compressão pode variar com a zlib.
export function finalizarBanco(destino,assinatura,grupos,salvo) {
  const saida=[assinatura]
  let pos=4
  if (salvo) assert(salvo.subarray(0,4).equals(assinatura))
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
  else writeFileSync(destino,Buffer.concat(saida))
  return pos
}

if (import.meta.main ?? (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url)) {
  const salvo = process.argv.includes('--verificar') ? readFileSync(destino) : null
  const grupos=[]
  let atores = 0, bytes = 0, maior = 0
  const {especies}=ler('combate.json')
  const tabela=[], porTecnica=new Map([[44,0],[48,0]])
  for (const reg of lerDisco()) {
    const {id}=reg
    const golpes=especies[id]?.golpes
    const chutes=golpes?.filter(g=>porTecnica.has(g)) ?? []
    if (!chutes.length) continue
    // Uma entrada KCK1 por espécie. Falhar se o mesmo ator exigir duas poses.
    assert.equal(chutes.length,1,'Mais de um chute no repertório de '+id)
    const [golpe]=chutes
    porTecnica.set(golpe,porTecnica.get(golpe)+1)
    const canal=46+golpes.indexOf(golpe)
    const m=abrir(reg)
    const c=m.clipes.find(clip=>clip.id===canal)
    assert(c, 'MMD sem clipe '+canal+' do ator '+id)
    const faixa=animacao(m,c)
    const n=faixa.quadros.length
    assert(n>=(golpe===44 ? 14 : 26) && n<=512)
    tabela.push([id,canal,n])
    // O canal 2 do ATC contém o 46. O guardião 148 também o tem
    // na Mansão. O 47 de EIGA já está no suplemento de Ninjamon.
    if (canal===46) {
      const a=readFileSync(new URL('recursos/atores/'+id+'.atc',aqui))
      assert.equal(a.readUInt32LE(36),n)
      continue
    }
    if (id===175) {
      assert.deepEqual([canal,n],[47,31])
      continue
    }
    try {
      const bloco=exportar(id,m,faixa)
      maior=Math.max(maior,bloco.length)
      agrupar(grupos,id,bloco)
      bytes+=bloco.length
      atores++
      console.log(id,reg.codigo,'clipe',canal,'amostras',n,'bytes',bloco.length)
    } catch (erro) {
      console.error('MMD',id,reg.codigo)
      throw erro
    }
  }
  assert.deepEqual([...porTecnica],[[44,40],[48,5]])
  assert.equal(atores,27)
  assert.equal(tabela.length,45)
  assert.deepEqual(tabela,ler('clipes-chute.json'))
  const pos=finalizarBanco(destino,assinatura,grupos,salvo)
  console.log('poses-chute.dat',atores,'gestos adicionais',
    '· maior bloco',maior,'· bytes',bytes,'→',pos)
}
