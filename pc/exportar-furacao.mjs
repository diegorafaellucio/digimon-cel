// Hurricane (15). node pc/exportar-furacao.mjs [--verificar]
// Em cópia parcial, DW_FURACAO_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_FURACAO_BASE ? pathToFileURL(resolve(process.env.DW_FURACAO_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-furacao.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-furacao.json')
const grupos=[], tabela=[], deltas={}
// O ator do Monte já tem a sequência completa no trecho de 60 a 124.
const cenas = new Map([[131,['guardioes','MNT1',2,60]]])
function conferirCena(id,bloco,n) {
  const [nome,magic,canal,base]=cenas.get(id)
  const a=readFileSync(new URL('recursos/dados/poses-'+nome+'.dat',pc))
  assert.equal(a.toString('ascii',0,4),magic)
  let anterior
  for(let i=4;i<a.length;) {
    const len=a.readUInt32LE(i), qtd=a.readUInt32LE(i+4)
    const ids=Array.from({length:qtd},(_,j)=>a.readUInt32LE(i+8+4*j))
    i+=8+4*qtd
    if(ids.includes(id)) {
      assert(!anterior)
      anterior=inflateSync(a.subarray(i,i+len),{maxOutputLength:20_000_000})
    }
    i+=len
  }
  assert(anterior,'Faixa de missão ausente: '+id)
  function recortar(buf,canal,base) {
    const [partes,x,y,z,k]=[0,4,8,12,16].map(i=>buf.readUInt32LE(i))
    const ns=[x,y,z],total=x+y+z,inicio=ns.slice(0,canal).reduce((v,u)=>v+u,base)
    assert(base+n<=ns[canal])
    let p=20
    const mapas=[]
    for(let j=0;j<k;j++){
      const ini=p,num=buf.readUInt32LE(p)
      p+=4
      for(let h=0;h<num;h++)p+=8+buf.readUInt32LE(p+4)
      mapas.push(buf.subarray(ini,p))
    }
    const atlas=Array.from(buf.subarray(p+inicio,p+inicio+n),i=>mapas[i])
    assert(atlas.length===n && atlas.every(Boolean))
    p+=total
    const tam=(buf.length-p)/total
    assert(Number.isInteger(tam) && tam>=partes*48)
    return {partes,atlas,poses:buf.subarray(p+inicio*tam,p+(inicio+n)*tam)}
  }
  const cena=recortar(anterior,canal,base)
  const mmd=recortar(bloco.subarray(4),2,0)
  assert.equal(cena.partes,mmd.partes)
  assert(cena.poses.equals(mmd.poses),'Transformações divergentes em '+id)
  assert(cena.atlas.every((a,i)=>a.equals(mmd.atlas[i])),'Texturas divergentes em '+id)
}

const registros=lerDisco()
for (const reg of registros) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(15)) continue
  const slot=golpes.indexOf(15)
  assert.equal(slot,golpes.lastIndexOf(15))
  const m=abrir(reg)
  const c=m.clipes.find(clip=>clip.id===46+slot)

  assert(c,'Sem Hurricane em '+id)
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
  assert.deepEqual([x,z],({33:[0,-145],37:[108,14],45:[0,100]})[id]??[0,0])
  assert(c.id>=48 && c.id<=58)
  const bloco=exportar(id,m,f)
  if(cenas.has(id)) conferirCena(id,bloco,n)
  else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_FURACAO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_FURACAO ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-furacao.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,19)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),1497)
assert(tabela.every(t=>t[2]>=41 && t[2]<=101))
assert.deepEqual(tabela.filter(t=>cenas.has(t[0])),[[131,48,65]])
assert.deepEqual(grupos.map(g=>g.ids),[[7],[19],[20],[21,143],[33],[37],[45],[50],[55],[56],[59],[61],[66],[85],[89],[102],[106]])
assert.deepEqual(tabela.filter(([id])=>deltas[id].every(([x,z])=>!x&&!z)).map(t=>t[0]),[7,21,59,61,66,106,131,143])
for(const [id,a] of [[7,131],[20,85],[21,106],[21,143]]) assert.deepEqual(deltas[id],deltas[a])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('FUR1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Hurricane • 1497 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
