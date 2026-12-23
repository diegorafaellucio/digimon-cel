// Water Blit (20). node pc/exportar-agua.mjs [--verificar]
// Em cópia parcial, DW_AGUA_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_AGUA_BASE ? pathToFileURL(resolve(process.env.DW_AGUA_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-agua.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-agua.json')
const grupos=[], tabela=[], deltas={}
for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(20)) continue
  const slot=golpes.indexOf(20)
  assert.equal(slot,golpes.lastIndexOf(20))
  const m=abrir(reg), c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Water Blit em '+id)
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
  assert.equal(z,({4:50,83:50,109:25,128:50})[id]??0)
  const bloco=exportar(id,m,f)
  agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'passos ativos',seq.filter(([x,z])=>x||z).length)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_AGUA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_AGUA ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-agua.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,20)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),650)
assert.equal(grupos.length,18)
assert.deepEqual(grupos.filter(g=>g.ids.length>1).map(g=>g.ids),[[4,128],[46,164]])
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x,z])=>x||z)).length,12)
assert.equal(Object.values(deltas).filter(seq=>seq.some(([x])=>x)).length,4)
assert.deepEqual(deltas[4],deltas[83])
assert.deepEqual(deltas[4],deltas[128])
assert.deepEqual(deltas[46],deltas[164])
assert.deepEqual(deltas[46],deltas[86])
assert.deepEqual(deltas[10],deltas[61])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('WTR1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Water Blit • 650 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
