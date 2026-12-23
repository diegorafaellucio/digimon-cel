// node local/pc/leomon-poses/exportar-leomon.mjs [--verificar]
// Instalado em pc/, node pc/exportar-leomon.mjs [--verificar].
// LEO1. Ator 166 ELEO, canais #28, #22 e #24+#25.
// O clipe #46, a marcha e o repouso são lidos diretamente de 166.atc.
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {deflateSync,inflateSync} from 'node:zlib'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-leomon.dat' : 'poses-leomon.dat',aqui)
const {lerDisco,base} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))
const pasta=resolve(base,'pc/recursos')
const canais=[28,22,24,25]
const assinatura=Buffer.from('LEO1')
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
  const faixas = []
  const pele = malhas.map(no => {
    const nv = atc.readUInt32LE(p), ni = atc.readUInt32LE(p+4), nf = atc.readUInt32LE(p+8)
    assert.deepEqual([nv,ni], [no.geometry.attributes.position.count,no.geometry.index.count])
    p += 12 + 40*nv + 2*ni
    const indices = Array.from({length:nf}, (_,i) => atc.readUInt16LE(p+2*i))
    p += nf*2
    // Evitar aplicar os movimentos a uma versão com partes trocadas.
    for (let i=0; i<12; i++)
      assert.equal(Math.fround(no.matrixWorld.elements[ordem[i]]), atc.readFloatLE(p+4*i))
    assert.equal(nf,0)
    faixas.push(atc.subarray(p,p+48*(n0+n1+n2)))
    p += (48+12*nf)*(n0+n1+n2)
    return indices
  })
  assert.equal(p, atc.length)
  return {paleta, repouso, pele, faixasAtc:faixas}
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
  assert.deepEqual(tamanhos,[45,17,17,17])
  const {objetos,modo} = criar(id,m,1)
  const rig = montar(m.ossos, objetos, null)
  const inicial = animacao(m, m.clipes.find(c => c.id===0)).quadros[0]
  rig.posar(inicial)
  rig.grupo.updateMatrixWorld(true)
  const malhas = []
  rig.grupo.traverse(no => {
    if (no.isMesh && no.geometry.index.count) malhas.push(no)
  })
  const {paleta, repouso, pele, faixasAtc} = abrirAtc(id,m,malhas)
  // Confirmar as 1.029 matrizes das três animações já gravadas no ATC.
  let iq=0
  for(const c of [0,2,46]) {
    const faixa=animacao(m,m.clipes.find(x=>x.id===c))
    for(const q of faixa.quadros){
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      for(const [i,malha] of malhas.entries()){
        assert(pose(malha,[]).equals(faixasAtc[i].subarray(iq*48,(iq+1)*48)))
      }
      iq++
    }
  }
  assert.equal(iq,49)
  const atlas = [], expressoes = [], poses = []
  for (const [kFaixa,{quadros,copias}] of faixas.entries()) {
    let rosto = 0
    for (const [t,q] of quadros.entries()) {
      if (!t || copias.some(c => c[0]===t)) {
        const eventos = copias.filter(c => c[0]<=t).map(c => c.slice(1))
        if (objetos.palpebras) objetos.expressao(eventos)
        if (modo !== 1) rosto = expressao(m.tex,eventos,paleta,atlas)
      }
      expressoes.push(rosto)
      // #28 avança 2800 unidades e recua. O roteiro posiciona os pés.
      // #24 tem um ajuste local mínimo, sem troca de célula.
      assert.equal(q[7],0)
      if(kFaixa===2)rig.grupo.position.set(q[6],-q[7],-q[8])
      else rig.grupo.position.set(0,0,0)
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
    ints(id,malhas.length,45,17,34,atlas.length),
    ...texturas, Buffer.from(expressoes), ...poses
  ])
  const porQuadro = pele.reduce((n,p) => n+48+12*p.length, 0)
  assert.equal(bloco.length,24+texturas.reduce((n,t)=>n+t.length,0)+expressoes.length*(1+porQuadro))
  assert(bloco.length <= limite)
  assert.equal(atlas.length,1)
  assert(expressoes.every(v=>v===0))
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

const registros=lerDisco()
const reg=registros.find(r=>r.id===166)
assert.equal(reg.codigo,'ELEO')
const m=abrir(reg)
const faixas=canais.map(n=>animacao(m,m.clipes.find(c=>c.id===n)))
assert.equal(faixas[0].quadros[17][8],-2800)
assert.equal(faixas[0].quadros[20][8],-2740)
for(const f of faixas.slice(2)) assert.deepEqual(f.quadros[8],f.quadros[9])
for(const c of [22,24,25,28]) {
  const volta=repeticao(m,m.clipes.find(x=>x.id===c))
  assert.deepEqual(volta,c===24||c===25?[8,9]:[0,0])
}
const egob=registros.find(r=>r.id===125)
assert.equal(egob.codigo,'EGOB')
const o=abrir(egob)
const recuo=animacao(o,o.clipes.find(c=>c.id===40))
assert.equal(recuo.quadros.length,41)
assert.equal(recuo.quadros[20][8],330)
assert.deepEqual(recuo.copias.map(c=>c[0]),[0,16,26,36])
// Duas faixas de pares (lateral,frente) f32 little endian em unidades
// originais. 166/#28 ocupa 0..44, 125/#40 45..85. Sem escala de retrato.
const curvas=Buffer.alloc(86*8)
for(const [i,q] of [...faixas[0].quadros,...recuo.quadros].entries()){
  assert.equal(q[7],0)
  curvas.writeFloatLE(Math.abs(q[6])<1e-6?0:q[6],8*i)
  curvas.writeFloatLE(-q[8],8*i+4)
}
const payload=exportar(reg.id,m,faixas).subarray(4)
const validar=process.argv.includes('--verificar')
const v=validar?readFileSync(destino):Buffer.concat([
  assinatura,ints(0,1,166),deflateSync(payload,{level:6})])
if(!validar)v.writeUInt32LE(v.length-16,4)
assert.equal(v.toString('ascii',0,4),'LEO1')
assert(v.subarray(4,16).equals(ints(v.length-16,1,166)))
assert(inflateSync(v.subarray(16),{maxOutputLength:limite}).equals(payload))
const raizes=new URL('raizes-leomon.dat',destino)
if(validar)assert(readFileSync(raizes).equals(curvas))
else {
  writeFileSync(destino,v)
  writeFileSync(raizes,curvas)
}
console.log('LEO1 ELEO',payload.length,'bytes →',v.length)
