// node pc/origem-aurora.mjs [--verificar]
// Aurora Freeze (22). Peça 1 ao longo de q1..56 no disco USA.
// Recalcula os 4.096 rumos de cada usuário e coteja o rumo zero com ancoras.json.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../','../../../../','../../../../../'].map(s=>new URL(s,aqui))
 .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_aurora.in',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-aurora.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+22*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),278)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0xf28)
const ini=1, fim=efe.readInt32LE(0xf7c)
assert.equal(fim,56)
for(const [p,op]of [[0xf4a,0x050e],[0xf5a,0x450e],[0xf7a,0xcd00],[0x101a,0x5f0e],
                    [0x10ae,0x050e],[0x1102,0x050e],[0x116e,0x5a0e]])
 assert.equal(efe.readUInt16LE(p),op)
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
 if(!golpes.includes(22))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(22)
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
assert.equal(fichas.length,504)

// O osso 1 é filho direto da raiz. O deslocamento local de contato é
// nulo nas nove fichas, por isso o giro da peça não move seu próprio pivô.
const matriz=new Map()
const ids=[23,24,35,52,61,66,108,112,115]
for(const {id,juntas,ponto,raiz,t,osso} of fichas){
  const [x,z]=passos[id].slice(0,t).reduce(([x,z],[a,b])=>[x+a,z+b],[0,0])
  assert.deepEqual(raiz,[x,0,z])
  assert.equal(osso,1)
  assert.equal(juntas.length,1)
  assert.deepEqual(ponto,[0,0,0])
  const xyz=juntas[0].slice(6)
  assert(xyz.every(v=>Number.isInteger(v)&&v>=-32768&&v<32768))
  if(!matriz.has(id))matriz.set(id,[])
  const serie=matriz.get(id)
  assert.equal(serie.length,t-1)
  serie.push(xyz)
}
assert.deepEqual([...matriz.keys()],ids)
assert.deepEqual(matriz.get(23),matriz.get(108))
assert.deepEqual(matriz.get(61),matriz.get(112))
const ancoras=JSON.parse(readFileSync(new URL('recursos/dados/ancoras.json',aqui)))
assert.deepEqual(ancoras.filter(r=>r[0]===22),fichas.map(f=>[22,f.id,f.t,...matriz.get(f.id)[f.t-1]]))
function projetar([x,y,z],rumo){
  const p=0x87960+4*(rumo&4095)
  const sn=exe.readInt16LE(p), cs=exe.readInt16LE(p+2)
  return [(x*cs+z*sn)>>12,y,(z*cs-x*sn)>>12]
}
for(const [id,x,y,z]of [[23,3,-145,-1],[24,4,-206,-1],[52,27,-129,-1],[61,0,-249,0]])
 assert.deepEqual(projetar(matriz.get(id)[55],1025),[x,y,z])
const grupos=new Map()
let controle=0
for(const [id,v] of matriz){
 const k=JSON.stringify(v)
 if(!grupos.has(k))grupos.set(k,[])
 grupos.get(k).push(id)
 for(const xyz of v)for(let rumo=0;rumo<4096;rumo++)
   for(const n of projetar(xyz,rumo))controle=(Math.imul(controle,31)+n)|0
}
const linhas=[]
for(const [s,indices] of grupos){
  const v=JSON.parse(s)
  linhas.push('        '+indices.join(' | ')+' => &[')
  for(let i=0;i<fim;i+=4)
    linhas.push('            '+v.slice(i,i+4).map(x=>'['+x.join(', ')+']').join(', ')+',')
  linhas.push('        ],')
}
const dados=['// INICIO MMD','#[rustfmt::skip]',"fn ficha(id: usize) -> Option<&'static [[i16; 3]; 56]> {",'    Some(match id {',...linhas,'        _ => return None,','    })','}','#[cfg(test)]','const CONTROLE: i32 = '+controle+';','// FIM MMD'].join('\n')
if(process.argv.includes('--verificar'))assert.equal(readFileSync(destino,'utf8').replaceAll('\r','').trimEnd(),dados)
else writeFileSync(destino,dados+'\n')
console.log('Aurora Freeze · 9 atores × 56 ciclos × 4096 rumos · '+grupos.size+' séries · controle '+controle)
