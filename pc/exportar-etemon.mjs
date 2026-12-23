// node pc/exportar-etemon.mjs [--verificar]
// ou node local/pc/etemon-poses/exportar-etemon.mjs [--verificar]
// EETE de MAYO04A e MAYO08A. O ATC já possui #0, #2 e #46,
// SHL1 contém #4 e REA1 inclui #40 de todos os parceiros.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-etemon.dat' : 'poses-etemon.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')

const assinatura=Buffer.from('ETE1')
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
const ator=dados.find(d=>d.id===162)
assert.equal(ator.codigo,'EETE')
const m=abrir(ator)
const clipe = id => {
 const c = m.clipes.find(v=>v.id===id)
 assert(c)
 const a = animacao(m,c)
 assert.deepEqual(a.copias,[])
 // O palco usa os movimentos de raiz no MAP. A malha fica no referencial dos pés.
 assert(a.quadros.every(q=>!q[7]))
 return a.quadros
}
const ficha = JSON.parse(readFileSync(resolve(pasta,'dados/campanha.json'))).encontros
    .find(e=>e.area===3 && e.id===162)
const golpes=JSON.parse(readFileSync(resolve(pasta,'dados/combate.json'))).especies[162].golpes
assert.deepEqual(ficha.ficha.golpes,[44,47,42,92])
assert.deepEqual(ficha.ficha.golpes.map(g=>46+golpes.indexOf(g)),[46,47,48,50])
for (const c of [29,7,47,48,50]) {
 assert.deepEqual(repeticao(m,m.clipes.find(x=>x.id===c)), [0,0])
}
const {objetos} = criar(162,m,1)
const rig=montar(m.ossos,objetos,null)
rig.posar(clipe(0)[0])
rig.grupo.updateMatrixWorld(true)
const malhas=[]
rig.grupo.traverse(no=>{if(no.isMesh&&no.geometry.index.count)malhas.push(no)})
const {pele}=abrirAtc(162,m,malhas)
assert.equal(malhas.length,19)
const emitir = q=>{
 rig.posar(q)
 rig.grupo.updateMatrixWorld(true)
 return Buffer.concat(malhas.map((no,i)=>pose(no,pele[i])))
}
// Comparar todas as matrizes e vértices móveis já instalados, quadro a quadro.
const atc = readFileSync(resolve(pasta,'atores','162.atc'))
const infos=Array.from({length:9},(_,i)=>atc.readUInt32LE(4+4*i))
assert.deepEqual(infos,[162,256,2049,59,1,19,17,17,21])
const orig=[...clipe(0),...clipe(2),...clipe(46)].map(emitir)
let cab=40+4*infos[3]+infos[1]*infos[2]+orig.length
let desloc=0
for (const pontos of pele) {
 const nv=atc.readUInt32LE(cab),ni=atc.readUInt32LE(cab+4)
 cab+=12+40*nv+2*ni+2*pontos.length
 const tamanho=48+12*pontos.length
 for(const q of orig) {
  assert(atc.subarray(cab,cab+tamanho).equals(q.subarray(desloc,desloc+tamanho)))
  cab+=tamanho
 }
 desloc+=tamanho
}
assert.equal(cab,atc.length)
const queda=clipe(29),teatro=clipe(7)
const quadros=[...queda,...teatro,...clipe(47),...clipe(48),...clipe(50)]
assert.deepEqual([queda.length,teatro.length,quadros.length],[29,41,263])
const bloco=Buffer.concat([ints(19,29,41,193,1,0),Buffer.alloc(263),...quadros.map(emitir)])
assert.equal(bloco.length,24+263*(1+desloc))
const verificar=process.argv.includes('--verificar')
const zip=deflateSync(bloco,{level:6})
const arquivo=Buffer.concat([assinatura,ints(zip.length,1,162),zip])
const ler=verificar?readFileSync(destino):arquivo
assert(ler.subarray(0,4).equals(assinatura))
assert.equal(ler.readUInt32LE(4)+16,ler.length)
assert.deepEqual([ler.readUInt32LE(8),ler.readUInt32LE(12)],[1,162])
assert(inflateSync(ler.subarray(16),{maxOutputLength:limite}).equals(bloco))
rig.liberar()

// Um par X,Z de i16 por amostra de #40 inclusive q0. Origem em zero,
// +Z recua. Os 13 pares do primeiro registro guardam #29 de EETE em Q1.
const curvas=Buffer.alloc(66*31*4)
const reacao=JSON.parse(readFileSync(resolve(pasta,'dados/reacao-combate.json')))
for (let i=0;i<=12;i++){
 const q=queda[i]
 assert.equal(q[6],0)
 curvas.writeInt16LE(2*q[8],4*i+2)
}
assert.equal(curvas.readInt16LE(12*4+2),-742)
for(const id of Array.from({length:65},(_,i)=>i+1).filter(n=>n!==62)){
 const a=abrir(dados.find(d=>d.id===id))
 const c=animacao(a,a.clipes.find(c=>c.id===40)).quadros
 const deltas=reacao[id][40]
 assert.equal(c.length,deltas.length)
 let x=0,z=0
 for(let i=0;i<=30;i++){
  const [dx,dz]=deltas[i]||[0,0]
  x+=dx;z+=dz
  const pos=(31*id+i)*4
  curvas.writeInt16LE(x,pos)
  curvas.writeInt16LE(z,pos+2)
  const q=c[Math.min(i,c.length-1)]
  assert(Math.abs(x-q[6])<1.01 && Math.abs(z-q[8])<1.01)
 }
}
const raizDados=new URL('raizes-etemon.dat',destino)
if(verificar) assert(readFileSync(raizDados).equals(curvas))
else {writeFileSync(destino,arquivo);writeFileSync(raizDados,curvas)}
console.log('EETE',orig.length*malhas.length,'registros ATC. ETE1',ler.length,'bytes. 64 parceiros, curvas',curvas.length,'bytes.')
