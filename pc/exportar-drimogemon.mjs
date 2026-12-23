// node local/pc/drimogemon-poses/poses-drimogemon.mjs [--verificar]
// Ou, após copiar para pc/exportar-drimogemon.mjs, node pc/exportar-drimogemon.mjs.
// DRI2 contém três faixas específicas de EDOR (4/28/29). O PC lê as
// outras duas (0/2) no próprio 158.atc. O laço de 28 termina em q=40,
// mas o arquivo conserva a cauda de retorno até q=54.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.', import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs', aqui))
const base = new URL(instalado ? '../' : '../../../', aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-drimogemon.dat' : 'poses-drimogemon.dat', aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs', base))
const {abrir, animacao} = await import(new URL('src/modelos/malha.mjs', base))
const {montar} = await import(new URL('src/modelos/cena.mjs', base))
const {criar} = await import(new URL('src/estudo/geometria.mjs', base))
const id = 158

// Conferir os registros de EDOR e as instruções do roteiro nos túneis.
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
  const mod = i => i & 65535
  assert.deepEqual(palavras(47075,197922,7),[158,1,1061,0,mod(-797),0,300])
  assert.deepEqual(palavras(47338,198682,7),[158,1,2869,0,1950,0,1979])
  assert.deepEqual(palavras(47338,198772,7),[158,1,2992,0,3018,0,1979])
  assert.deepEqual(palavras(47665,66458,7),[158,2,mod(-897),0,305,0,3500])
  assert.deepEqual(palavras(51643,198302,7),[158,1,mod(-994),0,mod(-1315),0,512])
  assert.deepEqual(palavras(142982,2776,3), [70+256*id,71+256*id,0])
  const scn = (p,...v) => assert.deepEqual(palavras(142589,p,v.length),v.map(mod))
  scn(104472,86,0x1c05,254)
  scn(104572,86,0x1c05,90,0xa08)
  scn(104634,86,0x1c05,86,4349,103,20)
  scn(105682,0x054e,1061,-767,0)
  for (const p of [106588,116816,116924,117650]) scn(p,86,0x1d05)
  scn(116780,0x056c,-1134,-566,3,103,5,1357,3072)
  scn(117670,0x054e,600,1700,1)
  scn(117694,103,25,76,1533,76,1532)
  scn(117718,90,0x808)
} finally { closeSync(fd) }

const disco = lerDisco()
const registro = disco.find(a => a.id === id)
assert.equal(registro.codigo, 'EDOR')
assert.equal(registro.nome, 'Drimogemon')
const m = abrir(registro)
assert.equal(m.ossos.length,28)
// O comparativo com DORI só verifica a procedência. A fonte é sempre EDOR.
const parceiro = abrir(disco.find(a => a.id === 38))
assert.deepEqual(m.ossos, parceiro.ossos)
const canais = [0,2,4,28,29]
const faixas = canais.map(canal => {
  const clipe = m.clipes.find(c => c.id === canal)
  const faixa = animacao(m,clipe)
  const equivalente = parceiro.clipes.find(c => c.id === canal)
  if (canal === 4) assert.notDeepEqual(faixa,animacao(parceiro,equivalente))
  else assert.deepEqual(faixa,animacao(parceiro,equivalente))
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
      else assert.fail('Comando inesperado em EDOR: ' + op)
    }
  }
  assert.equal(prox(),0)
  assert.deepEqual(ciclos,[[1,255],[canal === 28 ? 41 : n,1]])
  const eventos = {2:[[8,269],[21,269]],4:[[6,269],[18,269]],28:[[0,259],[20,259]]}
  assert.deepEqual(sons,eventos[canal] ?? [])
  console.log('EDOR',canal,'quadros',n,'sons [q,id]',JSON.stringify(sons))
  assert(faixa.copias.every(c=>c[2]===2072 && c[3]===0))
  const trocas = {
    0:[[0,10312],[7,6216],[9,8264],[12,6216],[14,10312]],
    28:[[0,8264],[10,6216],[20,8264],[30,6216],[41,10312]],
    29:[[0,4168]],
  }
  assert.deepEqual(faixa.copias.map(c => c.slice(0,2)),trocas[canal] ?? [[0,10312]])
  return faixa.quadros
})
assert.deepEqual(faixas.map(f=>f.length),[21,29,25,55,65])
assert.deepEqual(faixas.map(f=>f.at(-1)[8]),[0,-440,-840,-30,0])
assert.deepEqual([0,20,44,64].map(q=>Math.round(faixas[4][q][39])),[0,-4096,-8192,-12288])
assert.deepEqual([0,10,20,30,40].map(q=>faixas[3][q][6]),[0,0,110,110,0])
assert(faixas[4].every(q=>!q[6]&&!q[7]&&!q[8]))

