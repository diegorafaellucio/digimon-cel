// Meltdown (7). node pc/exportar-meltdown.mjs [--verificar]
// Em cópia parcial, DW_MELTDOWN_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_MELTDOWN_BASE ? pathToFileURL(resolve(process.env.DW_MELTDOWN_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-meltdown.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-meltdown.json')
const grupos=[], tabela=[], deltas={}
const registros=lerDisco()
for (const reg of registros) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(7)) continue
  const slot=golpes.indexOf(7)
  assert.equal(slot,golpes.lastIndexOf(7))
  const modelo=abrir(reg)
  const m=modelo
  const c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Meltdown em '+id)
  const f=animacao(m,c), n=f.quadros.length
  tabela.push([id,46+slot,n])
  const seq=deltas[id]=movimento(reg,c)
  assert.equal(seq.length,n)
  let x=0,z=0
  for (const [i,[dx,dz]] of seq.entries()) {
    x+=dx; z+=dz
    const q=f.quadros[i]
    assert.deepEqual(Array.from(q.slice(0,6)),[4096,4096,4096,0,0,0])
    assert(Math.abs(q[6]-x)<1.001 && Math.abs(q[8]-z)<1.001,'Raiz de '+id+' em q'+i)
  }
  const bloco=exportar(id,modelo,f)
  assert.deepEqual([x,z],[0,0])
  // MNT1 e DFE1 já preservam esses dois canais de missão.
  if (id !== 136 && id !== 174) agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
assert.deepEqual(tabela,[[5,52,57],[12,48,61],[21,52,61],[36,52,49],[47,50,61],[56,53,86],[59,50,74],[88,49,61],[113,47,49],[136,47,61],[174,46,86]])
assert.deepEqual(grupos.map(g=>g.ids),[[5],[12],[21],[36],[47],[56],[59],[88],[113]])
const fonte=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const clipes=/const\s+CLIPES_MELTDOWN\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
assert(clipes,'CLIPES_MELTDOWN ausente')
assert.deepEqual(tabela,JSON.parse('['+clipes[1].trim().replace(/,$/,'')+']'))
console.log('Grupos',JSON.stringify(grupos.map(g=>g.ids)))
console.log('Com deslocamento',JSON.stringify(tabela.filter(([id])=>deltas[id].some(([x,z])=>x||z)).map(t=>t[0])))
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('MEL1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Meltdown • 11 fichas, 9 blocos novos e 2 do Monte • poses',bytes,'bytes • passos',conteudo.length,'bytes')
