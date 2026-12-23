// node pc/origem-perfume.mjs [--verificar]
// Charm Perfume 36. Lê a tabela de origem do EFE e a pose MMD individual
// a cada emissão. O arquivo gerado conserva só as cadeias necessárias.
// --controles confere os rastros de RAM e vetores do ensaio privado.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../','../../../../','../../../../../'].map(s=>new URL(s,aqui))
 .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_perfume.in',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-perfume.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+36*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),292)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0x754)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
const fim=efe.readUInt16LE(0x782), ini=efe.readUInt16LE(0x792)+1
assert.deepEqual([ini,fim],[6,21])
assert.equal(efe.readUInt16LE(0x7a0),0x050e)
assert.equal(efe.readUInt16LE(0x7b8),0x5f0e)
assert.equal(efe.readUInt16LE(0x7bc)+52,0x8bc)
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
 if(!golpes.includes(36))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(36)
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
assert.equal(fichas.length,320)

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
  [10,19,24,25,28,35,38,46,51,55,57,58,60,77,86,91,99,111,141,175])
assert.deepEqual(pegar(25,6,1025),[100,-171,-3])
assert.deepEqual(pegar(25,21,1025),[-6,-218,-2])
assert.deepEqual(pegar(10,21,1025),[-23,-499,-46])
assert.deepEqual(pegar(46,21,1025),[30,-170,-1])
if(process.argv.includes('--controles')){
  const arq=new URL('local/pc/duelo-36-v37/origens.tsv',raiz)
  const linhas=readFileSync(arq,'utf8').trim().split(/\r?\n/).slice(1)
    .map(l=>l.split('\t')).filter(o=>Number(o[4])>=ini && Number(o[4])<=fim)
  assert.equal(linhas.length,320)
  for(const [i,o] of linhas.entries()){
    const f=fichas[i]
    assert.deepEqual(o.slice(0,5).map(Number),[f.id,f.clipe,f.osso,f.n,f.t])
    assert.deepEqual(o[5].split(',').map(Number),f.raiz)
    for (const [k,rumo] of [0,1025,511].entries()) {
      assert.deepEqual(projetar(f,rumo),o.slice(6+3*k,9+3*k).map(Number))
    }
  }
  console.log('960 origens nos três rumos e 320 posições locais da raiz conferidas')
  for(const nome of ['10padrao','25padrao','25diag']){
    const raw=inflateSync(readFileSync(new URL(nome+'.efe',arq)))
    const id=Number(nome.slice(0,2)), passo=21830
    assert.equal(raw.length,57*passo)
    for(let q=ini;q<=fim;q++){
      const p=(q-1)*passo
      const ler=k=>raw.readInt32LE(p+k)
      const pe=[178,182,186].map(ler)
      const base=1350+raw.readUInt32LE(p+778)-0x80010800
      const raiz=base+0x174, filho=base+0x410
      assert.equal(ler(raiz),q)
      const esperado=[4,8,12].map(i=>ler(raiz+i))
      assert.deepEqual(pegar(id,q,ler(raiz+20)).map((x,i)=>x+pe[i]),esperado)
      if(q===fim) {
        assert.equal(ler(filho),1)
        assert.deepEqual([4,8,12].map(i=>ler(filho+i)),
          [esperado[0],esperado[1]-350,esperado[2]])
      }
    }
    console.log(nome,'16 origens e posição inicial da seção +8BC em RAM')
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
console.log('Charm Perfume · 20 atores × 16 emissões × 4096 rumos · '+grupos.size+' cadeias · controle '+controle)
