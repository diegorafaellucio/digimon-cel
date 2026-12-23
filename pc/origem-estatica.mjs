// node pc/origem-estatica.mjs [--verificar]
// Static Elect (12). Segmento da raiz q12 a q14 no disco USA.
// Recalcula os 4.096 rumos de cada usuário e coteja o rumo zero com ancoras.json.
import assert from 'node:assert/strict'
import {existsSync,readFileSync,readSync,openSync,closeSync,writeFileSync} from 'node:fs'
const aqui=new URL('.',import.meta.url)
const raiz=['../','../../../','../../../../','../../../../../'].map(s=>new URL(s,aqui))
 .find(p=>existsSync(new URL('src/modelos/disco.mjs',p)))
const {lerDisco}=await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir}=await import(new URL('src/modelos/malha.mjs',raiz))
const destino=new URL('src/origem_estatica.rs',aqui)
const passos=JSON.parse(readFileSync(new URL('recursos/dados/passos-estatica.json',aqui)))
function setores(setor,n){
  const fd=openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
  const b=Buffer.alloc(2048*n)
  try{for(let j=0;j<n;j++)assert.equal(readSync(fd,b,j*2048,2048,(setor+j)*2352+24),2048)}
  finally{closeSync(fd)}
  return b
}
const exe=setores(148338,329), efe=setores(7560+12*10,10)
assert.equal(exe.toString('ascii',0,8),'PS-X EXE')
assert.equal(efe.readUInt32LE(48),268)
const inicio=efe.readUInt32LE(0)+52
assert.equal(inicio,0x6ec)
assert.equal(efe.readUInt16LE(inicio+12),0xcd0c)
const ini=efe.readInt32LE(0x770), fim=efe.readInt32LE(0x728)-1
assert.deepEqual([ini,fim],[12,14])
for(const p of [0x70e,0x724,0x7dc])assert.equal(efe.readUInt16LE(p),0x050e)
assert.equal(efe.readUInt16LE(0x790),0x590e)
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
const destinoJuntas=new URL('recursos/dados/juntas-estatica.dat',aqui)
const registros=[], unicas=new Map(), tabelas=new Map()
function inserir(j){
  assert.equal(j.length,9)
  assert(j.every(v=>Number.isInteger(v) && v>=-32768 && v<32768))
  const k=JSON.stringify(j)
  if(!unicas.has(k))unicas.set(k,unicas.size)
  return unicas.get(k)
}
const maximo=26
const rumos=[0,511,1025,2371,4059]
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



