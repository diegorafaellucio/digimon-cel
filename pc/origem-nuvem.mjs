// node pc/origem-nuvem.mjs [--verificar]
// Electric Cloud 10. Lê a tabela de origem do EFE e a pose MMD individual
// só na abertura. As partículas e o projétil conservam esta origem inicial.
// --controles confere os rastros de RAM e vetores do ensaio privado.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../','../../../../','../../../../../'].map(s=>new URL(s,aqui))
 .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_nuvem.in',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-nuvem.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+10*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),266)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0xd00)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
const fim=efe.readUInt16LE(0xdca)
assert.equal(fim,21)
for (const p of [0xd24,0xf4e,0x10aa,0x1440]) assert.equal(efe.readUInt16LE(p),0x050e)
assert.equal(efe.readUInt16LE(0xf2e)+52,0x1434)
assert.equal(efe.readUInt16LE(0x16f6),0x090e)
const origem=new Map()
for(let p=52+efe.readUInt16LE(inicio+14);p<inicio;p+=10){
  const [id,...info]=Array.from({length:5},(_,k)=>efe.readInt16LE(p+2*k))
  if(id<0)break
  if(!origem.has(id))origem.set(id,info)
}
// O cabeçalho é a primeira pose. Os incrementos dos canais do
// quadro 1 só se aplicam na atualização seguinte, fora desta leitura.
function inicial({mmd,ossos},clipe){
  let p=clipe.inicio
  function ler(){p+=2;return mmd.readInt16LE(p-2)}
  const cab=ler()
  assert((cab&32767)>0)
  return ossos.map((_,i)=>Array.from({length:9},(_,j)=>i&&(j>=3||cab<0)?ler():j<3?4096:0))
}
const fichas=[]
for(const r of lerDisco()){
 const {id,ossos}=r
 if(id>=177)continue
 const golpes=exe.subarray(0x9ced7+52*id,0x9ced7+52*id+16)
 if(!golpes.includes(10))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(10)
 const clip=abrir(r).clipes.find(c=>c.id===clipe)
 assert(clip,id)
 const n=r.mmd.readUInt16LE(clip.inicio)&32767

 assert(osso>=0 && osso<ossos.length)
 assert.equal(passos[id].length,n)
 // A raiz executa 05 uma única vez. Os filhos recebem a posição salva.
 const pose=inicial(r,clip)
 const juntas=[]
 for(let i=osso;i>0;i=ossos[i][1]){
    juntas.unshift(pose[i])
 }
 assert.deepEqual(pose[0].slice(0,6),[4096,4096,4096,0,0,0])
 fichas.push({id,clipe,osso,juntas,ponto,n,raiz:pose[0].slice(6)})
}
assert.equal(fichas.length,21)

// Reproduz as truncagens da matriz local do SLUS_010.32, 8009B804.
// Não é equivalente a arredondar uma composição em ponto flutuante.
function sc(a){
  const p=0x87960+4*(a&4095)
  return [exe.readInt16LE(p),exe.readInt16LE(p+2)]
}
const q=(x,y)=>(x*y)>>12
function local([x,y,z]){
  const [sx,cx]=sc(x),[sy,cy]=sc(y),[sz,cz]=sc(z)
  const a=q(cz,-sy), b=q(sz,-sy)
  return [
    [q(cz,cy),q(-sz,cy),sy],
    [q(sz,cx)-q(a,sx),q(cz,cx)+q(b,sx),q(-cy,sx)],
    [q(sz,sx)+q(a,cx),q(cz,sx)-q(b,cx),q(cy,cx)]
  ]
}
const dot=(r,v)=>(r[0]*v[0]+r[1]*v[1]+r[2]*v[2])>>12
const aplicar=(r,t,v)=>r.map((l,i)=>t[i]+dot(l,v))
function projetar({juntas,ponto},rumo){
  let r=local([0,rumo,0]), t=[0,0,0]
  for (const j of juntas){
    // ScaleMatrix, SLUS 8009B0C0, escala coluna a coluna após a rotação.
    const m=local(j.slice(3)).map(l=>l.map((x,k)=>q(x,j[k])))
    t=aplicar(r,t,j.slice(6))
    r=r.map(l=>[0,1,2].map(k=>dot(l,[m[0][k],m[1][k],m[2][k]])))
  }
  return aplicar(r,t,ponto)
}


