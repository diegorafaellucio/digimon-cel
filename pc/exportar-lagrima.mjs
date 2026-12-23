// Tear Drop (23). node pc/exportar-lagrima.mjs [--verificar]
// Em cópia parcial, DW_LAGRIMA_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_LAGRIMA_BASE ? pathToFileURL(resolve(process.env.DW_LAGRIMA_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-lagrima.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-lagrima.json')
const grupos=[], tabela=[], deltas={}
// O terceiro canal do ATC contém o clipe 46. Verificar a igualdade de
// cada matriz e da pele antes de dispensar o suplemento para estes atores.
// ATC é agrupado por parte, o suplemento por quadro.
function conferirCanal(id,bloco,n) {
  const a=readFileSync(new URL('recursos/atores/'+id+'.atc',pc))
  const [ator,w,h,nt,na,np,n0,n1,n2]=Array.from({length:9},(_,i)=>a.readUInt32LE(4+4*i))
  assert.deepEqual([ator,np,n2],[id,bloco.readUInt32LE(4),n])
  const texturas=[], pixels=w*h, base=40+4*nt
  let b=24
  for (let c=0;c<bloco.readUInt32LE(20);c++) {
    const t=bloco.readUInt32LE(b)
    b+=4
    const tex=Buffer.from(a.subarray(base,base+pixels))
    for (let i=0;i<t;i++) {
      const pos=bloco.readUInt32LE(b), tamanho=bloco.readUInt32LE(b+4)
      assert(pos+tamanho<=pixels)
      bloco.copy(tex,pos,b+8,b+8+tamanho)
      b+=8+tamanho
    }
    texturas.push(tex)
  }
  for(let q=0;q<n;q++) {
    const indice=a[base+pixels*na+n0+n1+q]
    const inicio=base+pixels*indice
    const tex=texturas[bloco[b+q]] ?? a.subarray(base,base+pixels)
    assert(indice<na && tex.equals(a.subarray(inicio,inicio+pixels)),
        'Expressão divergente em '+id+', quadro '+q)
  }
  b+=n
  const bytes=(bloco.length-b)/n
  assert(Number.isInteger(bytes) && bytes>0)
  let p=40+4*nt+w*h*na+n0+n1+n2, parte=0
  for(let k=0;k<np;k++) {
    const nv=a.readUInt32LE(p), ni=a.readUInt32LE(p+4), nf=a.readUInt32LE(p+8)
    const tam=48+12*nf
    p+=12+40*nv+2*ni+2*nf+(n0+n1)*tam
    for(let q=0;q<n;q++) {
      const inicio=b+parte+q*bytes
      assert(a.subarray(p,p+tam).equals(bloco.subarray(inicio,inicio+tam)),
          'ATC incompatível em '+id+', parte '+k+', quadro '+q)
      p+=tam
    }
    parte+=tam
  }
  assert.equal(p,a.length)
  assert.equal(parte,bytes)
}

const registros=lerDisco()
for (const reg of registros) {
  const {id}=reg, golpes=especies[id]?.golpes
  if (!golpes?.includes(23)) continue
  const slot=golpes.indexOf(23)
  assert.equal(slot,golpes.lastIndexOf(23))
  const modelo=abrir(reg)
  const m=modelo
  const c=m.clipes.find(clip=>clip.id===46+slot)
  assert(c,'Sem clipe de Tear Drop em '+id)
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
  assert.equal(x,0)
  assert.equal(z,0)
  if(c.id===46) conferirCanal(id,bloco,n)
  else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
assert.equal(tabela.length,13)
assert.deepEqual(tabela.filter(r=>r[1]===46).map(r=>r[0]),[49,61,109,110])
assert.deepEqual(tabela.filter(r=>deltas[r[0]].some(([x,z])=>x||z)).map(r=>r[0]),[10,46,49,56,61,86,110])
assert.equal(tabela.reduce((s,r)=>s+r[2],0),312)
assert.equal(tabela.filter(r=>r[1]!==46).reduce((s,r)=>s+r[2],0),208)
assert.deepEqual(grupos.map(g=>g.ids),[[10],[23],[24],[35,91],[46],[56],[81],[86]])
const fonte=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const clipes=/const\s+CLIPES_LAGRIMA\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(fonte)
assert(clipes,'CLIPES_LAGRIMA ausente')
assert.deepEqual(tabela,JSON.parse('['+clipes[1].trim().replace(/,$/,'')+']'))
console.log('Grupos',JSON.stringify(grupos.map(g=>g.ids)))
console.log('Com deslocamento',JSON.stringify(tabela.filter(([id])=>deltas[id].some(([x,z])=>x||z)).map(t=>t[0])))
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('LAG1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Tear Drop • 312 amostras, 104 de ATC • poses',bytes,'bytes • passos',conteudo.length,'bytes')
