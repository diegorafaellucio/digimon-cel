// Danger Sting (38). node pc/exportar-ferrao.mjs [--verificar]
// Os passos são pares [x,z] locais inteiros. Idade 1 é o índice zero.
// As poses de ataque usam o terceiro canal e mantêm os pés fixos na malha.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {inflateSync} from 'node:zlib'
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
const banco=dados('poses-ferrao.dat'), passos=dados('passos-ferrao.json')
const {especies}=ler('combate.json')
const grupos=[], tabela=[], deltas={}

// O canal 0 de EPIC no banco RAR1 já contém os 17 quadros completos.
// Comparar as matrizes e a pele do clipe, sem copiar as demais técnicas.
function conferirPiximon(bloco) {
  const raros=readFileSync(dados('poses-raros.dat'))
  assert.equal(raros.toString('ascii',0,4),'RAR1')
  assert.equal(raros.readUInt32LE(8),1)
  assert.equal(raros.readUInt32LE(12),173)
  const salvo=inflateSync(raros.subarray(16,16+raros.readUInt32LE(4)),{maxOutputLength:20_000_000})
  assert.equal(salvo.readUInt32LE(4),17)
  function poses(b) {
    const n=b.readUInt32LE(4)+b.readUInt32LE(8)+b.readUInt32LE(12)
    let pos=20
    for(let a=0;a<b.readUInt32LE(16);a++){
      const trechos=b.readUInt32LE(pos)
      pos+=4
      for(let t=0;t<trechos;t++) pos+=8+b.readUInt32LE(pos+4)
    }
    pos+=n
    const tamanho=(b.length-pos)/n
    assert(Number.isInteger(tamanho)&&tamanho>0)
    return b.subarray(pos,pos+17*tamanho)
  }
  assert(poses(salvo).equals(poses(bloco.subarray(4))))
}

for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(38)) continue
  const slot=golpes.indexOf(38)
  assert.equal(slot,golpes.lastIndexOf(38))
  const m=abrir(reg)
  const c=m.clipes.find(a=>a.id===46+slot)
  assert(c, 'MMD sem clipe do ferrão em '+id)
  const faixa=animacao(m,c)
  const n=faixa.quadros.length
  tabela.push([id,c.id,n])
  assert(n>=13 && n<=512)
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
  assert.deepEqual([x,z],[0,id===58 ? -500 : 0])
  const bloco=exportar(id,m,faixa)
  if (id===173) {
    assert.deepEqual([c.id,n],[46,17])
    conferirPiximon(bloco)
  } else {
    agrupar(grupos,id,bloco)
  }
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n)
}

assert.deepEqual(tabela,ler('clipes-ferrao.json'))
assert.equal(tabela.length,16)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),429)
assert.equal(grupos.length,14)
assert.deepEqual(grupos.filter(g=>g.ids.length>1).map(g=>g.ids),[[32,152]])
assert.deepEqual(deltas[49][10],[-8,-230])
assert.deepEqual(deltas[58].slice(25,29).map(p=>p[1]),[-196,-196,-196,-197])
assert.deepEqual(deltas[55],deltas[173])
assert.notDeepEqual(deltas[19],deltas[141])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar) assert(readFileSync(passos).equals(conteudo))
const n=finalizarBanco(banco,Buffer.from('FER1'),grupos,verificar?readFileSync(banco):null)
if(!verificar) writeFileSync(passos,conteudo)
console.log('Ferrão • 15 gestos adicionais e 1 de RAR1 • poses',n,'bytes • passos',conteudo.length,'bytes')

