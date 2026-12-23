// node pc/exportar-desfecho.mjs [--verificar]
// ou node local/pc/desfecho-poses/exportar-desfecho.mjs [--verificar]
// MGEN99, TEND02 e retorno. Poses de MUGE, ANLG, EDIG, JIJI e BOYS.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL((instalado?'recursos/dados/':'')+'poses-desfecho.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')

const assinatura=Buffer.from('DFE1')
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

  const {objetos,modo} = criar(id,m,id===0?2:1)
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
  for (const {quadros,copias,gesto} of faixas.filter(Boolean)) {
    let rosto = 0
    for (const [t,q] of quadros.entries()) {
      if (!t || copias.some(c => c[0]===t)) {
        const eventos = copias.filter(c => c[0]<=t).map(c => c.slice(1))
        if (objetos.palpebras) objetos.expressao(eventos)
        if (modo !== 1) rosto = expressao(m.tex,eventos,paleta,atlas)
      }
      expressoes.push(rosto)
      // A arena controla o avanço dos ataques. As cenas preservam a raiz do gesto.

      assert.equal(q[7], 0)
      rig.grupo.position.set(gesto?q[6]:0,-q[7],gesto?-q[8]:0)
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
    
      assert(volta>=1&&volta<q&&q<=255)
      return [volta-1,q-1,contador]
    }else if(tipo===3)p+=6
    else if(tipo===4)p+=2
    else throw Error('Comando de animação desconhecido')
  }
  return [0,0]
}

const dados=lerDisco()





const personagens=[
 [115,'MUGE',[28,43,46,48,50,52],[33,49,31,51,97,141],[82,82,238]],
 [116,'ANLG',[29],[51],[51,0,0]],
 [117,'JIJI',[32],[68],[68,0,0]],
 [174,'EDIG',[28,46,47,48,49],[51,86,79,81,56],[51,165,137]],
 [0,'BOYS',[11],[25],[25,0,0]],
]
const lutas=JSON.parse(readFileSync(resolve(pasta,'dados/campanha.json'))).desfecho.lutas
const combate=JSON.parse(readFileSync(resolve(pasta,'dados/combate.json'))).especies
const corrida=readFileSync(resolve(pasta,'dados/passos-shellmon.dat'))
assert.equal(corrida.toString('ascii',0,4),'RUN1')
const blocos=[]
for(const [id,codigo,canais,contagem,tamanhos] of personagens){
 const registro=dados.find(d=>d.id===id)
 assert.equal(registro.codigo,codigo)
 const m=abrir(registro)
 if(id===115 || id===174){
  const golpes=lutas.find(e=>e.id===id).golpes
  assert.deepEqual(golpes,{115:[46,8,25,106],174:[7,8,14,96]}[id])
  assert.deepEqual(golpes.map(g=>46+combate[id].golpes.indexOf(g)),canais.slice(-4))
  const faixa=animacao(m,m.clipes.find(c=>c.id===4))
  const p=corrida.readUInt32LE(4+4*id),n=corrida.readUInt16LE(p)
  assert.deepEqual(Array.from({length:n+1},(_,i)=>corrida.readFloatLE(p+4+4*i)),faixa.quadros.map(q=>-q[8]||0))
 }
 const faixas=canais.map(numero=>{
  const canal=m.clipes.find(c=>c.id===numero)
  const f=animacao(m,canal)
  const ciclo=repeticao(m,canal)
  assert.deepEqual(ciclo,id===174&&numero===28?[0,50,255]:[0,0])
  return {...f,gesto:numero<46}
 })
 assert.deepEqual(faixas.map(x=>x.quadros.length),contagem)
 const bloco=exportar(id,m,faixas,tamanhos)
 const dadosB=Array.from({length:5},(_,i)=>bloco.readUInt32LE(i*4))
 assert.deepEqual(dadosB,{0:[14,25,0,0,4],115:[30,82,82,238,2],116:[15,51,0,0,1],117:[15,68,0,0,1],174:[10,51,165,137,11]}[id])
 if(id===116){
  const c=m.clipes.find(c=>c.id===28)
  assert.deepEqual(repeticao(m,c),[24,64,255])
  assert.equal(animacao(m,c).quadros.length,81)
 }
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
console.log(assinatura.toString(),ler.length,'bytes.')
