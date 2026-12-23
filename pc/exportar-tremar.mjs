// Tremar (40). node pc/exportar-tremar.mjs [--verificar]
// Em cópia parcial, DW_TREMAR_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_TREMAR_BASE ? pathToFileURL(resolve(process.env.DW_TREMAR_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-tremar.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-tremar.json')
const grupos=[], tabela=[], deltas={}
const registros=lerDisco()
for (const reg of registros) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(40)) continue
  const slot=golpes.indexOf(40)
  assert.equal(slot,golpes.lastIndexOf(40))
  const modelo=abrir(reg)
  const m=modelo
  const c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Tremar em '+id)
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
  assert.equal(x,0)
  const saldos={17:-46,34:-50,40:96,82:-46,139:-46,154:-50}
  assert.equal(z,saldos[id]??0)
  assert(c.id>=47 && c.id<=53)
  const bloco=exportar(id,modelo,f)
  agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
const fonte=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const clipes=/const\s+CLIPES_TREMAR\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
assert(clipes,'CLIPES_TREMAR ausente')
assert.deepEqual(tabela,JSON.parse('['+clipes[1].trim().replace(/,$/,'')+']'))
assert.equal(tabela.length,25)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),965)
assert.deepEqual(grupos.map(g=>g.ids),[[8,132],[12],[13],[14],[17],[26],[27],[34,154],[38,79,158],[40],[42,65],[47],[48,63],[50],[68,113],[82],[88],[139]])
assert.deepEqual(tabela.filter(([id])=>deltas[id].some(([x,z])=>x||z)).map(t=>t[0]),[17,34,40,47,82,88,139,154])
assert.deepEqual(deltas[17],deltas[82])
assert.deepEqual(deltas[17],deltas[139])
assert.deepEqual(deltas[34],deltas[154])
assert.deepEqual(deltas[47],deltas[88])

console.log('Grupos',JSON.stringify(grupos.map(g=>g.ids)))
console.log('Com deslocamento',JSON.stringify(tabela.filter(([id])=>deltas[id].some(([x,z])=>x||z)).map(t=>t[0])))
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('TRM1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Tremar • 965 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
