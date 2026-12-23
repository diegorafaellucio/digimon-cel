// Poison Powder (32). node pc/exportar-veneno.mjs [--verificar]
// Em cópia parcial, DW_VENENO_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_VENENO_BASE ? pathToFileURL(resolve(process.env.DW_VENENO_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-veneno.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-veneno.json')
const grupos=[], tabela=[], deltas={}
const registros=lerDisco()
for (const reg of registros) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(32)) continue
  const slot=golpes.indexOf(32)
  assert.equal(slot,golpes.lastIndexOf(32))
  // EKUW (169) tem somente oito clipes de campo. Seu modelo 51 no
  // SLUS compartilha o esqueleto e fornece o ataque 32 no slot 54.
  const fonte=id===169?registros.find(f=>f.id===51):reg
  const modelo=abrir(reg)
  const m=id===169?abrir(fonte):modelo
  if(id===169) {
    assert.deepEqual(modelo.clipes.map(c=>c.id),[0,1,2,4,5,7,22,27])
    assert.equal(fonte.nome,reg.nome)
    assert.deepEqual(fonte.ossos,reg.ossos)
    assert.deepEqual([id,46+slot],[169,50])
  }
  const c=m.clipes.find(clip=>clip.id===46+especies[fonte.id].golpes.indexOf(32))

  assert(c,'Sem clipe de Poison Powder em '+id)
  const f=animacao(m,c), n=f.quadros.length
  tabela.push([id,46+slot,n])
  const seq=deltas[id]=movimento(fonte,c)
  assert.equal(seq.length,n)
  let x=0,z=0
  for (const [i,[dx,dz]] of seq.entries()) {
    x+=dx; z+=dz
    const q=f.quadros[i]
    assert.deepEqual(Array.from(q.slice(0,6)),[4096,4096,4096,0,0,0])
    assert(Math.abs(q[6]-x)<1.001 && Math.abs(q[8]-z)<1.001,'Raiz de '+id+' em q'+i)
  }
  assert.equal(x,0)
  assert.equal(z,0)
  assert(c.id>=47 && c.id<=58)
  const bloco=exportar(id,modelo,f)
  agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_VENENO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_VENENO ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-veneno.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,18)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),774)
assert(tabela.every(t=>t[2]>=37 && t[2]<=51))
assert.deepEqual(grupos.map(g=>g.ids),[[10],[19],[24],[25],[32],[35],[46,164],[51,169],
  [55],[58],[60],[74],[77],[86],[91],[99]])
assert.deepEqual(tabela.filter(([id])=>deltas[id].some(([x,z])=>x||z)).map(t=>t[0]),[10,25,35,77,91,99])
for(const [id,a] of [[25,77],[25,99],[35,91],[46,164],[51,169]])assert.deepEqual(deltas[id],deltas[a])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('VEN1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Poison Powder • 774 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
