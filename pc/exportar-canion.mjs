// node local/pc/canion-poses/poses-canion.mjs [--verificar]
// Após instalar o gerador, node pc/exportar-canion.mjs [--verificar].
// GCAN01, GCAN08_1/2 e GCAN10. O ATC preserva a respiração e a marcha.
// Dados de BOYS em formato de FaixasExtras. Os NPCs usam o atlas e a pele
// do primeiro quadro do ATC, conferidos durante toda a exportação.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-canion.dat' : 'poses-canion.dat',aqui)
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
  for(const [lba,p] of [[50542,198264],[73781,198208]]){
    conferir(lba,p,154,1,37,0,1499,0,3152,0,0,0,8)
    conferir(lba,p+90,3,1,3351,0,1862,0,592,0,0,0,9)
    conferir(lba,p+180,3,1,3623,0,760,0,1104,0,0,0,10)
  }
  conferir(74076,231918,143,1,-2400,0,-700,0,2807,0,1000,0,5)
  const scn=(p,...v)=>conferir(142589,p,...v)
  conferir(142982,2976,251,36,36)
  conferir(142982,3372,251,43,43)
  conferir(142982,7190,251,123,128)
  conferir(142982,7232,251,124,129)
  scn(125354,0xfd52,73,971,1)
  scn(125440,0xfd52,-782,1580,1)
  scn(125466,86,0xffd,103,15)
  scn(125526,0xfd52,856,1137,1)
  scn(125558,0xfd4d,2000,103,10,86,0x18fd,103,15)
  scn(125686,0xfd52,66,3240,0,103,20,0xfc4e,30,2646,0)
  scn(137816,86,0x12fd,103,20)
  scn(138192,86,0x2bfc,86,0x12fd,103,40,86,0x2cfc,103,40)
  scn(140042,90,0x808,86,0xffd,103,40)
  scn(140066,86,0x1afd,103,2,0xfc72,5000,0x501,103,1,0xfd72,5000,0x501,90,8)
  for(const p of [140494,359178]){
    scn(p,86,0x1f08,0x86c,1000,1288,30)
    scn(p+12,0x94e,2067,1561,1,0xa4e,2059,-383,1)
  }
  scn(359356,86,0x14fd,103,15)
  for(const p of [140984,359702])scn(p,0x94e,1350,2350,1,0xa4e,1850,2350,1)
  for(const p of [141078,359778])scn(p,0x84e,1650,2350,1)
  scn(360584,86,0x10fd)
  scn(360618,86,0x13fd,103,15)
  scn(360732,86,0x18fd,103,5,90,0xd08,103,20)
  scn(360796,0x552,278,-490,1)
  scn(360878,103,20,86,0x1c05,103,40)
  scn(360988,86,0x14fd)
  scn(361730,0x54e,167,-665,0)
  scn(361836,28,221,31,513,86,0x1d05,103,40)
} finally { closeSync(fd) }

