// node local/pc/tyrannomon-poses/poses-tyrannomon.mjs [--verificar]
// Após instalar o gerador, node pc/exportar-tyrannomon.mjs [--verificar].
// ETYR, INSE e TIRS nos encontros KODA00, KODA03, KODA04 e KODA07. BOYS usa
// o próprio ATC para 0 e 5 e os suplementos de Greymon e Kabuterimon para 16 e 19.
import assert from 'node:assert/strict'
import {closeSync, existsSync, openSync, readFileSync, readSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const aqui = new URL('.',import.meta.url)
const instalado = existsSync(new URL('../src/modelos/disco.mjs',aqui))
const raiz = new URL(instalado ? '../' : '../../../',aqui)
const destino = new URL(instalado ? 'recursos/dados/poses-tyrannomon.dat' : 'poses-tyrannomon.dat',aqui)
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
  conferir(61943,133138,132,2,-26,0,1693,0,3584,0,10,0,5)
  conferir(62751,350,132,2,-373,0,2313,0,0,0,1000,0,5)
  conferir(62751,440,132,2,-740,0,2145,0,0,0,1000,0,6)
  conferir(62751,530,124,2,64,0,-500,0,0,0,1000,0,7)
  conferir(63653,132722,113,1,-283,0,912,0,0,0,0,0,5)
  const scn=(p,...v)=>conferir(142589,p,...v)
  conferir(142982,4848,251,76,79)
  conferir(142982,5024,251,79,82)
  conferir(142982,5094,251,80,83)
  conferir(142982,5196,251,82,86)
  for (const p of [221440,221872])scn(p,0x54e,-421,374,1)
  scn(223690,0x54e,-293,1172,1)
  scn(232810,0x54e,-740,2145,1)
  scn(235096,0x64e,-243,-614,1)
  for (const p of [233988,234016,234044,234072])scn(p,0x74e,64,1093,0)
  scn(241718,86,0x1c05)
  scn(242168,86,0x1d05,103,10)
  scn(244082,86,0x1d05,103,20)
  scn(243634,86,0x1e05,103,10,22,0x7be,0x56c,1,-1050,40)
  scn(238002,25,0,188,24,448,25,254,86,0x18fd,103,20,0xfd1b,26)
  scn(238114,86,253,26)
  scn(238224,28,188,254)
  scn(241958,86,0x05fd,103,20)
  scn(221956,86,0x07fd,103,15)
  scn(233830,86,0x16fd)
  scn(234110,86,0x17fd)
  scn(221578,86,0x13fd,103,15)
  scn(222676,86,0x10fd,103,15)
} finally { closeSync(fd) }

const disco=lerDisco()
const ints=(...a)=>Buffer.from(Uint32Array.from(a).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]
const espera = {
  132: {codigo:'ETYR',atc:[132,256,2049,48,2,25,21,23,21],
    clipes:[[0,21,21,[]],[2,23,23,[[2,269],[13,269]]],[4,21,21,[[1,269],[11,269]]]]},
  124: {codigo:'TIRS',atc:[124,256,769,59,3,25,25,31,45],
    clipes:[[0,25,25,[]],[2,31,31,[[2,269],[17,269]]]]},
  113: {codigo:'INSE',atc:[113,256,2049,26,3,16,17,17,35],
    clipes:[[0,17,17,[]],[2,17,17,[[3,272],[11,272]]],[28,3,0,[]],
      [29,31,0,[[10,269],[19,269],[26,269],[28,269]]],[30,59,0,[]]]},
  0: {codigo:'BOYS',atc:[0,256,1025,83,4,14,21,21,21],
    clipes:[[0,21,21,[]],[2,21,21,[[3,283],[13,283]]],
      [5,21,[[10,255],[11,10]],[]],[7,17,0,[]],
      [22,15,[[6,255],[8,7]],[]],[23,15,[[7,255],[8,7]],[]],[24,31,0,[]]]},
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
    const poses=atc.subarray(p,p+48*(n0+n1+n2))
    p+=48*(n0+n1+n2)
    return {no,v,base:v.slice(),poses}
  })
  assert.equal(p,atc.length)
  const mapas=[],poses=[],seq=[]
  const comuns=id===0?3:2
  const tempos=[0,0,0]
  if(id===113){
    const idx=pecas[1].no.geometry.index.array
    assert.equal(pecas[1].v.length,5820*8)
    for(let j=0;j<idx.length;j+=3){
      const n=idx.slice(j,j+3).filter(a=>a>=1928&&a<5078).length
      assert(n===0||n===3)
    }
    assert.equal(faixas[4].quadros.at(-1)[8],-850)
  }
  if(id===132)assert.deepEqual(faixas[2].quadros.map(q=>q[8]),
    [0,-40,-110,-170,-230,-265,-300,-360,-420,-460,-500,-540,-610,-670,-730,-765,-800,-860,-920,-960,-1000])
  for(const [k,{quadros,copias}] of faixas.entries()){
    // O canal de expressões 2 de BOYS concatena 23 (15) e 24 (31).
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
        for(const [j,{v,base}] of pecas.entries()){
          if(id===113&&k===4&&j===1&&mapa===1){
            for(let t=0;t<v.length;t++)
              assert.equal(v[t],t>=1928*8&&t<5078*8&&t%8<3?0:base[t])
          }else assert.deepEqual(v,base)
        }
      }
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      assert.equal(q[7],0)
      const indice=i+[0,n0,n0+n1][k]
      if(k<comuns)assert.equal(mapa,atc[pos+w*h*na+indice])
      else seq.push(mapa)
      for(const {no,poses:repouso} of pecas){
        const mat=Float32Array.from(ordem,a=>no.matrixWorld.elements[a])
        assert(mat.every(Number.isFinite))
        if(k<comuns){
          const off=48*indice
          assert(Buffer.from(mat.buffer).equals(repouso.subarray(off,off+48)))
        }else{
          // O roteiro controla a posição da corrida. A oscilação fica na pose.
          // INSE #29 gira e volta à origem. Em #30 o comando 056C
          // substitui o avanço longitudinal pelo percurso até (1, -1050).
          if(id!==0)mat[3]+=q[6]
          if(id===113&&k===3)mat[11]-=q[8]
          poses.push(Buffer.from(mat.buffer))
        }
      }
    }
  }
  rig.liberar()
  if(id===124){
    assert.equal(faixas[1].quadros.at(-1)[8],-600)
    const x=Float32Array.from(faixas[1].quadros,q=>q[6])
    return Buffer.concat([ints(id,np,31),Buffer.from(x.buffer)])
  }
  assert.equal(seq.length,tempos.reduce((a,x)=>a+x,0))
  assert.equal(poses.length,seq.length*np)
  assert(mapas.length<=16)
  console.log(af.codigo,mapas.length,'atlas, expressões',seq.join(''))
  return Buffer.concat([ints(id,np,...tempos,mapas.length),...mapas.map(a=>diferenca(a,atlas[0])),Buffer.from(seq),...poses])
}
const dados=Buffer.concat([Buffer.from('TYR1'),...[132,124,113,0].flatMap(id=>{
  const bloco=exportar(id)
  return [ints(bloco.length),bloco]
})])
if(process.argv.includes('--verificar'))assert(readFileSync(destino).equals(dados))
else writeFileSync(destino,dados)
console.log('TYR1',dados.length,'bytes, sha256',createHash('sha256').update(dados).digest('hex'))
