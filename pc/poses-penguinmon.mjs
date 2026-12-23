// node local/pc/poses-penguinmon.mjs [--verificar]
// Gelo de FRZL15. Seção 206 eventos 6 e 10 de DG.SCN, opcode 78.
// PEN1, id 57 e FaixasExtras::bloco(m,d,false,false). A corrida (4)
// avança 840 unidades, a marcha (2) 440, a espera (0) não sai do lugar.
// Todos repetem em n-1 ticks. Usar q começando em 0. Passos 267 em
// q=2 e 12 nos canais 4 e 2. A posição no chão é dada pelo roteiro.
import assert from 'node:assert/strict'
import {existsSync, readFileSync, writeFileSync} from 'node:fs'

const aqui = new URL('.', import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs', aqui))
const base = new URL(instalado ? '../' : '../../', aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-penguinmon.dat' : 'poses-penguinmon.dat', aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs', base))
const {abrir, animacao} = await import(new URL('src/modelos/malha.mjs', base))
const {montar} = await import(new URL('src/modelos/cena.mjs', base))
const {criar} = await import(new URL('src/estudo/geometria.mjs', base))

const id = 57
const original = lerDisco().find(a => a.id === id)
assert.equal(original.codigo, 'PENM')
assert.equal(original.nome, 'Penguinmon')
const m = abrir(original)
assert.equal(m.ossos.length, 25)
const canais = [4, 2, 0, 28, 29, 30]
const faixas = canais.map(canal => {
  const clipe = m.clipes.find(c => c.id === canal)
  const faixa = animacao(m, clipe)
  assert.deepEqual(faixa.copias, [[0,3584,3608,0]])
  let p = clipe.inicio
  const prox = () => m.mmd.readUInt16LE(p)
  const ler = () => { const v = prox(); p += 2; return v }
  const cab = ler(), n = cab & 0x7fff
  p += (m.ossos.length - 1) * ((cab & 0x8000) ? 18 : 12)
  const sons = [], ciclos = []
  for (let q = 1; q <= n; q++) {
    if (prox() >>> 12 === 1) ciclos.push([q, ler() & 4095])
    while ((prox() & 4095) === q) {
      const op = ler() >>> 12
      if (op === 0) {
        while (prox() & 0x8000) {
          const bits = ler()
          assert((bits & 63) < m.ossos.length && ler() > 0)
          for (let b=0x4000; b>=0x40; b>>=1) if (bits & b) ler()
        }
      } else if (op === 2) ciclos.push([q, ler()])
      else if (op === 3) p += 6
      else if (op === 4) sons.push([q, ler()])
      else assert.fail('Comando MMD inesperado: ' + op)
    }
  }
  assert.equal(prox(), 0)
  assert.deepEqual(ciclos, canal < 29 ? [[1,255],[n,1]] : [])
  assert.deepEqual(sons, [4,2].includes(canal) ? [[3,267],[13,267]] : [])
  return faixa.quadros
})
assert.deepEqual(faixas.map(f => f.length), [21,21,17,17,41,11])
assert.deepEqual(faixas.map(f => f.at(-1)[8]), [-840,-440,0,0,95,0])

const {objetos,modo} = criar(id,m,1)
assert.equal(modo,2)
const rig = montar(m.ossos, objetos, null)
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const partes = []
rig.grupo.traverse(no => {
  if (no.isMesh && no.geometry.index.count) partes.push(no)
})

// O rosto é o mesmo nos seis clipes. Conferir cada texel contra o
// atlas 0 de 57.atc e cada peça da malha local antes de gerar as poses.
const ler = n => readFileSync(new URL('pc/recursos/' + n,base))
const atc = ler('atores/57.atc')
const ler32 = (b,p,n) => Array.from({length:n}, (_,i) => b.readUInt32LE(p+4*i))
const inteiros = (...valores) => Buffer.from(Uint32Array.from(valores).buffer)
assert.equal(atc.toString('ascii',0,4),'ATC1')
const [ator,w,h,nt,na,np,n0,n1,n2] = ler32(atc,4,9)
assert.deepEqual([ator,w,h,np,n0,n1], [57,m.tex.w,m.tex.altura,18,17,21])
assert.equal(np,partes.length)
m.tex.atualizar([[3584,3608,0]])
const rgba = Buffer.from(m.tex.rgba.buffer)
const tintas = ler32(atc,40,nt)
const atlas = 40+4*nt
for (let i=0; i<w*h; i++) assert.equal(tintas[atc[atlas+i]], rgba.readUInt32LE(i*4))
let p = atlas+na*w*h+n0+n1+n2
const bases = partes.map(no => {
  const [nv,ni,nf] = ler32(atc,p,3)
  assert.deepEqual([nv,ni,nf], [no.geometry.attributes.position.count,no.geometry.index.count,0])
  p += 12
  const v = no.geometry.attributes.position.data.array
  for (let i=0; i<nv; i++)
    for (let j=0; j<6; j++) assert.equal(atc.readFloatLE(p+40*i+4*j), v[i*8+j])
  p += nv*40
  assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+ni*2)))
  p += ni*2
  const dados = atc.subarray(p,p+(n0+n1)*48)
  p += 48*(n0+n1+n2)
  return dados
})
assert.equal(atc.length,p)

// Confirmar que a pista instalada usa exatamente os clipes do PENM
// (e não os do recepcionista EPEN, id 176). O CUR1 fixa toda a raiz.
const pista = ler('dados/poses-curling.dat')
assert.equal(pista.toString('ascii',0,4),'CUR1')
let cursor = 4, bloco
while (cursor < pista.length) {
  const [n, chave] = ler32(pista,cursor,2)
  if (chave === id) bloco = pista.subarray(cursor+4,cursor+4+n)
  cursor += n+4
}
assert.equal(cursor,pista.length)
assert.deepEqual(ler32(bloco,0,7),[id,np,17,41,11,1,0])
assert(bloco.subarray(28,28+69).equals(Buffer.alloc(69)))
let cp = 28+69
const poses = []
for (const [k,faixa] of faixas.entries()) {
  const canal = canais[k]
  for (const [i,q] of faixa.entries()) {
    assert.equal(q[7],0)
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    for (const [j,no] of partes.entries()) {
      const mat = Float32Array.from(ordem, a => no.matrixWorld.elements[a])
      assert(mat.every(Number.isFinite))
      if (k >= 3) {
        assert(Buffer.from(mat.buffer).equals(bloco.subarray(cp,cp+48)))
        cp += 48
        continue
      }
      if (canal !== 4) {
        const o = 48 * ((canal === 2 ? n0 : 0) + i)
        assert(Buffer.from(mat.buffer).equals(bases[j].subarray(o,o+48)))
      }
      // Manter a oscilação lateral, deixando o avanço ao roteiro.
      mat[3] += q[6]
      poses.push(Buffer.from(mat.buffer))
    }
  }
  console.log('PENM',canal,'· quadros',faixa.length,'· raiz final Z',faixa.at(-1)[8])
}
assert.equal(cp, bloco.length)
rig.liberar()

const total = 21+21+17
const dados = Buffer.concat([
  Buffer.from('PEN1'), inteiros(id,np,21,21,17,1,0), Buffer.alloc(total), ...poses,
])
assert.equal(dados.length,32+total*(1+np*48))
if (process.argv.includes('--verificar')) assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('57.atc + CUR1 conferidos · PEN1', dados.length, 'bytes')