const disco=lerDisco()
const ints=(...a)=>Buffer.from(Uint32Array.from(a).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]
const espera = {
  3: {codigo:'AGUM',atc:[3,256,2049,41,3,16,17,17,25],
    clipes:[[0,17,17,[]],[2,17,17,[[2,268],[10,268]]],[4,13,13,[[3,268],[9,268]]]]},
  154: {codigo:'EOGR',atc:[154,256,2049,96,2,16,17,23,41],
    clipes:[[0,17,17,[]],[2,23,23,[[2,272],[13,272]]],
      [4,21,21,[[2,272],[12,272]]],[31,31,0,[[22,259]]]]},
  143: {codigo:'EBIR',atc:[143,256,2049,48,2,22,21,21,42],
    clipes:[[0,21,21,[]],[2,21,21,[]],[4,29,29,[]],[28,24,24,[]],[29,86,0,[[7,271]]]]},
  0: {codigo:'BOYS',atc:[0,256,1025,83,4,14,21,21,21],
    clipes:[[0,21,21,[]],[2,21,21,[[3,283],[13,283]]],
      [3,13,13,[[2,283],[8,283]]],[20,17,[[7,255],[8,7]],[]],[26,15,0,[]],[18,27,2,[]]]},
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
  assert.deepEqual(ciclos,Array.isArray(laco)?laco:laco?[[1,255],[laco,1]]:[])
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
  const pecas=malhas.map((no,j)=>{
    const [nv,ni,nf]=u32(p,3)
    assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,id===154&&j===1?1400:0])
    p+=12
    const v=no.geometry.attributes.position.data.array
    for(let j=0;j<nv;j++)for(let k=0;k<6;k++)
      assert.equal(atc.readFloatLE(p+40*j+4*k),v[j*8+k])
    p+=40*nv
    assert(Buffer.from(Uint16Array.from(no.geometry.index.array).buffer).equals(atc.subarray(p,p+2*ni)))
    p+=2*ni
    const idx=Array.from({length:nf},(_,i)=>atc.readUInt16LE(p+2*i))
    p+=2*nf
    const passo=48+nf*12
    const poses=atc.subarray(p,p+passo*(n0+n1+n2))
    for(const [k,t] of idx.entries())for(let u=0;u<6;u++){
      const z=Math.round(v[t*8+u]*(u<3?32:32767))
      assert.equal(poses.readInt16LE(48+k*12+2*u),Math.max(-32767,Math.min(32767,z)))
    }
    p+=passo*(n0+n1+n2)
    return {no,v,base:v.slice(),poses,passo}
  })
  assert.equal(p,atc.length)
  const mapas=[],poses=[],seq=[]
  const comuns=2
  const tempos=[0,0,0]
  const avanco={0:600,3:540,154:1000,143:1400}
  assert.equal(faixas[2].quadros.at(-1)[8],-avanco[id])
  if(id===154)assert.equal(faixas[3].quadros.at(-1)[8],-1050)
  if(id===143)assert.equal(faixas[4].quadros.at(-1)[8],-300)
  for(const [k,{quadros,copias}] of faixas.entries()){
    // A faixa 2 de BOYS tem o clipe 26 (15 amostras) e o clipe 18 (27).
    if(k>=comuns)tempos[Math.min(k-comuns,2)]+=quadros.length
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
        if(k<comuns){
          mapa=atlas.findIndex(a=>a.equals(imagem))
          assert(mapa>=0)
        }else{
          mapa=mapas.findIndex(a=>a.equals(imagem))
          if(mapa<0){mapa=mapas.length;mapas.push(imagem)}
        }
        // EOGR altera as pálpebras em combate, mas os dois clipes deste
        // encontro preservam a malha e a expressão do ATC em repouso.
        for(const {v,base} of pecas)assert.deepEqual(v,base)
      }
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      assert.equal(q[7],0)
      const indice=i+[0,n0,n0+n1][k]
      if(k<comuns)assert.equal(mapa,atc[pos+w*h*na+indice])
      else seq.push(mapa)
      for(const {no,poses:repouso,passo} of pecas){
        const mat=Float32Array.from(ordem,a=>no.matrixWorld.elements[a])
        assert(mat.every(Number.isFinite))
        if(k<comuns){
          const off=passo*indice
          assert(Buffer.from(mat.buffer).equals(repouso.subarray(off,off+48)))
        }else{
          // O roteiro controla a posição da corrida. A oscilação fica na pose.
          // O salto 31 usa 086C. Na decolagem 29 sem destino, o próprio
          // EBIR avança 300 unidades, sem ajuste longitudinal externo.
          mat[3]+=q[6]
          if(id===143&&k===4)mat[11]-=q[8]
          poses.push(Buffer.from(mat.buffer))
        }
      }
    }
  }
  rig.liberar()
  assert.equal(seq.length,tempos.reduce((a,x)=>a+x,0))
  assert.equal(poses.length,seq.length*np)
  assert(mapas.length<=16)
  console.log(af.codigo,mapas.length,'atlas, expressões',seq.join(''))
  if(id!==0){
    assert.equal(mapas.length,1)
    assert(mapas[0].equals(atlas[0]))
    return Buffer.concat([ints(id,np,...tempos),...poses])
  }
  return Buffer.concat([ints(id,np,...tempos,mapas.length),...mapas.map(a=>diferenca(a,atlas[0])),Buffer.from(seq),...poses])
}
const dados=Buffer.concat([Buffer.from('CAN1'),...[0,3,154,143].flatMap(id=>{
  const bloco=exportar(id)
  return [ints(bloco.length),bloco]
})])
if(process.argv.includes('--verificar'))assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('CAN1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
