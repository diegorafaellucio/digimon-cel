// As variantes alteram a silhueta e o equipamento. O corte, a posição de
// cada articulação e as trocas de expressão vêm do próprio disco.
import {atelie} from './flora.mjs'
import {repouso} from '../modelos/acabamento.mjs'
import {olhar} from '../modelos/olhos.mjs'
import {animacao} from '../modelos/malha.mjs'
import {Vector3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'

const {PI,abs,sin,cos,max,min,floor,exp}=Math
const rgb=c=>[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const sat=t=>min(1,max(0,t))
const mix=(a,b,t)=>a.map((v,i)=>v+(b[i]-v)*sat(t))
function pigmento(tons){
  const pal=tons.map(rgb)
  return t=>{
    const f=sat(t)*(pal.length-1),i=min(pal.length-2,floor(f))
    return mix(pal[i],pal[i+1],f-i)
  }
}
const marfim=[0x986d58,0xc5a281,0xefd9ad,0xfff1d4,0xfffff0]
const metal=[0x383140,0x575166,0xc3bac4,0x898297,0x474154]
const ouro=[0x793b28,0xdd8521,0xffdf83,0xe89e36,0xffda62]
const couro=[0x251a25,0x432734,0x714137,0x58312c,0x2a1b24]
const gelo=[0x323964,0x427eb9,0x9ce7ff,0xeeffff]
const rubi=[0x56142f,0xb52e3c,0xe04e49,0x951828]
const gengiva=[0x3b1729,0x812f40,0x8d3942,0x521c32]
const prata= pigmento([0x554f67,0x948b99,0xc2b7bd,0xf0e5dc,0xfffaf0])
const manter=()=>true
const Y=[0,1,0],Z=[0,0,1]
const arco=(p,pts,pal,s=1,op={})=>p.curva(pts,pal,{espelho:s,passos:5,lados:8,brilho:.13,...op})
function pelo(p,pts,pal,s=1,f=.65,eixo=[1,0,0]){
  arco(p,pts,(t,x,y)=>pal(f-.16*x*x+.22*t-.2*exp(-15*t*t)+.084*cos(x*8+t)),s,
    {eixo,brilho:.039,vinco:.13*s,passos:7,lados:11})
}
function dente(p,x,y,z,r,h,s,cor=marfim){
  arco(p,[[x,y-.22*h,z,r*.72],[x,y,z,r],[x+.45,y+.4*h,z+1,r*.86],[x,y+.72*h,z,r*.51],[x-.45,y+h,z-1,0]],cor,s,{brilho:.17})
}
function aro(p,x,y,z,r,w,s,pal=ouro){
  const pts=[]
  for(let j=0;j<=12;j++){
    const a=j*PI/6
    pts.push([x+r*cos(a),y+r*sin(a),z-.34*r*cos(a),w])
  }
  arco(p,pts,pal,s,{eixo:Z,passos:22,lados:6,brilho:.46})
}
export function ogros(id,m,nivel,objetos){
  const grande=[34,154,72,89].includes(id)
  if(!grande&&![80,125,97,103].includes(id))return
  const frio=id===72||id===103,marrom=id===89||id===97
  const tom=marrom?(grande?[0x593023,0x83462b,0xb3743c,0xe4a560]:[0x2e1821,0x57311f,0x815226,0xbb8445]):
    frio?(grande?[0x2b3e5d,0x4f6983,0x7f9cba,0xc4dcec]:[0x123b54,0x1e6c86,0x469cba,0x89d6dd]):
          [0x213d29,0x3f7b25,0x6caf31,0xa9d861]
  const pele=pigmento(tom)
  const bind=repouso(m),peca=atelie(m,nivel,objetos)
  // Ajustes antes da escultura. Não tocar em pigmentos negativos dos olhos.
  const pintar=(i,func)=>{
    const {dados:d,cores:c}=objetos[i],p=new Vector3(),n=new Vector3()
    const inv=bind[i].clone().invert()
    for(let k=0;k<d.length;k+=8){
      if(c[k/2+3]<0)continue
      p.fromArray(d,k).applyMatrix4(bind[i])
      n.fromArray(d,k+3).transformDirection(bind[i])
      const tinta=func(p,n,d[k+6]*m.tex.w,d[k+7]*m.tex.altura)
      if(tinta)c.set([...tinta,-.042],k/2)
      p.applyMatrix4(inv).toArray(d,k)
    }
  }
  const bruto=(t,x,y)=>pele(.48+.1*t-.15*abs(x)+.11*y)
  const dados={peca,pintar,frio,marrom,pele,bruto}
  if(grande)ogremon(dados)
  else goburimon(dados)
  if(!objetos.expressao){
    const olho=grande?[1,15,241,11.5,5.8,frio?0x4972ac:0x545abf,.37]:
       [2,83.5,(frio?4:marrom?13:7)*m.tex.h+91.6,5.9,4.4,frio?0x459ad5:0xa66627,.36]
    olhar(id,{...m,regiaoOlho:olho},bind,nivel,objetos,animacao(m,m.clipes[0]))
  }
}

function ogremon({peca,pintar,frio,marrom,pele,bruto}){
  const bronze=[0x331e29,0x744125,0xd88d41,0xffe594,0xb36128]
  const ferro=[0x1f213a,0x423d58,0x716784,0x8c8ba1,0x353451]
  const ossoEscuro=[0x341d24,0x6d3942,0x573341,0x352031]
  const marfimFrio=frio?[0x4b5584,0xa4c8ee,0xddf8ff,0xfeffff]:marfim
  const carne=(t,x,y)=>pele(.52+.16*x+.10*t-.12*cos(y*2.2))
  // Remover a camada de sombras desenhadas sobre a textura de baixa
  // resolução. A pintura das maçãs e da testa continua sob a pálpebra.
  pintar(1,(p,n,u,v)=>{
    const pag=floor(v/128)
    if(pag===5)return prata(.32+n.y*.14)
    if(pag===6&&p.y<307)return
    return pele(.53+.185*n.y+.082*n.z-.081*cos(p.y*.123))
  })
  pintar(2,(p,n,u,v)=>{
    const pag=floor(v/128)
    if(pag===6||pag===2&&p.y>199)return rgb(p.y>230?0x331127:0x551a2d)
    return pele(.45+.136*n.y+.061*n.z)
  })
  for(const i of [0,10,13])pintar(i,(p,n,u,v)=>{
    if(v>128)return
    return pele(.52+.137*n.y+.072*n.z-.088*cos(p.y*.115))
  })
  // Remover as presas de textura e os chifres triangulares. Fugamon
  // não usa chifre, Hyogamon traz um cristal frontal em lugar do par.
  const cabeca=peca(1,vs=>!vs.some(q=>
    abs(q.x)>92&&q.y>359||abs(q.x)>75&&q.z>120||q.y<282&&q.z>118||frio&&q.y>398&&q.z>120))
  for(const s of [-1,1]){
    const mechas=[
      [[12,370,66,12],[18,392,38,23],[26,402,0,21,15],[37,408,-45,0]],
      [[29,356,55,13],[46,376,23,22],[61,384,-20,16],[72,369,-74,0]],
      [[29,376,26,16],[43,397,-15,24],[59,388,-64,16],[81,358,-100,0]],
      [[36,366,7,19],[62,360,-19,26],[79,339,-55,14],[87,313,-80,0]],
      [[35,373,-25,13],[48,375,-64,23],[66,348,-91,18],[91,303,-116,0]],
      [[25,381,-41,16],[29,381,-81,26],[42,356,-113,19],[62,309,-133,0]],
      [[19,348,-48,18],[33,331,-87,27],[49,292,-102,19],[65,244,-120,0]],
      [[30,343,-26,19],[55,322,-54,24],[69,292,-77,14],[82,262,-94,0]],
      [[8,321,-61,19],[18,291,-93,26],[24,258,-109,17],[36,222,-131,0]]]
    for(const [j,pts] of mechas.entries())pelo(cabeca,pts,prata,s,.66-j*.021)
    // A concha é esculpida com borda e interior em duas cores.
    arco(cabeca,[[41,335,60,10],[58,336,67,15,11],[83,343,64,12,8],[116,357,62,0]],
      (t,x,y)=>mix(pele(.58+.2*x),pele(.12+.25*t),sat((s*y-.51)*6)*sat((t-.13)*7)),s,
      {eixo:Y,lados:17,passos:10,vinco:.21*s})
    aro(cabeca,78,330,69,7,1.75,s)
    if(!frio&&!marrom){
      const pts=s<0?[[43,348,72,12],[75,363,68,16],[103,376,65,14],[129,390,64,11],[148,414,60,6],[161,444,55,0]]:
        [[43,348,72,12],[68,359,68,16],[89,371,64,14],[109,390,61,9],[122,411,57,0]]
      const cor=pigmento([0x2c2436,0x64515e,0x866052,0xb07846,0x514153,0xb68556])
      arco(cabeca,pts,(t,x,y)=>cor(.37+.15*cos(t*24)+.16*x+.21*t),s,{eixo:Y,brilho:.24,lados:16,passos:24})
    }
    // A sobrancelha esculpida encosta no olho sem cobrir a íris. A
    // dobra superior da pálpebra acompanha a testa, não o fundo da órbita.
    arco(cabeca,[[2,335,140,2],[14,340,145,9,7],[30,350,141,12,9],[47,361,133,9,7],[61,369,117,.2]],
      carne,s,{eixo:Y,passos:11,lados:12})
    arco(cabeca,[[5,327,146,1],[16,330,145,2.6],[31,337,138,2.5],[48,344,126,1.9],[58,345,119,.2]],
      (t,x,y)=>pele(.17+.06*x),s,{eixo:Y,passos:11})
    arco(cabeca,[[37,312,127,4],[52,315,116,10,7],[62,321,103,9,7],[71,330,80,0]],carne,s,
      {eixo:Y,passos:10,lados:11})
    // Narinas, lábio e presas laterais.
    arco(cabeca,[[4,306,151,.5],[8,309,151,2.6],[12,310,150,3.25],[17,309,148,2.35],[20,308,145,.3]],ossoEscuro,s,{eixo:Y})
    arco(cabeca,[[0,292,148,4],[14,293,144,6],[32,295,136,7],[47,297,119,6]],gengiva,s,{eixo:Y,passos:10})
    for(const d of [[5.6,291,148,5.4,-14],[16,292,144,6,-15],[28,294,137,7.4,-23],[40,297,126,6.8,-16]])
      dente(cabeca,...d,s,marfimFrio)
    arco(cabeca,[[39,301,124,7],[48,300,130,12],[62,299,140,10],[78,303,144,5],[90,312,141,0]],
      marfimFrio,s,{eixo:Y,passos:11,lados:14,brilho:.21})
  }
  pelo(cabeca,[[0,357,83,9],[0,388,63,23],[0,404,28,24],[0,417,-12,13],[0,423,-56,0]],prata)
  pelo(cabeca,[[0,391,0,14],[0,405,-38,24],[0,396,-79,19],[0,366,-122,0]],prata)
  pelo(cabeca,[[0,360,-68,14],[0,338,-101,24],[0,301,-120,17],[0,253,-141,0]],prata)
  if(frio){
    arco(cabeca,[[0,350,108,13],[0,378,120,14],[0,402,135,10],[0,444,156,0]],
      gelo,1,{lados:6,passos:8,brilho:.68})
  }
  cabeca.fim()
  const queixo=peca(2,manter)
  // O desenho original só tinha dentes pintados na mandíbula inferior.
  // O queixo arredondado e a gengiva seguem a junta da mandíbula aberta.
  arco(queixo,[[0,178,121,18,11],[0,182,130,32,15],[0,191,135,36,17],[0,198,138,33,16],[0,201,137,25,12]],
    (t,x,y)=>pele(.42+.17*t-.06*x*x),1,{lados:24,passos:13})
  arco(queixo,[[-33,200,132,3],[-27,198,149,5],[0,198,152,6],[27,198,149,5],[33,200,132,3]],gengiva,1,{eixo:Y,lados:9,passos:18})
  for(const s of [-1,1]){
    for(const d of [[5.8,198,155,6,12],[17,199,154,6,12],[27,200,151,6.7,17],[32,202,139,5,14]])
      dente(queixo,...d,s,marfimFrio)
    arco(queixo,[[26,188,127,7],[34,202,122,6.6],[32,224,106,6],[26,247,97,4],[43,282,94,6],[50,298,92,5]],
      (t,x,y)=>pele(.47+.13*x+.08*cos(t*8)),s,{passos:15,lados:11})
  }
  arco(queixo,[[0,238,96,8,6],[0,225,121,17,8],[0,220,141,19,9],[0,217,151,15,7],[0,216,161,6,3],[0,216,162,1,1]],
    [0x471324,0x7c2136,0xbf3a4e,0xc44c61],1,{brilho:.22})
  queixo.fim()
  for(const s of [-1,1]){
    const ombro=peca(s>0?3:6,manter)

    if(!marrom){
      if(!frio){
        arco(ombro,[[110,266,34,23,27],[112,277,35,31,34],[109,297,33,36,37],[105,313,26,32,30],[96,327,24,16,19]],
          ferro,s,{passos:15,lados:18,brilho:.24})
        for(const [y,r] of [[278,33],[309,34]]){
          const x=y===278?112:105,z=y===278?35:29
          arco(ombro,[[x,y-5,z,r-3],[x,y,z,r,r+4],[x,y+4,z,r-2]],metal,s,{lados:18,brilho:.41})
        }
      }
      if(frio){
        for(let j=0;j<3;j++)arco(ombro,[[100,289,30,10],[113,305,42+7*j,15],[123+j*8,329-j*7,51+9*j,13],[132+j*16,357-j*15,54+13*j,0]],gelo,s,{lados:5,brilho:.65})
      }else{
        for(const [x,y,z,dx,dy,dz] of [[136,303,31,30,22,-19],[126,306,59,27,29,25],[112,282,64,24,1,25]]){
          const q=(t,r)=>[x+t*dx,y+t*dy,z+t*dz,r]
          arco(ombro,[q(-.33,6),q(0,13),q(.26,11),q(.67,6),q(1,0)],metal,s,{eixo:Y,brilho:.42})
        }
      }
    }
    ombro.fim()
    const braco=s>0?4:7
    if(!frio&&!(marrom&&s>0)){
      pintar(braco,(p,n)=>{
        const t=.48*sat((221-p.y)/16)
        p.x+=((128-(p.y-149)*.10)*s-p.x)*t
        p.z+=((8-(p.y-149)*.19)-p.z)*t
      })
      const munheca=peca(braco,manter)
      const base=s<0?metal:couro
      arco(munheca,[[126,135,11,27,26],[128,147,8,38,37],[127,164,5,41,40],[124,188,2,35,37],[122,207,-2,26,27],[122,212,-3,19]],base,s,{lados:16,passos:10,brilho:.19})
      for(const [y,r] of [[149,39],[165,42],[181,39],[196,33]]){
        const x=128-(y-149)*.1,z=8-(y-149)*.19
        arco(munheca,[[x+.6,y-5,z+.5,r-3],[x,y,z,r+1],[x-.6,y+5,z-.5,r-3]],base,s,{lados:16,passos:3,brilho:.16})
      }
      // Rebordos sobrepostos e rebites de metal no couro.
      const orla=s>0?bronze:metal
      for(const [y,r] of [[140,34],[200,31]]){
        const x=128-.1*(y-149),z=8-(y-149)*.19
        arco(munheca,[[x+.27,y-4,z+.6,r-3],[x,y-2,z,r],[x,y+1,z,r+.86],[x-.3,y+4,z-.6,r-2]],orla,s,
          {lados:20,passos:5,brilho:.39})
      }
      for(const [y,z] of [[150,49],[166,48],[182,41],[195,34]]){
        const x=128-.1*(y-149)
        arco(munheca,[[x,y,z-6,5],[x,y,z,5],[x,y,z+1,3.65],[x,y,z+2,1.6]],orla,s,
          {passos:4,lados:7,brilho:.42})
      }
      if(s<0)for(let j=0;j<3;j++){
        const y=151+j*15,z=10-3*j
        arco(munheca,[[159,y,z,5],[166,y,z,9],[172,y,z,6],[182,y+3,z,0]],metal,s,
          {eixo:Y,lados:7,passos:6,brilho:.46})
      }
      munheca.fim()
    }
    const mao=peca(s>0?5:8)
    if(s<0){
      const osso=pigmento(marfim)
      // A clava e a palma são uma mesma peça. Interromper o cabo no
      // interior da mão conserva o ponto de contato durante o ataque.
      arco(mao,[[-118,77,-44,14],[-117,81,-31,20],[-116,84,-16,14],[-115,107,57,14],[-117,132,125,14],[-118,151,181,15]],
        frio?gelo:(t,x,y)=>osso(.51+.15*y+.04*cos(8*x+t)),1,{lados:16,passos:16,brilho:frio?.51:.11})
      if(frio){
        arco(mao,[[-117,120,83,11],[-118,140,127,22],[-119,146,164,34],[-121,159,208,31],[-98,176,258,0]],gelo,1,{lados:6,brilho:.68})
        arco(mao,[[-123,144,127,9],[-137,163,191,21],[-155,182,224,0]],gelo,1,{lados:6,brilho:.7})
      }else{
        for(const a of [-1,1])
          arco(mao,[[-118,152,164,12],[-118,153+9*a,181,22],[-118,155+20*a,202,26,28],[-118,155+25*a,220,23],[-118,154+24*a,232,9],[-118,154+24*a,234,1]],
            (t,x,y)=>osso(.46+.15*t+.13*y+.04*cos(3*x)),1,{lados:18,passos:10})
      }
    }
    // Punho completo. O eixo do terceiro componente acompanha o cabo do
    // osso. A palma, o polegar e quatro dedos se dobram ao redor dele.
    const q=(x,y,z,r,b=r)=>[115+x,98+y+.335*z,31+z-.335*y,r,b]
    const palma=(t,x,y)=>pele(.48+.12*t-.11*x+.075*y)
    const dedos=(t,x,y)=>pele(.46+.125*sin(t*6)-.067*x*x+.073*cos(t*11))
    arco(mao,[q(10,40,-7,21,27),q(10,28,-2,28,36),q(11,12,1,31,41),q(11,-5,2,26,37),q(9,-17,2,21,29)],
      palma,s,{lados:20,passos:13})
    for(let j=0;j<4;j++){
      const z=26-j*17,dy=2*abs(1-j),r=11.2-.65*abs(j-1)
      arco(mao,[q(26,14,z,9),q(29,-1+dy,z,r),q(22,-17+dy,z,r+.8),q(8,-23+dy,z,r),
        q(-12,-22+dy,z,r-.65),q(-23,-11+dy,z,r-.25),q(-23,2+dy,z,r-1.2),q(-18,7+dy,z,5)],
        dedos,s,{eixo:Z,passos:16,lados:11,brilho:.066})
      arco(mao,[q(-28,-13+dy,z,3,1),q(-31,-8+dy,z,5.5,2),q(-31,1+dy,z,5,2.4),q(-28,7+dy,z,1.6,1)],
        marfimFrio,s,{eixo:Z,passos:6,lados:9,brilho:.15})
      arco(mao,[q(31,7,z,5),q(34,1,z,5.5),q(31,-7,z,4),q(29,-8,z,.2)],(t,x,y)=>pele(.54+.16*t),s,{eixo:Z})
    }
    arco(mao,[q(6,29,7,14),q(-9,25,20,19),q(-23,17,24,17),q(-32,6,22,14),
      q(-34,-1,10,12),q(-28,-6,2,5)],carne,s,{eixo:Z,lados:14,passos:15})
    arco(mao,[q(-42,5,18,3),q(-46,0,14,6.8,2),q(-45,-3,6,6.3,2),q(-38,-5,2,3,1.7)],
      marfimFrio,s,{eixo:Y,passos:8,lados:10,brilho:.18})
    if(s<0&&!frio){
      // Faixas cruzadas em volta da haste segurada pela mão da clava.
      for(let j=0;j<4;j++){
        const z=88+11*j
        const centro=(dz,r)=>[-115-.022*(z-57),107+.35*(z+dz-57),z+dz,r]
        arco(mao,[centro(-7,14),centro(-4,16),centro(4,16.3),centro(7,14)],j===3?bronze:couro,1,
          {passos:4,lados:12,brilho:.125})
      }
    }
    mao.fim()
    // Faixas caneladas, cada par ligado à própria canela.
    if(!marrom&&!frio){
      const perna=peca(s>0?11:14,manter)
      for(let j=0;j<4;j++){
        const y=50+j*11,z=-10+j*3,r=20+j*2
        arco(perna,[[44,y-6,z,r-3,r],[44,y,z,r,r+6],[44,y+6,z+1,r-2,r+3]],s>0?couro:metal,s,{lados:14,passos:4})
      }
      perna.fim()
    }
    const i=s>0?12:15
    pintar(i,(p,n)=>{
      const d=max(0,p.z+.59*abs(p.x)-74)
      p.z-=.45*d;p.x-=s*.21*d
      return pele(.48+.2*n.y+.08*n.z)
    })
    const pe=peca(i,manter)
    for(let j=0;j<5;j++){
      const x=53+12*j,z=60-6*j
      const q=(t,h,r,a=r)=>[x+t*(5+2.5*j),h,z+t*(26-j*1.5),r,a]
      arco(pe,[q(-.8,12,8),q(-.31,13,11,16),q(.21,12,10,14),q(.46,9,7)],bruto,s,{piso:true})
      arco(pe,[q(0,10,6),q(.28,9,8,10),q(.63,6,6,7),q(1,1,0)],frio?gelo:marfim,s,{piso:true,brilho:.21})
    }
    pe.fim()
  }
  if(!marrom)pintar(9,(p,n)=>mix(rgb(0x201c32),rgb(0x483950),.39+.18*n.z+.24*cos(.084*p.y+.29*p.x)))
  const cintura=peca(9,manter)
  arco(cintura,[[0,180,-12,42,43],[0,184,-12,48,46],[0,194,-12,44,41],[0,200,-12,39,38]],couro,1,{lados:20,passos:6})
  for(const s of [-1,1]){
    arco(cintura,[[14,179,34,2],[15,188,34,2.5],[14,197,33,2]],metal,s)
    for(const j of [0,1,2]){
      const x=22+9*j,z=31-6*j
      arco(cintura,[[x,188,z-5,4],[x,188,z,4],[x,188,z+2,2]],bronze,s,{brilho:.35})
    }
    const h=188+s*9
    arco(cintura,[[-15,h,34,2],[0,h,36,2.6],[15,h,34,2]],metal,1,{eixo:Y})
  }
  cintura.fim()
}
function goburimon({peca,pintar,frio,marrom,pele,bruto}){
  const crista=pigmento(marrom?[0x173923,0x3c852e,0x7dda48,0xe1fc8d]:
      [0x582022,0xb53318,0xed6425,0xffb648])
  const pano=pigmento(frio?[0x645344,0x997e5d,0xc6ab79,0xf0dfac]:
    [0x1c1725,0x372c3d,0x565068,0x81788b])
  const p=peca(2,vs=>!vs.some(q=>abs(q.x)>46||q.y>(frio?271:251)))
  // A antiga crista era uma única lâmina, invisível de frente.
  if(!frio){
    for(let j=0;j<7;j++){
      const z=101-10*j,y=237-abs(2.8-j)*2,h=31+15*sin(j*.53)
      const k=j%2?2:-2
      pelo(p,[[0,y-11,z,4,7],[k,y+4,z-3,7,10],[k*1.4,y+h*.59,z-9,5,9],[0,y+h,z-8+1.5*j,0]],
        crista,1,.56)
    }
    for(const s of [-1,1])for(let j=0;j<4;j++){
      const z=92-13*j
      pelo(p,[[4,223,z,4,4],[7,238,z-5,5,8],[9,251,z-9,4,6],[12,263-j*2,z-8,0]],crista,s,.49)
    }
  }else{
    arco(p,[[0,247,81,10],[0,253,82,13],[0,257,83,11]],rubi)
    arco(p,[[0,256,82,11],[0,261,84,10],[0,280,94,0]],metal,1,{brilho:.57})
    // Barra felpuda do gorro e pequenas mechas para esconder a aresta.
    for(let j=0;j<18;j++){
      const a=2*PI*j/18,x=29*sin(a),z=78+39*cos(a)
      arco(p,[[x,237-.13*(z-78),z,3],[x,232-.13*(z-78),z,8],[x,225-.13*(z-78),z,7],[x,222-.13*(z-78),z,1]],
        (t,x,y)=>prata(.67+.17*x+.19*t),1,{passos:4,lados:6,brilho:.035})
    }
  }
  for(const s of [-1,1]){
    arco(p,[[18,205,71,8,6],[28,212,72,13,7],[41,221,73,8,5],[54,233,74,0]],
      (t,x,y)=>mix(pele(.64+.2*x),pele(.15+.23*t),sat((s*y-.53)*7)*sat(7*(t-.21))),
      s,{eixo:Y,lados:17,passos:9,vinco:.18*s})
    aro(p,37,207,76,4.4,1,s,frio?metal:ouro)
    arco(p,[[0,208,113,1],[10,214,111,3.7],[20,219,106,4.5],[27,220,98,3],[32,222,94,0]],bruto,s,{eixo:Y})
    arco(p,[[2,161,117,0],[5,161,117,1.7],[8,163,116,2],[11,165,115,0]],couro,s,{eixo:Y})
    // Dentes irregulares com vão entre os incisivos, como na textura.
    const esmalte=frio?[0x4a618a,0x9cbddb,0xecfaff,0xf8fbff]:marfim
    for(const [x,h,z,r] of [[7,141,114,3],[14,142,114,3.1],[21,146,110,3.2],[26,152,104,3.5],[31,161,96,3.6]]){
      arco(p,[[x,h+3,z-1,r*.5],[x,h,z,r],[x,h-3,z,r],[x,h-5,z-.4,r*.76]],esmalte,s,{passos:4,lados:6})
    }
  }
  p.fim()
  const queixo=peca(3,vs=>!vs.some(v=>abs(v.x)>39&&v.y>173))
  for(const s of [-1,1]){
    arco(queixo,[[31,144,87,4],[37,148,89,5.7],[40,158,93,4],[41,171,95,1.8],[40,181,96,0]],frio?gelo:marfim,s)
    for(const [x,h,z] of [[5,131,111],[12,131,111],[18,132,111],[24,138,104],[29,143,98]]){
      arco(queixo,[[x,h-2,z,1],[x,h,z,3.3],[x,h+4,z+.5,3.15],[x,h+5,z,2.9]],frio?gelo:marfim,s,{passos:4,lados:6})
    }
  }
  queixo.fim()
  // O bastão atravessa a mão direita do disco. As duas mãos pertencem a
  // juntas diferentes, só a mão que segura o cabo leva a clava consigo.
  const clava=peca(9,vs=>vs.every(v=>v.x< -30&&v.x> -96))
  const madeira=frio?metal:marfim
  const eixo={eixo:Y,passos:12,lados:12}
  arco(clava,[[-127,271,29,10],[-94,271,28,9],[-53,272,27,10],[0,273,27,9],[53,273,26,10],[79,274,25,14]],
    madeira,1,eixo)
  if(frio){
    arco(clava,[[55,273,26,13],[60,274,26,24],[70,274,26,26],[92,274,26,26],[100,274,26,23],[103,274,26,17]],metal,1,{...eixo,brilho:.54})
    for(const x of [64,94])arco(clava,[[x-3,274,26,24],[x,274,26,28],[x+3,274,26,25]],gelo,1,{...eixo,passos:4})
    arco(clava,[[-106,271,29,10],[-109,271,29,13],[-121,271,29,12],[-125,271,29,10]],metal,1,eixo)
  }else{
    // Cabeça dupla e duas pontas de queratina. A silhueta e a direção
    // das pontas seguem os vértices terminais da arma MMD.
    const osso=pigmento(marfim)
    for(const s of [-1,1]){
      arco(clava,[[55,273,26,9],[68,273+s*7,25,16],[83,273+s*10,26,18],[95,273+s*11,26,12],[101,273+s*11,26,3]],
        (t,x,y)=>osso(.57+.16*x+.08*t),1,eixo)
      arco(clava,[[80,273+9*s,26,8],[79,273+17*s,26,11],[75,273+30*s,28,6],[71,273+43*s,31,0]],metal,1,{brilho:.47})
    }
    arco(clava,[[-95,271,27,9],[-108,271,27,10],[-122,271,28,18],[-129,271,28,17],[-133,271,28,6]],
      (t,x,y)=>osso(.59+.14*x),1,eixo)
    for(const x of [-99,-92])arco(clava,[[x-2,271,27,9],[x,271,27,11],[x+2,271,27,9]],couro,1,{eixo:Y})
  }
  for(const s of [-1,1]){
    const mao=s<0?clava:peca(6,manter)
    arco(mao,[[60,246,24,8],[60,254,27,15],[58,262,28,21,19],[58,276,29,22,18],[58,285,28,13,9]],bruto,s,{lados:14,passos:7})
    for(let j=0;j<4;j++){
      const x=40+j*11,y=279+(s<0?-5:4)
      arco(mao,[[x,y-14,19,4],[x,y,15,7.5],[x,y+11,25,8.3],[x,y+12,39,7.8],[x,y+2,47,7],[x,y-7,42,5]],
        bruto,s,{passos:8})
    }
    arco(mao,[[63,260,25,8],[52,259,37,11],[40,266,45,9],[36,277,47,5]],bruto,s)
    if(s>0)mao.fim()
  }
  clava.fim()
  const peito=peca(0,manter)
  arco(peito,[[0,95,1,38,37],[0,99,1,44,40],[0,106,1,45,40],[0,110,1,43,40],[0,114,1,37,36]],
    frio?marfim:couro,1,{lados:20,passos:7})
  for(const s of [-1,1]){
    // Acabamento da frente da faixa de couro e da fivela de caveira.
    arco(peito,[[19,137,27,2],[26,150,30,3],[28,164,34,3],[34,179,25,3],[35,187,14,2]],
      frio?marfim:metal,s)
    const x=s*11
    arco(peito,[[x,97,35,1.7],[x,103,38,1.75],[x,109,38,2]],ouro)
  }
  arco(peito,[[-27,104,29,2],[-13,104,36,4],[0,104,37,4],[13,104,36,4],[27,104,29,2]],couro,1,{eixo:Y})
  arco(peito,[[0,107,35,6,7],[0,107,40,11,9],[0,107,44,9,7],[0,107,46,7,5]],marfim)
  for(const s of [-1,1])arco(peito,[[4,108,43,2.6,3],[4,108,46,2.4,2.5],[4,108,47,1.6]],couro,s)
  for(const x of [-4,0,4])arco(peito,[[x,104,44,2.3],[x,101,45,2.2],[x,98,45,1.6]],marfim)
  peito.fim()
  for(const s of [-1,1]){
    const i=s>0?13:16,ar=s>0?5:8
    pintar(ar,(p,n)=>{
      const t=.26*sat((p.y-211)/12)
      p.x+=((71-(p.y-230)*.25)*s-p.x)*t
      p.z+=((18+(p.y-230)*.22)-p.z)*t
    })
    const punho=peca(ar,manter)
    arco(punho,[[76,211,14,8],[72,226,17,12],[69,239,20,12],[66,253,23,10],[64,260,24,9]],
      frio?marfim:marrom?metal:couro,s,{lados:12,passos:8})
    for(const h of [230,237,243]){
      const x=71-(h-230)*.25,z=18+(h-230)*.22
      arco(punho,[[x,h-3,z,11],[x,h,z,13.5],[x,h+3,z,11]],frio?marfim:marrom?metal:couro,s,{lados:12,passos:4})
    }
    punho.fim()
    if(frio){
      const bota=peca(i,manter)
      const dz=s>0?0:-42
      for(let j=0;j<3;j++){
        const x=61+j*7,z=42+j*7+dz
        arco(bota,[[x-11,4,z+15,1],[x-9,13,z+11,2],[x,19,z,2],[x+13,9,z-9,2],[x+13,1,z-13,1]],pano,s)
      }
      bota.fim()
    }else{
      pintar(i,(p,n)=>{
        const k=max(0,.79*abs(p.x)+.66*(p.z+(s>0?0:43))-85)
        p.z-=k*.4;p.x-=s*k*.41
        return pele(.55+.13*n.y)
      })
      const pe=peca(i,manter)
      for(let j=0;j<4;j++){
        const x=61+8.8*j,z=62-j*8.6+(s>0?0:-43)
        const q=(t,h,r,b=r)=>[x+t*(15+j*1.8),h,z+t*(17-j*1.8),r,b]
        arco(pe,[q(-1,8,5),q(-.24,8,8,10),q(.26,7,8,9),q(.54,6,6)],bruto,s,{piso:true})
        arco(pe,[q(.1,6,4),q(.4,6,6),q(.72,4,4),q(1,0,0)],marfim,s,{piso:true})
      }
      pe.fim()
    }
  }
}
