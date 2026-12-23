// node pc/origem-laser.mjs [--verificar]
// Heat Laser (5). Junta da emissão única q21 no disco USA.
// Recalcula os 4.096 rumos de cada usuário e coteja o rumo zero com ancoras.json.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../','../../../../','../../../../../'].map(s=>new URL(s,aqui))
 .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_laser.in',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-laser.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+5*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),261)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0x270)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
const ini=efe.readInt32LE(0x29e)+1, fim=ini
assert.equal(ini,21)
assert.equal(efe.readUInt16LE(0x2a2),0x3407)
for (const p of [0x2ac,0x3c8])assert.equal(efe.readUInt16LE(p),0x050e)
assert.equal(efe.readUInt16LE(0x2ae),0x5f0e)
assert.equal(efe.readUInt16LE(0x55a),0x090e)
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
 if(!golpes.includes(5))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(5)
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
assert.equal(fichas.length,17)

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
  [3,5,7,9,12,17,21,36,45,47,56,69,84,88,98,101,133])
const ancoras=JSON.parse(readFileSync(new URL('recursos/dados/ancoras.json',aqui)))
assert.deepEqual(ancoras.filter(r=>r[0]===5),fichas.map(f=>[5,f.id,ini,...projetar(f,0)]))
for(const id of [3,5,7,36,45,47,133])console.log(id,pegar(id,21,1025))
function arr(v){return '['+v.map(x=>Array.isArray(x)?arr(x):x).join(', ')+']'}
const linhas=[]
for(const [k,pares] of grupos){
  const [juntas,ponto]=JSON.parse(k)
  // Uma só definição se os ossos e o ponto forem idênticos.
  const padroes=pares.map(([id])=>id)
  linhas.push('        '+padroes.join(' | ')+' => (&'+arr(juntas)+', '+arr(ponto)+'),')
}
let controle=0
for(const f of fichas)for(let rumo=0;rumo<4096;rumo++){
  for(const n of projetar(f,rumo))controle=(Math.imul(controle,31)+n)|0
}
const dados=['// INICIO MMD','#[rustfmt::skip]',"fn ficha(id: usize) -> Option<(&'static [Junta], Vetor)> {",'    Some(match id {',...linhas,'        _ => return None,','    })','}','#[cfg(test)]','const CONTROLE: i32 = '+controle+';','// FIM MMD'].join('\n')
if(process.argv.includes('--verificar'))assert.equal(readFileSync(destino,'utf8').replaceAll('\r','').trimEnd(),dados)
else writeFileSync(destino,dados+'\n')
console.log('Heat Laser · 17 atores × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
