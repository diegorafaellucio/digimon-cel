// Odor Spray (49). node pc/exportar-odor.mjs [--verificar]
// Em cópia parcial, DW_ODOR_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_ODOR_BASE ? pathToFileURL(resolve(process.env.DW_ODOR_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-odor.dat')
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

const grupos=[], tabela=[]
for (const reg of lerDisco()) {
  const {id}=reg, golpes=especies[id]?.golpes
  if(!golpes?.includes(49)) continue
  const slot=golpes.indexOf(49)
  assert.equal(slot,golpes.lastIndexOf(49))
  const m=abrir(reg), c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Odor Spray em '+id)
  const f=animacao(m,c), n=f.quadros.length
  tabela.push([id,c.id,n])
  const passos=movimento(reg,c)
  assert(passos.length===n && passos.every(([x,z])=>x===0 && z===0))
  for(const q of f.quadros)
    assert.deepEqual(Array.from(q.slice(0,9)),[4096,4096,4096,0,0,0,0,0,0])
  const b=exportar(id,m,f)
  if(c.id===46) conferirAtaque(id,n,b)
  else agrupar(grupos,id,b)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,c.id===46?'ATC1':'ODR1')
}
assert.deepEqual(tabela,[[11,47,46],[39,47,41],[53,50,49],[73,46,41],[87,47,46],[135,46,46]])
const clipes=dados('clipes-odor.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.deepEqual(grupos.map(g=>g.ids),[[11,87],[39],[53]])
const bytes=finalizarBanco(banco,Buffer.from('ODR1'),grupos,verificar?readFileSync(banco):null)
console.log('Odor Spray • 269 amostras sem deslocamento • 4 gestos novos e 2 ATC •',bytes,'bytes')
