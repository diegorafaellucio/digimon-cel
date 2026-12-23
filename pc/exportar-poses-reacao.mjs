// node pc/exportar-poses-reacao.mjs [--verificar]
// REA1 + [u32 tamanho comprimido, u32 ator, zlib(bloco)] por ator.
// Bloco CUR1: ator, partes, n37, n40, n41, nAtlas, diferenças de textura,
// expressão por quadro, poses por quadro e parte com a pele do próprio ATC.
// Um canal ausente ocupa zero quadros. Não há empréstimos entre modelos.
import {readFileSync, writeFileSync} from 'node:fs'
import {deflateSync, inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
import {base, lerDisco} from '../src/modelos/disco.mjs'
import {abrir, animacao} from '../src/modelos/malha.mjs'
import {montar} from '../src/modelos/cena.mjs'
import {criar} from '../src/estudo/geometria.mjs'

const pasta = resolve(base, 'pc/recursos')
const destino = resolve(pasta, 'dados/poses-reacao.dat')
const movimentos = JSON.parse(readFileSync(resolve(pasta, 'dados/reacao-combate.json'), 'utf8'))
const canais = [37, 40, 41]
const assinatura = Buffer.from('REA1')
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
  const tamanhos = faixas.map(a => a?.quadros.length ?? 0)
  if (id===3) assert.deepEqual(tamanhos, [9,41,41])
  for (const i of [1,2])
    assert.equal(tamanhos[i], movimentos[id]?.[canais[i]]?.length ?? 0)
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
  for (const {quadros,copias} of faixas.filter(Boolean)) {
    let rosto = 0
    for (const [t,q] of quadros.entries()) {
      if (!t || copias.some(c => c[0]===t)) {
        const eventos = copias.filter(c => c[0]<=t).map(c => c.slice(1))
        if (objetos.palpebras) objetos.expressao(eventos)
        if (modo !== 1) rosto = expressao(m.tex,eventos,paleta,atlas)
      }
      expressoes.push(rosto)
      // O deslocamento XZ pertence à simulação, inclusive ao colidir.
      // O Y da raiz é zero na edição USA. As alturas das articulações
      // permanecem intactas, inclusive nos tombos e na recuperação.
      assert.equal(q[7], 0)
      q[6] = q[8] = 0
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
const saida = [assinatura]
let pos = 4, atores = 0, bytes = 0, maior = 0
const total = [0,0,0]
if (salvo) assert(salvo.subarray(0,4).equals(assinatura))
for (const reg of lerDisco()) {
  const {id} = reg
  if ([0,116,118].includes(id)) continue
  const m = abrir(reg)
  const faixas = canais.map((canal,i) => {
    const c = m.clipes.find(c => c.id===canal)
    if (!c) return null
    total[i]++
    return animacao(m,c)
  })
  if (!faixas.some(Boolean)) continue
  try {
    const bloco = exportar(id,m,faixas)
    maior = Math.max(maior,bloco.length)
    const n = salvo?.readUInt32LE(pos)
    if (salvo) assert.equal(salvo.readUInt32LE(pos+4),id)
    const comprimido = salvo ? salvo.subarray(pos+8,pos+8+n) : deflateSync(bloco,{level:6})
    assert(inflateSync(comprimido,{maxOutputLength:limite}).equals(bloco))
    if (!salvo) saida.push(ints(comprimido.length,id),comprimido)
    bytes += bloco.length
    pos += 8 + comprimido.length
    atores++
  } catch (erro) {
    console.error('MMD',id,reg.codigo)
    throw erro
  }
}
assert.deepEqual(total,[140,141,140])
if (salvo) assert.equal(pos,salvo.length)
else writeFileSync(destino,Buffer.concat(saida))
console.log('poses-reacao.dat',atores,'atores · 37/40/41',total.join('/'),
  '· maior bloco',maior,'· bytes',bytes,'→',pos)
