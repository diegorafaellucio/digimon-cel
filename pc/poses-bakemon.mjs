// node local/pc/poses-bakemon.mjs [--verificar]
// Original USA. DGHA02 usa o figurante 157 (EBAK), com os clipes
// 4, 29 e 13 no próprio MMD. Não há dependência da espécie jogável.
// BAK1, u32 id e bloco de FaixasExtras::bloco(m,d,false,false).
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'

// A mesma fonte também pode ser instalada em pc/ junto aos exportadores.
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const base = new URL(instalado ? '../' : '../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-bakemon.dat' : 'poses-bakemon.dat',aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs',base))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',base))
const {montar} = await import(new URL('src/modelos/cena.mjs',base))
const {criar} = await import(new URL('src/estudo/geometria.mjs',base))

const id = 157, canais = [4,29,13]
const ator = lerDisco().find(a => a.id===id)
assert.equal(ator.codigo,'EBAK')
assert.equal(ator.nome,'Bakemon')
const m = abrir(ator)
const obter = n => {
  const canal = m.clipes.find(c => c.id===n)
  assert(canal,'EBAK.MMD não possui o canal '+n)
  return animacao(m,canal)
}
const faixas = canais.map(obter)
const tamanhos = faixas.map(f => f.quadros.length)
assert.deepEqual(tamanhos,[22,46,58])
const {objetos,modo} = criar(id,m,1)
assert.notEqual(modo,1)
const rig = montar(m.ossos,objetos,null)
const ordem = [0,4,8,12,1,5,9,13,2,6,10,14]
const inteiros = (...v) => Buffer.from(Uint32Array.from(v).buffer)
const matriz = no => Float32Array.from(ordem,i => no.matrixWorld.elements[i])
rig.posar(obter(0).quadros[0])
rig.grupo.updateMatrixWorld(true)
const partes = []
rig.grupo.traverse(no => {
  if (no.isMesh && no.geometry.index.count) partes.push(no)
})

// Conferir a malha realmente instalada, os pivôs, a ordem das peças
// e os buffers de índices antes de associar as novas matrizes.
const atc = readFileSync(new URL('pc/recursos/atores/157.atc',base))
assert.equal(atc.toString('ascii',0,4),'ATC1')
const [atorAtc,w,h,nt,na,np,n0,n1,n2] = Array.from({length:9},(_,i)=>atc.readUInt32LE(4+i*4))
assert.deepEqual([atorAtc,w,h,np],[id,m.tex.w,m.tex.altura,partes.length])
assert.equal(np,8)
const paleta = new Map(Array.from({length:nt},(_,i)=>[atc.readUInt32LE(40+i*4),i]))
const baseTex = 40+nt*4
const repouso = atc.subarray(baseTex,baseTex+w*h)
let p = baseTex+na*w*h+n0+n1+n2
for (const no of partes) {
  const nv=atc.readUInt32LE(p), ni=atc.readUInt32LE(p+4), nf=atc.readUInt32LE(p+8)
  assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,0])
  p+=12
  const v=no.geometry.attributes.position.data.array
  for (let i=0; i<nv; i++)
    for (let j=0; j<6; j++) assert.equal(v[8*i+j],atc.readFloatLE(p+40*i+4*j))
  p+=40*nv
  assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+ni*2)))
  p+=ni*2
  assert(Buffer.from(matriz(no).buffer).equals(atc.subarray(p,p+48)))
  p+=48*(n0+n1+n2)
}
assert.equal(p,atc.length)

const atlas=[], expressoes=[], poses=[]
function rosto(eventos) {
  m.tex.atualizar(eventos)
  const pixels = Buffer.from(m.tex.rgba.buffer)
  const mapa = Buffer.alloc(w*h)
  for (let j=0; j<mapa.length; j++) {
    const cor = paleta.get(pixels.readUInt32LE(4*j))
    assert.notEqual(cor,undefined,'Cor ausente na paleta do ATC')
    mapa[j]=cor
  }
  const anterior=atlas.findIndex(a => mapa.equals(a))
  if (anterior>=0) return anterior
  atlas.push(mapa)
  return atlas.length-1
}
for (const [k,{quadros,copias}] of faixas.entries()) {
  let expressao=0
  const distintas=new Set()
  for (const [i,q] of quadros.entries()) {
    if (!i||copias.some(c => c[0]===i))
      expressao=rosto(copias.filter(c => c[0]<=i).map(c => c.slice(1)))
    expressoes.push(expressao)
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    // A rotação X de cena.mjs inverte Y e Z do disco. No clipe 4 o
    // percurso no chão fica a cargo do roteiro (785 unidades por volta).
    // O balanço transversal e os gestos locais ficam na pose. Não é
    // necessário mover a posição lógica do NPC durante o diálogo.
    assert.equal(q[7],0)
    const quadro=Buffer.concat(partes.map(no=>{
      const mat=matriz(no)
      mat[3]+=q[6]
      if (canais[k]!==4) mat[11]-=q[8]
      assert(mat.every(Number.isFinite))
      return Buffer.from(mat.buffer)
    }))
    poses.push(quadro)
    distintas.add(quadro.toString('base64'))
  }
  assert(distintas.size>1)
  console.log('Canal',canais[k],'· quadros',quadros.length,'· poses distintas',distintas.size)
}
rig.liberar()

// Formato da pele rígida. Cada mapa contém apenas trechos alterados
// sobre a expressão de repouso do ATC. Depois vêm índices e poses.
const blocos=[Buffer.from('BAK1'),inteiros(id,np,...tamanhos,atlas.length)]
assert(atlas.length>0 && atlas.length<=16)
for (const mapa of atlas) {
  const trechos=[]
  for (let i=0; i<mapa.length;) {
    if (mapa[i]===repouso[i]) { i++; continue }
    const inicio=i++
    while (i<mapa.length&&mapa[i]!==repouso[i]) i++
    trechos.push(inteiros(inicio,i-inicio),mapa.subarray(inicio,i))
  }
  blocos.push(inteiros(trechos.length/2),...trechos)
}
const total=tamanhos.reduce((a,b)=>a+b)
assert.equal(expressoes.length,total)
assert.equal(poses.length,total)
const dados=Buffer.concat([...blocos,Buffer.from(expressoes),...poses])
if (process.argv.includes('--verificar')) assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('BAK1 · EBAK.MMD',id,'· partes',np,'· expressões',atlas.length,'· bytes',dados.length)
