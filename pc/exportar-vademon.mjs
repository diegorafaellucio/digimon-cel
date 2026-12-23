// node pc/exportar-vademon.mjs [--verificar]
// ou node local/pc/vademon-poses/exportar-vademon.mjs [--verificar]
// EVED, mapa MIHA06. Mesmo TMD e rig de VEDA. O NPC omite o gesto 22
// solicitado duas vezes pelo roteiro, aproveitamos o gesto de VEDA.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-vademon.dat' : 'poses-vademon.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')

const assinatura=Buffer.from('VAD1')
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
const ator=dados.find(d=>d.id===150), parceiro=dados.find(d=>d.id===28)
assert.equal(ator.codigo,'EVED')
assert.equal(parceiro.codigo,'VEDA')
const m=abrir(ator), n=abrir(parceiro)
assert.equal(m.mmd.readUInt32LE(m.mmd.readUInt32LE(4)+22*4),0)
assert.deepEqual(m.ossos,n.ossos)
assert(m.mmd.subarray(8,m.mmd.readUInt32LE(4)).equals(n.mmd.subarray(8,n.mmd.readUInt32LE(4))))
const clipe = (id,a=m) => animacao(a,a.clipes.find(c=>c.id===id))
const passos = (id,a=m) => clipe(id,a).quadros
const rosto=[[0,4184,1048,88],[0,10824,1048,8776]]
assert.deepEqual(m.clipes.map(c=>c.id),[0,2,4,28])
for(const i of [0,2,4,28]) {
 assert.deepEqual(clipe(i).copias,rosto)
 assert(JSON.stringify(clipe(i))===JSON.stringify(clipe(i,n)))
}
assert.deepEqual(clipe(22,n).copias,rosto)
assert(passos(2).every((q,i)=>q[8]===-20*i))
assert.deepEqual(passos(4).map(q=>Math.round(-q[8])||0),[0,72,144,216,288,310,333,355,378,400,476,552,627,703,722,742,761,781,800])
for (const [i,r] of [[28,m],[22,n]]) {
 assert.deepEqual(repeticao(r,r.clipes.find(x=>x.id===i)),i===28?[8,24]:[0,0])
 assert(passos(i,r).every(q=>!q[6]&&!q[7]&&!q[8]))
}
const {objetos} = criar(150,m,1)
const rig=montar(m.ossos,objetos,null)
rig.posar(passos(0)[0])
rig.grupo.updateMatrixWorld(true)
const malhas=[]
rig.grupo.traverse(no=>{if(no.isMesh&&no.geometry.index.count)malhas.push(no)})
const {pele}=abrirAtc(150,m,malhas)
assert.equal(malhas.length,10)
const emitir = q=>{
 rig.posar(q)
 rig.grupo.updateMatrixWorld(true)
 return Buffer.concat(malhas.map((no,i)=>pose(no,pele[i])))
}
// Comparar todas as matrizes e vértices móveis já instalados, quadro a quadro.
const atc = readFileSync(resolve(pasta,'atores','150.atc'))
const infos=Array.from({length:9},(_,i)=>atc.readUInt32LE(4+4*i))
assert.deepEqual(infos,[150,256,2049,73,2,10,33,23,37])
const orig=[...passos(0),...passos(2),...passos(46,n)].map(emitir)
let cab=40+4*infos[3]+infos[1]*infos[2]*infos[4]+orig.length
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

const quadros=[...passos(28),...passos(22,n)]
const bloco=Buffer.concat([ints(10,33,21,0,1,0),Buffer.alloc(54),...quadros.map(emitir)])
assert.equal(bloco.length,24+54*(1+desloc))
const verificar=process.argv.includes('--verificar')
const zip=deflateSync(bloco,{level:6})
const arquivo=Buffer.concat([assinatura,ints(zip.length,1,150),zip])
const ler=verificar?readFileSync(destino):arquivo
assert(ler.subarray(0,4).equals(assinatura))
assert.equal(ler.readUInt32LE(4)+16,ler.length)
assert.deepEqual([ler.readUInt32LE(8),ler.readUInt32LE(12)],[1,150])
assert(inflateSync(ler.subarray(16),{maxOutputLength:limite}).equals(bloco))
rig.liberar()

if (!verificar) writeFileSync(destino,arquivo)
console.log('EVED',orig.length*malhas.length,'registros ATC. VAD1',ler.length,'bytes.')
