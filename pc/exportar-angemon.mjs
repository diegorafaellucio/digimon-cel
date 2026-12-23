// node local/pc/angemon-poses/poses-angemon.mjs [--verificar]
// Ou, após copiar para pc/exportar-angemon.mjs, node pc/exportar-angemon.mjs.
// ANG1, 142, bloco de FaixasExtras com os clipes 4 (corrida), 28 (chegada)
// e 0 (repouso). Os dois laços usam período 16. O pouso começa em q=0,
// termina em q=60 e passa ao clipe 0. O script move a raiz só na corrida.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.', import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs', aqui))
const base = new URL(instalado ? '../' : '../../../', aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-angemon.dat' : 'poses-angemon.dat', aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs', base))
const {abrir, animacao} = await import(new URL('src/modelos/malha.mjs', base))
const {montar} = await import(new URL('src/modelos/cena.mjs', base))
const {criar} = await import(new URL('src/estudo/geometria.mjs', base))
const id = 142

// Conferir o MAP da sala e as instruções reais do evento 5 da seção 93.
// Cada um dos pequenos intervalos lidos está dentro de um único setor.
const fd = openSync(new URL('local/disc/Digimon World (USA).bin', base), 'r')
function palavras(lba, offset, n) {
  const b = Buffer.alloc(n * 2)
  assert(offset % 2048 + b.length <= 2048)
  const p = (lba + Math.floor(offset / 2048)) * 2352 + 24 + offset % 2048
  assert.equal(readSync(fd, b, 0, b.length, p), b.length)
  return Array.from({length:n}, (_,i) => b.readUInt16LE(2*i))
}
try {
  assert.deepEqual(palavras(66117,198126,5), [id,1,53,0,740])
  assert.deepEqual(palavras(142589,268890,11),
    [70+256*id,71+256*id,0,90,8+256*10,86,5+256*28,103,60,86,5])
  assert.deepEqual(palavras(142589,269820,6),[22,1536,78+256*5,47,65536-2650,1])
} finally { closeSync(fd) }

const disco = lerDisco()
const registro = disco.find(a => a.id === id)
assert.equal(registro.codigo, 'EANG')
assert.equal(registro.nome, 'Angemon')
const m = abrir(registro)
assert.equal(m.ossos.length,26)
// O comparativo com ANGE só verifica a procedência. A fonte é sempre EANG.
const parceiro = abrir(disco.find(a => a.id === 20))
assert.deepEqual(m.ossos, parceiro.ossos)
const canais = [4,28,0]
const faixas = canais.map(canal => {
  const clipe = m.clipes.find(c => c.id === canal)
  const faixa = animacao(m,clipe)
  assert.deepEqual(faixa,animacao(parceiro,parceiro.clipes.find(c => c.id === canal)))
  assert.deepEqual(faixa.copias,[[0,4608,1048,512]])
  let p = clipe.inicio
  const prox = () => m.mmd.readUInt16LE(p)
  const ler = () => { const v = prox(); p += 2; return v }
  const cab = ler(), n = cab & 0x7fff
  p += (m.ossos.length - 1) * ((cab & 0x8000) ? 18 : 12)
  const sons = [], ciclos = []
  for (let q = 1; q <= n; q++) {
    if (prox() >>> 12 === 1) ciclos.push([q,ler() & 4095])
    while ((prox() & 4095) === q) {
      const op = ler() >>> 12
      if (op === 0) {
        while (prox() & 0x8000) {
          const bits = ler()
          assert((bits & 63) < m.ossos.length && ler() > 0)
          for (let b=0x4000; b>=0x40; b>>=1) if (bits & b) ler()
        }
      } else if (op === 2) ciclos.push([q,ler()])
      else if (op === 3) p += 6
      else if (op === 4) sons.push([q-1,ler()])
      else assert.fail('Comando inesperado em EANG: ' + op)
    }
  }
  assert.equal(prox(),0)
  assert.deepEqual(ciclos,canal === 28 ? [] : [[1,255],[17,1]])
  assert.deepEqual(sons,canal === 28 ? [[8,271],[24,271],[42,271],[55,272]] :
    canal === 4 ? [[3,272],[11,272]] : [])
  console.log('EANG',canal,'quadros',n,'sons [q,id]',JSON.stringify(sons))
  return faixa.quadros
})
const tamanhos = faixas.map(f => f.length)
assert.deepEqual(tamanhos,[17,61,17])
assert.deepEqual(faixas.map(f => f.at(-1)[8]),[-600,10,0])
assert.deepEqual([0,8,24,42,60].map(q => faixas[1][q][16]),[-800,-840,-740,-340,-176])
assert.equal(faixas[2][0][16],-176)

