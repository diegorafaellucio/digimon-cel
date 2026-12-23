// node local/pc/ogremon-poses/exportar-ogremon.mjs [--verificar]
// Instalado em pc/, node pc/exportar-ogremon.mjs [--verificar].
// TUNN02, 25/51. OGR1 com bloco comprimido de FaixasExtras::suplemento.
// Canal 0 repete #29. Canal 1, #28. Canal 2 concatena #30 e #32.
// Estes quatro gestos in situ incluem a raiz, sem deslocar os pés no palco.
import {deflateSync, inflateSync} from 'node:zlib'
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-ogremon.dat' : 'poses-ogremon.dat',aqui)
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
  conferir(46387,198924,154,2,252,0,-578,0,2148,0,500,0,8)
  conferir(46387,199014,3,2,-477,0,-567,0,0,0,500,0,9)
  conferir(46387,199104,3,2,784,0,-105,0,0,0,500,0,10)
  const scn=(p,...w)=>conferir(142589,p,...w)
  scn(98842,0xfd52,-165,221,0,0xfc4e,171,615,0)
  scn(98862,0x094e,-323,93,0,0x0a4e,498,-51,0,0x084e,160,-193,0)
  scn(99264,86,0x2008)
  scn(99390,86,8)
  scn(99508,86,0x2b09,86,0x2b0a,0x084e,89,-659,0)
  scn(99540,86,0x1c08,103,30)
  scn(99602,86,0x1d08,86,0x13fd,103,20)
  scn(100152,86,0x13fd,103,15)
  scn(100404,86,0x07fd,103,15)
  scn(100490,86,0xfd,0xfd52,160,-193,1)
  scn(100632,86,0x1e08)
  scn(100778,0x084e,119,-494,1)
  scn(100946,0x084e,155,873,1)
  scn(100990,90,0x0808)
} finally {closeSync(fd)}

const disco=lerDisco()
const ints=(...a)=>Buffer.from(Uint32Array.from(a).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]
const espera={
  154:{codigo:'EOGR',atc:[154,256,2049,96,2,16,17,23,41],
    clipes:[[0,17,17,[]],[2,23,23,[[2,272],[13,272]]],
            [29,17,17,[]],[28,27,0,[[14,271]]],[30,37,0,[]],[32,57,0,[]]]},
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
    assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,j===1?1400:0])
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
    return {no,v,base:v.slice(),poses,passo,idx}
  })
  assert.equal(p,atc.length)
  const mapas=[],poses=[],seq=[]
  const comuns=2
  const tempos=[0,0,0]
  for(const [k,{quadros,copias}] of faixas.entries()){
    if(k>=comuns)tempos[Math.min(2,k-comuns)]+=quadros.length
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
        for(const {v,base,idx} of pecas) {
          const flex=new Set(idx)
          for(let j=0;j<v.length;j++)
            if(Math.abs(v[j]-base[j])>1e-4)assert(flex.has(j>>3),'vértice rígido alterado '+(j>>3))
        }
      }
      rig.posar(q)
      if(k>=comuns)rig.grupo.position.set(q[6],-q[7],-q[8])
      rig.grupo.updateMatrixWorld(true)
      assert.equal(q[7],0)
      const indice=i+(k===1 ? n0 : 0)
      if(k<comuns)assert.equal(mapa,atc[pos+w*h*na+indice])
      else seq.push(mapa)
      for(const {no,v,idx,poses:repouso,passo} of pecas){
        const mat=Float32Array.from(ordem,a=>no.matrixWorld.elements[a])
        assert(mat.every(Number.isFinite))
        const flex=new Int16Array(idx.length*6)
        for(const [l,r] of idx.entries())for(let a=0;a<6;a++){
          const f=Math.round(v[r*8+a]*(a<3?32:32767))
          assert(Number.isFinite(f)&&Math.abs(f)<=32768)
          flex[6*l+a]=Math.max(-32767,Math.min(32767,f))
        }
        const pose=Buffer.concat([Buffer.from(mat.buffer),Buffer.from(flex.buffer)])
        if(k<comuns){
          assert(pose.equals(repouso.subarray(passo*indice,passo*(indice+1))))
        }else poses.push(pose)
      }
    }
  }
  rig.liberar()
  assert.deepEqual(tempos,[17,27,94])
  assert.equal(poses.length,138*np)
  assert.equal(mapas.length,4)
  assert.equal(seq.length,138)
  const gestos=seq.slice(81)
  assert(gestos.every((e,q)=>e===(q<48&&q%8>=5?2:0)))
  assert(mapas[0].equals(atlas[0]))
  console.log(af.codigo,mapas.length,'atlas, expressões',seq.join(''))
  return Buffer.concat([ints(np,...tempos,mapas.length),...mapas.map(a=>diferenca(a,atlas[0])),Buffer.from(seq),...poses])
}

// Clipes já instalados. Ambos os AGUM deitados reaproveitam poses-queda.dat.
for(const [id,clipes] of [
  [3,[[2,17,17,[[2,268],[10,268]]],[43,21,0,[[15,260]]]]],
  [0,[[2,21,21,[[3,283],[13,283]]],[3,13,13,[[2,283],[8,283]]],[7,17,0,[]],[19,61,0,[]]]],
  [154,[[4,21,21,[[2,272],[12,272]]]]]
]){
  const m=abrir(disco.find(v=>v.id===id))
  for(const c of clipes){
    const {quadros}=ler(m,c)
    if (id===3 && c[0]===43) {
      const raiz=[0,-1.5,-3,3.5,10,18.5,27,33.5,40,42.5,45,61,77,274/3,317/3,120,121,122,123,124,125]
      for(const [i,v] of quadros.entries()){
        assert(v[6]===0 && v[7]===0)
        assert(Math.abs(v[8]+raiz[i])<.0001)
      }
    }
  }
}
const bloco=exportar(154)
const z=deflateSync(bloco,{level:6})
assert(inflateSync(z).equals(bloco))
const dados=Buffer.concat([Buffer.from('OGR1'),ints(z.length,1,154),z])
const verificar=process.argv.includes('--verificar')
const salvo=verificar?readFileSync(destino):dados
assert(salvo.subarray(0,16).equals(Buffer.concat([Buffer.from('OGR1'),ints(salvo.length-16,1,154)])))
const decodificado=inflateSync(salvo.subarray(16),{info:true})
assert.equal(decodificado.engine.bytesWritten,salvo.length-16)
assert(decodificado.buffer.equals(bloco))
if(!verificar)writeFileSync(destino,dados)
console.log('OGR1',salvo.length,'bytes, sha256',createHash('sha256').update(salvo).digest('hex'))