const {objetos,modo} = criar(id,m,1)
assert.equal(modo,1)
assert(objetos.pivos)
const frente = Float32Array.from({length:objetos[1].skin},(_,i)=>objetos[1].dados[i*8])
const rig = montar(m.ossos,objetos,null)
// O primeiro posicionamento calcula os pivôs da malha refinada no repouso.
rig.posar(faixas[0][0])
rig.grupo.updateMatrixWorld(true)
const ordem = [0,4,8,12, 1,5,9,13, 2,6,10,14]
const partes = []
rig.grupo.traverse(no => { if (no.isMesh && no.geometry.index.count) partes.push(no) })
const atc = readFileSync(new URL('pc/recursos/atores/158.atc',base))
const ints = (...v) => Buffer.from(Uint32Array.from(v).buffer)
const u32 = (p,n) => Array.from({length:n}, (_,i) => atc.readUInt32LE(p+4*i))
assert.equal(atc.toString('ascii',0,4),'ATC1')
const [ator,w,h,nt,na,np,n0,n1,n2] = u32(4,9)
assert.deepEqual([ator,w,h,nt,na,np,n0,n1,n2], [id,m.tex.w,m.tex.altura,0,0,19,21,29,21])
assert.equal(np,partes.length)
let p = 40+n0+n1+n2
const pecas = partes.map((no,j) => {
  const [nv,ni,nf] = u32(p,3)
  assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,j===0?15052:0])
  p += 12
  const v = no.geometry.attributes.position.data.array
  for (let i=0; i<nv; i++) {
    for (let k=0; k<6; k++) assert.equal(atc.readFloatLE(p+40*i+4*k),v[i*8+k])
    assert.equal(atc[p+40*i+36],255)
  }
  p += nv*40
  assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+ni*2)))
  p += ni*2
  const flex = Array.from({length:nf},(_,i)=>atc.readUInt16LE(p+2*i))
  p += nf*2
  const stride = 48+12*nf, pos = p
  p += stride*(n0+n1+n2)
  return {no,v,base:v.slice(),flex,move:new Set(flex),stride,pos}
})
assert.equal(atc.length,p)

// Os olhos não fazem parte dos índices flexíveis do ATC. O visor interpola
// o ponto aberto e o alvo fechado com pesos .945 e .42. Guardar o mesmo
// destino em Q5, uma única vez, para os dois lados e todos os quadros.
const rosto = pecas[0], palpebras = objetos[1].blink
assert.equal(rosto.v,objetos[1].dados)
assert.deepEqual([palpebras[0],palpebras.at(-1),palpebras.length],[20362,23319,2520])
assert(palpebras.every(i=>!rosto.move.has(i)))
const inicio = palpebras[0], tam = palpebras.at(-1)+1-inicio
const fechados = new Int16Array(tam*3)
rig.piscar(0)
for(let j=0;j<fechados.length;j++) {
  const v = rosto.v[(inicio+Math.floor(j/3))*8 + j%3]
  const x = Math.round(v*32)
  assert(Number.isFinite(x)&&Math.abs(x)<=32767)
  fechados[j]=x
}
for (const peso of [.055,.58,1]) {
  rig.piscar(peso)
  for(let j=0;j<fechados.length;j++) {
    const k=(inicio+Math.floor(j/3))*8+j%3
    const x=rosto.base[k]*peso+(1-peso)*fechados[j]/32
    assert(Math.abs(rosto.v[k]-x)<.016)
  }
}
// A pele do dorso é a mesma de src/modelos/cena.mjs. Guardar os cinco
// pesos e as transformações relativas ao crânio, em vez de duplicar
// 15052 posições e normais para cada uma das 145 amostras.
const juntas=[]
rig.grupo.traverse(o=>{if(o.isGroup && o!==rig.grupo)juntas.push(o)})
assert.equal(juntas.length,m.ossos.length)
for(const [j,no] of juntas.entries()) assert.equal(juntas.indexOf(no.parent),m.ossos[j][1])
const cranio=juntas[3].matrixWorld
const ossos=[3,2,18,19,5].map(i=>juntas[i].matrixWorld)
const repouso=ossos.map(b=>b.clone().invert().multiply(cranio))
const pesos=new Float32Array(rosto.flex.length*5)
function suave(x,ini,fim){
  const k=Math.max(0,Math.min(1,(x-ini)/(fim-ini)))
  return k*k*(3-2*k)
}
for(const [i,v] of rosto.flex.entries()){
  const x=frente[v], a=suave(x,12,93), b=suave(x,-133,-20), c=suave(x,-200,-127)
  const queixo=objetos[1].jaw[v]||0
  pesos.set([a-queixo,b-a,c-b,1-c,queixo],5*i)
  const grupo=pesos.subarray(5*i,5*i+5)
  assert(Math.abs(grupo.reduce((x,y)=>x+y)-1)<1e-6)
}
const poses = []
let resto = 0, maiorPos=0, maiorNorm=0
function conferir(quad){
  const f=Math.fround
  const tr=new Float32Array(12)
  const {v,base,flex}=rosto
  for (let i=0;i<flex.length;i++) {
    const j=flex[i]*8
    tr.fill(0)
    for (let b=0;b<5;b++){
      const w=pesos[i*5+b]
      if (!w) continue
      for(let k=0;k<12;k++)tr[k]+=f(w*quad[12*b+k])
    }
    const produto=(k,q)=>f(f(f(tr[k]*base[q])+f(tr[k+1]*base[q+1]))+f(tr[k+2]*base[q+2]))
    const nx=produto(0,j+3),ny=produto(4,j+3),nz=produto(8,j+3)
    const n=f(Math.sqrt(f(f(f(nx*nx)+f(ny*ny))+f(nz*nz))))
    assert(n>0)
    maiorNorm=Math.max(maiorNorm,Math.abs(f(nx/n)-v[j+3]),Math.abs(f(ny/n)-v[j+4]),Math.abs(f(nz/n)-v[j+5]))
    for(let k=0;k<3;k++) maiorPos=Math.max(maiorPos,Math.abs(f(produto(4*k,j)+tr[4*k+3])-v[j+k]))
  }
}

