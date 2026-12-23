// node pc/origem-magma.mjs [--verificar] [--controles]
// Articulações na emissão de Magma Bomb (4), pose 26 a 20 Hz.
// O arquivo gerado usa matrizes Q12 em execução, sem tabela 23 × 4096.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
// Mesma descoberta de mídia na instalação e nos espelhos de validação.
let raiz=aqui
while(!existsSync(new URL('src/modelos/disco.mjs',raiz))){
  const acima=new URL('../',raiz)
  assert.notEqual(acima.href,raiz.href,'Projeto com o disco local não encontrado')
  raiz=acima
}
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_magma.in',aqui)
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+4*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),260)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0x77c)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
// A pose do ciclo anterior é a última montada em +820, antes de encerrar
// a raiz em q27. A seção +866 recebe a origem salva e faz o primeiro passo.
const emissao=efe.readUInt16LE(0x7aa)
assert.equal(emissao,27)
assert.equal(efe.readUInt16LE(0x820),0x050e)
assert.equal(efe.readUInt16LE(0x7b8),0x5f0e)
assert.equal(efe.readUInt16LE(0x7ba),0xcd0d)
assert.equal(efe.readUInt16LE(0x7bc)+52,0x866)
assert.equal(efe.readUInt16LE(0x872),0x050e)
const idade=emissao-1
const origem=new Map()
for(let p=52+efe.readUInt16LE(inicio+14);p<inicio;p+=10){
  const [id,...info]=Array.from({length:5},(_,k)=>efe.readInt16LE(p+2*k))
  if(id<0)break
  if(!origem.has(id))origem.set(id,info)
}
function quadro({mmd:raw,ossos},clipe){
 let p=clipe.inicio
 function ler(){p+=2;return raw.readInt16LE(p-2)}
 const cab=ler()
 assert((cab&32767)>=idade)
 const pos=ossos.map((_,i)=>Array.from({length:9},(_,j)=>i&&(j>=3||cab<0)?ler():j<3?4096:0))
 const vel=pos.map(l=>l.map(()=>()=>0))
 function canal(d,n){
   assert(n>0)
   let r=n, s=Math.abs(d%n), v=Math.trunc(d/n)
   return ()=>{r-=s;if(r>0)return v;r+=n;return v+Math.sign(d)}
 }
 for(let i=1;i<=idade;i++){
    pos.forEach((l,j)=>l.forEach((_,k)=>l[k]+=vel[j][k]()))
    while((raw.readUInt16LE(p)&4095)===i){
      const op=(ler()&65535)>>12
      if(op===0){
        while(raw.readInt16LE(p)<0){
            let mask=ler(), n=ler()
            for(let u=0;u<9;u++) if(mask&(0x4000>>u))vel[mask&63][u]=canal(ler(),n)
        }
      }else if(op===3)p+=6
      else if([2,4].includes(op))p+=2
      else if(op!==1)throw Error('MMD '+op)
    }
 }
 return pos
}
const fichas=[]
for(const r of lerDisco()){
 const {id,ossos}=r
 if(id>=177)continue
 const golpes=exe.subarray(0x9ced7+52*id,0x9ced7+52*id+16)
 if(!golpes.includes(4))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(4)
 const pose=quadro(r,abrir(r).clipes.find(c=>c.id===clipe))
 const juntas=[]
 for(let i=osso;i>0;i=ossos[i][1]){
    assert.deepEqual(pose[i].slice(0,3),[4096,4096,4096])
    juntas.unshift(pose[i].slice(3))
 }
 assert.deepEqual(pose[0].slice(0,6),[4096,4096,4096,0,0,0])
 // O motor de deslocamento já aplicou a raiz do clipe ao mover os pés.
 // Portanto a cadeia omitirá a translação de pose[0].
 fichas.push({id,clipe,osso,juntas,ponto})

}
assert.deepEqual(fichas.map(f=>f.id),[3,5,9,10,21,22,34,36,56,58,59,69,80,84,89,97,98,101,113,129,133,154,175])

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
    const m=local(j)
    t=aplicar(r,t,j.slice(3))
    r=r.map(l=>[0,1,2].map(k=>dot(l,[m[0][k],m[1][k],m[2][k]])))
  }
  return aplicar(r,t,ponto)
}
const pegar=(id,yaw)=>projetar(fichas.find(f=>f.id===id),yaw)

// Em MAYO00, nas duas direções observadas, a origem da bomba em
// q27 coincide com a articulação atualizada no ciclo anterior.
assert.deepEqual(pegar(3,1025),[-110,-172,-1])
assert.deepEqual(pegar(3,511),[-79,-172,-80])
if(process.argv.includes('--controles')){
  const arq=new URL('local/pc/duelo-04-v36/origens.tsv',raiz)
  const dados=readFileSync(arq,'utf8').trim().split(/\r?\n/).slice(1)
    .map(l=>l.split('\t')).filter(o=>Number(o[4])===idade)
  assert.deepEqual(dados.map(o=>Number(o[0])),fichas.map(f=>f.id))
  for(const o of dados){
    for (const [i,rumo] of [0,1025,511].entries()) {
      assert.deepEqual(pegar(Number(o[0]),rumo),o.slice(6+3*i,9+3*i).map(Number))
    }
  }
  const controles=['03padrao','03diag','05padrao','09padrao','10padrao']
  for(const nome of controles){
    const raw=inflateSync(readFileSync(new URL(nome+'.efe',arq)))
    const id=Number(nome.slice(0,2)), passo=21306
    assert.equal(raw.length,84*passo)
    const raiz=idade*passo+826+0x1298c-0x10800+0x228
    const ler=p=>raw.readInt32LE(p)
    const pe=[0,4,8].map(i=>ler((idade-1)*passo+178+i))
    const rumo=ler(raiz+20)
    const esperado=[4,8,12].map(i=>ler(raiz+i))
    assert.equal(ler(raiz),-1)
    assert.equal(ler(raiz+28),1)
    assert.deepEqual(pegar(id,rumo).map((n,k)=>n+pe[k]),esperado)
    if(id!==3)assert.notEqual(pe[0],ler(idade*passo+178))
    console.log(nome,pe,rumo,esperado)
  }
  console.log('69 origens conferidas em três rumos contra as tabelas locais.')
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
console.log('Magma Bomb · 23 atores × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
