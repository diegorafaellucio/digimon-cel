// Charm Perfume (36). node pc/exportar-perfume.mjs [--verificar]
// Em cópia parcial, DW_PERFUME_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_PERFUME_BASE ? pathToFileURL(resolve(process.env.DW_PERFUME_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-perfume.dat')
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

// A terceira faixa do banco de Ninjamon concatena #48 e #49.
// Conferir as 29 amostras do primeiro clipe com o MMD, inclusive o atlas,
// ainda que os índices de expressão sejam diferentes entre os dois bancos.
function conferirNinjamon(bloco) {
  const banco=readFileSync(new URL('recursos/dados/poses-ninjamon.dat',pc))
  assert.equal(banco.toString('ascii',0,4),'NIN1')
  assert.equal(banco.readUInt32LE(4),banco.length-16)
  assert.deepEqual([8,12].map(p=>banco.readUInt32LE(p)),[1,175])
  const a=readFileSync(new URL('recursos/atores/175.atc',pc))
  const ini=40+a.readUInt32LE(16)*4
  const tex=a.subarray(ini,ini+a.readUInt32LE(8)*a.readUInt32LE(12))
  function decodificar(b, tamanhos) {
    const u=p=>b.readUInt32LE(p)
    assert.equal(u(0),13)
    assert.deepEqual([4,8,12].map(u),tamanhos)
    let p=20
    const telas=Array.from({length:u(16)},()=>{
      const t=Buffer.from(tex), n=u(p)
      p+=4
      for(let j=0;j<n;j++){
        const i=u(p), tam=u(p+4)
        p+=8
        assert(i+tam<=t.length && p+tam<=b.length)
        b.copy(t,i,p,p+tam)
        p+=tam
      }
      return t
    })
    const total=tamanhos.reduce((s,n)=>s+n,0)
    const inicio=tamanhos[0]+tamanhos[1]
    const passo=(b.length-p-total)/total
    assert(Number.isInteger(passo) && passo>=13*48)
    const tela=Array.from({length:29},(_,i)=>telas[b[p+inicio+i]])
    const poses=b.subarray(p+total+passo*inicio,p+total+passo*(inicio+29))
    return {tela,poses}
  }
  const esp=decodificar(bloco.subarray(4),[0,0,29])
  const atual=decodificar(inflateSync(banco.subarray(16)),[35,31,70])
  assert(atual.poses.equals(esp.poses))
  for (let i=0;i<29;i++) assert(atual.tela[i].equals(esp.tela[i]))
}

const passos=dados('passos-perfume.json')
const grupos=[], tabela=[], deltas={}
for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(36)) continue
  const slot=golpes.indexOf(36)
  assert.equal(slot,golpes.lastIndexOf(36))
  const m=abrir(reg), c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Charm Perfume em '+id)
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
  assert.equal(z,0)
  const bloco=exportar(id,m,f)
  if(c.id===46) conferirAtaque(id,n,bloco)
  else if(id===175) conferirNinjamon(bloco)
  else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'passos ativos',seq.filter(([x,z])=>x||z).length)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_PERFUME\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_PERFUME ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-perfume.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,20)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),591)
assert.deepEqual(tabela.filter(t=>t[1]===46).map(t=>t[0]),[24,35,91])
assert.deepEqual(tabela.find(t=>t[0]===175),[175,48,29])
assert.deepEqual(tabela.find(t=>t[0]===141),[141,48,29])
assert.equal(grupos.length,16)
assert(grupos.every(g=>g.ids.length===1))
assert.deepEqual(Object.keys(deltas).filter(i=>deltas[i].some(([x,z])=>x||z)).map(Number),
                 [10,25,55,58,77,99,111,141,175])
assert.deepEqual(Object.keys(deltas).filter(i=>deltas[i].some(([x])=>x)).map(Number),[10])
for (const [id,z] of [[10,50],[25,25],[55,-20],[58,10],[111,87],[141,0]]) {
  assert.equal(deltas[id].slice(0,21).reduce((s,d)=>s+d[1],0),z)
}
for(const [a,b] of [[25,77],[25,99],[58,175]])assert.deepEqual(deltas[a],deltas[b])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('PRF1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Charm Perfume • 591 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
