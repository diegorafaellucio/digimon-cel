// Megaton Punch (46). node pc/exportar-megaton.mjs [--verificar]
// Os passos são pares [x,z] locais inteiros. Idade 1 é o índice zero.
// As poses de ataque usam o terceiro canal e mantêm os pés fixos na malha.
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
const banco=dados('poses-megaton.dat'), passos=dados('passos-megaton.json')
const {especies}=ler('combate.json')
const grupos=[], tabela=[], deltas={}

// O terceiro canal do ATC contém o clipe 46. Verificar a igualdade de
// cada matriz e da pele antes de dispensar o suplemento para estes atores.
// ATC é agrupado por parte, o suplemento por quadro.
function conferirCanal(id,bloco,n) {
  const a=readFileSync(new URL('recursos/atores/'+id+'.atc',aqui))
  const [ator,w,h,nt,na,np,n0,n1,n2]=Array.from({length:9},(_,i)=>a.readUInt32LE(4+4*i))
  assert.deepEqual([ator,np,n2],[id,bloco.readUInt32LE(4),n])
  const texturas=[], pixels=w*h, base=40+4*nt
  let b=24
  for (let c=0;c<bloco.readUInt32LE(20);c++) {
    const t=bloco.readUInt32LE(b)
    b+=4
    const tex=Buffer.from(a.subarray(base,base+pixels))
    for (let i=0;i<t;i++) {
      const pos=bloco.readUInt32LE(b), tamanho=bloco.readUInt32LE(b+4)
      assert(pos+tamanho<=pixels)
      bloco.copy(tex,pos,b+8,b+8+tamanho)
      b+=8+tamanho
    }
    texturas.push(tex)
  }
  for(let q=0;q<n;q++) {
    const indice=a[base+pixels*na+n0+n1+q]
    const inicio=base+pixels*indice
    const tex=texturas[bloco[b+q]] ?? a.subarray(base,base+pixels)
    assert(indice<na && tex.equals(a.subarray(inicio,inicio+pixels)),
        'Expressão divergente em '+id+', quadro '+q)
  }
  b+=n
  const bytes=(bloco.length-b)/n
  assert(Number.isInteger(bytes) && bytes>0)
  let p=40+4*nt+w*h*na+n0+n1+n2, parte=0
  for(let k=0;k<np;k++) {
    const nv=a.readUInt32LE(p), ni=a.readUInt32LE(p+4), nf=a.readUInt32LE(p+8)
    const tam=48+12*nf
    p+=12+40*nv+2*ni+2*nf+(n0+n1)*tam
    for(let q=0;q<n;q++) {
      const inicio=b+parte+q*bytes
      assert(a.subarray(p,p+tam).equals(bloco.subarray(inicio,inicio+tam)),
          'ATC incompatível em '+id+', parte '+k+', quadro '+q)
      p+=tam
    }
    parte+=tam
  }
  assert.equal(p,a.length)
  assert.equal(parte,bytes)
}

for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(46)) continue
  const slot=golpes.indexOf(46)
  assert.equal(slot,golpes.lastIndexOf(46))
  const m=abrir(reg)
  const c=m.clipes.find(a=>a.id===46+slot)
  assert(c, 'MMD sem clipe do soco em '+id)
  const faixa=animacao(m,c)
  const n=faixa.quadros.length
  tabela.push([id,c.id,n])
  assert(n>=17 && n<=33)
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
  if (c.id===46) conferirCanal(id,bloco,n)
  else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,c.id===46?'ATC':'MEG1')
}

assert.deepEqual(tabela,ler('clipes-megaton.json'))
assert.equal(tabela.length,49)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),1151)
assert.equal(tabela.filter(t=>t[1]!==46).reduce((s,t)=>s+t[2],0),824)
assert.deepEqual(tabela.filter(t=>t[1]===46).map(t=>t[0]),[40,41,66,68,70,90,94,105,115,130,132,137,172])
assert.equal(grupos.length,32)
assert.deepEqual(grupos.filter(g=>g.ids.length>1).map(g=>g.ids),[[12,136],[26,148],[38,158],[42,65]])
assert.deepEqual(deltas[80],deltas[97])
assert.deepEqual(deltas[80],deltas[103])
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x,z])=>x||z)).length,32)
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar) assert(readFileSync(passos).equals(conteudo))
const n=finalizarBanco(banco,Buffer.from('MEG1'),grupos,verificar?readFileSync(banco):null)
if(!verificar) writeFileSync(passos,conteudo)
console.log('Megaton Punch • 36 gestos adicionais e 13 de ATC • poses',n,'bytes • passos',conteudo.length,'bytes')
