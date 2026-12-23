// node local/pc/meramon-poses/poses-meramon.mjs [--verificar]
// Ou, após copiar para pc/exportar-meramon.mjs, node pc/exportar-meramon.mjs.
// MER1, 133, FaixasExtras. 4 = corrida em 12 ciclos, 28 = gesto de
// 40 ciclos sem laço, 0 = repouso em 16 ciclos. O roteiro move o ator em Z.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.', import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs', aqui))
const base = new URL(instalado ? '../' : '../../../', aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-meramon.dat' : 'poses-meramon.dat', aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs', base))
const {abrir, animacao} = await import(new URL('src/modelos/malha.mjs', base))
const {montar} = await import(new URL('src/modelos/cena.mjs', base))
const {criar} = await import(new URL('src/estudo/geometria.mjs', base))
const id = 133

// Conferir o MAP da sala e as instruções reais do evento 51 da seção 31.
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
  assert.deepEqual(palavras(51380,66546,7), [id,2,65536-1555,0,65536-186,0,1636])
  assert.deepEqual(palavras(142589,113100,17),
    [86,5+256*28,103,20,8804,90,8+256*4,103,20,90,8+256*4,103,20,90,8+256*4,103,10])
  assert.deepEqual(palavras(142589,114614,6), [22,1978,78+256*5,691,65536-1990,1])
  assert.deepEqual(palavras(142589,114642,14), [103,10,76,1533,76,1532,22,1978,1354,1352,30,101,90,8+256*8])
} finally { closeSync(fd) }

const disco = lerDisco()
const registro = disco.find(a => a.id === id)
assert.equal(registro.codigo, 'EMER')
assert.equal(registro.nome, 'Meramon')
const m = abrir(registro)
assert.equal(m.ossos.length,22)
// O comparativo com MERA só verifica a procedência. A fonte é sempre EMER.
const parceiro = abrir(disco.find(a => a.id === 9))
assert.deepEqual(m.ossos, parceiro.ossos)
const canais = [4,28,0]
const copias = []
const faixas = canais.map(canal => {
  const clipe = m.clipes.find(c => c.id === canal)
  const faixa = animacao(m,clipe)
  const equivalente = parceiro.clipes.find(c => c.id === canal)
  if (canal === 28) assert(!equivalente)
  else assert.deepEqual(faixa,animacao(parceiro,equivalente))
  assert.deepEqual(faixa.copias, canal === 28 ?
    [[0,10272,2072,12368],[5,10296,2072,12368],[12,10272,2072,12368]] :
    [[0,10344,2072,12368]])
  copias.push(faixa.copias)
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
      else assert.fail('Comando inesperado em EMER: ' + op)
    }
  }
  assert.equal(prox(),0)
  assert.deepEqual(ciclos,canal === 28 ? [] : [[1,255],[n,1]])
  assert.deepEqual(sons, canal === 4 ? [[1,272],[7,272]] : [])
  console.log('EMER',canal,'quadros',n,'sons [q,id]',JSON.stringify(sons))
  return faixa.quadros
})
const tamanhos = faixas.map(f => f.length)
assert.deepEqual(tamanhos,[13,41,17])
assert.deepEqual(faixas[0].map(q => q[8]),[0,-40,-90,-160,-220,-260,-300,-340,-390,-460,-520,-560,-600])
assert.deepEqual(faixas[0].map(q => q[6]),[0,0,5,0,-5,-5,-5,-10,-15,-10,-5,-5,-5])
assert.deepEqual([0,11,12,13,14,20,34,40].map(q => faixas[1][q][16]),[-165,-120,-98,-139,-180,-180,-180,-165])
assert(faixas.slice(1).flat().every(q => !q[6] && !q[7] && !q[8]))
assert.equal(faixas[2][0][16],-167)

const {objetos,modo} = criar(id,m,1)
assert.equal(modo,2)
const rig = montar(m.ossos,objetos,null)
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const partes = []
rig.grupo.traverse(no => { if (no.isMesh && no.geometry.index.count) partes.push(no) })
const atc = readFileSync(new URL('pc/recursos/atores/133.atc',base))
const u32 = (p,n) => Array.from({length:n}, (_,i) => atc.readUInt32LE(p+4*i))
assert.equal(atc.toString('ascii',0,4),'ATC1')
const [ator,w,h,nt,na,np,n0,n1,n2] = u32(4,9)
assert.deepEqual([ator,w,h,np,n0,n1], [id,m.tex.w,m.tex.altura,15,17,17])
assert.equal(np,partes.length)
// Todos os texels da expressão base e todos os vértices rígidos, triângulos
// e poses de espera devem bater com os da versão instalada do ator 133.
m.tex.atualizar([[10344,2072,12368]])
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
        // Só a corrida tem deslocamento de raiz. Preservar a pequena
        // oscilação lateral e deixar o avanço a cargo do roteiro.
        mat[3] += q[6]
        assert.equal(q[7], 0)
      }
      poses.push(Buffer.from(mat.buffer))
    }
  }
}
// A mudança de expressão recolhe só os olhos em relevo na versão PC.
const olhos = objetos[1], original = olhos.dados.slice()
assert.equal(partes[1].geometry.attributes.position.data.array, olhos.dados)
assert.equal(original.length,6147*8)
const ehOlho = i => i >= 1535 && i < 4685
for (let i=0; i<olhos.indices.length; i+=3) {
  const dentro = olhos.indices.slice(i,i+3).filter(ehOlho).length
  assert(dentro === 0 || dentro === 3)
}
const inteiros = (...v) => {
  const b = Buffer.alloc(4*v.length)
  v.forEach((x,i) => b.writeUInt32LE(x,4*i))
  return b
}
function expressao(k,q) {
  const cop = copias[k].filter(c => c[0] <= q).map(c => c.slice(1))
  objetos.expressao(cop)
  for (let i=0; i<original.length; i++) {
    const recolher = k === 1 && ehOlho(i>>3) && i%8 < 3
    assert.equal(olhos.dados[i], recolher ? 0 : original[i])
  }
  m.tex.atualizar(cop)
  const b = Buffer.from(m.tex.rgba.buffer)
  const novo = Buffer.alloc(w*h)
  const segmentos = []
  let inicio = -1, n = 0
  for (let i=0; i<=novo.length; i++) {
    if (i < novo.length) {
      const t = tintas.indexOf(b.readUInt32LE(i*4))
      assert(t >= 0)
      novo[i] = t
      if (t !== atc[atlas+i]) {
        if (inicio < 0) inicio = i
        n++
        continue
      }
    }
    if (inicio >= 0) {
      segmentos.push(inteiros(inicio,i-inicio),novo.subarray(inicio,i))
      inicio = -1
    }
  }
  assert.equal(n,k === 1 ? (q === 5 ? 236 : 266) : 0)
  return Buffer.concat([inteiros(segmentos.length/2), ...segmentos])
}
const mapas = [expressao(0,0),expressao(1,0),expressao(1,5)]
assert(mapas[1].equals(expressao(1,12)))
assert(mapas[0].equals(expressao(2,0)))
rig.liberar()
const total = tamanhos.reduce((a,b) => a+b,0)
const indices = Buffer.alloc(total)
indices.fill(1,13,54)
indices.fill(2,18,25)
const dados = Buffer.concat([Buffer.from('MER1'),inteiros(id,np,...tamanhos,mapas.length),
  ...mapas,indices,...poses])
assert.equal(dados.length,28+mapas.reduce((a,b)=>a+b.length,0)+total*(1+np*48))
if (process.argv.includes('--verificar')) assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('133.atc validado. MER1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
