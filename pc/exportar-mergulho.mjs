// Buster Dive (47). node pc/exportar-mergulho.mjs [--verificar]
// Em cópia parcial, DW_MERGULHO_BASE aponta para o PC com os recursos de leitura.
// O arquivo gerado fica sempre junto à cópia deste exportador.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,writeFileSync} from 'node:fs'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
const aqui=new URL('.',import.meta.url)
const pc=process.env.DW_MERGULHO_BASE ? pathToFileURL(resolve(process.env.DW_MERGULHO_BASE)+'/') : aqui
const raiz=['../','../../../../'].map(s=>new URL(s,pc))
    .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao}=await import(new URL('src/modelos/malha.mjs',raiz))
const {agrupar,exportar,finalizarBanco}=await import(new URL('exportar-chute.mjs',pc))
const {movimento}=await import(new URL('exportar-raiz-48.mjs',pc))
const dados=nome=>new URL('recursos/dados/'+nome,aqui)
const banco=dados('poses-mergulho.dat')
const verificar=process.argv.includes('--verificar')
const {especies}=JSON.parse(readFileSync(new URL('recursos/dados/combate.json',pc),'utf8'))

const passos=dados('passos-mergulho.json')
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

// As seis faixas de missão são usadas diretamente em Atores::desenhar.
// Conferir comprimentos, atlas e transformações quadro a quadro, inclusive
// o trecho de cada canal empacotado com outros golpes do mesmo ator.
const cenas = new Map([
  [70,  ['brinquedos', 'BRQ1', 1, 0]],
  [90,  ['skullgreymon', 'SKU1', 1, 0]],
  [136, ['guardioes', 'MNT1', 2, 0]],
  [137, ['raros', 'RAR1', 2, 21]],
  [148, ['skullgreymon', 'SKU1', 2, 35]],
  [162, ['etemon', 'ETE1', 2, 0]],
])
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
  if (!golpes?.includes(47)) continue
  const slot=golpes.indexOf(47)
  assert.equal(slot,golpes.lastIndexOf(47))
  const m=abrir(reg)
  const c=m.clipes.find(clip=>clip.id===46+slot)

  assert(c,'Sem Buster Dive em '+id)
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
  assert.equal(z,{"8":-400,"12":-600,"13":-500,"14":-490,"22":-720,"26":-750,"27":-500,"31":-700,"34":-910,"38":-800,"40":-800,"41":-300,"42":-800,"48":-1000,"60":-800,"63":-1000,"65":-800,"68":-650,"70":-480,"72":-910,"76":0,"79":-800,"90":-300,"96":-700,"105":-720,"132":-400,"136":-600,"137":-500,"144":-720,"148":-750,"149":-500,"151":-700,"162":-800}[id])
  assert(c.id>=46 && c.id<=52)
  const bloco=exportar(id,m,f)
  if(c.id===46) conferirCanal(id,bloco,n)
  else if(cenas.has(id)) conferirCena(id,bloco,n)
  else agrupar(grupos,id,bloco)
  console.log(id,reg.codigo,'clipe',c.id,'amostras',n,'ativos',seq.filter(([x,z])=>x||z).length,'tot',x,z)
}
const atores=readFileSync(new URL('src/atores.rs',aqui),'utf8')
const trecho=/const\s+CLIPES_MERGULHO\s*:[^=]+?=\s*\[([\s\S]*?)\]\s*;/.exec(atores)
assert(trecho,'Manifesto CLIPES_MERGULHO ausente')
assert.deepEqual(tabela,JSON.parse('['+trecho[1].trim().replace(/,$/,'')+']'))
const clipes=dados('clipes-mergulho.json')
if(existsSync(clipes))assert.deepEqual(JSON.parse(readFileSync(clipes,'utf8')),tabela)
assert.equal(tabela.length,33)
assert.equal(tabela.reduce((s,t)=>s+t[2],0),1697)
assert(tabela.every(t=>t[2]>=35 && t[2]<=81))
assert.deepEqual(tabela.filter(t=>t[1]===46),[[144,46,47],[149,46,51]])
assert.deepEqual(grupos.map(g=>g.ids),[[8,132],[12],[13],[14],[22,105],[26],[27],[31,96,151],[34],[38,79],[40],[41],[42,65],[48,63],[60],[68],[72],[76]])
assert(Object.values(deltas).every(seq=>seq.some(([x,z])=>x||z)))
for(const [id,a] of [[8,132],[12,136],[22,105],[22,144],[26,148],[27,149],[31,96],[31,151],[38,79],[41,90],[42,65],[42,162],[48,63]])assert.deepEqual(deltas[id],deltas[a])
const conteudo=Buffer.from(JSON.stringify(deltas)+'\n')
if(verificar)assert(readFileSync(passos).equals(conteudo))
const bytes=finalizarBanco(banco,Buffer.from('MRG1'),grupos,verificar?readFileSync(banco):null)
if(!verificar)writeFileSync(passos,conteudo)
console.log('Buster Dive • 1697 amostras • poses',bytes,'bytes • passos',conteudo.length,'bytes')
