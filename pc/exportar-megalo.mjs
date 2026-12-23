// Megalo Spark (11). node pc/exportar-megalo.mjs [--verificar]
// O índice 0 contém o passo da idade 1. A física aplica a raiz uma só vez.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {agrupar,exportar,finalizarBanco} from './exportar-chute.mjs'
import {movimento} from './exportar-raiz-48.mjs'

const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../../'].map(s=>new URL(s,aqui))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const ler=nome=>JSON.parse(readFileSync(dados(nome),'utf8'))
const verificar=process.argv.includes('--verificar')
const banco=dados('poses-megalo.dat'), passos=dados('passos-megalo.json')
const {especies}=ler('combate.json')
const grupos=[], tabela=[], deltas={}

// Os três adversários têm a faixa completa já entregue em um suplemento
// de missão. Conferir o trecho exato, inclusive as expressões por amostra.
const missoes = new Map([
  [130,['guardioes','MNT1',49,41,[41,23,123],2,82]],
  [131,['guardioes','MNT1',46,27,[21,25,162],2,0]],
  [168,['kokatorimon','KOK1',48,27,[49,27,71],1,0]]
])
function suplemento(id,nome,magic) {
  const banco=readFileSync(dados('poses-'+nome+'.dat'))
  assert.equal(banco.toString('ascii',0,4),magic)
  for (let p=4;p<banco.length;) {
    const n=banco.readUInt32LE(p), qtd=banco.readUInt32LE(p+4)
    assert(n>0 && qtd>0 && qtd<=180)
    const ids=Array.from({length:qtd},(_,k)=>banco.readUInt32LE(p+8+4*k))
    p+=8+4*qtd
    assert(p+n<=banco.length)
    if(ids.includes(id)) return inflateSync(banco.subarray(p,p+n),{maxOutputLength:20_000_000})
    p+=n
  }
  throw Error('Sem faixa '+magic+' para '+id)
}
function trecho(b,quadros,canal,offset,n) {
  assert.deepEqual([4,8,12].map(i=>b.readUInt32LE(i)),quadros)
  assert(offset+n<=quadros[canal])
  const inicio=quadros.slice(0,canal).reduce((s,x)=>s+x,offset)
  const total=quadros.reduce((s,x)=>s+x,0)
  let p=20
  const mapas=[]
  for(let a=0;a<b.readUInt32LE(16);a++) {
    const de=p, k=b.readUInt32LE(p)
    p+=4
    for(let t=0;t<k;t++) p+=8+b.readUInt32LE(p+4)
    mapas.push(b.subarray(de,p))
  }
  const atlas=Array.from(b.subarray(p+inicio,p+inicio+n),i=>mapas[i])
  assert(atlas.length===n && atlas.every(Boolean))
  p+=total
  const bytes=(b.length-p)/total
  assert(Number.isInteger(bytes) && bytes>=48*b.readUInt32LE(0))
  return {atlas,poses:b.subarray(p+inicio*bytes,p+(inicio+n)*bytes)}
}
for(const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if(!golpes?.includes(11))continue
  const slot=golpes.indexOf(11)
  assert.equal(slot,golpes.lastIndexOf(11))
  const m=abrir(reg), c=m.clipes.find(a=>a.id===46+slot)
  assert(c,'MMD sem Megalo Spark em '+id)
  const faixa=animacao(m,c), n=faixa.quadros.length
  assert(n>=27 && n<=41)
  tabela.push([id,c.id,n])
  deltas[id]=movimento(reg,c)
  assert.equal(deltas[id].length,n)
  let x=0,z=0
  for(const [i,[dx,dz]] of deltas[id].entries()) {
    x+=dx; z+=dz
    const q=faixa.quadros[i]
    assert.deepEqual(Array.from(q.slice(0,6)),[4096,4096,4096,0,0,0])
    assert(Math.abs(q[6]-x)<1.001 && Math.abs(q[8]-z)<1.001,'Raiz divergente '+id+' q'+i)
  }
  assert.equal(x,0)
  assert.equal(z,({18:-187,140:-187,20:128,85:128,42:-135,65:-135})[id]??0)
  const bloco=exportar(id,m,faixa)
  if(id===6 || id===130) assert(bloco.subarray(4).equals(suplemento(id,'estatua','EST1')), 'Devimon deve manter as mesmas 41 poses nas técnicas 11 e 17')
  if(missoes.has(id)) {
    const [nome,magic,clipe,tamanho,quadros,canal,offset]=missoes.get(id)
    assert.deepEqual([c.id,n],[clipe,tamanho])
    const extra=suplemento(id,nome,magic)
    assert.equal(extra.readUInt32LE(0),bloco.readUInt32LE(4))
    const a=trecho(extra,quadros,canal,offset,n)
    const b=trecho(bloco.subarray(4),[0,0,n],2,0,n)
    assert(a.poses.equals(b.poses) && a.atlas.every((v,i)=>v.equals(b.atlas[i])))
  } else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,missoes.get(id)?.[1]??'SPK1')
}

assert.deepEqual(tabela,ler('clipes-megalo.json'))
assert.equal(tabela.length,26)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),858)
assert.equal(grupos.length,19)
assert.deepEqual(grupos.filter(g=>g.ids.length>1).map(g=>g.ids),[[18,140],[20,85],[33,75],[42,65]])
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x,z])=>x||z)).length,17)
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x])=>x)).length,7)
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const n=finalizarBanco(banco,Buffer.from('SPK1'),grupos,verificar?readFileSync(banco):null)
if(!verificar) writeFileSync(passos,conteudo)
console.log('Megalo Spark • 23 gestos novos e 3 de missão • poses',n,'bytes • passos',conteudo.length,'bytes')
