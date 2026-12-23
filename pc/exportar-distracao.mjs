// node pc/exportar-distracao.mjs [--verificar]
// Captura o movimento 19 diretamente de cada MMD do disco USA. O ATC já
// instalado fornece as partes, os índices da pele dinâmica e a paleta.
// Não substitui faixas, não empresta movimentos de outra espécie.
import {readFileSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
import {base,lerDisco} from '../src/modelos/disco.mjs'
import {abrir,animacao} from '../src/modelos/malha.mjs'
import {montar} from '../src/modelos/cena.mjs'
import {criar} from '../src/estudo/geometria.mjs'

const pasta=resolve(base,'pc/recursos')
const destino=resolve(pasta,'dados/poses-distracao.dat')
const ints=(...v)=>Buffer.from(Uint32Array.from(v).buffer)
const ordem=[0,4,8,12,1,5,9,13,2,6,10,14]

// tickAnimation, SLUS 800C1CC8 e 800C1D8C. O marcador 1xxx inicia
// uma repetição e 2xxx traz o quadro a que voltar. O contador FF não
// diminui. Em Tokomon o byte 00 vira FF no primeiro decremento.
// Percorrer a estrutura do canal evita ler operandos como opcodes.
function repeticao({mmd,ossos},{inicio}){
  let p=inicio
  const ler=()=>{const x=mmd.readUInt16LE(p);p+=2;return x}
  const cab=ler(), n=cab&0x7fff
  p+=(ossos.length-1)*(cab&32768?18:12)
  let contador
  while(p<mmd.length){
    const op=ler(),tipo=op>>>12,q=op&4095
    if(tipo===1){contador=q&255;continue}
    if(!q||q>=n)break
    if(tipo===0){
      while(mmd.readInt16LE(p)<0){
        const canais=ler()
        p+=2
        for(let b=0x4000;b>=64;b>>=1)if(canais&b)p+=2
      }
    }else if(tipo===2){
      const volta=ler()
      assert(contador===255||contador===0)
      assert(volta>=1&&volta<q)
      return [volta,q]
    }else if(tipo===3)p+=6
    else if(tipo===4)p+=2
    else throw Error('Comando de animação desconhecido')
  }
  return [n-1,n]
}

function exportar(reg,m,canal){
  const id=reg.id
  const {quadros,copias}=animacao(m,canal)
  const [volta,fim]=repeticao(reg,canal)
  if(id===3)assert.deepEqual([quadros.length,volta,fim],[21,10,11])
  const {objetos,modo}=criar(id,m,1)
  const rig=montar(m.ossos,objetos,null)
  // A primeira pose de repouso fixa os pontos de vínculo da pele.
  rig.posar(animacao(m,m.clipes.find(c=>c.id===0)).quadros[0])
  rig.grupo.updateMatrixWorld(true)
  const malhas=[]
  rig.grupo.traverse(no=>{if(no.isMesh&&no.geometry.index.count)malhas.push(no)})
  const atc=readFileSync(resolve(pasta,'atores',id+'.atc'))
  assert.equal(atc.toString('ascii',0,4),'ATC1')
  const [ator,w,h,nt,na,np,n0,n1,n2]=Array.from({length:9},(_,i)=>atc.readUInt32LE(4+4*i))
  assert.deepEqual([ator,w,h,np],[id,m.tex.w,m.tex.altura,malhas.length])
  const paleta=new Map(Array.from({length:nt},(_,i)=>[atc.readUInt32LE(40+4*i),i]))
  const inicio=40+4*nt
  const base=atc.subarray(inicio,inicio+w*h)
  let p=inicio+na*w*h+n0+n1+n2
  const pele=malhas.map(no=>{
    const nv=atc.readUInt32LE(p),ni=atc.readUInt32LE(p+4),nf=atc.readUInt32LE(p+8)
    assert.deepEqual([nv,ni],[no.geometry.attributes.position.count,no.geometry.index.count])
    p+=12+40*nv+2*ni
    const indices=Array.from({length:nf},(_,j)=>atc.readUInt16LE(p+2*j))
    p+=nf*2
    for(let i=0;i<12;i++)
      assert.equal(Math.fround(no.matrixWorld.elements[ordem[i]]),atc.readFloatLE(p+4*i))
    p+=(48+12*nf)*(n0+n1+n2)
    return indices
  })
  assert.equal(p,atc.length)
  const atlas=[],expressoes=[],poses=[]
  let expressao=0
  for(const [t,q] of quadros.entries()){
    if(!t||copias.some(c=>c[0]===t)){
      const eventos=copias.filter(c=>c[0]<=t).map(c=>c.slice(1))
      if(objetos.palpebras)objetos.expressao(eventos)
      if(modo!==1){
        m.tex.atualizar(eventos)
        const rgba=Buffer.from(m.tex.rgba.buffer)
        const mapa=Buffer.alloc(w*h)
        for(let i=0;i<mapa.length;i++){
          const indice=paleta.get(rgba.readUInt32LE(4*i))
          assert.notEqual(indice,undefined,'Cor ausente no ATC '+id)
          mapa[i]=indice
        }
        expressao=atlas.findIndex(a=>a.equals(mapa))
        if(expressao<0){expressao=atlas.length;atlas.push(mapa)}
      }
    }
    expressoes.push(expressao)
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    for(const [k,no] of malhas.entries()){
      const mat=Float32Array.from(ordem,i=>no.matrixWorld.elements[i])
      assert(mat.every(Number.isFinite))
      poses.push(Buffer.from(mat.buffer))
      if(!pele[k].length)continue
      const dados=no.geometry.attributes.position.data.array
      const flex=new Int16Array(pele[k].length*6)
      for(const [j,v] of pele[k].entries())for(let i=0;i<6;i++){
        const a=Math.round(dados[8*v+i]*(i<3?32:32767))
        assert(Number.isFinite(a)&&Math.abs(a)<=32768)
        flex[j*6+i]=Math.max(-32767,Math.min(32767,a))
      }
      poses.push(Buffer.from(flex.buffer))
    }
  }
  rig.liberar()
  const bloco=[ints(id,np,quadros.length,volta,fim,atlas.length)]
  // Somente os trechos de expressão diferentes da primeira textura ATC.
  for(const mapa of atlas){
    const trechos=[]
    for(let j=0;j<mapa.length;){
      if(mapa[j]===base[j]){ j++; continue }
      const pos=j++
      while(j<mapa.length&&mapa[j]!==base[j])j++
      trechos.push(ints(pos,j-pos),mapa.subarray(pos,j))
    }
    bloco.push(ints(trechos.length/2),...trechos)
  }
  assert(atlas.length<=16)
  const buf=Buffer.concat([...bloco,Buffer.from(expressoes),...poses])
  assert(buf.length<=8_000_000)
  if([3,5,17,38].includes(id))
    console.log(reg.nome,id,'· quadros',quadros.length,'· ciclo',volta+1,'até',fim,'· expressões',atlas.length)
  return buf
}

const blocos=[Buffer.from('DST1')], ausentes=[]
for(const reg of lerDisco()){
  if([0,116,118].includes(reg.id))continue
  const m=abrir(reg), canal=m.clipes.find(c=>c.id===19)
  if(!canal){ausentes.push(reg.id);continue}
  try{
    const bloco=exportar(reg,m,canal)
    blocos.push(ints(bloco.length),bloco)
  }catch(e){console.error('MMD',reg.id,reg.codigo);throw e}
}
const dados=Buffer.concat(blocos)
const n=(blocos.length-1)/2
assert.equal(n+ausentes.length,175)
if(process.argv.includes('--verificar'))assert(dados.equals(readFileSync(destino)))
else writeFileSync(destino,dados)
console.log('poses-distracao.dat',dados.length,'bytes ·',n,'atores · sem clipe 19:',ausentes.join(','))
