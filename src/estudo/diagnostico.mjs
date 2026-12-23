// Auditoria da geometria realmente montada pelo visor no detalhe 3/3.
// Contagens de vértices são do buffer. Porcentagens usam área de superfície,
// não a quantidade de amostras em costuras e nos detalhes menores.
import {lerDisco, base} from '../modelos/disco.mjs'
import {abrir, animacao} from '../modelos/malha.mjs'
import {criar} from './geometria.mjs'
import {montar} from '../modelos/cena.mjs'
import {nomes} from '../modelos/materiais.mjs'
import {resolve} from 'node:path'
import {mkdirSync, writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const nivel = 2
const arred = x => Math.round(x*10000)/10000
const pct = (x,total) => total > 0 ? arred(100*x/total) : 0
const tipos = [...nomes, 'Ouro de Agumon', 'Neve de SnowAgumon']
function geometria(m, objetos, modo) {
  let vertices=0, pecas=0, triangulos=0, degenerados=0, indicesInvalidos=0
  let uvFora=0, normaisInvalidas=0, naoFinitos=0, materiaisMistos=0, materiaisInvalidos=0
  let area=0, pontual=0, normalRuim=0, plana=0, invertida=0, solida=0, fina=0, textura=0, distorcida=0
  const materiais = new Set()
  const foco=[]
  for(const [obj] of m.ossos) {
    if(obj < 0) continue
    const {dados:p,indices,cores}=objetos[obj]
    const n=p.length/8
    if(!n) continue
    pecas++
    vertices+=n
    triangulos+=indices.length/3
    const tiposPorVertice=new Int16Array(n), irregular=new Uint8Array(n)
    for(let i=0;i<n;i++) {
      const b=i*8,k=i*4
      const u=p[b+6],v=p[b+7]
      const pigmento=modo===1 || cores[k+3]<0
      // A linha branca no fim do atlas é a amostra dos triângulos sem TIM.
      const branco=v*m.tex.altura>=m.tex.altura-1
      const tipo=pigmento ? -1 : branco ? -2 : Math.floor(cores[k])
      tiposPorVertice[i]=tipo
      if(pigmento) materiais.add(modo===1?'Pintura por vértice':'Pintura sólida')
      else if(branco) materiais.add('Cor sem textura')
      else if(tipos[tipo]) materiais.add(tipos[tipo])
      else materiaisInvalidos++
      if(!pigmento && !(u>=0 && u<=1 && v>=0 && v<=1)) uvFora++
      const norma=Math.sqrt(p[b+3]**2+p[b+4]**2+p[b+5]**2)
      if(!Number.isFinite(norma)||Math.abs(norma-1)>0.05) {normaisInvalidas++; irregular[i]=1}
      if(!Number.isFinite(p[b]+p[b+1]+p[b+2]+norma+u+v+cores[k]+cores[k+1]+cores[k+2]+cores[k+3])) naoFinitos++
    }
    const antes=[area,plana,invertida]
    for(let i=0;i<indices.length;i+=3) {
      const a=indices[i]*8,b=indices[i+1]*8,c=indices[i+2]*8
      if(!(a<p.length && b<p.length && c<p.length)) {indicesInvalidos++;continue}
      const tipo=tiposPorVertice[a/8]
      if(tiposPorVertice[b/8]!==tipo||tiposPorVertice[c/8]!==tipo) materiaisMistos++
      const x=p[b]-p[a], y=p[b+1]-p[a+1],z=p[b+2]-p[a+2]
      const X=p[c]-p[a], Y=p[c+1]-p[a+1],Z=p[c+2]-p[a+2]
      const nx=y*Z-z*Y,ny=z*X-x*Z,nz=x*Y-y*X
      const s=Math.sqrt(nx*nx+ny*ny+nz*nz)
      const aa=x*x+y*y+z*z, bb=X*X+Y*Y+Z*Z, cc=(X-x)**2+(Y-y)**2+(Z-z)**2
      if(!Number.isFinite(s)||s<=1e-9*Math.max(1,aa,bb,cc)){degenerados++;continue}
      // Utiliza o dobro da área no numerador e no denominador.
      area+=s
      if(irregular[a/8]||irregular[b/8]||irregular[c/8])normalRuim+=s
      if(2*Math.sqrt(3)*s/(aa+bb+cc)<0.08) fina+=s
      const dot=nx*(p[a+3]+p[b+3]+p[c+3])+ny*(p[a+4]+p[b+4]+p[c+4])+nz*(p[a+5]+p[b+5]+p[c+5])
      if(dot < -0.75*s) invertida+=s
      if(tipo<0) {solida+=s;continue}
      textura+=s
      const u=(p[b+6]-p[a+6])*m.tex.w,v=(p[b+7]-p[a+7])*m.tex.altura
      const U=(p[c+6]-p[a+6])*m.tex.w,V=(p[c+7]-p[a+7])*m.tex.altura
      const det=Math.abs(u*V-v*U)
      if(det<1e-6) {
        plana+=s
        if(Math.max(Math.abs(u),Math.abs(v),Math.abs(U),Math.abs(V))<1e-5) pontual+=s
        continue
      }
      // Traço / determinante de JtJ normalizado = razão + inverso.
      // O valor absoluto preserva ilhas espelhadas intencionais.
      const tr=bb*(u*u+v*v)+aa*(U*U+V*V)-2*(x*X+y*Y+z*Z)*(u*U+v*V)
      if(tr>12.0833333333*s*det) distorcida+=s
    }
    if(invertida>antes[2]||plana>antes[1]) foco.push({
      objeto:obj, peso:area-antes[0], plana:plana-antes[1], invertida:invertida-antes[2]
    })
  }
  const detalhes=foco.sort((a,b)=>b.plana+b.invertida-a.plana-a.invertida).slice(0,4).map(f=>({
    objeto:f.objeto,areaPct:pct(f.peso,area),uvPlanaPct:pct(f.plana,f.peso),invertidaPct:pct(f.invertida,f.peso)
  }))
  return {vertices,pecas,triangulos,originais:m.objetos.reduce((s,f)=>s+f.length,0),poligonosOriginais:m.poligonos,degenerados,indicesInvalidos,
    uvFora,normaisInvalidas,naoFinitos,materiaisMistos,materiaisInvalidos,
    materiais:[...materiais],areaUvPlanaPct:pct(plana,area),areaUvPontoPct:pct(pontual,area),
    areaUvLinhaPct:pct(plana-pontual,area),areaNormalInvalidaPct:pct(normalRuim,area),areaInvertidaPct:pct(invertida,area),
    areaSolidaPct:pct(solida,area),areaFinaPct:pct(fina,area),areaDistorcidaPct:pct(distorcida,area),
    areaTexturizadaPct:pct(textura,area),detalhes}
}

// A pose passa pelo mesmo caminho do visor, inclusive vínculos e pele flexível.
// Caixas calculadas dos vértices já transformados, sem contar coincidência ou
// contato entre peças como erro. Ossos sem geometria ligam-se ao ancestral
// visível mais próximo. Ausência de contato serve somente para inspeção.
function esqueleto(m,objetos) {
  const rig=montar(m.ossos,objetos,null)
  const blocos=[],ordem=new Map()
  for(const [obj,pai] of m.ossos){
    const raiz=pai<0?rig.grupo:blocos[pai].grupo
    const k=ordem.get(pai)||0
    const grupo=raiz.children.filter(o=>o.isGroup)[k]
    ordem.set(pai,k+1)
    const pos=grupo.children.find(o=>o.isMesh)?.geometry.attributes.position
    blocos.push({grupo,buf:pos?.data.array,lim:new Float64Array(6),pai,obj})
  }
  function atualizar(pose) {
    rig.posar(pose)
    rig.grupo.updateMatrixWorld(true)
    for(const {grupo,buf,lim} of blocos) {
      if(!buf?.length) continue
      const e=grupo.matrixWorld.elements
      let l=Infinity,d=Infinity,f=Infinity,r=-Infinity,u=-Infinity,t=-Infinity
      for(let i=0;i<buf.length;i+=8){
        const a=buf[i],b=buf[i+1],c=buf[i+2]
        const x=a*e[0]+b*e[4]+c*e[8]+e[12], y=a*e[1]+b*e[5]+c*e[9]+e[13], z=a*e[2]+b*e[6]+c*e[10]+e[14]
        if(x<l)l=x
        if(x>r)r=x
        if(y<d)d=y
        if(y>u)u=y
        if(z<f)f=z
        if(z>t)t=z
      }
      lim[0]=l;lim[1]=d;lim[2]=f;lim[3]=r;lim[4]=u;lim[5]=t
    }
  }
  return {blocos,atualizar,liberar:rig.liberar}
}
function distancia(a,b){
  let q=0
  for(let i=0;i<3;i++) q+=Math.max(a[i]-b[i+3],b[i]-a[i+3],0)**2
  return Math.sqrt(q)
}
function movimento(m,objetos){
  const fonte=esqueleto(m,m.objetos), novo=esqueleto(m,objetos), pares=[]
  const ativo=i=>fonte.blocos[i].buf?.length && novo.blocos[i].buf?.length
  for(let i=0;i<m.ossos.length;i++){
    if(!ativo(i))continue
    let pai=m.ossos[i][1]
    while(pai>=0&&!ativo(pai)) pai=m.ossos[pai][1]
    if(pai>=0)pares.push([pai,i])
  }
  let abertura=0,ossoCritico=-1,clipeCritico=-1,quadroCritico=-1,paiCritico=-1,poses=0,altura=0,posesComAbertura=0
  for(const clipe of m.clipes){
    const {quadros}=animacao(m,clipe)
    const fim=quadros.length-1
    for(const idx of new Set([0,Math.round(fim/2),fim])){
      if(fim<0)continue
      const q=quadros[idx]
      fonte.atualizar(q)
      novo.atualizar(q)
      if(!poses){
        const pecas=fonte.blocos.filter(b=>b.buf?.length)
        altura=Math.max(...pecas.map(b=>b.lim[4]))-Math.min(...pecas.map(b=>b.lim[1]))
        assert(altura>0)
      }
      poses++
      let alerta=false
      for(const [pai,i] of pares){
        const anterior=distancia(fonte.blocos[i].lim,fonte.blocos[pai].lim)
        const atual=distancia(novo.blocos[i].lim,novo.blocos[pai].lim)
        const delta=atual-anterior
        if(delta>altura*.02) alerta=true
        if(delta>abertura+1e-5){
          abertura=delta
          ossoCritico=i
          paiCritico=pai
          clipeCritico=clipe.id
          quadroCritico=idx
        }
      }
      if(alerta)posesComAbertura++
    }
  }
  fonte.liberar()
  novo.liberar()
  return {clipes:m.clipes.length,poses,articulacoes:pares.length,posesComAbertura,
    aberturaPct:pct(abertura,altura),ossoCritico,paiCritico,clipeCritico,quadroCritico}
}

const relatorio=[]
for(const registro of lerDisco()){
  const {id,nome,codigo}=registro
  const m=abrir(registro)
  const {objetos,modo}=criar(id,m,nivel)
  if(!modo)continue
  const medidas=geometria(m,objetos,modo)
  const juntas=movimento(m,objetos)
  relatorio.push({id,nome,codigo,modo,nivel,ossos:m.ossos.length,...medidas,...juntas})
  if(relatorio.length%25===0)console.log(relatorio.length,'registros')
}
assert.equal(relatorio.length,175)
const dir=resolve(base,'local/modelos')
mkdirSync(dir,{recursive:true})
const dados=JSON.stringify(relatorio,(_,v)=>{
  if(typeof v==='number')assert(Number.isFinite(v))
  return v
},2)
writeFileSync(resolve(dir,'diagnostico4.json'),dados+'\n')
for(const key of ['triangulos','clipes','poses','uvFora','normaisInvalidas','naoFinitos','materiaisInvalidos','materiaisMistos','indicesInvalidos','degenerados','areaUvPlanaPct','areaUvLinhaPct','areaNormalInvalidaPct','areaInvertidaPct','areaDistorcidaPct','aberturaPct']){
  const casos=relatorio.filter(o=>o[key]>0).sort((a,b)=>b[key]-a[key])
  console.log(key,casos.length,arred(casos.reduce((s,o)=>s+o[key],0)),casos.slice(0,6).map(o=>[o.id,o[key]]))
}

