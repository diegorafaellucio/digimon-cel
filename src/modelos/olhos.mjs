// Região de cada olho no atlas TIM (peça, u, v, semieixos no espaço
// do modelo, cor da íris, inclinação das pálpebras, proporção da pupila).
import {forma} from './materiais.mjs'
import {Vector3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const olhos={
 7:[0,220.9,396.4,10.4,9.1,0xd9282f,.22],
 21:[2,209.84,117.84,10.8,12,0x447bde,.4],
 56:[0,4.34,11.4,8.6,11,0xffdc39,0,'luz'],
 59:[2,25,243.83,12,8.8,0xb7491a,.36],
 61:[0,21.8,231.84,13.5,9,0x1594ec,.28],
 70:[1,29.8,19.74,17.5,6.5,0xbe262f,-.1,'fenda'],
 81:[1,40.56,24.86,21,11,0x443245,.03,'vidro'],
 91:[3,15.5,394.44,20,22.5,0xeea53a,.16],
 106:[2,209.84,117.84,10.8,12,0xf17735,.4],
 109:[0,105.64,573.05,22,21,0x493c66,.04],
 119:[2,59.36,659.68,26,24,0x9e3727,.06],
 120:[1,15.18,268.03,25,25,0xd04429,.06],
 127:[0,210.97,115.42,10.4,10.2,0xb841f3,.06,'luz'],
 9:[1,207.4,92,14,10,0xa117f4,.22],
 26:[2,18.2,15.5,17,9,0x23efb7,.27],
 28:[2,10,221,13,14,0xffa627,.01],
 37:[0,181,61.3,15,17,0x352342,.0],
 39:[1,14.3,268.5,12,14,0xd74832,.38],
 40:[1,14,271,9,9,0xeb4525,.02],
 41:[0,12.2,16.3,14,9,0xff323a,.36],
 48:[1,15,6.5,12,7,0x2e82d6,.28],
 55:[0,22.65,17.2,14,13,0x301a2f,.04],
 58:[0,19.8,923.4,11.4,9,0xd42836,.25],
 63:[1,15,6.5,12,7,0x2e82d6,.28],
 69:[3,214.4,64.2,13,15,0xeb5421,.18],
 73:[1,14.3,268.5,12,14,0xd74832,.38],
 84:[1,140,405.8,17,17,0x352342,.0],
 86:[1,25,17.6,21,18,0x3b3329,.11],
 95:[2,10,13.6,15,18,0xc84215,.22],
 98:[1,140,405.8,17,17,0x2d3a51,.0],
 100:[1,15,578,11,6,0x2ecbff,.18],
 101:[3,214.4,64.2,13,15,0xe33822,.18],
 104:[1,207.4,92,14,10,0xe3342e,.22],
 107:[0,181,61.3,15,17,0x352342,.0],

 4:[1,23,19,24,19,0xf43246,.3],
 5:[2,20.6,143.3,13,16,0xe13220,.34],
 6:[1,15,578,11,6,0xff2530,.18],
 8:[2,224.4,148.7,20,20,0x12a2df,.32],
 10:[0,23.3,1236,21,20,0x116ec5,.12],
 12:[2,22,9.6,13,16,0xffad19,.31],
 13:[0,16,24,12,11,0x443d51,0],
 17:[1,20.6,44.3,14,13,0xd34740,.28],
 18:[1,139,14,24,19,0x297be1,.21],
 22:[2,16,13.4,14.5,18,0xbc3a24,.52],
 23:[1,41,23.6,17,10,0x252335,-.1],
 27:[0,14.8,16.7,16,15,0xdf1e2b,.13],
 31:[1,31,25.5,19,17,0x4379bd,.12],
 34:[1,15,241,12,6,0x353dcc,.4],
 35:[3,16,394,21,25,0x3652d7,.08],
 45:[1,14.7,144,15.6,15.2,0x317bd6,.14],
 46:[1,25,17.6,21,18,0x30244b,.11],
 47:[2,39.6,15,19,22,0x21b780,.14],
 49:[2,28.7,14,22,19,0xf76a24,.26],
 50:[2,10,13.6,15,18,0xc84215,.22],
 57:[1,21,12.7,15,16,0xf99819,.30],
 68:[1,16,11.8,19,13,0xffb91e,.08],
 82:[1,20.6,44.3,14,13,0xb9246e,.28],
 83:[1,23,19,24,19,0xef3652,.3],
 88:[2,39.6,15,19,22,0x26e8c6,.14],
 93:[1,21,12.7,15,16,0xffb41d,.3],
 94:[1,16,11.8,19,13,0xffb91e,.08],
 96:[1,31,25.5,19,17,0xe97823,.12],
 105:[2,16,13.4,14.5,18,0x4684af,.52],
 113:[1,16,11.8,19,13,0xedac24,.08],
 124:[2,224.4,148.7,20,20,0x12a2df,.32]
}
// O primeiro retângulo do TIM varia entre repouso, ataque e fechamento.
// Estas famílias têm pálpebras esculpidas e conservam a íris no ataque.
const expressivos=new Set([17,82,34,72,89])
const {abs,min,max,cos,sin,PI,sqrt}=Math
const rgb=c=>[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const saturar=x=>min(1,max(0,x))
const mesclar=(a,b,t)=>a.map((c,i)=>c+(b[i]-c)*saturar(t))
// A parte superior da íris fica na sombra da pálpebra. O anel inferior
// clareia em direção ao centro sem apagar o contorno da pupila.
function iris(c){
  const base=rgb(c),escuro=mesclar(base,[.055,.03,.12],.57)
  const claro=mesclar(base,[1,.97,.79],.45)
  return (x,y)=>{
    const cor=mesclar(base,escuro,.34+y)
    return mesclar(cor,claro,-.35-1.38*y-.32*x*x)
  }
}
export function olhar(id,m,bind,nivel,objetos,clipe){
  const f=forma(id)
  const partes=f===11||f===87?
    [[15,12.3,395.4,14.5,14.7,0xee3344,0],[11,51,403.1,14.5,14.7,0xee3344,0]]:
    f===110?[[2,7.26,524.33,10,11,0xd64031,.05],[2,39.38,519.88,12,14,0xd64031,.16]]:
    f===121?[[0,7.35,27.35,20,22,0x52402f,.04,null,[-68,351,140]],[0,9.62,27.64,20,23,0x52402f,.04,null,[48,391,132]]]:
    [m.regiaoOlho??olhos[f]]
  if(!partes[0])return
  const expressoes=[]
  for(const def of partes){
    const estado=camada(def,m,bind,nivel,objetos,clipe,partes.length===1?2:1,f)
    if(estado)expressoes.push(estado)
  }
  if(expressoes.length){
    objetos.expressao=evento=>expressoes.forEach(e=>e(evento))
    objetos.olhos=expressoes.length===partes.length?2:1
  }
}
function camada(def,m,bind,nivel,objetos,clipe,quantidade,especie){
  const vivo=expressivos.has(especie),ogro=[34,72,89].includes(especie),capuz=[17,82].includes(especie)
  const [obj,x,y,rx,ry,cor,tilt,tipo]=def,alvo=objetos[obj]
  if(!alvo)return
  const {dados:b,indices:ind}=alvo
  const bases=[]
  const vec=(k,d)=>new Vector3().fromArray(b,8*k+d)
  for(let i=0;i<ind.length;i+=3){
    const a=ind[i],b1=ind[i+1],c=ind[i+2]
    const dir=(k,d)=>b[k*8+d+6]*(d?m.tex.altura:m.tex.w)
    const s=dir(a,0),t=dir(a,1),p=dir(b1,0)-s,q=dir(b1,1)-t,r=dir(c,0)-s,v=dir(c,1)-t
    const div=p*v-q*r
    if(abs(div)<1e-7)continue
    const l=((x-s)*v-r*(y-t))/div,h=(p*(y-t)-q*(x-s))/div
    if(l<-.0001||h<-.0001||l+h>1.0001)continue
    const read=d=>vec(a,d).multiplyScalar(1-h-l).addScaledVector(vec(b1,d),l).addScaledVector(vec(c,d),h)
    const center=read(0),out=read(3).normalize()
    if(def[8]&&center.clone().applyMatrix4(bind[obj]).distanceTo(new Vector3(...def[8]))>rx)continue
    if(!bases.some(e=>e.center.distanceTo(center)<.35*rx))bases.push({center,out})
  }
  const inv=bind[obj].clone().invert(),vertical=new Vector3(0,1,0).transformDirection(inv)
  // Nestes atlas as metades da face têm UVs independentes. Espelhar no
  // plano sagital da pose evita centralizar ambos os olhos na mesma metade.
  if(quantidade===2&&bases.length===1&&[olhos[56],olhos[120]].includes(def)){
    const center=bases[0].center.clone().applyMatrix4(bind[obj])
    const out=bases[0].out.clone().transformDirection(bind[obj])
    center.x*=-1
    out.x*=-1
    bases.push({center:center.applyMatrix4(inv),out:out.transformDirection(inv)})
  }
  if(bases.length!==quantidade)return
  const dados=Array.from(b),cores=Array.from(alvo.cores),indices=Array.from(ind)
  const original=b.length,ataques=[]
  for(const {center,out} of bases){
    const s=Math.sign(center.clone().applyMatrix4(bind[obj]).x)
    const across=vertical.clone().cross(out).normalize(),up=out.clone().cross(across)
    function elipse(x0,y0,w,h,z,prof,c,brilho=.16){
      const nu=vivo?(w<.32?10:21)+4*nivel:16+8*nivel,nv=vivo?(w<.32?1:3)+nivel:5+3*nivel
      const tinta=typeof c==='function'?c:rgb(c)
      for(let j=0;j<=nv;j++)for(let i=0;i<=nu;i++){
        const a=i/nu*PI*2,t=j/nv*PI*.5
        const u=x0+w*cos(a)*sin(t),v=y0+h*sin(a)*sin(t)
        const px=rx*u*(vivo&&ogro?1.39:1),py=ry*(vivo&&ogro?1.77:1)*((tipo==='vidro'&&v<0?.45*v:v)+s*u*tilt)
        const pos=center.clone().addScaledVector(across,px).addScaledVector(up,py)
                           .addScaledVector(out,rx*((vivo?.63:.86)*(z+prof*cos(t))-(vivo?(capuz?.126:.175):.18)*(u*u+v*v)+(vivo?(ogro?.221:capuz?.196:.086):0)))
        if(vivo){
          // A pálpebra externa fecha primeiro e a pupila segue o centro.
          const altura=ry*((ogro?.26:.49)*v-(ogro?.18:.12)+s*u*(.50+.36*tilt))
          const ataque=pos.clone().addScaledVector(up,altura-py)
                             .addScaledVector(out,-ry*.035*abs(u))
          ataques.push(...ataque.toArray())
        }
        const n=out.clone().multiplyScalar(cos(t)+.4).addScaledVector(across,.5*u).addScaledVector(up,.5*v).normalize()
        dados.push(...pos.toArray(),...n.toArray(),0,0)
        cores.push(...(typeof tinta==='function'?tinta(u,v):tinta),-brilho)
        if(i&&j){
          const k=dados.length/8-1
          indices.push(k-nu-2,k-1,k,k-nu-2,k,k-nu-1)
        }
      }
    }
    if(vivo){
      const gabu=capuz
      const irisCor=especie===17?0xeb4821:ogro?(especie===72?0x38c9f4:0x397bf0):cor
      const pupila=ogro?.31:.396
      const r=ogro?.57:.73
      const x=ogro?-.135*s:-.067*s
      if(gabu){
        for(let k=0;k<2;k++){
          const cy=.29+.32*k
          for(let j=0;j<=9;j++){
            const t=j/9,a=s*(.85+.65*t-.11*k),h=cy+.22*t*t,w=.127*(1-t*t)
            for(const lado of [-1,1]){
              const d=h+w*lado+tilt*s*a
              const p=center.clone().addScaledVector(across,rx*a).addScaledVector(up,ry*d)
                .addScaledVector(out,rx*(.21-.09*a*a))
              const l=dados.length/8
              dados.push(...p.toArray(),...out.toArray(),0,0)
              cores.push(...rgb(0x22122f),-.012)
              ataques.push(...p.addScaledVector(up,ry*(-.5*h-.12+.34*t)).toArray())
              if(lado===1&&j){
                if(s>0)indices.push(l-3,l-1,l-2,l-2,l-1,l)
                else indices.push(l-3,l-2,l-1,l-2,l,l-1)
              }
            }
          }
        }
      }
      elipse(0,0,1.19,1.18,.11,.137,0x211330,.016)
      elipse(0,-.06,1.025,.977,.156,.134,(u,v)=>mesclar([1,.968,.903],[.47,.44,.69],v*1.41-.39),.032)
      elipse(x,-.033,r+.071,.925,.21,.152,0x21172f,.032)
      elipse(x,-.033,r,.84,.258,.167,(u,v)=>{
        const c=iris(irisCor)(u,v)
        const halo=saturar((.28-v)*1.7)*saturar((.65-u*u-v*v)*3)
        return mesclar(c,gabu?(especie===82?[1,.49,.73]:[1,.645,.125]):[.29,.88,1],halo*.63)
      },.092)
      elipse(x,gabu?.017:.079,pupila,.55,.31,.178,0x110d24,.021)
      elipse(-.25,.277,.191,.188,.547,.062,0xfffffd,.05)
      elipse(.255,-.298,.096,.086,.517,.048,0xffedd9,.068)
      elipse(.13,.374,.084,.065,.54,.041,0xede9ff,.04)
      continue
    }
    if(tipo==='luz'){
      elipse(0,0,1.15,1.15,.08,.12,cor,.14)
      elipse(0,0,.87,.87,.12,.125,cor===0xffdc39?0xfff071:0xc676ff,.19)
      elipse(-.07,.03,.61,.65,.16,.13,0xfffbe3,.12)
      continue
    }
    if(tipo==='vidro'||tipo==='fenda'){
      elipse(0,0,1.19,1.23,.1,.15,0x28182b)
      elipse(0,0,.99,1,.14,.19,iris(cor))
      if(tipo==='fenda')elipse(0,0,.24,.89,.23,.16,0x1f1827)
      elipse(-.22,.42,.21,.19,.34,.04,0xfffefe)
      elipse(.32,.26,.09,.12,.32,.03,0xe4d5f6)
      continue
    }
    elipse(0,0,1.14,1.14,.08,.15,0x24142a,.06)
    elipse(0,-.025,.957,.94,.12,.154,(x,y)=>mesclar([1,.973,.925],[.67,.58,.75],2*y-1.02),.08)
    elipse(-s*.07,.016,.762,.88,.16,.164,0x272035)
    elipse(-s*.07,.008,.69,.83,.22,.15,iris(cor),.23)
    elipse(-s*.095,.10,.426,.57,.28,.15,0x160e25,.12)
    elipse(-.27,.345,.19,.196,.44,.05,0xfffefa)
    elipse(.22,-.3,.078,.086,.433,.028,0xffedd4)
  }
  if(dados.length/8>65535)return
  alvo.dados=new Float32Array(dados)
  alvo.cores=new Float32Array(cores)
  alvo.indices=new Uint16Array(indices)
  const evento=e=>e.filter(([src,tam,dst])=>x>=(dst>>8)*4 && x<(dst>>8)*4+(tam>>8)*4 && y%m.tex.h>=(dst&255) && y%m.tex.h<(dst&255)+(tam&255)).at(-1)?.[0]
  const aberto=evento(clipe.copias.filter(c=>c[0]===0).map(c=>c.slice(1)))
  const fim=alvo.dados.length,inicio=alvo.dados.slice(original)
  if(vivo){
    // Guardar as duas poses no gerador. O ATC só leva os vértices móveis.
    objetos.palpebras=true
    const forte=inicio.slice()
    for(let i=0,j=0;i<forte.length;i+=8,j+=3)forte.set(ataques.slice(j,j+3),i)
    return eventos=>{
      const src=evento(eventos)
      alvo.dados.set(src==null||aberto===src?inicio:forte,original)
    }
  }
  return eventos=>{
    const src=evento(eventos)
    if(src==null||src===aberto)alvo.dados.set(inicio,original)
    else for(let i=original;i<fim;i+=8)alvo.dados.fill(0,i,i+3)
  }
}
