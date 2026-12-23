// node local/pc/poses-patamon.mjs [--verificar]
// GIAS03, Patamon 151 em CHDAT/MMD5/EPAT.MMD da cópia USA.
// PAT1 + u32 id + FaixasExtras::bloco(m, dados, false, false).
// Os canais são 4 (correr), 28 (gesto) e 0 (espera) do próprio figurante.
import {existsSync, readFileSync, writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const aqui = new URL('.', import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs', aqui))
const base = new URL(instalado ? '../' : '../../', aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-patamon.dat' : 'poses-patamon.dat', aqui)
const faces = new URL(instalado ? 'recursos/dados/faces-patamon.dat' : 'faces-patamon.dat', aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs', base))
const {abrir, animacao} = await import(new URL('src/modelos/malha.mjs', base))
const {montar} = await import(new URL('src/modelos/cena.mjs', base))
const {criar} = await import(new URL('src/estudo/geometria.mjs', base))

const id = 151, canais = [4, 28, 0]
const ator = lerDisco().find(a => a.id === id)
assert.equal(ator.codigo, 'EPAT')
assert.equal(ator.nome, 'Patamon')
const m = abrir(ator)
assert.equal(m.ossos.length, 23)

// Os comandos MMD usam contagem iniciada em 1. Conferir também a
// repetição no quadro terminal, ignorada na prévia estática de malha.mjs.
function eventos(clipe, faixa) {
  let p = clipe.inicio
  const espiar = () => m.mmd.readUInt16LE(p)
  const ler = () => { const v = espiar(); p += 2; return v }
  const cab = ler(), n = cab & 0x7fff
  assert.equal(n, faixa.quadros.length)
  p += (m.ossos.length - 1) * ((cab & 0x8000) ? 18 : 12)
  const sons = [], copias = [], repeticoes = []
  for (let q = 1; q <= n; q++) {
    if (espiar() >>> 12 === 1) repeticoes.push([q, ler() & 4095])
    while ((espiar() & 4095) === q) {
      const op = ler() >>> 12
      if (op === 0) {
        while (espiar() & 0x8000) {
          const mascara = ler()
          assert((mascara & 63) < m.ossos.length && ler() > 0)
          for (let b = 0x4000; b >= 0x40; b >>= 1) if (mascara & b) ler()
        }
      } else if (op === 2) repeticoes.push([q, ler()])
      else if (op === 3) copias.push([q-1, ler(), ler(), ler()])
      else if (op === 4) sons.push([q, ler()])
      else assert.fail('Comando MMD inesperado: ' + op)
    }
  }
  assert.equal(espiar(), 0)
  assert.deepEqual(copias, faixa.copias)
  assert.deepEqual(repeticoes, clipe.id === 28 ? [] : [[1, 255], [n, 1]])
  const esperados = clipe.id === 28
    ? [[10,258], ...Array.from({length:10}, (_,i) => [15+4*i, 267])]
    : clipe.id === 4 ? [[13,267]] : []
  assert.deepEqual(sons, esperados)
  console.log('Canal', clipe.id, '· quadro/efeito', JSON.stringify(sons),
              '· repetições', JSON.stringify(repeticoes))
}

const faixas = canais.map(n => {
  const clipe = m.clipes.find(c => c.id === n)
  assert(clipe)
  const faixa = animacao(m, clipe)
  eventos(clipe, faixa)
  return faixa
})
const tamanhos = faixas.map(f => f.quadros.length)
assert.deepEqual(tamanhos, [15, 59, 17])
assert.deepEqual(faixas[1].copias, [
  [0,3072,2080,1032], [0,5672,1048,48], [12,1576,1048,48], [54,5672,1048,48],
])
assert.deepEqual(faixas[0].quadros.map(q => q[8]),
  [0,5,-85,-220,-340,-450,-505,-560,-612.5,-665,-697.5,-730,-715,-707.5,-700])

const {objetos, modo} = criar(id, m, 1)
assert.equal(modo, 1)
const rig = montar(m.ossos, objetos, null)
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const inteiros = (...v) => Buffer.from(Uint32Array.from(v).buffer)
const matriz = no => Float32Array.from(ordem, i => no.matrixWorld.elements[i])
rig.posar(faixas[2].quadros[0])
rig.grupo.updateMatrixWorld(true)
const partes = []
rig.grupo.traverse(no => {
  if (no.isMesh && no.geometry.index.count) partes.push(no)
})

// O 151.atc usa pigmentos nos vértices. Não tem atlas, pele variável
// nem expressões de textura. Conferir os vértices, as faces, o pivô de
// repouso e a ausência de índices flexíveis de cada uma das 21 peças.
const atc = readFileSync(new URL('pc/recursos/atores/151.atc', base))
assert.equal(atc.toString('ascii', 0, 4), 'ATC1')
const [atorAtc,w,h,nt,na,np,n0,n1,n2] = Array.from({length:9}, (_,i) => atc.readUInt32LE(4+i*4))
assert.deepEqual([atorAtc,w,h,nt,na,np,n0], [id,m.tex.w,m.tex.altura,0,0,partes.length,17])
assert.equal(np, 21)
let p = 40+n0+n1+n2
const repouso = []
for (const no of partes) {
  const nv = atc.readUInt32LE(p), ni = atc.readUInt32LE(p+4), nf = atc.readUInt32LE(p+8)
  assert.deepEqual([nv,ni,nf], [no.geometry.attributes.position.count,no.geometry.index.count,0])
  p += 12
  const v = no.geometry.attributes.position.data.array
  for (let i=0; i<nv; i++) {
    for (let j=0; j<6; j++) assert.equal(v[8*i+j], atc.readFloatLE(p+40*i+4*j))
    assert.equal(atc[p+40*i+36], 255)
  }
  p += 40*nv
  assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+ni*2)))
  p += ni*2
  assert(Buffer.from(matriz(no).buffer).equals(atc.subarray(p,p+48)))
  repouso.push(atc.subarray(p,p+48*n0))
  p += 48*(n0+n1+n2)
}
assert.equal(p, atc.length)

const poses = []
for (const [k,{quadros}] of faixas.entries()) {
  const distintas = new Set()
  for (const [i,q] of quadros.entries()) {
    assert.equal(q[7], 0)
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    const quadro = Buffer.concat(partes.map((no, j) => {
      const mat = matriz(no)
      // A corrida (4) avança 700 unidades por ciclo sob controle do
      // roteiro. O gesto (28) mantém a oscilação local da raiz em X e Z.
      mat[3] += q[6]
      if (canais[k] !== 4) mat[11] -= q[8]
      assert(mat.every(Number.isFinite))
      const bloco = Buffer.from(mat.buffer)
      if (canais[k] === 0) assert(bloco.equals(repouso[j].subarray(i*48,i*48+48)))
      return bloco
    }))
    distintas.add(quadro.toString('base64'))
    poses.push(quadro)
  }
  assert(distintas.size > 1)
  console.log('Canal', canais[k], '· quadros', quadros.length, '· poses distintas', distintas.size)
}
rig.liberar()

const total = tamanhos.reduce((a,b) => a+b, 0)
const dados = Buffer.concat([
  Buffer.from('PAT1'), inteiros(id,np,...tamanhos,0), Buffer.alloc(total), ...poses,
])
assert.equal(dados.length, 28 + total * (1 + np*48))

// PFE1 é independente de PAT1. Depois da assinatura vêm cinco u32 LE:
// ator, parte, número de vértices da parte, primeiro vértice e quantidade.
// Em seguida, duas séries contíguas de "quantidade" registros [i16;6] LE.
// Na renderização do canal 28, imediatamente antes de girar p e n, usar
// esses atributos no lugar de parte.base[vertice] dentro do intervalo.
// XYZ local / 32 e normal / 32767. Usar a segunda série quando o índice
// de quadro (base 0) estiver em 12..54 exclusivo. Nos canais 0 e 4 o
// próprio ATC já contém o rosto correto. Preservar pigmentos e UV.
function expressoes() {
  const parte = 1
  const v = objetos[parte].dados, base = v.slice(), n = v.length / 8
  assert.equal(n, 12984)
  assert.equal(partes[parte].geometry.attributes.position.data.array, v)
  function rosto(q) {
    const ev = faixas[1].copias.filter(c => c[0] <= q).map(c => c.slice(1))
    objetos.expressao(ev)
    const a = v.slice()
    // A preparação da malha original recalcula normais degeneradas. Nas
    // áreas imóveis, mantê-las exatamente como vieram do arquivo ATC.
    for (let j=0; j<a.length; j+=8) {
      if (a[j] === base[j] && a[j+1] === base[j+1] && a[j+2] === base[j+2])
        a.set(base.subarray(j+3,j+6), j+3)
    }
    return a
  }
  const olhar = rosto(0), voz = rosto(12)
  assert.deepEqual(rosto(54), olhar)
  const indices = []
  for (let j=0; j<base.length; j++)
    if (base[j] !== olhar[j] || base[j] !== voz[j]) indices.push(j>>3)
  const inicio = indices[0], quantidade = indices.at(-1) + 1 - inicio
  assert(inicio >= 0 && quantidade && inicio+quantidade <= n)
  function codificar(a) {
    const s = Buffer.alloc(quantidade * 12)
    for (let i=0; i<quantidade; i++) for (let j=0; j<6; j++) {
      const escala = j<3 ? 32 : 32767
      const f = a[(inicio+i)*8+j]
      const q = Math.round(f*escala)
      assert(Number.isFinite(q) && Math.abs(q) <= 32767)
      s.writeInt16LE(q, i*12+j*2)
      assert(Math.abs(f - s.readInt16LE(i*12+j*2)/escala) <= .5/escala)
    }
    return s
  }
  const a = codificar(olhar), b = codificar(voz)
  assert(!a.equals(b))
  console.log('PFE1 · parte', parte, '· início', inicio, '· vértices por série', quantidade)
  return Buffer.concat([Buffer.from('PFE1'), inteiros(id,parte,n,inicio,quantidade), a, b])
}
const deformacoes = expressoes()
if (process.argv.includes('--verificar')) {
  assert(readFileSync(destino).equals(dados))
  assert(readFileSync(faces).equals(deformacoes))
} else {
  writeFileSync(destino, dados)
  writeFileSync(faces, deformacoes)
}
console.log('PAT1 · EPAT.MMD', id, '· partes', np, '· bytes', dados.length)
