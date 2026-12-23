// node pc/origem-vento.mjs [--verificar]
// Wind Cutter 13. Lê a tabela de origem do EFE e a pose MMD individual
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
const destino=new URL('src/origem_vento.in',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-vento.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+13*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),269)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0x33c)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
const ini=efe.readUInt16LE(0x3a6),fim=efe.readUInt16LE(0x3da)
assert.deepEqual([ini,fim],[1,15])
assert.equal(efe.readUInt16LE(0x364),0x050e)
assert.equal(efe.readUInt16LE(0x3c4),14)
assert.equal(efe.readUInt16LE(0x3d4)+52,0x67a)
assert.equal(efe.readUInt16LE(0x70c),0x450e)
assert.equal(efe.readUInt16LE(0x8a4),0x060e)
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
for(const r of lerDisco()){
 const {id,ossos}=r
 if(id>=177)continue
 const golpes=exe.subarray(0x9ced7+52*id,0x9ced7+52*id+16)
 if(!golpes.includes(13))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(13)
 const clip=abrir(r).clipes.find(c=>c.id===clipe)
 assert(clip,id)
 const n=r.mmd.readUInt16LE(clip.inicio)&32767

 assert(osso>=0 && osso<ossos.length)
 assert.equal(passos[id].length,n)
 for(let t=ini;t<=fim;t++){
 const pose=quadro(r,clip,t)
 const juntas=[]
 for(let i=osso;i>0;i=ossos[i][1]){
    juntas.unshift(pose[i])
 }
 assert.deepEqual(pose[0].slice(0,6),[4096,4096,4096,0,0,0])
 fichas.push({id,clipe,osso,juntas,ponto,t,n,raiz:pose[0].slice(6)})
 }

}
assert.equal(fichas.length,300)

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
const pegar=(id,t,rumo)=>projetar(fichas.find(f=>f.id===id&&f.t===t),rumo)
for(const {id,juntas,ponto,raiz,t} of fichas){
  const [x,z]=passos[id].slice(0,t).reduce(([x,z],[a,b])=>[x+a,z+b],[0,0])
  assert.deepEqual(raiz,[x,0,z])
  for(const j of juntas)assert(j.every(v=>v>=-32768&&v<32768))
  const k=JSON.stringify([juntas,ponto])
  if(!grupos.has(k))grupos.set(k,[])
  grupos.get(k).push([id,t])
}
assert.deepEqual(fichas.filter(f=>f.t===ini).map(f=>f.id),
  [7,18,19,20,21,31,33,37,45,50,51,55,59,61,67,89,95,96,106,151])
assert.deepEqual(pegar(21,14,1026),[-100,-248,0])
assert.deepEqual(pegar(21,14,530),[-73,-248,-69])
assert.deepEqual(pegar(55,14,1025),[-211,-451,-111])
if(process.argv.includes('--controles')){
  const arq=new URL('local/pc/duelo-13-v42/',raiz)
  function conferir(id,raw,passo,inicio,base,peAtor,nome,primeiro=ini){
    const ler=(q,p)=>raw.readInt32LE((inicio+q-1)*passo+p)
    const ponto=(q,p)=>[0,4,8].map(k=>ler(q,p+k))
    const r=base+0x124,filho=base+0x2a0
    for(let q=primeiro;q<=fim;q++){
      assert.equal(ler(q,r),q===15?-1:q)
      const pe=ponto(q,peAtor), rumo=ler(q,r+20)
      const origem=pegar(id,q,rumo).map((v,i)=>v+pe[i])
      assert.deepEqual(ponto(q,r+4),origem,nome+' q'+q)
      if(q===14) {
        origem[1]-=1
        assert.equal(ler(q,filho),1)
        assert.deepEqual(ponto(q,filho+4),origem)
      }
    }
    console.log(nome,'q'+primeiro+' a q15 com lançamento em q14 conferidos em RAM')
  }
  for(const nome of ['21base+','21diag+','21giro+','21longe+','55base+','07base+','33base+','37base+','50base+']){
    const id=Number(nome.slice(0,2)), f=fichas.find(f=>f.id===id)
    const raw=inflateSync(readFileSync(new URL(nome+'.efe',arq)))
    const passo=7774, total=raw.length/passo, base=passo-6144+0x18c
    assert.equal(total,87)
    const inicio=Array.from({length:total},(_,i)=>i).find(i=>raw[i*passo+56]===f.clipe)
    assert(Number.isInteger(inicio) && inicio+fim<total)
    conferir(id,raw,passo,inicio,base,178,nome)
  }
  // Em 13-base o primeiro registro NTSC não completou a atualização de q1.
  for(const [area,id,inicio,primeiro] of [[87,106,15,1],[72,151,90,1],[13,67,34,2]]){
    const nome=area+'-base'
    const n=1+readFileSync(new URL('abertura'+area+'.bin',arq))[1864]
    const raw=inflateSync(readFileSync(new URL(nome+'.riv',arq)))
    const passo=raw.length/125,base=34+n*(84+260+60)
    assert.equal((passo-base-448)%1280,0)
    assert.equal(raw[inicio*passo+34+84+46],fichas.find(f=>f.id===id).clipe)
    conferir(id,raw,passo,inicio,base,34+84*n+260+40,nome,primeiro)
  }
}
function arr(v){return '['+v.map(x=>Array.isArray(x)?arr(x):x).join(', ')+']'}
const linhas=[]
for(const [k,pares] of grupos){
  const [juntas,ponto]=JSON.parse(k)
  // Uma só definição se os ossos e o ponto forem idênticos.
  const padroes=pares.map(([id,t])=>'('+id+', '+t+')')
  linhas.push('        '+padroes.join(' | ')+' => (&'+arr(juntas)+', '+arr(ponto)+'),')
}
let controle=0
for(const f of fichas)for(let rumo=0;rumo<4096;rumo++){
  for(const n of projetar(f,rumo))controle=(Math.imul(controle,31)+n)|0
}
const dados=['// INICIO MMD','#[rustfmt::skip]',"fn ficha(id: usize, idade: i32) -> Option<(&'static [Junta], Vetor)> {",'    Some(match (id, idade) {',...linhas,'        _ => return None,','    })','}','#[cfg(test)]','const CONTROLE: i32 = '+controle+';','// FIM MMD'].join('\n')
if(process.argv.includes('--verificar'))assert.equal(readFileSync(destino,'utf8').replaceAll('\r','').trimEnd(),dados)
else writeFileSync(destino,dados+'\n')
console.log('Wind Cutter · 20 atores × 15 idades × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
