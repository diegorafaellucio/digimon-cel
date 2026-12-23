// ELEC/EELE, LEOM/ELEO e PANJ. Esculturas em coordenadas de repouso
// do MMD do disco, com cada uma das nove caudas em sua própria junta.
// Referências de silhueta, paleta e detalhes
// https://digimon-story.mtwildwood.net/digimon/elecmon/
// https://digimon-story.mtwildwood.net/digimon/leomon/
// https://digimon-story.mtwildwood.net/digimon/iceleomon/
import {atelie} from './flora.mjs'
import {repouso} from '../modelos/acabamento.mjs'
import {Vector3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'

const {min,max,sin,cos,PI,abs,floor,exp}=Math
const sat=t=>min(1,max(0,t))
const smooth=t=>sat(t)**2*(3-2*sat(t))
const rgb=c=>[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const mix=(a,b,f)=>a.map((v,k)=>v+sat(f)*(b[k]-v))
function paleta(tons){
  const p=tons.map(rgb)
  return t=>{
    const q=sat(t)*(p.length-1),a=min(p.length-2,floor(q))
    return mix(p[a],p[a+1],q-a)
  }
}
const manter=()=>true
const marfim=[0x976b6b,0xe2bbb0,0xfff2e9,0xfff9ee]
const boca=[0x6f2a38,0x42172a,0x481728,0x852738]
const carvao=[0x1d1423,0x282132,0x393244,0x211c2a]
const prata=[0x534e63,0x827b8a,0xf6f3ea,0xb3b0c1,0x60566b]
const ouro=[0x734123,0xbb7829,0xffed9b,0xfcbc50,0x9b5727]

// Não se altera o índice das camadas dos olhos. O visor retém os eventos
// de cópia da TIM para o piscar, a dor e os comandos do jogador.
export function felinos(id,m,nivel,objetos){
  if(![18,140,48,166,63].includes(id))return
  const montar=atelie(m,nivel,objetos),bind=repouso(m)
  function ajustar(i,f){
    const {dados:d,cores:c}=objetos[i],p=new Vector3(),n=new Vector3()
    const inv=bind[i].clone().invert()
    for(let k=0;k<d.length;k+=8){
      if(c[k/2+3]<0)continue
      p.fromArray(d,k).applyMatrix4(bind[i])
      n.fromArray(d,k+3).transformDirection(bind[i])
      const tinta=f(p,n,d[k+6]*m.tex.w,d[k+7]*m.tex.altura)
      if(tinta)c.set([...tinta,-.041],k/2)
      p.applyMatrix4(inv).toArray(d,k)
    }
  }
  if(id===18||id===140)elecmon(montar)
  else leomon(montar,ajustar,id===63)
}

function elecmon(montar){
  const pele=paleta([0x9e2638,0xd63f36,0xff664e,0xff9072])
  const lavanda=paleta([0x444288,0x7573c7,0x9cacf6,0xcdd8ff])
  const interior=paleta([0x762a50,0xb44067,0xe86c8b,0xff9fa2])
  // Nove folhas caudais achatadas, com sulco longitudinal. A listra em
  // relâmpago muda de largura em cada cauda. Alternar a curvatura evita
  // que formem uma chapa única nas vistas de lado.
  const leque=[
    [60,90,152,92,-99,16],
    [53,108,151,149,-113,19],
    [44,127,129,206,-121,22],
    [25,139,76,250,-127,25],
    [0,144,0,279,-136,27]]
  for(let i=13;i<=21;i++){
    const p=montar(i),j=4-abs(17-i),espelho=i<=17?1:-1
    const [x,y,X,Y,Z,r]=leque[j]
    function ponto(t,w,h){
      const arco=sin(PI*t)
      return [x+(X-x)*t+(4-j)*2*arco,y+(Y-y)*t+3*arco,
        -34+(Z+34)*t+(8-3*(j%2))*arco,w*r,h*r]
    }
    p.curva([ponto(-.1,.32,.24),ponto(.08,.57,.4),ponto(.29,.86,.5),
      ponto(.53,1,.59),ponto(.71,.81,.42),ponto(.87,.44,.25),ponto(1,0,0)],
      (t,u,v)=>{
        const faixa=.45+.102*cos(2.72*PI*u+.4*j)-.115*abs(u)
        const marca=max(smooth((faixa-t)*44),smooth((t-.79+.092*u+.035*cos(9*u))*40))
        const luz=.52+.14*v*espelho-.1*abs(u)+.17*t+.042*cos(11*u+.48*t)
        return mix(pele(luz),lavanda(luz),marca)
      },{espelho,eixo:[Y-y,x-X,0],vinco:.32,lados:31,passos:29})
    p.fim()
  }
  const corpo=montar(0,manter)
  corpo.fim()
  for(const s of [-1,1]){
    const lado=montar(s>0?3:4)
    lado.curva([[43,135,78,13,8],[47,158,81,20,14],[54,190,90,24,17],
      [65,220,98,23,14],[76,243,108,15,10],[82,259,121,8,5],[89,274,134,0]],
      (t,u,v)=>{
        v*=s
        const dentro=smooth((.79-abs(u))*17)*smooth((t-.13)*21)*smooth((.78-t-.15*abs(u))*28)*smooth((-v-.24)*7)
        const ponta=smooth((t-.66+.1*abs(u)+.031*cos(u*9))*28)
        const luz=.67-.23*abs(u)-.1*v
        const cor=mix(pele(luz),lavanda(luz+.09),ponta)
        return mix(cor,interior(.76-.48*abs(u)+.18*cos(8*t)),dentro)
      },{espelho:s,vinco:.21,passos:25,lados:27,ajuste(q,t,u,v){
        if(v*s<0)q.z+=7*v*s*smooth(t*8)*smooth((.76-t)*8)
      }})
    lado.fim()
    for(const frente of [true,false]){
      const i=(s>0?6:8)+(frente?0:4)
      const perna=montar(i-1,manter)
      perna.fim()
      const p=montar(i,vs=>!vs.some(q=>frente?q.z>105:abs(q.x)>130||q.z>40))
      const dedos=frente?[[74,98,1,32],[94,94,10,30],[111,81,21,26]]:
        [[90,26,18,26],[109,8,25,25],[121,-11,31,15]]
      for(const [x,z,dx,dz] of dedos){
        const ponto=(t,h,r,b=r)=>[x+t*dx,h,z+t*dz,r,b]
        p.curva([ponto(-.73,13,8),ponto(-.32,12,16,17),ponto(0,12,14,16),ponto(.28,11,10,13),ponto(.38,10,3)],
          (t,x,y)=>pele(.33+.31*t+.125*y),{espelho:s,piso:true,passos:4,lados:8})
        p.curva([ponto(-.13,13,7),ponto(.04,12,11,13),ponto(.32,11,10,12),ponto(.67,7,6,7),ponto(1,1,0)],
          marfim,{espelho:s,piso:true,brilho:.16,passos:6,lados:9})
      }
      p.fim()
    }
  }
  const rosto=montar(1,manter)
  // As presas ficam presas à arcada superior. A mandíbula do disco é
  // livre para se abrir nos clipes de alimentação e ataque.
  for(const s of [-1,1]){
    rosto.curva([[0,51,172,1.5],[19,52,167,2],[36,54,159,2.1],[52,60,146,2],[66,62,127,1.6],[78,68,105,0]],boca,
      {eixo:[0,1,0],espelho:s,passos:13,lados:6})
    for(const [x,y,z,r,h] of [[10,52,171,4,7],[23,54,165,4,8],[36,56,158,5.4,11],[49,60,148,4,7]]){
      rosto.curva([[x,y+6,z-3,r*.5],[x,y,z,r],[x,y-h*.51,z,r*.62],[x+.5,y-h,z-1,0]],marfim,{espelho:s,brilho:.12,lados:6,passos:4})
    }
    rosto.curva([[7,78,172,0],[10,78,173,1.7],[12,77,172.8,1.65],[14,75,172.7,0]],boca,
      {eixo:[0,1,0],espelho:s,lados:6,passos:4})
    for(let j=0;j<2;j++){
      rosto.curva([[62,91-12*j,94,8,5],[75,93-11*j,77,9,6],[86,95-10*j,61,0]],
        (t,x,y)=>mix(pele(.58+.18*x),lavanda(.72),smooth((t-.57+.12*x)*9)),
        {espelho:s,eixo:[0,1,0],passos:4,lados:7})
    }
  }
  rosto.fim()
}

// Leomon e Panjyamon compartilham o mesmo corte. A distribuição dos tons
// acompanha a TIM da variante em vez de tingir de azul a juba dourada.
function leomon(montar,ajustar,gelo){
  const juba=paleta(gelo?[0x3d3458,0x645e87,0x948eac,0xc0bfd6,0xf4f2ff,0xfffcff]:
    [0x67361c,0xaa5419,0xde9524,0xf9bc37,0xffdc71,0xffef99])
  const pelo=paleta(gelo?[0x776c90,0xaeabc4,0xe9e5f5,0xfffdff]:
    [0x93511f,0xbe7e37,0xedae55,0xffdf90])
  const pele=paleta(gelo?[0x51465d,0x676481,0xa2a4c4,0xd6ddf1]:[0x774322,0xa46d3a,0xd9a762,0xffdc88])
  const gema=gelo?[0x171738,0x242754,0x44449e,0x6265c8,0xcabcf8]:
    [0x43132d,0x821131,0xc72331,0xee4652,0xffb299]
  const metal=gelo?ouro:prata
  const couro=[0x171526,0x302837,0x473b46,0x342b34,0x1f1926]
  function mecha(p,s,pts,luz=.65,eixo=[1,0,0],passos=6){
    p.curva(pts,(t,u,v)=>{
      // Duas faixas de brilho na crista de cada mecha, sombra fria na raiz.
      const crista=exp(-29*(u+.25-.14*t)**2)
      const risco=exp(-115*(u-.29-.13*t)**2)
      const sombra=.26*(1-smooth(2.72*t))+.17*u*u+.072*risco
      return juba(luz+.19*crista+.094*t-sombra+.039*cos(8*u+2*t))
    },{espelho:s,eixo,lados:10,passos,vinco:.15*s,brilho:.042})
  }
  const rosto=montar(1,vs=>!vs.some(p=>p.y>429||p.z< -124||p.y<250||p.y>400&&abs(p.x)>71))
  // A linha de implantação permanece na testa, as pontas se afastam da
  // nuca em três níveis, formando uma silhueta de chamas ao caminhar.
  for(const s of [-1,1]){
    const camadas=[
      [ .76,[6,391,40,10],[14,407,28,20,16],[19,428,1,16,10],[28,448,-18,0]],
      [ .71,[18,387,36,12],[32,403,15,17,13],[46,419,-17,13,9],[61,431,-38,0]],
      [ .63,[32,389,21,11],[47,399,5,18,14],[64,406,-25,13,12],[78,400,-59,0]],
      [ .72,[21,401,-8,11],[34,414,-26,21,16],[44,418,-53,14,12],[52,413,-89,0]],
      [ .58,[13,401,-24,11],[21,411,-54,21,16],[25,403,-83,16,12],[29,389,-115,0]],
      [ .64,[35,382,-30,11],[55,389,-48,19,19],[73,384,-74,13,11],[82,364,-100,0]],
      [ .68,[38,378,-9,13],[60,381,-24,21,19],[82,372,-49,13,14],[95,350,-59,0]],
      [ .74,[33,366,14,14],[57,365,6,24,18],[79,359,-10,17,12],[96,345,-31,0]],
      [ .67,[27,350,25,12],[49,345,26,24,19],[74,342,14,18,13],[96,334,-6,0]],
      [ .76,[26,348,39,10],[41,336,42,15,15],[58,330,43,14,10],[77,330,39,0]],
      [ .62,[27,337,29,16],[49,323,27,23,21],[72,317,20,15,15],[92,316,14,0]],
      [ .71,[30,325,44,11],[42,315,42,16,16],[57,303,44,12,10],[78,297,36,0]],
      [ .61,[37,321,7,11],[57,311,1,21,21],[78,304,-7,14,14],[94,296,-25,0]],
      [ .53,[53,347,-13,14],[74,337,-30,22,20],[83,321,-59,16,13],[91,292,-82,0]],
      [ .54,[53,374,-36,13],[68,358,-64,19,16],[78,341,-88,13,13],[82,317,-116,0]],
      [ .6,[44,372,-57,10],[55,355,-87,19,16],[61,333,-111,13,12],[68,302,-127,0]],
      [ .6,[25,385,-58,11],[32,370,-87,19,19],[34,346,-112,13,10],[33,312,-135,0]],
      [ .54,[18,392,-62,12],[19,383,-90,17,16],[20,368,-112,12,9],[18,347,-140,0]],
      [ .56,[43,332,-30,18],[64,311,-42,23,19],[77,289,-58,17,13],[81,256,-77,0]],
      [ .48,[48,319,-52,16],[58,291,-66,21,15],[65,268,-84,12,10],[73,238,-106,0]],
      [ .55,[34,337,-70,12],[46,311,-94,22,16],[52,274,-111,14,13],[61,245,-125,0]],
      [ .49,[18,330,-84,11],[25,302,-108,21,17],[31,270,-122,12,11],[37,233,-136,0]],
      [ .58,[25,363,-77,10],[39,340,-107,21,17],[44,318,-120,14,10],[49,290,-136,0]]]
    for(const [j,[tone,...pts]] of camadas.entries()){
      const eixo=j>=6&&j<=14?[0,1,0]:[1,0,0]
      mecha(rosto,s,pts,tone,eixo)
    }
    // Orelhas com concha sombreada e uma dobra de pele na borda.
    rosto.curva([[31,367,29,8],[40,378,35,14,9],[49,392,30,14,10],[56,399,19,8,6],[61,399,8,0]],
      (t,x,y)=>mix(pele(.68+.08*x),pele(.13+.12*t),smooth((-s*y-.36)*6)*smooth(t*8)*smooth((.9-t)*8)),
      {espelho:s,vinco:s*.33,passos:9,lados:14})
    // Sobrancelhas inclinadas e bigodes curtos. Os olhos ficam livres.
    rosto.curva([[5,359,74,1],[14,364,70,4.8],[26,371,60,5],[37,375,48,3],[42,379,41,0]],
      (t,x,y)=>pele(.39+.19*x+.10*t),{espelho:s,eixo:[0,1,0],passos:8,lados:9})
    rosto.curva([[2,312,90,.9],[13,313,87,1.25],[24,314,80,1.25],[31,320,67,0]],carvao,{espelho:s,eixo:[0,1,0],lados:5,passos:5})
  }
  mecha(rosto,1,[[0,382,51,9],[0,397,60,16,10],[0,416,40,12,8],[0,432,12,0]],.76)
  for(const s of [-1,1])mecha(rosto,s,[[6,383,54,6],[13,395,53,9],[23,405,38,7],[31,416,28,0]],.73)
  mecha(rosto,1,[[0,391,52,10],[0,411,39,14,12],[0,429,19,11,7],[0,451,7,0]],.8)
  mecha(rosto,1,[[0,398,6,12],[0,420,-19,19,15],[0,431,-45,12,10],[0,437,-70,0]],.75)
  mecha(rosto,1,[[0,396,-54,11],[0,387,-88,19,16],[0,369,-113,16,13],[0,349,-141,0]],.62)
  mecha(rosto,1,[[0,364,-93,12],[0,335,-119,22,16],[0,309,-130,15,13],[0,272,-148,0]],.58)
  mecha(rosto,1,[[0,308,-98,14],[0,282,-113,22,18],[0,253,-118,15,11],[0,221,-128,0]],.54)
  rosto.curva([[0,337,83,8,4],[0,337,93,13,8],[0,337,99,12,7],[0,335,102,6,3]],
    (t,x,y)=>mix(rgb(0x211926),rgb(0x5c4852),sat(.21+.42*y+.12*t)),{brilho:.29,passos:6,lados:17})
  rosto.fim()
  const barba=montar(2,vs=>!vs.some(p=>p.y<289))
  for(const s of [-1,1]){
    mecha(barba,s,[[15,315,63,7],[19,304,69,12],[30,293,72,8],[42,286,67,0]],.61)
    mecha(barba,s,[[23,315,41,13],[38,305,43,15],[46,295,46,9],[61,286,42,0]],.53)
    mecha(barba,s,[[6,314,69,6],[11,304,77,11],[16,295,80,8],[22,286,81,0]],.7)
  }
  mecha(barba,1,[[0,312,74,7],[0,299,79,11],[0,286,86,0]],.66)
  barba.fim()
  const colar=montar(0,manter)
  // Duas fileiras de cinco presas esculpidas em volta de um medalhão.
  for(const s of [-1,1]){
    colar.curva([[0,268,70,6],[24,274,65,6],[44,285,47,6],[53,296,18,6],[48,303,-8,6],[24,304,-21,5]],
      couro,{espelho:s,eixo:[0,1,0],lados:8,passos:15})
    for(let j=0;j<5;j++){
      const x=13+j*10.6,y=270+4.4*j+0.51*j*j,z=71-3*j-1.72*j*j
      const f=1-.055*j
      colar.curva([[x,y+6,z-2,2],[x,y,z+2,6*f],[x+1.4,y-6*f,z+6,7.2*f],
        [x+3+j,y-15*f,z+9,5.8*f],[x+5+2*j,y-24*f,z+8,3.1*f],[x+5+3*j,y-31*f,z+4,0]],
        gema,{espelho:s,lados:7,passos:7,brilho:.29})
      colar.curva([[x,y+4,z,3],[x,y+1,z+1,5.6],[x,y-2,z+3,5.9]],metal,{espelho:s,lados:7,passos:3,brilho:.55})
    }
  }
  colar.curva([[0,283,17,11],[0,282,44,9],[0,276,58,6],[0,267,68,6]],
    couro,{lados:9,passos:5})
  colar.curva([[0,267,58,8,10],[0,267,69,14,17],[0,267,75,14,16],[0,267,78,11,14]],metal,{brilho:.55,lados:14,passos:6})
  colar.curva([[0,267,75,10,14],[0,267,80,10.5,13.3],[0,267,85,7,9],[0,267,87,3,4]],
    (t,x,y)=>mix(rgb(0x063754),rgb(0x39fbe7),.37+.46*t-.44*y),{lados:6,passos:4,brilho:.47})
  colar.curva([[-6,273,81,.7],[-4,274,84,2],[-2,274,85,.4]],[0x68fafa,0xffffff,0x8ef9ff],{eixo:[0,1,0],lados:4,passos:3})
  colar.fim()
  trajes(montar,ajustar,gelo,pele,pelo,mecha,metal,couro)
}
function trajes(montar,ajustar,gelo,pele,pelo,mecha,metal,couro){
  const jeans=paleta([0x13101c,0x211e2c,0x302d3d,0x413f50,0x615769])
  const tira=paleta([0x191320,0x28222c,0x3c3242,0x635869])
  const aco=paleta(metal)
  // Cinto curvado em torno da cintura. As duas abas do couro desenham a
  // linha da dobra sob a fivela polida.
  ajustar(9,(p,n)=>tira(.31+.17*n.y+.10*cos(.24*p.x)))
  const cinto=montar(9,manter)
  cinto.curva([[0,182,5,34,33],[0,185,6,40,36],[0,188,6,41,36],[0,198,7,41,38],[0,206,7,40,38],[0,211,6,36,34]],
    (t,u,v)=>tira(.34+.16*t+.14*cos(t*PI*3)),{lados:28,passos:10,brilho:.12})
  // Moldura metálica com chanfro, passador e lingueta do fecho.
  for(const s of [-1,1]){
    cinto.curva([[19,185,46,3.1],[20,187,47,3.2],[20,205,48,3.15],[18,208,47,3.1]],metal,
      {espelho:s,lados:6,passos:6,brilho:.72})
    cinto.curva([[27,183,31,3.5,3],[28,187,35,4,3],[28,206,37,4,3],[27,211,32,3,3]],
      couro,{espelho:s,lados:7,passos:5,brilho:.13})
    const y=s>0?208:185,z=s>0?48:46
    cinto.curva([[-21,y-.7*s,z-1,2.5],[-18,y,z,3.2],[0,y,z+2,3.2],[18,y,z,3.2],[21,y-.7*s,z-1,2.5]],
      (t,x,v)=>aco(.25+.35*x+.21*t),{eixo:[0,1,0],lados:7,passos:8,brilho:.69})
  }
  cinto.curva([[-22,197,47,2.1],[-18,197,50,2.8],[-3,197,50,2.2],[1,197,48,1.4]],metal,
    {eixo:[0,1,0],lados:8,passos:6,brilho:.61})
  cinto.fim()
  // Estudo de dobras nos mesmos volumes da calça do disco.
  for(const s of [-1,1]){
    for(const i of s===1?[13,14]:[17,18]){
      ajustar(i,(p,n)=>{
        const t=p.y+.19*abs(p.x)+.08*p.z+3*sin(p.x*.112+p.z*.041)
        const dobra=.042*cos(.38*t)+.09*cos(.18*t+.4)
        const costura=.16*exp(-((p.z+18)**2)/19)*abs(n.x)
        const sombra=smooth((p.y-134)/46)*.13
        return jeans(.42+.19*n.y+.09*n.z+dobra-costura-sombra)
      })
    }
    const canela=montar(s===1?14:18,manter)
    canela.curva([[37,38,-21,15,21],[37,42,-21,22,26],[37,47,-21,23,27],[36,54,-21,23,26],[36,57,-21,20,24]],couro,
      {espelho:s,lados:16,passos:6,brilho:.22})
    for(let j=0;j<2;j++){
      const h=44+j*7
      canela.curva([[53,h,-34,1],[58,h,-27,1.8],[60,h,-17,1.8],[58,h,-10,1]],metal,
        {espelho:s,eixo:[0,1,0],lados:5,passos:4,brilho:.46})
    }
    canela.fim()
    // Mechas mais curtas e escuras no tornozelo e no lado da panturrilha.
    const tornozelo=montar(s===1?15:19,manter)
    for(const [y,z,r] of [[39,-26,10],[34,-39,8],[38,-9,9]]){
      tornozelo.curva([[40,y,z,6],[54,y-4,z,r],[63,y-9,z-5,r*.72],[73,y-9,z-16,0]],
        (t,u,v)=>pelo(.49+.25*t-.16*abs(u)),{espelho:s,eixo:[0,1,0],lados:7,passos:4})
    }
    tornozelo.fim()
    // Cinco dedos. Encurtar a extremidade onde a unha plana estava pintada.
    const i=s===1?16:20
    ajustar(i,(p,n)=>{
      const frente=max(0,p.z+.42*abs(p.x)-56)
      p.z-=.48*frente;p.x-=s*.16*frente
      return pele(.49+.21*n.y+.09*n.z)
    })
    const pe=montar(i,manter)
    for(let j=0;j<5;j++){
      const x=32+12.7*j,z=75-6*j,w=8.4-j*.46
      const q=(t,h,r,a=r)=>[x+(9+1.5*j)*t,h,z+(28-1.2*j)*t,r,a]
      pe.curva([q(-1.36,13,6),q(-.75,15,w+2,15),q(-.23,14,w+1.7,15),q(.15,12,w,12),q(.39,10,w*.7,7)],
        (t,x,y)=>pele(.51+.12*t-.14*abs(x)+.11*y),{espelho:s,piso:true,lados:9,passos:7})
      pe.curva([q(-.22,12,w*.68,7),q(.13,12,w,11),q(.4,10,w*.86,10),q(.7,6,w*.58,6),q(.94,1,0)],
        (t,x,y)=>tira(.3+.27*t+.13*y-.16*abs(x)),{espelho:s,piso:true,lados:8,passos:6,brilho:.35})
    }
    pe.fim()
    // Tiras de couro no punho esquerdo e placa de fecho.
    if(s>0){
      ajustar(4,(p,n)=>{
        const f=.23*smooth((201-p.y)/16)
        p.x+=(105-p.x)*f;p.z+=(-26-p.z)*f
        return tira(.35+.13*n.y)
      })
      const luva=montar(4,manter)
      luva.curva([[107,150,-22,24,28],[106,156,-23,33,36],[104,170,-25,36,38],[102,184,-27,35,38],[100,198,-29,29,33],[99,202,-30,26,28]],
        couro,{espelho:s,lados:18,passos:10,brilho:.18})
      for(const [x,y,z] of [[105,161,-24],[101,189,-28]]){
        luva.curva([[x+.48,y-3,z+.48,34,36],[x+.2,y-1,z+.2,36,39],[x-.2,y+1,z-.2,36,39],[x-.48,y+3,z-.48,34,36]],
          (t,u,v)=>aco(.16+.22*t+.06*u),{espelho:s,lados:18,passos:5,brilho:.32})
      }
      luva.curva([[103,176,4,7],[104,176,13,11],[104,176,16,10],[104,176,18,6]],metal,
        {espelho:s,lados:4,passos:6,brilho:.48})
      luva.fim()
    }
    const punho=s===1?5:8
    ajustar(punho,(p,n)=>{
      const t=smooth((p.z+38)/37)
      p.x+=(s*111-p.x)*t*.15
      p.z-=t*11
      p.y+=(125-p.y)*t*.16
      return pele(.41+.16*n.y+.065*n.z)
    })
    const mao=montar(punho,manter)
    for(let j=0;j<4;j++){
      const x=96+12*j,y=118+1.5*j
      mao.curva([[x+2,y+17,-3,7],[x+2,y+12,14,10.5],[x,y+4,22,10],[x-2,y-10,21,9.3],[x-6,y-19,11,9],[x-7,y-21,-3,5]],
        (t,u,v)=>pele(.51+.17*cos(4*t)-.12*abs(u)),
        {espelho:s,lados:8,passos:8})
    }
    mao.curva([[96,145,0,12],[88,141,20,13],[90,130,27,11],[100,121,30,10],[111,117,29,6]],
      (t,x,y)=>pele(.58+.14*t-.11*abs(x)),{espelho:s,lados:9,passos:8})
    if(s>0){
      mao.curva([[94,145,4,4],[100,147,12,5],[117,143,20,5],[137,137,20,5],[141,130,2,4],[132,127,-13,3]],couro,
        {espelho:s,eixo:[0,1,0],lados:7,passos:10})
    }
    mao.fim()
  }
  const rabo=montar(12)
  rabo.curva([[0,102,-134,7],[0,104,-149,8],[0,104,-162,8],[0,103,-178,6]],
    (t,x,y)=>pele(.53+.14*y),{passos:6,lados:10})
  mecha(rabo,1,[[0,103,-156,6],[0,105,-179,15,13],[0,108,-203,12,9],[0,114,-232,0]],.68)
  for(const s of [-1,1]){
    mecha(rabo,s,[[0,103,-156,4],[7,102,-181,9],[13,104,-198,6],[18,107,-215,0]],.57)
    mecha(rabo,s,[[3,103,-166,6],[6,98,-189,9],[7,95,-201,5],[7,94,-219,0]],.55)
  }
  rabo.fim()
}