const {objetos,modo} = criar(id,m,1)
assert.equal(modo,2)
const rig = montar(m.ossos,objetos,null)
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const partes = []
rig.grupo.traverse(no => { if (no.isMesh && no.geometry.index.count) partes.push(no) })
const atc = readFileSync(new URL('pc/recursos/atores/142.atc',base))
const u32 = (p,n) => Array.from({length:n}, (_,i) => atc.readUInt32LE(p+4*i))
assert.equal(atc.toString('ascii',0,4),'ATC1')
const [ator,w,h,nt,na,np,n0,n1,n2] = u32(4,9)
assert.deepEqual([ator,w,h,np,n0,n1], [id,m.tex.w,m.tex.altura,24,17,17])
assert.equal(np,partes.length)
// Todos os texels da expressão base e todos os vértices rígidos, triângulos
// e poses de espera devem bater com os da versão instalada do ator 142.
m.tex.atualizar([[4608,1048,512]])
const rgba = Buffer.from(m.tex.rgba.buffer)
const tintas = u32(40,nt), atlas = 40+4*nt
for (let i=0; i<w*h; i++) assert.equal(tintas[atc[atlas+i]], rgba.readUInt32LE(i*4))
let p = atlas+na*w*h+n0+n1+n2
const bases = partes.map(no => {
  const [nv,ni,nf] = u32(p,3)
  assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,0])
  p += 12
  const v = no.geometry.attributes.position.data.array
  for (let i=0; i<nv; i++)
    for (let j=0; j<6; j++) assert.equal(atc.readFloatLE(p+40*i+4*j),v[i*8+j])
  p += nv*40
  assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+ni*2)))
  p += ni*2
  const dados = atc.subarray(p,p+n0*48)
  p += 48*(n0+n1+n2)
  return dados
})
assert.equal(atc.length,p)
const poses = []
for (const [k,faixa] of faixas.entries()) {
  for (const [i,q] of faixa.entries()) {
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    for (const [j,no] of partes.entries()) {
      const mat = Float32Array.from(ordem, a => no.matrixWorld.elements[a])
      assert(mat.every(Number.isFinite))
      if (canais[k] === 0) {
        assert(Buffer.from(mat.buffer).equals(bases[j].subarray(48*i,48*(i+1))))
      } else {
        // montar() inverte Y e Z do disco e já integra o osso 1. Só a
        // raiz do pouso recebe o balanço Z. A corrida é movida pelo script.
        mat[3] += q[6]
        mat[7] -= q[7]
        if (canais[k] === 28) mat[11] -= q[8]
      }
      poses.push(Buffer.from(mat.buffer))
    }
  }
}
rig.liberar()
const total = tamanhos.reduce((a,b) => a+b,0)
const cab = Buffer.alloc(32)
cab.write('ANG1')
;[id,np,...tamanhos,1,0].forEach((v,i) => cab.writeUInt32LE(v,4*i+4))
const dados = Buffer.concat([cab,Buffer.alloc(total),...poses])
assert.equal(dados.length,32+total*(1+np*48))
if (process.argv.includes('--verificar')) assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('142.atc validado. ANG1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
