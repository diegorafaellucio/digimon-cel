// node pc/origem-giro.mjs [--verificar]
// Spinning Shot 9. Lê a tabela de origem do EFE e a pose MMD individual
// da preparação ao fim da raiz. O arquivo gerado conserva só as cadeias necessárias.
// --controles confere os rastros de RAM e vetores do ensaio privado.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../','../../../../','../../../../../'].map(s=>new URL(s,aqui))
 .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_giro.in',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-giro.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+9*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),265)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0xd8c)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
const ini=1,fim=efe.readUInt16LE(0xe92)
assert.equal(fim,39)
assert.equal(efe.readUInt16LE(0xe8c),0x50e)
assert.equal(efe.readUInt16LE(0xee0),24)
assert.equal(efe.readUInt16LE(0xf38),27)
assert.equal(efe.readUInt16LE(0x10c8),0x200e)
assert.equal(efe.readUInt16LE(0x1188),0x060e)
const brilho=q=>efe.readUInt8(52+0x1d6+q)!==0
const seno=Array.from({length:129},(_,i)=>exe.readInt16LE(0x92480+2*i))
const frente=a=>((a&256?-1:1)*25*seno[Math.min(a&255,256-(a&255))])>>12
const origem=new Map()
for(let p=52+efe.readUInt16LE(inicio+14);p<inicio;p+=10){
  const [id,...info]=Array.from({length:5},(_,k)=>efe.readInt16LE(p+2*k))
  if(id<0)break
  if(!origem.has(id))origem.set(id,info)
}
function quadro({mmd:raw,ossos},clipe,t){
 let p=clipe.inicio
 function ler(){p+=2;return raw.readInt16LE(p-2)}
 const cab=ler()
 assert((cab&32767)>=t)
 const pos=ossos.map((_,i)=>Array.from({length:9},(_,j)=>i&&(j>=3||cab<0)?ler():j<3?4096:0))
 const vel=pos.map(l=>l.map(()=>()=>0))
 function canal(d,n){
   assert(n>0)
   let r=n, s=Math.abs(d%n), v=Math.trunc(d/n)
   return ()=>{r-=s;if(r>0)return v;r+=n;return v+Math.sign(d)}
 }
 for(let i=1;i<=t;i++){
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
const registros=lerDisco()
for (const ator of registros) {
 const {id,ossos}=ator
 if(id>=177)continue
 const golpes=exe.subarray(0x9ced7+52*id,0x9ced7+52*id+16)
 if(!golpes.includes(9))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const r=id===169?registros.find(f=>f.id===51):ator
 if(id===169) {
   assert.equal(codigo,51)
   assert.deepEqual(r.ossos,ossos)
   assert(!abrir(ator).clipes.some(c=>c.id===48))
 }
 const clipe=46+exe.subarray(0x9ced7+52*r.id,0x9ced7+52*r.id+16).indexOf(9)
 const modelo=abrir(r)
 const clip=modelo.clipes.find(c=>c.id===clipe)
 assert(clip,id)
 const n=r.mmd.readUInt16LE(clip.inicio)&32767
 assert(osso>=0 && osso<ossos.length)
 assert.equal(passos[id].length,n)
 for(let t=ini;t<=fim;t++){
   const repouso=t>n+1
   const pose=quadro(r,repouso?modelo.clipes.find(c=>c.id===33):clip,repouso?t-n-1:Math.min(t,n))
   // 55base+.efe mostra a junta 1 em -195 e -190 durante a retomada
   // de #33. A pose estática do mesmo clipe, sem a transição, é -200.
   if(id===55 && t>=38){
      assert.equal(pose[1][7],-200)
      pose[1][7]=t===38?-195:-190
   }
   const [x,z]=passos[id].slice(0,t).reduce(([x,z],[a,b])=>[x+a,z+b],[0,0])
   assert.deepEqual(pose[0],[4096,4096,4096,0,0,0,x,0,z])
   for(const luz of (brilho(t)?[false,true]:[false])){
     const juntas=[]
     for(let i=luz?1:osso;i>0;i=ossos[i][1])juntas.unshift(pose[i])
     fichas.push({id,clipe,osso,juntas,ponto:luz?[0,0,0]:ponto,t,n,luz})
   }
 }
}
assert.equal(fichas.length,975+375)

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


const grupos=new Map()
const cache=new Map()
for(const f of fichas){
 const {id,t,juntas,ponto,luz}=f
 for(const j of juntas)assert(j.every(v=>v>=-32768&&v<32768))
 const k=JSON.stringify([juntas,ponto])
 if(!grupos.has(k))grupos.set(k,[])
 grupos.get(k).push([id,t,luz])
 f.chave=k
}
const pegar=(id,t,rumo,luz=false)=>{
 const f=fichas.find(f=>f.id===id&&f.t===t&&f.luz===luz)
 const [x,y,z]=projetar(f,rumo),a=-(rumo>>3)
 return luz?[x+frente(a),y,z+frente(a-128)]:[x,y,z]
}
assert.deepEqual(fichas.filter(f=>f.t===ini).map(f=>f.id),
  [5,6,7,20,21,31,33,37,42,45,50,51,55,56,59,65,67,85,95,96,102,106,151,162,169])
assert.deepEqual(pegar(5,24,1025),[15,-160,-1])
assert.deepEqual(pegar(55,39,1023),[0,-190,0])
assert.deepEqual(pegar(33,24,1025),[18,-164,-1])
assert.deepEqual(pegar(33,10,1026,true),[-25,-239,0])
assert.deepEqual(pegar(5,10,1025,true),[-12,-162,-1])
const ancoras=JSON.parse(readFileSync(new URL('recursos/dados/ancoras.json',aqui))).filter(a=>a[0]===9)
assert.deepEqual(ancoras,fichas.filter(f=>!f.luz).map(f=>[9,f.id,f.t,...projetar(f,0)]))
if(process.argv.includes('--controles')){
  const arq=new URL('local/pc/duelo-9-v43/',raiz)
  let total=0,totalLuz=0,totalFilhos=0
  const angulos=new Map(Array.from({length:4096},(_,i)=>[sc(i).toString(),i]))
  for(const nome of ['05base+','33base+','55base+','05diag+','05giro+','05longe+']){
    const id=Number(nome.slice(0,2)), raw=inflateSync(readFileSync(new URL(nome+'.efe',arq)))
    const passo=7774, base=passo-6144+0x18c
    const inicio=Array.from({length:raw.length/passo},(_,i)=>i).find(i=>raw.readInt32LE(i*passo+base+0x20c)===1)
    const ler=(q,p)=>raw.readInt32LE((inicio+q-1)*passo+p)
    const h=(q,p)=>raw.readInt16LE((inicio+q-1)*passo+p)
    const ponto=(q,p)=>[0,4,8].map(k=>ler(q,p+k))
    for(let q=ini;q<=fim;q++){
      assert.equal(ler(q,base+0x20c),q===39?-1:q)
      const pe=ponto(q,178), mat=770
      const rumo=angulos.get([h(q,mat+24),h(q,mat+20)].toString())
      assert.notEqual(rumo,undefined)
      // API 05 lê a pose e os pés do ciclo ANTES de a API 58 girar.
      const antes=q===1?rumo:angulos.get([h(q-1,mat+24),h(q-1,mat+20)].toString())
      const origem=pegar(id,q,antes).map((v,i)=>v+pe[i])
      const registro=ponto(q,base+0x210)
      // O fechamento q39 já não desenha nada. Se a IA iniciou outra
      // marcha em vez de #33, a junta do novo clipe ocupa o registro.
      if(id===5 && q===39 && raw[(inicio+q-1)*passo+56]===36) {
        assert.deepEqual(registro,[1445,-250,1299])
        assert.deepEqual(registro,ponto(q,mat+208))
        continue
      }
      assert.deepEqual(registro,[origem[0],brilho(q)||q===39?origem[1]:0,origem[2]],nome+' q'+q)
      assert.deepEqual(ponto(q,mat+72+136*(id===33?2:1)),pegar(id,q,rumo).map((v,i)=>v+pe[i]),nome+' q'+q)
      total++
      if(brilho(q)){
         const a=-(h(q,mat+114)>>3)
         const junta=ponto(q,mat+208)
         junta[0]+=frente(a);junta[2]+=frente(a-128)
         const luz=pegar(id,q,rumo,true).map((v,i)=>v+pe[i])
         assert.deepEqual(luz,junta,nome+' brilho q'+q)
         totalLuz++
      }
      for(const f of q===24?[0,1]:q===27?[2]:[]){
         const p=base+0x34c+44*f
         const [s,c]=sc(ler(q,p+20)), pos=ponto(q,p+4)
         pos[0]-=(-680*s)>>15;pos[2]-=(-680*c)>>15
         assert.deepEqual(pos,origem,nome+' q'+q+' filho '+f)
         totalFilhos++
      }
    }
  }
  const linhas=readFileSync(new URL('origens.tsv',arq),'utf8').trim().split(/\r?\n/)
  const campos=linhas.shift().split('\t')
  assert.equal(campos.slice(0,10).join(' '),'caso id clipe q rumo pe_x pe_z x y z')
  const ids=new Set()
  for(const linha of linhas){
    const [id,c,q,rumo,px,pz,x,y,z]=linha.split('\t').slice(1,10).map(Number)
    assert(q===24||q===27)
    assert.equal(fichas.find(f=>f.id===id).clipe,c)
    const [a,h,b]=pegar(id,q,rumo)
    assert.deepEqual([px+a,h,pz+b],[x,y,z],linha)
    ids.add(id)
  }
  for(const id of [5,33,51,55,106,151])assert(ids.has(id))
  console.log('RAM:',total,'origens,',totalLuz,'brilhos e',totalFilhos,'lançamentos')
  console.log('Origens de parceiros e rivais:',linhas.length,'em',ids.size,'fichas')
}
function arr(v){return '['+v.map(x=>Array.isArray(x)?arr(x):x).join(', ')+']'}
const linhas=[]
for(const [k,pares] of grupos){
  const [juntas,ponto]=JSON.parse(k)
  // Uma só definição se os ossos e o ponto forem idênticos.
  const padroes=pares.map(([id,t,luz])=>'('+id+', '+t+', '+luz+')')
  linhas.push('        '+padroes.join(' | ')+' => (&'+arr(juntas)+', '+arr(ponto)+'),')
}
let controle=0
for(const f of fichas){
 if(!cache.has(f.chave))cache.set(f.chave,Array.from({length:4096},(_,i)=>projetar(f,i)))
 const dados=cache.get(f.chave)
 for(let i=0;i<4096;i++){
   let [x,y,z]=dados[i]
   if(f.luz){x+=frente(-(i>>3));z+=frente(-(i>>3)-128)}
   for(const n of [x,y,z])controle=(Math.imul(controle,31)+n)|0
 }
}
const dados=['// INICIO MMD', "const SENO: [i32;129] = "+arr(seno)+";",'#[rustfmt::skip]',"fn ficha(id: usize, idade: i32, luz: bool) -> Option<(&'static [Junta], Vetor)> {",'    Some(match (id, idade, luz) {',...linhas,'        _ => return None,','    })','}','#[cfg(test)]','const CONTROLE: i32 = '+controle+';','// FIM MMD'].join('\n')
if(process.argv.includes('--verificar'))assert.equal(readFileSync(destino,'utf8').replaceAll('\r','').trimEnd(),dados)
else writeFileSync(destino,dados+'\n')
console.log('Spinning Shot · 25 atores × (39 origens + 15 brilhos) × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
