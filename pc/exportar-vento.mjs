// Wind Cutter (13). node pc/exportar-vento.mjs [--verificar]
// Em cópia parcial, DW_VENTO_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_VENTO_BASE ? pathToFileURL(resolve(process.env.DW_VENTO_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-vento.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-vento.json')
const grupos=[], tabela=[], deltas={}
for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(13)) continue
  const slot=golpes.indexOf(13)
  assert.equal(slot,golpes.lastIndexOf(13))
  const m=abrir(reg), c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Wind Cutter em '+id)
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
  assert.equal(x,id===67?10:0)
  assert.equal(z,({19:-60,31:80,51:-60,61:-100,67:-13,96:80,151:80})[id]??0)
  assert(c.id>=47 && c.id<=54)
  const bloco=exportar(id,m,f)
  agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_VENTO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_VENTO ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-vento.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,20)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),550)
assert(tabela.every(t=>t[2]>=21 && t[2]<=35))
assert.deepEqual(grupos.map(g=>g.ids),[[7],[18],[19],[20],[21],[31,96,151],[33],[37],[45],
  [50],[51],[55],[59],[61],[67],[89],[95],[106]])
assert.deepEqual(Object.keys(deltas).filter(i=>!deltas[i].some(([x,z])=>x||z)).map(Number),
  [33,50,95])
for(const [id,a] of [[31,96],[31,151]])assert.deepEqual(deltas[id],deltas[a])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('VNT1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Wind Cutter • 550 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
