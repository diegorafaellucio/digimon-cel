// node pc/exportar-atores.mjs — compila as poses em espaço local. O executável
// de PC só precisa dos arquivos ATC e já não precisa reconstituir o esqueleto.
// node pc/exportar-atores.mjs 116 — gera apenas atores/116.atc do ANLG.MMD,
// sem alterar a lista do catálogo. Na cena MGEN99, usar id=116 e anim=2
// para o clipe 28 (abrir o computador). A faixa dura 0,8 s no render do PC.
import {lerDisco,base} from '../src/modelos/disco.mjs'
import {abrir,animacao} from '../src/modelos/malha.mjs'
import {montar} from '../src/modelos/cena.mjs'
import {criar} from '../src/estudo/geometria.mjs'
import {mkdirSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'

// --visor gera as malhas de detalhe máximo para os retratos do catálogo.
// Os movimentos de campo, cuidados e combate continuam com o ATC de campo.
const args=process.argv.slice(2)
const visor=args.includes('--visor')
const dir=resolve(base,visor?(process.env.DW_DESTINO_VISOR || 'pc/recursos/visor'):'pc/recursos/atores')
mkdirSync(dir,{recursive:true})
// Parado, marcha e uma técnica de ataque. No caso dos dois guias a terceira
// faixa é um gesto de comando. A raiz permanece fixa para o controle de jogo.
const elenco=new Map([[0,5],[3,46],[4,46],[17,46],[34,46],[38,46],[46,47],[116,28],[117,31]])
const byte=x=>Math.round(Math.min(1,Math.max(0,x))*255)
const matriz=[0,4,8,12,1,5,9,13,2,6,10,14]
const disco=lerDisco()
const registros=disco.filter(r=>r.id!==116 && r.id!==118)
const nomes=[], filtro=args.filter(s=>s!=='--visor').map(Number)
assert(filtro.every(Number.isInteger))
assert.equal(registros.length,176)
// Analogman participa da cena final. Exportá-lo por ID separadamente
// mantém o elenco de parceiros e a ordem de lista.txt inalterados.
if(filtro.includes(116)){
  const analogman=disco.find(r=>r.id===116)
  assert.equal(analogman?.codigo,'ANLG')
  registros.push(analogman)
}
for(const registro of registros){
  const {id}=registro
  const nome=id===0?'Treinador':id===149?'MetalMamemon':registro.nome
  nomes.push(id+'|'+nome)
  if((visor && (id===0||id===116)) || (filtro.length && !filtro.includes(id)))continue
  const m=abrir(registro)
  // Os modelos de encontros e cenas ocasionalmente só trazem um gesto.
  // Usar a técnica da mesma espécie quando os esqueletos forem idênticos.
  const irmao=registros.find(r=>r.id<id && r.nome===registro.nome &&
    JSON.stringify(r.ossos)===JSON.stringify(registro.ossos))
  const faixa=(canal,alternativas)=>{
    for(const fonte of [m,...(irmao?[abrir(irmao)]:[])]){
      const acao=fonte.clipes.find(a=>a.id===canal)
      if(acao)return animacao(fonte,acao)
    }
    // Personagens fixos têm gestos próprios, sem golpe ou passada no disco.
    for(const canal of alternativas){
      const acao=m.clipes.find(a=>a.id===canal)
      if(acao)return animacao(m,acao)
    }
    throw Error('Sem faixa de animação para '+nome)
  }
  const clips=[faixa(0,[]),faixa(2,[0]),faixa(elenco.get(id)??46,[40,31,30,29,12,4,0])]
  // Os #0 de cena são aliases de #28. Reter toda a entrada original
  // preserva a pose de referência, o porte, o atlas e o quadro inicial.
  // Só o visor percorre o ciclo anexo. Não refazer a câmera a cada quadro.
  if(visor && (id===134 || id===138)){
    const original=clips[0]
    const obter=(r,canal)=>r.clipes.find(c=>c.id===canal)
    assert.equal(obter(m,0).inicio,obter(m,28).inicio)
    if(id===138){
      assert.equal(irmao?.id,14)
      const tmd=b=>b.subarray(b.readUInt32LE(0),b.readUInt32LE(4))
      assert(tmd(registro.mmd).equals(tmd(irmao.mmd)) && registro.tim.equals(irmao.tim))
    }
    // MAYO06, ESEA #30. EMON, mesmo TMD, TIM e esqueleto de MONZ #0.
    const fonte=id===134?m:abrir(irmao)
    const ciclo=animacao(fonte,obter(fonte,id===134?30:0))
    const n=original.quadros.length
    assert.deepEqual([n,ciclo.quadros.length],id===134?[31,21]:[25,17])
    assert(ciclo.quadros[0].every((x,k)=>Math.abs(x-ciclo.quadros.at(-1)[k])<1e-4))
    clips[0]={
      quadros:original.quadros.concat(ciclo.quadros),
      copias:original.copias.concat(ciclo.copias.map(([q,...resto])=>[q+n,...resto])),
    }
  }
  const {objetos,modo}=criar(id,m,visor||id===0?2:1)
  const rig=montar(m.ossos,objetos,null)
  rig.posar(clips[0].quadros[0])
  rig.grupo.updateMatrixWorld(true)
  const malhas=[]
  rig.grupo.traverse(no=>{
    if(!no.isMesh || !no.geometry.index.count)return
    const a=no.geometry.attributes
    const original=a.position.data.array.slice()
    malhas.push({no,original,cores:a.pigment?.array,movem:new Set()})
  })
  // Guardar mudanças locais apenas na pele flexível. Nas demais peças basta
  // uma transformação 3×4 por quadro. Isso mantém os movimentos originais.
  const poses=clips.map(({quadros,copias})=>quadros.map((q,i)=>{
    if(objetos.palpebras && (!i || copias.some(c=>c[0]===i)))
      objetos.expressao(copias.filter(c=>c[0]<=i).map(c=>c.slice(1)))
    rig.posar(q)
    rig.grupo.updateMatrixWorld(true)
    return malhas.map(({no,original,movem})=>{
      const dados=no.geometry.attributes.position.data.array
      let mudanca
      if(objetos.pivos||objetos.costurar||objetos.palpebras){
        for(let i=0;i<dados.length;i+=8){
          for(let j=0;j<6;j++)if(Math.abs(dados[i+j]-original[i+j])>1e-4){
            movem.add(i/8)
            mudanca??=dados.slice()
            break
          }
        }
      }
      return {mat:Float32Array.from(matriz,i=>no.matrixWorld.elements[i]),dados:mudanca||original}
    })
  }))
  const partes=[Buffer.from('ATC1')]
  const ints=(...v)=>partes.push(Buffer.from(Uint32Array.from(v).buffer))
  const tex=m.tex, largura=tex.w
  // A textura contém a expressão da cena. Os blocos iguais são reutilizados
  // por referência, inclusive quando o clipe de marcha usa o rosto em repouso.
  const atlas=[]
  const quadros=clips.map(({copias,quadros})=>{
    let ultimo=-1
    return quadros.map((_,i)=>{
      if(modo===1)return 0
      if(!i || copias.some(c=>c[0]===i)){
        tex.atualizar(copias.filter(c=>c[0]<=i).map(c=>c.slice(1)))
        const pixels=Buffer.from(tex.rgba.buffer)
        ultimo=atlas.findIndex(x=>x.equals(pixels))
        if(ultimo<0){ultimo=atlas.length;atlas.push(Buffer.from(pixels))}
      }
      return ultimo
    })
  })
  // Paleta de pigmentos em RGBA e índices por texel. Sem decodificador externo.
  const tintas=new Map()
  const mapas=atlas.map(buf=>{
    const indices=Buffer.alloc(buf.length/4)
    for(let j=0;j<indices.length;j++){
      const cor=buf.readUInt32LE(j*4)
      if(!tintas.has(cor))tintas.set(cor,tintas.size)
      indices[j]=tintas.get(cor)
    }
    return indices
  })
  assert(tintas.size<=256)
  ints(id,largura,tex.altura,tintas.size,mapas.length,malhas.length,...poses.map(c=>c.length))
  ints(...tintas.keys())
  partes.push(...mapas)
  for(const seq of quadros)partes.push(Buffer.from(seq))
  for(const [k,{no,original,cores,movem}] of malhas.entries()){
    const idx=no.geometry.index.array,n=original.length/8
    assert(n<65536 && idx.length%3===0 && idx.every(i=>i<n))
    const variaveis=Array.from(movem).sort((a,b)=>a-b)
    ints(n,idx.length,variaveis.length)
    const buf=Buffer.alloc(n*40)
    for(let i=0;i<n;i++){
      const a=i*8, b=i*40, c=i*4
      for(let j=0;j<6;j++){
        assert(Number.isFinite(original[a+j]))
        buf.writeFloatLE(original[a+j],b+j*4)
      }
      const solido=modo===1 || (modo===2 && cores[c+3]<0)
      buf.writeFloatLE(original[a+6]*largura-.5,b+24)
      buf.writeFloatLE(original[a+7]*tex.altura-.5,b+28)
      for(let j=0;j<3;j++)buf[b+32+j]=byte(solido?cores[c+j]:1)
      buf[b+35]=byte(Math.abs(cores?.[c+3]??.16))
      buf[b+36]=solido?255:modo===2?Math.round(cores[c]):0
    }
    partes.push(buf,Buffer.from(Uint16Array.from(idx).buffer),Buffer.from(Uint16Array.from(variaveis).buffer))
    for(const seq of poses)for(const quadro of seq){
      const {mat,dados}=quadro[k]
      partes.push(Buffer.from(mat.buffer))
      if(!variaveis.length)continue
      const flex=new Int16Array(variaveis.length*6)
      for(const [j,v] of variaveis.entries())for(let i=0;i<6;i++){
        const value=Math.round(dados[v*8+i]*(i<3?32:32767))
        assert(Number.isFinite(value)&&Math.abs(value)<32769)
        flex[6*j+i]=Math.max(-32767,Math.min(32767,value))
      }
      partes.push(Buffer.from(flex.buffer))
    }
  }
  const dados=Buffer.concat(partes)
  writeFileSync(resolve(dir,id+'.atc'),dados)
  console.log(id,nome,rig.triangulos,'triângulos',poses.map(c=>c.length).join('/'),'quadros',mapas.length,'expressões',dados.length,'bytes')
  rig.liberar()
}
if(!visor&&!filtro.length)writeFileSync(resolve(dir,'lista.txt'),nomes.join('\n')+'\n')