for (const [k,faixa] of faixas.entries()) {
  const clipe=canais[k]
  for (const [i,q] of faixa.entries()) {
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    assert.equal(q[7],0)
    for (const {no,v,base,flex,move,pos,stride} of pecas) {
      // Manter a posição deitada do 28 e a oscilação de 4. A corrida
      // em Z é aplicada pela cena. Os clipes 0 e 2 são lidos do ATC.
      const mat = Float32Array.from(ordem, a => no.matrixWorld.elements[a])
      if(clipe===28 || clipe===4) mat[3]+=q[6]
      if(clipe===28) mat[11]-=q[8]
      assert(mat.every(Number.isFinite))
      const pele=new Int16Array(k<2?flex.length*6:0)
      if(k<2)for(let j=0;j<flex.length;j++)for(let t=0;t<6;t++){
        const x=Math.round(v[8*flex[j]+t]*(t<3?32:32767))
        assert(Number.isFinite(x) && Math.abs(x)<=32768)
        pele[j*6+t]=Math.max(-32767,Math.min(32767,x))
      }
      if (flex.length) for(let j=0;j<v.length/8;j++) {
        if (move.has(j))continue
        for(let t=0;t<6;t++) resto=Math.max(resto,Math.abs(base[j*8+t]-v[j*8+t]))
      }
      const b=Buffer.concat([Buffer.from(mat.buffer),Buffer.from(pele.buffer)])
      if(k<2) {
        const off=pos+stride*(i+(k===1?n0:0))
        assert(b.equals(atc.subarray(off,off+stride)))
      } else poses.push(b)
    }
    if(k>=2){
      const inv=cranio.clone().invert()
      const quad=new Float32Array(5*12)
      for(let j=0;j<5;j++){
        const mat=inv.clone().multiply(ossos[j]).multiply(repouso[j])
        quad.set(ordem.map(i=>mat.elements[i]),12*j)
      }
      conferir(quad)
      poses.push(Buffer.from(quad.buffer))
    }
  }
}
rig.liberar()
assert(resto<.001 && maiorPos<.001 && maiorNorm<.00001)
const tamanhos=faixas.slice(2).map(f=>f.length)
const nq=tamanhos.reduce((a,b)=>a+b,0)
const dados=Buffer.concat([Buffer.from('DRI2'),ints(id,np,...tamanhos,inicio,tam,rosto.flex.length),
  Buffer.from(fechados.buffer),Buffer.from(pesos.buffer),...poses])
assert.equal(dados.length,36+tam*6+rosto.flex.length*20+nq*48*(np+5))
if(process.argv.includes('--verificar'))assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('DRI2',dados.length,'bytes, desvio máximo por componente', {resto,maiorPos,maiorNorm})
console.log('158.atc validado. sha256',createHash('sha256').update(dados).digest('hex'))
