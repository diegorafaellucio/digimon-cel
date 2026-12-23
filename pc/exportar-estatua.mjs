// Ice Statue (17). node pc/exportar-estatua.mjs [--verificar]
// Os passos são pares [x,z] locais inteiros. Idade 1 é o índice zero.
// As poses de ataque usam o terceiro canal e mantêm os pés fixos na malha.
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
const banco=dados('poses-estatua.dat'), passos=dados('passos-estatua.json')
const {especies}=ler('combate.json')
const grupos=[], tabela=[], deltas={}

// Em FRZL08, o terceiro canal do banco GAR1 concatena os clipes #49
// (Ice Statue, índices 0..28) e #50. Validar exatamente as 29 poses
// do primeiro e suas expressões antes de reutilizar a faixa existente.
function conferirGarurumon(bloco) {
  const banco=readFileSync(dados('poses-garurumon.dat'))
  assert.equal(banco.toString('ascii',0,4),'GAR1')
  assert.equal(banco.readUInt32LE(4),banco.length-16)
  assert.equal(banco.readUInt32LE(8),1)
  assert.equal(banco.readUInt32LE(12),144)
  const gar=inflateSync(banco.subarray(16),{maxOutputLength:20_000_000})
  function lerTrecho(b,quadros) {
    assert.equal(b.readUInt32LE(0),20)
    assert.deepEqual([4,8,12].map(i=>b.readUInt32LE(i)),quadros)
    let p=20
    const mapas=[]
    for(let a=0;a<b.readUInt32LE(16);a++){
      const inicio=p
      const trechos=b.readUInt32LE(p)
      p+=4
      for(let t=0;t<trechos;t++) p+=8+b.readUInt32LE(p+4)
      mapas.push(b.subarray(inicio,p))
    }
    const inicio=quadros[0]+quadros[1], n=inicio+quadros[2]
    const atlas=Array.from(b.subarray(p+inicio,p+inicio+29),i=>mapas[i])
    assert(atlas.length===29 && atlas.every(Boolean))
    p+=n
    const tamanho=(b.length-p)/n
    assert.equal(tamanho,20*48)
    return {atlas,poses:b.subarray(p+inicio*tamanho,p+(inicio+29)*tamanho)}
  }
  const salvo=lerTrecho(gar,[55,45,78])
  const obtido=lerTrecho(bloco.subarray(4),[0,0,29])
  assert(salvo.poses.equals(obtido.poses))
  assert(salvo.atlas.every((tex,i)=>tex.equals(obtido.atlas[i])))
}

for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(17)) continue
  const slot=golpes.indexOf(17)
  assert.equal(slot,golpes.lastIndexOf(17))
  const m=abrir(reg)
  const c=m.clipes.find(a=>a.id===46+slot)
  assert(c, 'MMD sem clipe de gelo em '+id)
  const faixa=animacao(m,c)
  const n=faixa.quadros.length
  tabela.push([id,c.id,n])
  assert(n>=29 && n<=41)
  deltas[id]=movimento(reg,c)
  assert.equal(deltas[id].length,n)
  let x=0,z=0
  for (const [i,[dx,dz]] of deltas[id].entries()) {
    x+=dx; z+=dz
    const q=faixa.quadros[i]
    // A origem é uma translação da raiz, sem escalonamento ou giro local.
    assert.deepEqual(Array.from(q.slice(0,6)),[4096,4096,4096,0,0,0])
    assert(Math.abs(q[6]-x)<1.001 && Math.abs(q[8]-z)<1.001)
  }
  const bloco=exportar(id,m,faixa)
  if (id===144) {
    assert.deepEqual([c.id,n],[49,29])
    conferirGarurumon(bloco)
  } else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,id===144?'GAR1':'EST1')
}

assert.deepEqual(tabela,ler('clipes-estatua.json'))
assert.equal(tabela.length,18)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),621)
assert.equal(grupos.length,15)
assert.deepEqual(grupos.filter(g=>g.ids.length>1).map(g=>g.ids),[[6,130],[22,105]])
assert.deepEqual(deltas[22],deltas[105])
assert.deepEqual(deltas[22],deltas[144])
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x,z])=>x||z)).length,11)
for (const [id,seq] of Object.entries(deltas)) {
  const final=seq.reduce(([x,z],[dx,dz])=>[x+dx,z+dz],[0,0])
  assert.deepEqual(final,[0,({24:-300,49:-450,54:-180,61:-350,64:-180})[id] ?? 0])
}
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar) assert(readFileSync(passos).equals(conteudo))
const n=finalizarBanco(banco,Buffer.from('EST1'),grupos,verificar?readFileSync(banco):null)
if(!verificar) writeFileSync(passos,conteudo)
console.log('Ice Statue • 17 gestos adicionais e 1 de GAR1 • poses',n,'bytes • passos',conteudo.length,'bytes')
