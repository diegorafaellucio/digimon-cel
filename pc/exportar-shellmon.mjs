// node local/pc/shellmon-poses/exportar-shellmon.mjs [--verificar]
// Após instalação: node pc/exportar-shellmon.mjs [--verificar].
// SHL1 conserva a organização de blocos de QDA2, com um só canal #4.
// RUN1 contém 180 ponteiros u32, zero se não houver o clipe. Cada entrada
// inclui u16 período, u16 número de eventos, f32[período+1] za acumulados,
// pares de bytes (q, slot). Apenas esse índice pequeno é embutido.
// A tabela não substitui CAN1, o ataque de EOGR ou o acervo de quedas.
import {openSync,readSync,closeSync} from 'node:fs'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-shellmon.dat' : 'poses-shellmon.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')
const destinoPassos=new URL('passos-shellmon.dat',destino)
const assinatura=Buffer.from('SHL1')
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

function exportar(id, m, faixa) {
  const tamanhos=[faixa.quadros.length,0,0]
  if (id===155) assert.deepEqual(tamanhos,[23,0,0])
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
  {
    const {quadros,copias} = faixa
    let rosto = 0
    for (const [t,q] of quadros.entries()) {
      if (!t || copias.some(c => c[0]===t)) {
        const eventos = copias.filter(c => c[0]<=t).map(c => c.slice(1))
        if (objetos.palpebras) objetos.expressao(eventos)
        if (modo !== 1) rosto = expressao(m.tex,eventos,paleta,atlas)
      }
      expressoes.push(rosto)
      // O caminho usa o deslocamento longitudinal da raiz gravado em RUN1.
      // A oscilação lateral fica no corpo, eliminando a deriva entre voltas.
      assert.equal(q[7], 0)
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      const lateral = q[6]-quadros.at(-1)[6]*t/(quadros.length-1)
      for (const [k,no] of malhas.entries()) {
        const matriz=pose(no,pele[k])
        matriz.writeFloatLE(matriz.readFloatLE(12)+lateral,12)
        poses.push(matriz)
      }
    }
  }
  rig.liberar()
  if (id===155) {
    assert.equal(malhas.length,11)
    assert.equal(atlas.length,1)
    assert(atlas[0].equals(repouso))
    assert(pele.every(p=>p.length===0))
  }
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


const fd = openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
function confirmar(lba,offset,...v) {
  const b=Buffer.alloc(2*v.length)
  assert(offset%2048+b.length<=2048)
  const p=(lba+Math.floor(offset/2048))*2352+24+offset%2048
  assert.equal(readSync(fd,b,0,b.length,p),b.length)
  v.forEach((x,i)=>assert.equal(b.readUInt16LE(2*i),x&65535))
}
try {
  // 4E com argumento 1 seleciona 4 para FC e para as ocorrências de MAP.
  const scn=(p,...v)=>confirmar(142589,p,...v)
  scn(134390,86,0x07fd,103,15)
  scn(131264,86,0x17fd,103,15)
  scn(150264,0x084e,224,-784,1,0x094e,116,-784,1)
  scn(150312,86,0x2e07,103,30,90,0x0908)
  scn(150720,0xfd52,1234,2267,1,0xfc4e,774,2251,1)
  scn(357146,0x054e,-111,-2962,1,25,13,0x365)
  scn(357170,103,20,76,0x05fd,76,0x05fc)
  scn(357186,0x054a,0x0548,30,101,90,0xa08)
  for(const [a,x] of [
    [0x105498,0x240100fc],[0x1054a4,0x20a20001],[0x1054a8,0x0c037d79],
    [0x1054ac,0x22040],[0xdf5e4,0x308500ff],[0xdf5ec,0x08030681],
    [0x1054c4,0x0c02de31],[0x1054c8,0x22840],[0xb7918,0x0c030681]
  ]) confirmar(148338,a-0x90000,x,x>>>16)
} finally { closeSync(fd) }

const slots = new Map([
  [260,34],[266,36],[267,8],[268,26],[269,16],[270,37],[271,9],[272,10],
  [273,62],[274,63],[275,64],[276,38],[277,39],[280,40],[281,41],[282,65]
])
function ler(m,c,n) {
  let p=c.inicio
  const prox=()=>m.mmd.readUInt16LE(p)
  const proximo=()=>{const w=prox();p+=2;return w}
  const cab=proximo()
  assert.equal(cab&32767,n)
  p+=(m.ossos.length-1)*((cab&32768)?18:12)
  const sons=[],ciclos=[]
  for(let q=1;q<=n;q++){
    if(prox()>>>12===1)ciclos.push([q,proximo()&4095])
    while((prox()&4095)===q){
      const op=proximo()>>>12
      if(op===0){
        while(prox()&0x8000){
          const bits=proximo()
          assert((bits&63)<m.ossos.length && proximo()>0)
          for(let b=0x4000;b>=64;b>>=1)if(bits&b)proximo()
        }
      } else if(op===2)ciclos.push([q,proximo()])
      else if(op===3)p+=6
      else if(op===4)sons.push([q-1,proximo()])
      else assert.fail('Comando MMD desconhecido '+op)
    }
  }
  assert.equal(prox(),0)
  return {sons,ciclos}
}
const indice = Buffer.alloc(4*181)
indice.write('RUN1')
const marcas = [indice]
let posicao=indice.length, numSons=0
function passos(id,m,c,faixa){
  const n=faixa.quadros.length
  const {sons,ciclos}=ler(m,c,n)
  assert.deepEqual(ciclos,[[1,255],[n,1]])
  const avanco=Float32Array.from(faixa.quadros,q=>-q[8]||0)
  assert(avanco.every(Number.isFinite) && avanco[0]===0 && avanco.at(-1)>0)
  if(id===155){
    assert.deepEqual(sons,[[6,269],[17,269]])
    assert.equal(avanco[20],725)
    assert.equal(avanco[22],800)
  }
  if(id===3) assert.deepEqual(sons,[[3,268],[9,268]])
  if(id===154){
    assert.deepEqual(sons,[[2,272],[12,272]])
    const c46=m.clipes.find(c=>c.id===46)
    assert.deepEqual(ler(m,c46,41).sons,[[26,1079]])
  }
  const eventos = Buffer.from(sons.flatMap(([q,s])=>{
    assert(q<n-1 && slots.has(s), [id,q,s])
    return [q,slots.get(s)]
  }))
  const item=Buffer.concat([
    Buffer.from(Uint16Array.of(n-1,sons.length).buffer),
    Buffer.from(avanco.buffer),eventos
  ])
  indice.writeUInt32LE(posicao,4+4*id)
  marcas.push(item)
  numSons+=sons.length
  posicao+=item.length
}
// Conferir o conteúdo decodificado: duas versões da zlib podem gerar
// representações comprimidas diferentes do mesmo conjunto de poses.
const salvo = process.argv.includes('--verificar') ? readFileSync(destino) : null
const saida = [assinatura], grupos=[]
let pos = 4, atores = 0, bytes = 0, maior = 0
let total = 0
if (salvo) assert(salvo.subarray(0,4).equals(assinatura))
for (const reg of lerDisco()) {
  const {id} = reg
  if ([0,116,118].includes(id)) continue
  const m = abrir(reg)

  const c=m.clipes.find(c=>c.id===4)
  if(!c)continue
  const faixa=animacao(m,c)
  passos(id,m,c,faixa)
  total++
  if ([3,143,154].includes(id)) continue // Já em CAN1.
  try {
    const bloco = exportar(id,m,faixa)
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
assert.equal(total,161)
assert.equal(atores,158)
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
console.log('poses-shellmon.dat',atores,'atores, contando CAN1',total,
  '· maior bloco',maior,'· bytes',bytes,'→',pos)


const tabela=Buffer.concat(marcas)
assert.equal(tabela.length,posicao)
if(salvo)assert(tabela.equals(readFileSync(destinoPassos)))
else writeFileSync(destinoPassos,tabela)
console.log('passos-shellmon.dat',tabela.length,'bytes,',numSons,'marcações')
