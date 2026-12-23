// node pc/exportar-curling.mjs
// Lê o disco USA e os três ATC já existentes, sem regravá-los.
// A pista requer outras poses e expressões, mas não outras malhas.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {base,lerDisco} from '../src/modelos/disco.mjs'
import {abrir,animacao} from '../src/modelos/malha.mjs'
import {montar} from '../src/modelos/cena.mjs'
import {criar} from '../src/estudo/geometria.mjs'

const disco=lerDisco()
const recursos=resolve(base,'pc/recursos')
// KAR_REL.BIN +4F70 (preparar), +5278 (mirar), +18F4 (lançar).
// Na primeira etapa o 149 continua em repouso.
const clipes=[[0,[35,36,37]],[57,[28,29,30]],[149,[0,31,32]]]
const matriz=[0,4,8,12,1,5,9,13,2,6,10,14]
const ints=(...valores)=>Buffer.from(Uint32Array.from(valores).buffer)

function exportar(id, canais){
  const m=abrir(disco.find(r=>r.id===id))
  const clips=canais.map(canal=>animacao(m,m.clipes.find(c=>c.id===canal)))
  const {objetos}=criar(id,m,id===0?2:1)
  const rig=montar(m.ossos,objetos,null)
  const malhas=[]
  rig.grupo.traverse(no=>{
    if(no.isMesh && no.geometry.index.count) malhas.push(no)
  })
  const atc=readFileSync(resolve(recursos,'atores',id+'.atc'))
  assert.equal(atc.subarray(0,4).toString(),'ATC1')
  const [ator,w,h,nt,na,np,n0,n1,n2]=Array.from({length:9},(_,i)=>atc.readUInt32LE(4+4*i))
  assert.deepEqual([ator,w,h,np],[id,m.tex.w,m.tex.altura,malhas.length])
  const paleta=new Map(Array.from({length:nt},(_,i)=>[atc.readUInt32LE(40+4*i),i]))
  const inicio=40+4*nt
  const base=atc.subarray(inicio,inicio+w*h)
  let p=inicio+na*w*h+n0+n1+n2
  for(const no of malhas){
    const nv=atc.readUInt32LE(p),ni=atc.readUInt32LE(p+4),nf=atc.readUInt32LE(p+8)
    assert.deepEqual([nv,ni,nf],[no.geometry.attributes.position.count,no.geometry.index.count,0])
    p+=12+40*nv+2*ni+48*(n0+n1+n2)
  }
  assert.equal(p,atc.length)
  const atlas=[],expressoes=[],poses=[]
  for(const {quadros,copias} of clips){
    let expressao
    for(const [i,q] of quadros.entries()){
      if(i===0||copias.some(c=>c[0]===i)){
        m.tex.atualizar(copias.filter(c=>c[0]<=i).map(c=>c.slice(1)))
        const rgba=Buffer.from(m.tex.rgba.buffer)
        const tex=Buffer.alloc(w*h)
        for(let j=0;j<tex.length;j++){
          const indice=paleta.get(rgba.readUInt32LE(4*j))
          assert.notEqual(indice,undefined,'Cor fora da paleta de '+id)
          tex[j]=indice
        }
        expressao=atlas.findIndex(a=>a.equals(tex))
        if(expressao<0){expressao=atlas.length;atlas.push(tex)}
      }
      expressoes.push(expressao)
      rig.posar(q)
      rig.grupo.updateMatrixWorld(true)
      for(const no of malhas){
        const f=Float32Array.from(matriz,k=>no.matrixWorld.elements[k])
        assert(f.every(Number.isFinite))
        poses.push(Buffer.from(f.buffer))
      }
    }
  }
  const tamanhos=clips.map(c=>c.quadros.length)
  const dados=[ints(id,np,...tamanhos,atlas.length)]
  // Somente os texels diferentes da expressão de repouso.
  for(const tex of atlas){
    const trechos=[]
    for(let j=0;j<tex.length;){
      if(tex[j]===base[j]){ j++; continue }
      const pos=j++
      while(j<tex.length && tex[j]!==base[j])j++
      trechos.push(ints(pos,j-pos),tex.subarray(pos,j))
    }
    dados.push(ints(trechos.length/2),...trechos)
  }
  rig.liberar()
  console.log(id,'· clipes',canais.join('/'),'· quadros',tamanhos.join('/'),'· expressões',atlas.length)
  return Buffer.concat([...dados,Buffer.from(expressoes),...poses])
}

const blocos=clipes.map(c=>exportar(...c))
const dados=Buffer.concat([Buffer.from('CUR1'),...blocos.flatMap(b=>[ints(b.length),b])])
writeFileSync(resolve(recursos,'dados/poses-curling.dat'),dados)
console.log('poses-curling.dat ·',dados.length,'bytes')