let testeJuntas=0
const fichas=[]
for(const r of lerDisco()){
 const {id,ossos}=r
 if(id>=177)continue
 const golpes=exe.subarray(0x9ced7+52*id,0x9ced7+52*id+16)
 if(!golpes.includes(12))continue
 const codigo=exe.readInt16LE(0x9a84c+2*id)
 const [osso,...ponto]=origem.get(codigo<0?id:codigo)
 const clipe=46+golpes.indexOf(12)
 const clip=abrir(r).clipes.find(c=>c.id===clipe)
 assert(clip,id)
 const n=r.mmd.readUInt16LE(clip.inicio)&32767

 assert(osso===0 && ponto[0]===0)
 const pecas=exe.readUInt32LE(0x9cec8+52*id)
 assert.equal(pecas,ossos.length)
 assert(pecas>1 && passos[id].length===n && n>=fim)
 const duracao=Math.min(maximo,n)
 const indices=ossos.slice(1).map(([,pai],j)=>{
   assert(pai>=0 && pai<=j && pecas<=32)
   return pai
 })
 let x=0,z=0
 for(let t=1;t<=n;t++){
   const [dx,dz]=passos[id][t-1]
   x+=dx; z+=dz
   const pose=quadro(r,clip,t)
   assert.deepEqual(pose[0],[4096,4096,4096,0,0,0,x,0,z])
   if(t>duracao)continue
   for(let i=1;i<pecas;i++){
     indices.push(inserir(pose[i]))
     const juntas=[]
     for(let j=i;j>0;j=ossos[j][1])juntas.unshift(pose[j])
     for(const rumo of rumos){
       const v=projetar({juntas,ponto:[0,0,0]},rumo)
       for(const a of v)testeJuntas=(Math.imul(testeJuntas,31)+a)|0
     }
   }
 }
 const chave=JSON.stringify(indices)
 if(!tabelas.has(chave)){
   tabelas.set(chave,registros.length)
   registros.push(...indices)
 }
 fichas.push({id,ponto,pecas,duracao,inicio:tabelas.get(chave)})
}
assert.deepEqual(fichas.map(f=>f.id),[4,7,14,18,20,32,33,37,40,48,50,59,63,75,83,89,95,107,128,140,152])
const ancoras=JSON.parse(readFileSync(new URL('recursos/dados/ancoras.json',aqui)))
assert.deepEqual(ancoras.filter(r=>r[0]===12),fichas.flatMap(f=>[12,13,14].map(q=>[12,f.id,q,...f.ponto])))
let controle=0
assert(unicas.size<65536)
const partes=Array.from(unicas.keys()).flatMap(k=>JSON.parse(k))
const dados=Buffer.alloc(4+2*(partes.length+registros.length))
dados.write('JST1')
partes.forEach((v,i)=>dados.writeInt16LE(v,4+2*i))
registros.forEach((v,i)=>dados.writeUInt16LE(v,4+2*(partes.length+i)))
if(process.argv.includes('--verificar'))assert.deepEqual(readFileSync(destinoJuntas),dados)
else writeFileSync(destinoJuntas,dados)
console.log('Índices da pose',unicas.size,'partes únicas,',tabelas.size,'tabelas,',dados.length,'bytes, controle',testeJuntas)
const linhas=[]
for(const {id,ponto:[x,y,z],pecas,duracao,inicio} of fichas){
  linhas.push('        '+id+' => ('+y+', '+z+', '+pecas+', '+duracao+', '+(4+2*(partes.length+inicio))+'),')
  for(let rumo=0;rumo<4096;rumo++){
    const p=0x87960+4*rumo
    const sn=exe.readInt16LE(p), cs=exe.readInt16LE(p+2)
    for(const v of [(x*cs+z*sn)>>12,y,(z*cs-x*sn)>>12,pecas])
      controle=(Math.imul(controle,31)+v)|0
  }
}
const texto=`//! Static Elect (12). Arquivo gerado por origem-estatica.mjs.
//! A junta 0 usa os pés reais em cada ciclo, sem somar duas vezes o avanço.
use super::reacao::girar;

// Y, Z do segmento e peças incluindo a raiz, quadros úteis e índice no banco.
fn ficha(id: usize) -> Option<(i32, i32, i32, i32, usize)> {
    Some(match id {
${linhas.join('\n')}
        _ => return None,
    })
}

pub(super) fn origem(id: usize, rumo: i32) -> Option<(i32, i32, i32)> {
    let (y, z, ..) = ficha(id)?;
    let [x, z] = girar(0, z, rumo);
    Some((x >> 12, y, z >> 12))
}

/// A faísca de API 1B sorteia uma peça de 1 até o total menos um.
pub(super) fn pecas(id: usize) -> Option<i32> {
    Some(ficha(id)?.2)
}

type Vetor = [i32; 3];
type Matriz = [Vetor; 3];
const PARTES: &[u8] = include_bytes!("../recursos/dados/juntas-estatica.dat");

// SLUS 8009B804..8009BA88. A ordem dos deslocamentos importa, inclusive
// nos produtos que mudam de sinal e nas articulações com três rotações.
fn rotacao(x: i32, y: i32, z: i32) -> Matriz {
    let [sx, cx] = girar(0, 1, x);
    let [sy, cy] = girar(0, 1, y);
    let [sz, cz] = girar(0, 1, z);
    let q = |u: i32, v: i32| (u * v) >> 12;
    let (a, b) = (q(cz, -sy), q(sz, -sy));
    [
        [q(cz, cy), q(-sz, cy), sy],
        [q(sz, cx) - q(a, sx), q(cz, cx) + q(b, sx), q(-cy, sx)],
        [q(sz, sx) + q(a, cx), q(cz, sx) - q(b, cx), q(cy, cx)],
    ]
}

fn produto(a: Vetor, b: Vetor) -> i32 {
    (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) >> 12
}

fn aplicar(m: Matriz, t: Vetor, v: Vetor) -> Vetor {
    std::array::from_fn(|i| t[i] + produto(m[i], v))
}

/// Posição da peça na pose atual de Static Elect, relativa aos pés.
/// q é o ciclo do ataque. Fora dele a animação não é fornecida por este banco.
/// Para faíscas residuais preservar a última pose de ataque disponível.
pub(super) fn junta(id: usize, q: i32, peca: i32, rumo: i32) -> Option<(i32, i32, i32)> {
    let (_, _, n, duracao, base) = ficha(id)?;
    if !(1..=26).contains(&q) || !(1..n).contains(&peca) {
        return None;
    }
    let indice = |i: usize| {
        let p = base + i * 2;
        u16::from_le_bytes([PARTES[p], PARTES[p+1]]) as usize
    };
    let linha = q.min(duracao) as usize * (n as usize - 1);
    let mut p = peca as usize;
    let mut cadeia = [0; 32];
    let mut usados = 0;
    while p > 0 {
        cadeia[usados] = indice(linha + p - 1);
        usados += 1;
        p = indice(p-1);
    }
    let [sn, cs] = girar(0, 1, rumo);
    let mut m = [[cs, 0, sn], [0, 4096, 0], [-sn, 0, cs]];
    let mut t = [0; 3];
    for &i in cadeia[..usados].iter().rev() {
        let [sx, sy, sz, rx, ry, rz, x, y, z] = std::array::from_fn(|j| {
            let p = 4 + 18 * i + j * 2;
            i16::from_le_bytes([PARTES[p], PARTES[p+1]]) as i32
        });
        t = aplicar(m, t, [x, y, z]);
        let r = rotacao(rx, ry, rz).map(|[a, b, c]| [a * sx >> 12, b * sy >> 12, c * sz >> 12]);
        m = m.map(|l| std::array::from_fn(|k| produto(l, [r[0][k], r[1][k], r[2][k]])));
    }
    Some((t[0], t[1], t[2]))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn estatica_faiscas_nas_juntas() {
        assert_eq!(&PARTES[..4], b"JST1");
        let mut controle = 0i32;
        for id in 0..177 {
            let Some((_, _, n, duracao, _)) = ficha(id) else { continue };
            assert_eq!(junta(id, 0, 1, 0), None);
            assert_eq!(junta(id, 1, 0, 0), None);
            assert_eq!(junta(id, 1, n, 0), None);
            assert_eq!(junta(id, 27, 1, 0), None);
            assert_eq!(junta(id, 26, 1, 0), junta(id, duracao, 1, 0));
            for q in 1..=duracao {
                for peca in 1..n {
                    for rumo in [0, 511, 1025, 2371, 4059] {
                        let (x,y,z) = junta(id, q, peca, rumo).unwrap();
                        for v in [x, y, z] {
                            controle = controle.wrapping_mul(31).wrapping_add(v);
                        }
                    }
                }
            }
        }
        assert_eq!(controle, ${testeJuntas});
    }

    #[test]
    fn estatica_contato_e_fichas() {
        let ancoras: Vec<[i32; 6]> = serde_json::from_str(
            include_str!("../recursos/dados/ancoras.json")
        ).unwrap();
        let mut n = 0;
        for [g, id, q, x, y, z] in ancoras {
            if g == 12 {
                assert!((12..=14).contains(&q));
                assert_eq!(origem(id as usize, 0), Some((x, y, z)));
                n += 1;
            }
        }
        assert_eq!(n, 63);
        assert_eq!(pecas(7), Some(20));
        assert_eq!(origem(7, 1024), Some((-400, -110, 0)));
        assert_eq!(origem(7, 1024 - 4096), origem(7, 1024));
        for id in [34, 72, 74, 85, 131, 138, 142, 153, 154, 157, 160, 166, 168, usize::MAX] {
            assert_eq!(origem(id, 0), None);
            assert_eq!(pecas(id), None);
        }
    }

    #[test]
    fn estatica_todas_as_fichas_e_rumos() {
        let mut controle = 0i32;
        let mut fichas = 0;
        for id in 0..177 {
            let Some(n) = pecas(id) else { continue };
            assert!(n > 1);
            fichas += 1;
            for rumo in 0..4096 {
                let (x, y, z) = origem(id, rumo).unwrap();
                for v in [x, y, z, n] {
                    controle = controle.wrapping_mul(31).wrapping_add(v);
                }
            }
        }
        assert_eq!(fichas, 21);
        assert_eq!(controle, ${controle});
    }
}
`
if(process.argv.includes('--verificar'))assert.equal(readFileSync(destino,'utf8').replaceAll('\r',''),texto)
else writeFileSync(destino,texto)
console.log('Static Elect · 21 atores × 4096 rumos · 63 âncoras · controle '+controle)