for (const f of fichas) {
  assert.deepEqual(f.raiz,[0,0,0])
  assert.deepEqual(passos[f.id][0],[0,0])
  for (const j of f.juntas) assert(j.every(v=>v>=-32768&&v<32768))
}
assert.deepEqual(fichas.map(f=>f.id),[4,6,7,14,18,20,32,33,37,41,45,50,59,67,75,83,95,107,128,140,152])
assert.deepEqual(fichas.filter(f=>f.osso!==0).map(f=>f.id),[6,14])
const pegar=(id,yaw)=>projetar(fichas.find(f=>f.id===id),yaw)
assert.deepEqual(pegar(6,1025),[-163,-491,49])
assert.deepEqual(pegar(6,511),[-151,-491,-81])
assert.deepEqual(pegar(14,1025),[-70,-422,-1])
assert.deepEqual(pegar(33,1025),[150,-650,-1])
assert.deepEqual(pegar(37,1025),[-40,-515,0])
if(process.argv.includes('--controles')){
  const arq=new URL('local/pc/duelo-10-v39/origens.tsv',raiz)
  const [titulos,...linhas]=readFileSync(arq,'utf8').trim().split(/\r?\n/).map(l=>l.split('\t'))
  const rumos=titulos.slice(6).filter(c=>c.startsWith('x')).map(c=>Number(c.slice(1)))
  assert.equal(linhas.length,21)
  assert(rumos.includes(0)&&rumos.includes(511)&&rumos.includes(1025))
  for(const [i,o] of linhas.entries()){
    const f=fichas[i]
    assert.deepEqual(o.slice(0,5).map(Number),[f.id,f.clipe,f.osso,f.n,1])
    assert.deepEqual(o[5].split(',').map(Number),f.raiz)
    for(const [k,rumo] of rumos.entries()){
      assert.deepEqual(projetar(f,rumo),o.slice(6+3*k,9+3*k).map(Number))
    }
  }
  console.log(linhas.length*rumos.length,'origens conferidas em',rumos.length,'rumos')
  for(const nome of ['06base','06diag','14base','33base','37base']){
    const id=Number(nome.slice(0,2)), f=fichas.find(f=>f.id===id)
    const raw=inflateSync(readFileSync(new URL(nome+'.efe',arq)))
    const passo=9818, total=raw.length/passo, base=passo-8192+0x18c
    assert(Number.isInteger(total))
    const r=base+0x25c, filho=base+0x640
    const ini=Array.from({length:total},(_,i)=>i).find(i=>raw[i*passo+56]===f.clipe)
    assert(Number.isInteger(ini) && ini+20<total)
    const ler=(q,p)=>raw.readInt32LE((ini+q-1)*passo+p)
    const ponto=(q,p)=>[0,4,8].map(k=>ler(q,p+k))
    const pe=ponto(1,178), rumo=ler(1,r+20)
    const origem=pegar(id,rumo).map((v,i)=>v+pe[i])
    for(let q=1;q<=21;q++){
      assert.deepEqual(ponto(q,r+4),origem)
      assert.equal(ler(q,r+20),rumo)
      if(q<21)assert.equal(ler(q,filho),-1)
    }
    assert.equal(ler(21,r),-1)
    assert.equal(ler(21,filho),1)
    const vy=Math.trunc(origem[1]/-19)-66
    assert.equal(ler(21,filho+28),vy)
    assert.equal(ler(21,filho+8),origem[1]+vy)
    if(id===14)assert.equal(raw[(ini+20)*passo+56],33)
    if(id===33 || id===37)assert.notDeepEqual(pe,ponto(21,178))
    console.log(nome, 'pé q1',pe,'rumo',rumo,'origem mantida até q21',origem)
  }
}
const grupos=new Map()
for (const {id,juntas,ponto}of fichas){
  const k=JSON.stringify([juntas,ponto])
  if(!grupos.has(k))grupos.set(k,[])
  grupos.get(k).push(id)
}
function arr(v){return '['+v.map(x=>Array.isArray(x)?arr(x):x).join(', ')+']'}
const linhas=[]
for(const [k,ids]of grupos){
  const [juntas,ponto]=JSON.parse(k)
  linhas.push('        '+ids.join(' | ')+' => (&'+arr(juntas)+', '+arr(ponto)+'),')
}
let controle=0
for (const f of fichas)for(let rumo=0;rumo<4096;rumo++){
  for(const n of projetar(f,rumo))controle=(Math.imul(controle,31)+n)|0
}
const dados=['// INICIO MMD','#[rustfmt::skip]','fn ficha(id: usize) -> Option<(&\'static [Junta], Vetor)> {','    Some(match id {',...linhas,'        _ => return None,','    })','}','#[cfg(test)]','const CONTROLE: i32 = '+controle+';','// FIM MMD'].join('\n')
if(process.argv.includes('--verificar'))assert.equal(readFileSync(destino,'utf8').replaceAll('\r','').trimEnd(),dados)
else writeFileSync(destino,dados+'\n')
console.log('Electric Cloud · 21 atores × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
