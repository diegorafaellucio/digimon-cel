// node local/pc/whamon-poses/exportar-whamon.mjs [--verificar]
// Após instalar o gerador, node pc/exportar-whamon.mjs [--verificar].
// EHOE #31 e BOYS #25. O canal 1 preserva o último quadro.
// O primeiro canal de 146.atc coincide com #0 e #28 do disco.
// WHA1, 41 avanços de #31 e 39 de #40 (f32), blocos com tamanho + CUR1.
// O avanço pertence ao palco, não às matrizes das articulações.
import {inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-whamon.dat' : 'poses-whamon.dat',aqui)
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
  conferir(13343,101382,146,1,-3000,600,3080,0,3843,0,500,0,6)
  conferir(14514,203116,146,1,752,0,4022,0,0,0,500,0,5)
  conferir(14514,203206,154,1,411,0,812,0,1536,0,300,0,6)
  conferir(14740,128774,139,1,586,0,-461,0,3631,0,300,0,7)
  conferir(14740,128864,112,1,719,0,-1447,0,1071,0,300,0,8)
  conferir(16873,231554,146,1,-2072,0,-931,0,3152,0,0,0,9)
  conferir(21532,206072,146,1,2842,0,1200,0,1024,0,0,0,12)
  const scn=(p,...w)=>conferir(142589,p,...w)
  scn(375170,86,0x19fd,103,15)
  scn(375904,86,0x10fd,103,15)
  scn(376290,86,0x1c06,90,0x0308,103,40)
  scn(376454,0xfd4e,-2454,2707,0)
  scn(395468,90,0x0308,0x056c,1457,2916,30)
  scn(395890,90,0x0508,86,0x1f05,103,20,86,6)
  scn(395950,86,0x2806,103,20,86,6)
  scn(399576,86,0x14fd,103,15)
  scn(399746,86,0x07fd,103,15)
  scn(400134,0x064e,861,-1338,1)
  scn(400168,0x084e,586,-461,0)
  scn(400502,0x054e,1100,1000,1,0x074e,1100,1000,1)
  scn(477392,0xfd4e,2594,630,1,0xfc4e,2189,545,1)
} finally { closeSync(fd) }

const disco=lerDisco()
const ints=(...a)=>Buffer.from(Uint32Array.from(a).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]
const espera={
  0:{codigo:'BOYS',atc:[0,256,1025,83,4,14,21,21,21],
     clipes:[[0,21,21,[]],[2,21,21,[[3,283],[13,283]]],[25,41,0,[]]]},
  146:{codigo:'EHOE',atc:[146,256,2049,64,1,8,21,27,29],
     clipes:[[0,21,21,[]],[28,21,21,[]],[31,41,0,[[10,1078],[26,1079]]]]},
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
  assert.notEqual(modo,1)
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
    assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,0])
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
  for(const [k,{quadros,copias}] of faixas.entries()){
    if(k>=comuns)tempos[1]=quadros.length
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
        for(const {v,base} of pecas)assert.deepEqual(v,base)
      }
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      assert.equal(q[7],0)
      const indice=i+(k===1 && id===0 ? n0 : 0)
      if(k<comuns)assert.equal(mapa,atc[pos+w*h*na+indice])
      else seq.push(mapa)
      for(const {no,poses:repouso,passo} of pecas){
        const mat=Float32Array.from(ordem,a=>no.matrixWorld.elements[a])
        assert(mat.every(Number.isFinite))
        if(k<comuns){
          const off=passo*indice
          assert(Buffer.from(mat.buffer).equals(repouso.subarray(off,off+48)))
        }else{
          assert.equal(q[6],0)
          poses.push(Buffer.from(mat.buffer))
        }
      }
    }
  }
  rig.liberar()
  assert.deepEqual(tempos,[0,41,0])
  assert.equal(poses.length,41*np)
  assert(mapas.length<=16)
  if(id===146){
    assert.equal(mapas.length,1)
    assert(mapas[0].equals(atlas[0]))
  }
  console.log(af.codigo,mapas.length,'atlas, expressões',seq.join(''))
  return Buffer.concat([ints(id,np,...tempos,mapas.length),...mapas.map(a=>diferenca(a,atlas[0])),Buffer.from(seq),...poses])
}

// A marcha, a corrida, a reação, os gestos e o som já publicados são
// usados sem duplicar seus dados. Conferir a correspondência dos canais.
const dadosPC=nome=>readFileSync(new URL('pc/recursos/dados/'+nome,raiz))
const corrida=dadosPC('passos-shellmon.dat')
assert.equal(corrida.toString('ascii',0,4),'RUN1')
for(const [id,n,sons,slot] of [
  [139,13,[[3,268],[9,268]],26], [112,21,[[7,273]],62],
  [154,21,[[2,272],[12,272]],10]
]){
  const m=abrir(disco.find(r=>r.id===id))
  const p=corrida.readUInt32LE(4+4*id)
  const {quadros}=ler(m,[4,n,n,sons])
  assert.equal(corrida.readUInt16LE(p),n-1)
  assert.equal(corrida.readUInt16LE(p+2),sons.length)
  for (const [q,t] of quadros.entries())
    assert.equal(corrida.readFloatLE(p+4+4*q),Math.fround(-t[8])||0)
  for (const [k,[q]] of sons.entries()) {
    assert.equal(corrida[p+4+n*4+2*k],q)
    assert.equal(corrida[p+5+n*4+2*k],slot)
  }
}
const reacao=dadosPC('poses-reacao.dat')
assert.equal(reacao.toString('ascii',0,4),'REA1')
let p=4
while(p<reacao.length && reacao.readUInt32LE(p+4)!==154)p+=8+reacao.readUInt32LE(p)
const rec=inflateSync(reacao.subarray(p+8,p+8+reacao.readUInt32LE(p)))
assert(rec.subarray(0,24).equals(ints(154,16,7,39,41,4)))
function passos(id,spec,final) {
  const m=abrir(disco.find(d=>d.id===id))
  const {quadros}=ler(m,spec)
  const v=Float32Array.from(quadros,q=>-q[8]||0)
  assert(v.every(Number.isFinite))
  assert.equal(v[0],0)
  assert.equal(v.at(-1),final)
  return Buffer.from(v.buffer)
}
const dados=Buffer.concat([Buffer.from('WHA1'),
  passos(146,[31,41,0,[[10,1078],[26,1079]]],180),
  passos(154,[40,39,0,[[8,259]]],-540),
  ...[0,146].flatMap(id=>{
    const bloco=exportar(id)
    return [ints(bloco.length),bloco]
  })
])
if(process.argv.includes('--verificar'))assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('WHA1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
