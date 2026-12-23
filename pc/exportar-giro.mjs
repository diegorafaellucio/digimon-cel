// Spinning Shot (9). node pc/exportar-giro.mjs [--verificar]
// Em cópia parcial, DW_GIRO_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_GIRO_BASE ? pathToFileURL(resolve(process.env.DW_GIRO_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-giro.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-giro.json')
const grupos=[], tabela=[], deltas={}
const registros=lerDisco()
for (const reg of registros) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(9)) continue
  const slot=golpes.indexOf(9)
  assert.equal(slot,golpes.lastIndexOf(9))
  // EKUW (169) tem somente oito clipes de campo. Seu modelo 51 no
  // SLUS compartilha o esqueleto e fornece o ataque 9 no slot 49.
  const fonte=id===169?registros.find(f=>f.id===51):reg
  const modelo=abrir(reg)
  const m=id===169?abrir(fonte):modelo
  if(id===169) {
    assert.deepEqual(modelo.clipes.map(c=>c.id),[0,1,2,4,5,7,22,27])
    assert.equal(fonte.nome,reg.nome)
    assert.deepEqual(fonte.ossos,reg.ossos)
    assert.deepEqual([id,46+slot],[169,48])
  }
  const c=m.clipes.find(clip=>clip.id===46+especies[fonte.id].golpes.indexOf(9))

  assert(c,'Sem clipe de Spinning Shot em '+id)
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
  assert.equal(z,[31,96,151].includes(id)?100:0)
  assert(c.id>=47 && c.id<=57)
  const bloco=exportar(id,modelo,f)
  agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_GIRO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_GIRO ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-giro.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,25)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),1105)
assert(tabela.every(t=>t[2]>=35 && t[2]<=61))
assert.deepEqual(grupos.map(g=>g.ids),[[5],[6],[7],[20],[21],[31,96,151],[33],[37],
  [42,65,162],[45],[50],[51,169],[55],[56],[59],[67,102],[85],[95],[106]])
assert.deepEqual(Object.keys(deltas).filter(i=>!deltas[i].some(([x,z])=>x||z)).map(Number),
  [5,7,21,37,42,45,50,59,65,95,106,162])
for(const [id,a] of [[31,96],[31,151],[42,65],[42,162],[51,169],[67,102]])assert.deepEqual(deltas[id],deltas[a])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('GIR1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Spinning Shot • 1105 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
