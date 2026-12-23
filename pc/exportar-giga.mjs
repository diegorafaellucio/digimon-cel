// Giga Freeze (16). node pc/exportar-giga.mjs [--verificar]
// Em cópia parcial, DW_GIGA_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_GIGA_BASE ? pathToFileURL(resolve(process.env.DW_GIGA_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-giga.dat')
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

// Os dois chefes já trazem as 45 poses no segundo canal. Comparar
// os pixels de atlas de cada quadro e a sequência de todas as matrizes.
function conferirChefe(id,bloco) {
  const [nome,tag,partes,quadros]=id===144
    ? ['garurumon','GAR1',20,[55,45,78]]
    : ['megadramon','MGD1',23,[33,45,152]]
  const b=readFileSync(new URL('recursos/dados/poses-'+nome+'.dat',pc))
  assert.equal(b.toString('ascii',0,4),tag)
  assert.deepEqual([4,8,12].map(i=>b.readUInt32LE(i)),[b.length-16,1,id])
  const salvo=inflateSync(b.subarray(16),{maxOutputLength:20_000_000})
  function faixa(a,ns) {
    assert.deepEqual([0,4,8,12].map(i=>a.readUInt32LE(i)),[partes,...ns])
    let p=20
    const mapas=[]
    for(let j=0;j<a.readUInt32LE(16);j++) {
      const ini=p,n=a.readUInt32LE(p)
      p+=4
      for(let k=0;k<n;k++)p+=8+a.readUInt32LE(p+4)
      mapas.push(a.subarray(ini,p))
    }
    const total=ns.reduce((x,y)=>x+y)
    const atlas=Array.from(a.subarray(p+ns[0],p+ns[0]+45),i=>mapas[i])
    assert(atlas.length===45 && atlas.every(Boolean))
    p+=total
    const tamanho=(a.length-p)/total
    assert(Number.isInteger(tamanho) && tamanho>=partes*48)
    return {atlas,poses:a.subarray(p+ns[0]*tamanho,p+(ns[0]+45)*tamanho)}
  }
  const atc=faixa(salvo,quadros)
  const mmd=faixa(bloco.subarray(4),[0,0,45])
  assert(atc.poses.equals(mmd.poses))
  assert(atc.atlas.every((a,i)=>a.equals(mmd.atlas[i])))
}

const passos=dados('passos-giga.json')
const grupos=[], tabela=[], deltas={}
for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(16)) continue
  const slot=golpes.indexOf(16)
  assert.equal(slot,golpes.lastIndexOf(16))
  const m=abrir(reg), c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Giga Freeze em '+id)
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
  assert.equal(z,({35:-42,101:-114})[id]??0)
  const bloco=exportar(id,m,f)
  if (c.id===46) {
    assert([72,112].includes(id))
    conferirAtaque(id,n,bloco)
  } else if(id===144 || id===172) {
    assert.equal(c.id,id===144?48:47)
    conferirChefe(id,bloco)
  } else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'passos ativos',seq.filter(([x,z])=>x||z).length)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_GIGA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_GIGA ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-giga.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,31)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),1313)
assert.deepEqual([41,45,51].map(n=>tabela.filter(t=>t[2]===n).length),[22,8,1])
assert.deepEqual(grupos.map(g=>g.ids),[[4],[6,130],[10],[22,105],[23],[24],[26],[35],
  [37],[49],[52],[54],[57],[61],[64],[66],[80],[93],[94],[100],[101],[103],[104],[107],[110]])
assert.deepEqual(Object.keys(deltas).filter(i=>deltas[i].some(([x,z])=>x||z)).map(Number),
  [6,10,22,35,37,49,61,66,72,94,100,101,105,107,110,112,130,144])
for(const [id,a] of [[6,130],[22,105],[22,144],[54,172]])assert.deepEqual(deltas[id],deltas[a])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('GIG1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Giga Freeze • 1313 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
