// node local/pc/kabuterimon-poses/poses-kabuterimon.mjs [--verificar]
// Após instalar o gerador, node pc/exportar-kabuterimon.mjs [--verificar].
// EKAB e EKUW têm os clipes 0 e 2 no ATC. Aqui vão só o balanço de 2,
// a corrida de 4 e o gesto 19 de BOYS na seção 104, evento 5.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-kabuterimon.dat' : 'poses-kabuterimon.dat',aqui)
const {lerDisco} = await import(new URL('src/modelos/disco.mjs',raiz))
const {abrir,animacao} = await import(new URL('src/modelos/malha.mjs',raiz))
const {montar} = await import(new URL('src/modelos/cena.mjs',raiz))
const {criar} = await import(new URL('src/estudo/geometria.mjs',raiz))

const fd = openSync(new URL('local/disc/Digimon World (USA).bin',raiz),'r')
function conferir(lba,offset,...v) {
  const b=Buffer.alloc(2*v.length)
  assert(offset%2048+b.length<=2048)
  const p=(lba+Math.floor(offset/2048))*2352+24+offset%2048
  assert.equal(readSync(fd,b,0,b.length,p),b.length)
  v.forEach((x,i)=>assert.equal(b.readUInt16LE(2*i),x&65535))
}
try {
  conferir(68840,200290,141,1,-1665,0,-443,0,3072,0,1000,0,5)
  conferir(69104,206574,169,1,41,0,1906,0,0,0,1000,0,5)
  const scn=(p,...v)=>conferir(142589,p,...v)
  conferir(142982,6182,251,103,107)
  conferir(142982,6224,251,104,108)
  scn(299692,0x54e,-1342,-2147,1)
  scn(303750,0x54e,664,-1963,1)
  for(const p of [299692,303750]){
    scn(p+24,103,20,76,0x5fd,76,0x5fc)
    scn(p+40,0x54a,0x548,30,101,90,0x1108,0xff1b,26)
  }
  scn(299806,28,219,31,513,254)
  scn(303864,28,251,31,513,254)
  scn(303582,86,0x13fd,103,15,0xfd1b,26)
  scn(303642,86,253,0x51b,26)
} finally { closeSync(fd) }

const disco=lerDisco()
const ints=(...a)=>Buffer.from(Uint32Array.from(a).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]
const passos=[[0,272],[10,272]]
const besouro=[[0,21,21,[]],[2,21,21,passos],[4,21,21,passos]]
const espera = {
  141: {codigo:'EKAB',atc:[141,256,2049,43,1,26,21,21,45],clipes:besouro},
  169: {codigo:'EKUW',atc:[169,256,2049,41,1,28,21,21,19],clipes:besouro},
  0: {codigo:'BOYS',atc:[0,256,1025,83,4,14,21,21,21],
    clipes:[[0,21,21,[]],[2,21,21,[[3,283],[13,283]]],[19,61,0,[]]]},
}

function ler(m,[canal,n,laco,efeitos]){
  const c=m.clipes.find(v=>v.id===canal)
  let p=c.inicio
  const prox=()=>m.mmd.readUInt16LE(p)
  const ler=()=>{const v=prox();p+=2;return v}
  const cab=ler()
  assert.equal(cab&32767,n)
  p+=(m.ossos.length-1)*((cab&32768)?18:12)
  const sons=[],ciclos=[]
  for(let q=1;q<=n;q++){
    if(prox()>>>12===1)ciclos.push([q,ler()&4095])
    while((prox()&4095)===q){
      const op=ler()>>>12
      if(op===0){
        while(prox()&0x8000){
          const bits=ler()
          assert((bits&63)<m.ossos.length && ler()>0)
          for(let b=0x4000;b>=64;b>>=1)if(bits&b)ler()
        }
      } else if(op===2)ciclos.push([q,ler()])
      else if(op===3)p+=6
      else if(op===4)sons.push([q-1,ler()])
      else assert.fail('Comando desconhecido '+op)
    }
  }
  assert.equal(prox(),0)
  assert.deepEqual(ciclos,laco?[[1,255],[laco,1]]:[])
  assert.deepEqual(sons,efeitos)
  const faixa=animacao(m,c)
  assert.equal(faixa.quadros.length,n)
  console.log('Clipe',canal,'quadros',n,'sons [q,id]',JSON.stringify(sons))
  return faixa
}

function diferenca(imagem,base){
  const runs=[]
  for(let i=0;i<imagem.length;){
    if(imagem[i]===base[i]){i++;continue}
    const pos=i++
    while(i<imagem.length && imagem[i]!==base[i])i++
    runs.push(ints(pos,i-pos),imagem.subarray(pos,i))
  }
  return Buffer.concat([ints(runs.length/2),...runs])
}

