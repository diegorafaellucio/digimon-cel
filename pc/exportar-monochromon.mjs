// node pc/exportar-monochromon.mjs [--verificar]
// ou node local/pc/monochromon-poses/exportar-monochromon.mjs [--verificar]
// GCAN11, EMNO 165, gesto 28 do MAP e trajetórias dos atores de DG.SCN.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-monochromon.dat' : 'poses-monochromon.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')

const assinatura=Buffer.from('MNO1')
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
  assert.deepEqual(tamanhos,[41,0,0])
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
      // EMNO #28 não desloca a raiz.
      assert(!q[6]&&!q[8])
      assert.equal(q[7], 0)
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
    ints(malhas.length,...tamanhos,atlas.length),
    ...texturas, Buffer.from(expressoes), ...poses
  ])
  const porQuadro = pele.reduce((n,p) => n+48+12*p.length, 0)
  assert.equal(bloco.length,20+texturas.reduce((n,t)=>n+t.length,0)+expressoes.length*(1+porQuadro))
  assert(bloco.length <= limite)
  return bloco
}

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
      assert.equal(contador,255)
      assert(volta>=1&&volta<q&&q<=255)
      return [volta-1,q-1]
    }else if(tipo===3)p+=6
    else if(tipo===4)p+=2
    else throw Error('Comando de animação desconhecido')
  }
  return [0,0]
}

const dados=lerDisco()

const registro=dados.find(d=>d.id===165)
assert.equal(registro.codigo,'EMNO')
const m=abrir(registro)
const gesto=m.clipes.find(d=>d.id===28)
const g=animacao(m,gesto)
assert.deepEqual(repeticao(m,gesto),[0,40])
assert.deepEqual(g.copias,[[0,9288,1040,2056],[37,8264,1040,2056]])
const bloco=exportar(165,m,[g,null,null])
assert.deepEqual(Array.from({length:5},(_,i)=>bloco.readUInt32LE(i*4)),[20,41,0,0,2])
const verificar=process.argv.includes('--verificar')
const zip=deflateSync(bloco,{level:6})
const arquivo=Buffer.concat([assinatura,ints(zip.length,1,165),zip])
const ler=verificar?readFileSync(destino):arquivo
assert(ler.subarray(0,4).equals(assinatura))
assert.equal(ler.readUInt32LE(4)+16,ler.length)
assert.deepEqual([ler.readUInt32LE(8),ler.readUInt32LE(12)],[1,165])
assert(inflateSync(ler.subarray(16),{maxOutputLength:limite}).equals(bloco))

// Tabela MNP1. 166 entradas [u32 offset,u32 período] seguidas dos
// pares de floats acumulados X e avanço frontal (-Z), inclusive q0.
const header=Buffer.concat([Buffer.from('MNP1'),Buffer.alloc(166*8)])
const curvas=[header]
let offset=header.length
const atores=[...Array.from({length:66},(_,i)=>i).filter(i=>i!==62),80,68,99,93,165]
for(const id of atores) {
 const m=abrir(dados.find(d=>d.id===id))
 const marcha=animacao(m,m.clipes.find(c=>c.id===2)).quadros
 const atc=readFileSync(resolve(pasta,'atores',id+'.atc'))
 assert.equal(atc.readUInt32LE(32),marcha.length)
 const v=marcha.flatMap(q=>[q[6],-q[8]])
 assert(v.every(Number.isFinite))
 assert(v.at(-1)>0,'sem avanço '+id)
 if (id>=68||!id) {
  const q=marcha.findIndex(x=>-x[8]>=Math.hypot(392,345))
  console.log(id,marcha.length-1,v.at(-1),'até balcão',q>0?q:marcha.length-1+marcha.findIndex(x=>-x[8]+v.at(-1)>=Math.hypot(392,345)))
 }
 const dadosCurva=Buffer.from(Float32Array.from(v).buffer)
 header.writeUInt32LE(offset,4+id*8)
 header.writeUInt32LE(marcha.length-1,8+id*8)
 curvas.push(dadosCurva)
 offset+=dadosCurva.length
}
const caminho=new URL('passos-monochromon.dat',destino)
const movimentos=Buffer.concat(curvas)
assert.equal(movimentos.length,12436)
if(verificar) assert(readFileSync(caminho).equals(movimentos))
else {writeFileSync(destino,arquivo);writeFileSync(caminho,movimentos)}
console.log('MNO1',ler.length,'bytes, MNP1',movimentos.length,'bytes',atores.length,'atores.')
