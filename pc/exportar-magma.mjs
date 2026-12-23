// Magma Bomb (4). node pc/exportar-magma.mjs [--verificar]
// Em cópia parcial, DW_MAGMA_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_MAGMA_BASE ? pathToFileURL(resolve(process.env.DW_MAGMA_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-magma.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

// O ATC armazena as peças em sequência. O suplemento armazena quadros.
// Remontar a faixa de ataque em memória e comparar também o atlas de cada pose.
function conferirAtaque(id,n,bloco) {
  const a=readFileSync(new URL('recursos/atores/'+id+'.atc',pc)), u=i=>a.readUInt32LE(i)
  assert.equal(a.toString('ascii',0,4),'ATC1')
  assert.equal(u(4),id)
  const [w,h,cores,expressoes,partes,n0,n1,n2]=[8,12,16,20,24,28,32,36].map(u)
  assert.equal(n2,n)
  const b=bloco.subarray(4), le=i=>b.readUInt32LE(i)
  assert.deepEqual([0,4,8,12].map(le),[partes,0,0,n])
  const ini=40+4*cores, tex=w*h
  const mapas=[]
  let p=20
  for(let j=0;j<le(16);j++) {
    const base=Buffer.from(a.subarray(ini,ini+tex))
    const count=le(p); p+=4
    for(let k=0;k<count;k++) {
      const dest=le(p),len=le(p+4)
      assert(dest+len<=tex)
      p+=8; b.copy(base,dest,p,p+len); p+=len
    }
    mapas.push(base)
  }
  let t=ini+expressoes*tex+n0+n1
  for(let k=0;k<n;k++) {
    assert(a[t+k]<expressoes)
    const e=ini+a[t+k]*tex
    assert(mapas[b[p+k]].equals(a.subarray(e,e+tex)))
  }
  t+=n; p+=n
  const poses=Array.from({length:n},()=>[])
  for(let j=0;j<partes;j++) {
    const nv=u(t),ni=u(t+4),nf=u(t+8),stride=48+12*nf
    t+=12+nv*40+ni*2+nf*2+(n0+n1)*stride
    for(let k=0;k<n;k++) {
      poses[k].push(a.subarray(t,t+stride)); t+=stride
    }
  }
  assert.equal(t,a.length)
  assert(Buffer.concat(poses.flat()).equals(b.subarray(p)))
}

const passos=dados('passos-magma.json')
const grupos=[], tabela=[], deltas={}
for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(4)) continue
  const slot=golpes.indexOf(4)
  assert.equal(slot,golpes.lastIndexOf(4))
  const m=abrir(reg), c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Magma Bomb em '+id)
  const f=animacao(m,c), n=f.quadros.length
  tabela.push([id,c.id,n])
  const seq=deltas[id]=movimento(reg,c)
  assert.equal(seq.length,n)
  let x=0,z=0
  for (const [i,[dx,dz]] of seq.entries()) {
    x+=dx; z+=dz
    const q=f.quadros[i]
    assert.deepEqual(Array.from(q.slice(0,6)),[4096,4096,4096,0,0,0])
    assert(Math.abs(q[6]-x)<1.001 && Math.abs(q[8]-z)<1.001,'Raiz de '+id+' em q'+i)
  }
  assert.equal(x,0)
  assert.equal(z,({10:-450,34:-55,89:-55,154:-55})[id]??0)
  const bloco=exportar(id,m,f)
  if(c.id===46) conferirAtaque(id,n,bloco)
  else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'passos ativos',seq.filter(([x,z])=>x||z).length)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_MAGMA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_MAGMA ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-magma.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,23)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),973)
assert.deepEqual(tabela.filter(t=>t[1]===46).map(t=>t[0]),[59,101,113,129,133,154,175])
assert.equal(grupos.length,15)
assert.deepEqual(grupos.filter(g=>g.ids.length>1).map(g=>g.ids),[[84,98]])
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x,z])=>x||z)).length,17)
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x])=>x)).length,12)
for(const [a,b] of [[3,84],[3,98],[5,129],[9,133],[34,89],[34,154],[58,175],[69,101],[80,97]])
  assert.deepEqual(deltas[a],deltas[b])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('MGM1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Magma Bomb • 973 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
