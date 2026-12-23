// node pc/exportar-raros.mjs [--verificar]
// ou node local/pc/raros-poses/exportar-raros.mjs [--verificar]
// Raros. Três encontros USA, doze técnicas, dois gestos de Mamemon.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-raros.dat' : 'poses-raros.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')

const assinatura=Buffer.from('RAR1')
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

function exportar(id, m, faixas, tamanhos) {
  const contagem=faixas.map(f=>f.quadros.length)
  assert.equal(contagem.reduce((a,b)=>a+b),tamanhos.reduce((a,b)=>a+b))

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
      // A posição é controlada pela arena e fica fora das poses locais.

      assert.equal(q[7], 0)
      rig.grupo.position.set(0,-q[7],0)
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



const personagens=[
  [173,'EPIC',12,[38,33,14,73],[46,47,48,49],[17,41,71,51],[17,41,122]],
  [137,'EMAM',19,[46,47,30,68],[28,29,46,47,49,50],[15,51,21,51,45,51],[15,51,168]],
  [149,'EMTM',153,[27,26,25,77],[47,48,49,50],[41,37,67,41],[41,37,108]],
]
const equipe=JSON.parse(readFileSync(resolve(pasta,'dados/campanha.json'))).encontros
const combate=JSON.parse(readFileSync(resolve(pasta,'dados/combate.json'))).especies
const corridaPC=readFileSync(resolve(pasta,'dados/passos-shellmon.dat'))
assert.equal(corridaPC.toString('ascii',0,4),'RUN1')
const blocos=[]
for (const [id,codigo,area,tecnicas,canais,contagem,tamanhos] of personagens) {
 const registro=dados.find(d=>d.id===id)
 assert.equal(registro.codigo,codigo)
 const m=abrir(registro)
 const ficha=equipe.find(e=>e.area===area&&e.id===id)
 assert.deepEqual(ficha.ficha.golpes,tecnicas)
 assert.deepEqual(tecnicas.map(g=>46+combate[id].golpes.indexOf(g)),canais.slice(-4))
 const gestos=canais.map(c=>m.clipes.find(a=>a.id===c))
 for(const c of gestos)assert.deepEqual(repeticao(m,c),[0,0])
 const corrida=animacao(m,m.clipes.find(c=>c.id===4))
 // O canal SHL1 já incorpora o pequeno balanço no eixo local X.
 assert(corrida.quadros.every(q=>!q[7]))
 assert.deepEqual(corrida.quadros.map(q=>q[6]||0),id===173?Array(17).fill(0):[0,-3,-5,-5,-3,-2,-1,0,3,5,5,3,2,1,0])
 const p=corridaPC.readUInt32LE(4+4*id)
 const n=corridaPC.readUInt16LE(p)
 assert.deepEqual(Array.from({length:n+1},(_,i)=>corridaPC.readFloatLE(p+4+4*i)),corrida.quadros.map(q=>-q[8]||0))
 const faixas=gestos.map(c=>animacao(m,c))
 assert.deepEqual(faixas.map(x=>x.quadros.length),contagem)
 const bloco=exportar(id,m,faixas,tamanhos)
 const dadosB=Array.from({length:5},(_,i)=>bloco.readUInt32LE(i*4))
 assert.deepEqual(dadosB,{173:[16,17,41,122,10],137:[13,15,51,168,8],149:[12,41,37,108,6]}[id])
 console.log(codigo,canais,contagem,dadosB)
 blocos.push([id,bloco])
}
const ss=[assinatura]
for(const [id,b]of blocos) {
 const zip=deflateSync(b,{level:6})
 ss.push(ints(zip.length,1,id),zip)
}
const arquivo=Buffer.concat(ss)
const verificar=process.argv.includes('--verificar')
const ler=verificar?readFileSync(destino):arquivo
assert(ler.subarray(0,4).equals(assinatura))
let pos=4
for(const [id,b]of blocos) {
 const n=ler.readUInt32LE(pos)
 assert.deepEqual([ler.readUInt32LE(pos+4),ler.readUInt32LE(pos+8)],[1,id])
 assert(inflateSync(ler.subarray(pos+12,pos+12+n),{maxOutputLength:limite}).equals(b))
 pos+=12+n
}
assert.equal(pos,ler.length)
if (!verificar)writeFileSync(destino,arquivo)
console.log('RAR1',ler.length,'bytes.')
