// node local/pc/greymon-poses/poses-greymon.mjs [--verificar]
// Após instalar o gerador, node pc/exportar-greymon.mjs [--verificar].
// EGRE usa o ATC para 0 e 2. Guardamos apenas o balanço de 2 e a corrida 4.
// BOYS recebe neste mesmo arquivo as reações 1, 15 e 16 do evento 162/57.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-greymon.dat' : 'poses-greymon.dat',aqui)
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
  // Quinto registro nas doze variantes de vila, TWNA02..13.
  for(const [lba,p] of [[21532,205802],[21880,205858],[22227,206418],[22574,206362],
      [22921,206418],[23268,206978],[23616,206306],[23963,206362],[24310,206922],
      [24658,206810],[25006,206866],[25354,207426]]) {
    conferir(lba,p,129,1,240,0,-4007,0,3900,0,0,0,9,4800,3800,4800,3800,630)
  }
  const scn=(p,...v)=>conferir(142589,p,...v)
  conferir(142982,9092,251,162,168)
  scn(478004,0x8146,0x8147,4,76,0x09fd,76,0x09fc,0x094d,2048,103,20)
  scn(478032,0x094e,256,-3385,0)
  scn(478078,86,0x0ffd,103,5)
  scn(478158,0x094e,432,-2236,0,0x094a,76,0xfd09,103,5)
  for(const p of [478296,478876]) scn(p,86,0x01fd,103,5)
  scn(478538,86,0x10fd,103,30)
  scn(478660,0xfc4e,50,-1950,1,0xfc4a)
  scn(479008,0x094e,412,-4500,1)
  scn(479032,103,20,76,0x9fd,76,0x9fc)
  scn(479048,0x094a,0x0948,30,101,90,0x0c08)
  scn(479114,28,87,28,205,31,513)
} finally { closeSync(fd) }

const disco=lerDisco()
const ints=(...a)=>Buffer.from(Uint32Array.from(a).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]
const espera = {
  129: {codigo:'EGRE',atc:[129,256,2049,64,3,20,21,21,41],
    clipes:[[0,21,21,[]],[2,21,21,[[1,269],[11,269]]],[4,19,19,[[2,269],[11,269]]]]},
  0: {codigo:'BOYS',atc:[0,256,1025,83,4,14,21,21,21],
    clipes:[[0,21,21,[]],[2,21,21,[[3,283],[13,283]]],[1,21,17,[]],
      [15,27,0,[[9,283],[14,283],[19,283]]],[16,51,0,[[32,283],[40,283]]]]},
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
  if(id===129){
    assert(objetos.cauda)
    assert.equal(pecas[2].v.length,6906*8)
    const idx=pecas[2].no.geometry.index.array
    for(let i=0;i<idx.length;i+=3){
      const n=idx.slice(i,i+3).filter(j=>j>=1080&&j<4230).length
      assert(n===0||n===3)
    }
    assert.deepEqual(faixas[1].quadros.map(q=>q[8]),
      [0,-70,-84,-98,-112,-128,-144,-167.5,-191,-220.5,-250,-320,-334,-348,-362,-378,-394,-417.5,-441,-470.5,-500])
    assert.deepEqual(faixas[2].quadros.map(q=>q[8]),
      [0,-45.5,-91,-148,-189,-230,-275,-320,-360,-400,-445.5,-491,-548,-589,-630,-675,-720,-760,-800])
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
        if(id===129 || k<2){
          assert(imagem.equals(atlas[id===129 && k>0?1:0]))
        }else{
          mapa=mapas.findIndex(a=>a.equals(imagem))
          if(mapa<0){mapa=mapas.length;mapas.push(imagem)}
        }
        for(const [j,{v,base}] of pecas.entries()){
          for(let t=0;t<v.length;t++){
            const piscar=id===129&&k>0&&j===2&&t>=1080*8&&t<4230*8&&t%8<3
            assert.equal(v[t],piscar?0:base[t])
          }
        }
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
          if(id===129)mat[3]+=q[6]
          poses.push(Buffer.from(mat.buffer))
        }
      }
    }
  }
  rig.liberar()
  if(id===129){
    const x=Float32Array.from(faixas[1].quadros,q=>q[6])
    assert.equal(poses.length,19*20)
    return Buffer.concat([Buffer.from('GRE1'),ints(129,20,19),Buffer.from(x.buffer),...poses])
  }
  assert.equal(seq.length,99)
  assert(mapas.length<=16)
  assert.equal(poses.length,99*14)
  console.log('BOYS',mapas.length,'atlas')
  return Buffer.concat([ints(0,14,21,27,51,mapas.length),...mapas.map(a=>diferenca(a,atlas[0])),Buffer.from(seq),...poses])
}
const dados=Buffer.concat([exportar(129),exportar(0)])
if(process.argv.includes('--verificar'))assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('GRE1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
