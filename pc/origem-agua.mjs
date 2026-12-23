// node pc/origem-agua.mjs [--verificar] [--controles]
// Articulações na emissão de Water Blit (20), ciclo 20 a 20 Hz.
// O arquivo gerado usa matrizes Q12 em execução, sem tabela 20 × 4096.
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
const destino=new URL(existsSync(new URL('src/movimento.rs',aqui))?'src/origem_agua.in':'origem_agua.in',aqui)
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+20*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),276)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0x30c)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
// 05 copia a posição atual da peça, 5F finaliza o preparo e CD0D cria
// a seção de movimento 39C, que já avança na primeira atualização.
const idade=efe.readUInt16LE(0x372)
assert.equal(idade,20)
assert.equal(efe.readUInt16LE(0x36e),0x050e)
assert.equal(efe.readUInt16LE(0x384),0x5f0e)
assert.equal(efe.readUInt16LE(0x386),0xcd0d)
assert.equal(efe.readUInt16LE(0x388)+52,0x39c)
assert.equal(efe.readUInt16LE(0x3a8),0x050e)
assert.deepEqual([0,1,2].map(i=>efe.readInt32LE(0x48+4*i)),[91,691,91])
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
 if(!golpes.includes(20))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(20)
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
assert.deepEqual(fichas.map(f=>f.id),[4,10,23,24,25,35,46,49,52,57,61,78,81,83,86,91,109,110,128,164])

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

// Controles MAYO00 e ICSA06 em local/pc/duelo-20-v35. Os pés são os
// medidos em q20, com a translação da raiz de Seadramon e Coelamon.
const casos=[
  [23,1025,[1400,0,1300],26,[805,-255,1292]],
  [23,1025,[1483,0,1299],24,[1008,-255,1291]],
  [23,511,[1300,0,1550],25,[922,-255,1163]],
  [10,1025,[1387,0,1300],27,[801,-227,1344]],
  [49,1025,[1430,0,1299],27,[838,-266,1298]],
  [23,3111,[-90,0,-964],24,[377,-255,-990]],
  [23,3071,[20,0,-970],25,[553,-255,-965]]
]
function tiro(id,rumo,pes,t){
  const [sn,cs]=sc(rumo)
  const passo=[(-480*sn)>>15,0,(-480*cs)>>15]
  return pegar(id,rumo).map((x,i)=>pes[i]+x+(t-idade+1)*passo[i])
}
for(const [id,rumo,pes,t,esperado] of casos)
  assert.deepEqual(tiro(id,rumo,pes,t),esperado)

// Conferência opcional com as capturas locais. O gerador e --verificar
// também funcionam na instalação sem a pasta de sondagens.
if(process.argv.includes('--controles')){
  const pasta=new URL('local/pc/duelo-20-v35/',raiz)
  function dados(nome){
    const [cab,...linhas]=readFileSync(new URL(nome,pasta),'utf8').trim().split(/\r?\n/)
    const cols=cab.split('\t')
    return linhas.map(l=>{
      const c=l.split('\t')
      return Object.fromEntries(cols.map((k,i)=>[k,c[i]]))
    })
  }
  const pontos=dados('origens.tsv').filter(o=>Number(o.q)===idade)
  assert.equal(pontos.length,20)
  assert.deepEqual(pontos.map(o=>Number(o.id)),fichas.map(f=>f.id))
  for(const o of pontos)for(const rumo of [0,1025,511]){
    assert.deepEqual(pegar(Number(o.id),rumo),['x','y','z'].map(k=>Number(o[k+rumo])))
  }
  const passos=dados('passos.tsv')
  assert.equal(passos.length,173)
  for(const reg of passos){
    const pes=reg.modo==='23diag' ? [1300,0,1550] : [1400,0,1300]
    assert.deepEqual(tiro(23,Number(reg.rumo),pes,Number(reg.q)),[+reg.x,+reg.y,+reg.z],reg.modo)
  }
  const tripla=s=>s.slice(1,-1).split(',').map(Number)
  const duelos=dados('resumo.tsv')
  assert.equal(duelos.length,7)
  for(const d of duelos){
    const rumo=({grupo:3111,junto:3071,empate:3071})[d.modo]??1025
    assert.deepEqual(tiro(Number(d.especie.split(',')[0]),rumo,tripla(d.pe_q20),Number(d.q_contato)),
        tripla(d.xyz_contato),d.modo)
  }
  console.log('Referência local conferida em 7 duelos e 173 posições do projétil.')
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
console.log('Water Blit · 20 atores × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