function exportar(id){
  const af=espera[id]
  const registro=disco.find(d=>d.id===id)
  assert.equal(registro.codigo,af.codigo)
  console.log(registro.codigo,id)
  const m=abrir(registro)
  const faixas=af.clipes.map(c=>ler(m,c))
  const {objetos,modo}=criar(id,m,id===0?2:1)
  assert.equal(modo,id===0?0:2)
  const rig=montar(m.ossos,objetos,null)
  rig.posar(faixas[0].quadros[0])
  rig.grupo.updateMatrixWorld(true)
  const malhas=[]
  rig.grupo.traverse(no=>{if(no.isMesh&&no.geometry.index.count)malhas.push(no)})
  const atc=readFileSync(new URL('pc/recursos/atores/'+id+'.atc',raiz))
  const u32=(p,n)=>Array.from({length:n},(_,i)=>atc.readUInt32LE(p+4*i))
  assert.equal(atc.toString('ascii',0,4),'ATC1')
  assert.deepEqual(u32(4,9),af.atc)
  const [,w,h,nt,na,np,n0,n1,n2]=af.atc
  assert.deepEqual([w,h,np],[m.tex.w,m.tex.altura,malhas.length])
  const tintas=new Map(u32(40,nt).map((v,i)=>[v,i]))
  const pos=40+nt*4
  const atlas=Array.from({length:na},(_,k)=>atc.subarray(pos+w*h*k,pos+w*h*(k+1)))
  let p=pos+na*w*h+n0+n1+n2
  const pecas=malhas.map(no=>{
    const [nv,ni,nf]=u32(p,3)
    assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,0])
    p+=12
    const v=no.geometry.attributes.position.data.array
    for(let j=0;j<nv;j++)for(let k=0;k<6;k++)
      assert.equal(atc.readFloatLE(p+40*j+4*k),v[j*8+k])
    p+=40*nv
    assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+2*ni)))
    p+=2*ni
    const poses=atc.subarray(p,p+48*(n0+n1))
    p+=48*(n0+n1+n2)
    return {no,v,base:v.slice(),poses}
  })
  assert.equal(p,atc.length)
  const mapas=[],poses=[],seq=[]
  if(id!==0){
    for(const faixa of faixas)assert.deepEqual(faixa.copias,[])
    assert.deepEqual(faixas[1].quadros.map(q=>q[8]),Array.from({length:21},(_,i)=>-20*i||0))
    assert.deepEqual(faixas[2].quadros.map(q=>q[8]),
      [0,-30,-60,-90,-157.5,-225,-285,-345,-405,-427.5,-450,-480,-510,-540,-607.5,-675,-735,-795,-855,-877.5,-900])
  }
  for(const [k,{quadros,copias}] of faixas.entries()){
    let mapa
    for(const [i,q] of quadros.entries()){
      if(!i || copias.some(c=>c[0]===i)){
        const eventos=copias.filter(c=>c[0]<=i).map(c=>c.slice(1))
        m.tex.atualizar(eventos)
        objetos.expressao?.(eventos)
        const b=Buffer.from(m.tex.rgba.buffer)
        const imagem=Buffer.alloc(w*h)
        for(let j=0;j<w*h;j++){
          const cor=tintas.get(b.readUInt32LE(j*4))
          assert.notEqual(cor,undefined)
          imagem[j]=cor
        }
        if(id!==0 || k<2){
          assert(imagem.equals(atlas[0]))
        }else{
          mapa=mapas.findIndex(a=>a.equals(imagem))
          if(mapa<0){mapa=mapas.length;mapas.push(imagem)}
        }
        for(const {v,base} of pecas)assert.deepEqual(v,base)
      }
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      assert.equal(q[7],0)
      if(id===0&&k>=2){
        assert.equal(q[6],0);assert.equal(q[8],0)
        seq.push(mapa)
      }
      for(const {no,poses:repouso} of pecas){
        const mat=Float32Array.from(ordem,a=>no.matrixWorld.elements[a])
        assert(mat.every(Number.isFinite))
        if(k<2){
          const off=48*(i+(k===1?n0:0))
          assert(Buffer.from(mat.buffer).equals(repouso.subarray(off,off+48)))
        }else{
          // O roteiro controla a posição da corrida. A oscilação fica na pose.
          if(id!==0)mat[3]+=q[6]
          poses.push(Buffer.from(mat.buffer))
        }
      }
    }
  }
  rig.liberar()
  if(id!==0){
    const x=Float32Array.from(faixas[1].quadros,q=>q[6])
    assert.equal(poses.length,21*np)
    return Buffer.concat([ints(id,np,21),Buffer.from(x.buffer),...poses])
  }
  assert.equal(seq.length,61)
  assert(mapas.length<=16)
  assert.equal(poses.length,61*14)
  console.log('BOYS',mapas.length,'atlas, expressões',seq.join(''))
  return Buffer.concat([ints(0,14,0,61,0,mapas.length),...mapas.map(a=>diferenca(a,atlas[0])),Buffer.from(seq),...poses])
}
const dados=Buffer.concat([Buffer.from('KAB1'),exportar(141),exportar(169),exportar(0)])
if(process.argv.includes('--verificar'))assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('KAB1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
