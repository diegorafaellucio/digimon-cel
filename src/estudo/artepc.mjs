// Esculturas adicionais da edição PC. Todos os detalhes entram no espaço local
// da peça móvel, sem alterar a hierarquia ou o tamanho das juntas de origem.
import {peca} from './escultura.mjs'
import {repouso} from '../modelos/acabamento.mjs'
import {Matrix4} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'

const {sin,cos,abs,PI}=Math
const marfim=[0x845564,0xe1c8ad,0xfff9d9,0xffffff]
const lados=[1,-1]

// Superfície visível do tecido. Usar a mesma seção da malha suavizada nos
// três níveis evita que os lábios e caninos flutuem ou entrem no rosto.
function frente(p){
  const malha=[]
  for(let i=0;i<p.ix.length;i+=3){
    const [a,b,c]=[0,1,2].map(j=>p.ler(p.ix[i+j]))
    b.sub(a);c.sub(a)
    const area=b.x*c.y-b.y*c.x
    if(abs(area)>.00001)malha.push([a,b,c,area])
  }
  return (x,y)=>{
    let z=-Infinity
    for(const [a,b,c,d] of malha){
      const u=((x-a.x)*c.y-(y-a.y)*c.x)/d
      const v=((y-a.y)*b.x-(x-a.x)*b.y)/d
      if(u>=-.0001 && v>=-.0001 && u+v<=1.0001)z=Math.max(z,a.z+b.z*u+c.z*v)
    }
    return Number.isFinite(z)?z:null
  }
}

function meramon(azul,p){
  // Núcleos luminosos, pontas muito finas e fluxo do fogo em três planos.
  const quente=azul?[0x282358,0x433eaf,0x268aff,0x54e7ff,0xedffff]:
    [0x921c32,0xe63215,0xff6513,0xffca25,0xffff98]
  const centro=azul?[0x2367cb,0x33d4fa,0xd4ffff,0xffffff]:
    [0xff5a0b,0xffbe12,0xfffb6e,0xffffff]
  function chama(o,s,linha,cor=quente,esp=.74,eixo=[1,0,0]){
    o.tubo(linha,cor,{s,eixo,achatado:esp,lados:7,andares:8,brilho:.059})
  }
  const h=p[1]
  chama(h,1,[[0,347,20,17],[0,382,19,23],[5,407,15,18],[-6,432,1,10],[4,461,-11,.1]])
  chama(h,1,[[-4,356,38,6],[0,379,39,10],[5,396,32,7],[-3,416,21,3],[1,433,10,.1]],centro)
  for(const s of lados){
    const ombro=s===1?2:5, mao=ombro+2,canela=s===1?10:13
    chama(h,s,[[30,326,-9,18],[49,361,-13,21],[48,390,-23,10],[56,415,-23,.1]])
    chama(h,s,[[17,357,-44,25],[32,398,-57,20],[25,419,-69,12],[46,439,-82,.1]])
    chama(h,s,[[29,331,25,8],[37,347,22,10],[34,362,19,6],[43,381,4,.1]],centro)
    chama(h,s,[[23,350,-61,15],[16,372,-80,17],[24,393,-91,12],[13,420,-109,.1]])
    chama(p[ombro],s,[[79,224,-23,18],[98,253,-17,21],[95,278,-29,16],[111,300,-29,11],[105,343,-43,.1]])
    chama(p[ombro],s,[[75,232,-8,7],[90,253,-3,11],[93,274,-11,8],[101,298,-14,.1]],centro)
    chama(p[ombro],s,[[90,217,-41,12],[97,251,-55,14],[113,267,-71,6],[109,291,-77,.1]])
    chama(p[mao],s,[[101,86,-2,8],[110,104,3,14],[116,125,2,9],[112,143,-6,6],[118,165,-18,.1]])
    chama(p[mao],s,[[91,100,12,9],[97,113,20,8],[96,128,11,6],[105,143,7,.1]],centro)
    chama(p[canela],s,[[39,41,-26,16],[53,62,-29,13],[57,83,-41,6],[53,94,-40,.1]])
    chama(p[0],s,[[4,193,24,5],[21,203,32,7],[40,210,32,10],[51,219,20,8],[54,243,6,.1]],quente,.75,[0,1,0])
    chama(p[0],s,[[32,177,-43,16],[49,211,-52,18],[53,238,-75,11],[65,270,-90,.1]])
    // Cordão de pontos claros na boca.
    for(let j=0;j<2;j++){
      const x=7+14*j,z=37-5*j
      h.tubo([[x+1,276+j*4,z-2,.3],[x,281+j*3,z,2.5],[x,293+j*4,z,2.5],[x-1,299+j*4,z-4,.2]],
        azul?[0x83b7fb,0xffffff,0x8ecdff]:marfim,{s,lados:5,andares:4})
    }
  }
  chama(p[0],1,[[0,170,14,9],[0,193,21,12],[4,210,31,11],[-4,221,29,9],[2,242,15,.1]],quente)
}

function bakemon(chapeu,p,m){
  const h=p[0],z=frente(h)
  // A primeira fileira de dentes estava pintada no tecido. Cobrir só o
  // retângulo dessa pintura com a amostra branca do mesmo atlas.
  for(let i=0;i<h.d.length;i+=8){
     const u=h.d[i+6]*m.tex.w,v=h.d[i+7]*m.tex.altura
     if(u>1&&u<41&&v>=128&&v<176&&h.c[i/2+3]>=0){
       h.d[i+6]=161.5/m.tex.w;h.d[i+7]=49.5/m.tex.altura
     }
  }
  const noite=[0x312039,0x652237,0x491629,0x27122a]
  const nuvem=[0x8580ae,0xe2daee,0xfffbef,0xf9f5f8]
  const base=x=>235+4*sin(-.062*x)+.092*abs(x)
  const topo=x=>base(x)+40-abs(x)*.09
  const boca=(x,y)=>z(x,y)??112
  const curva=(x,y,r,alto=0)=>[x,y,boca(x,y)+alto,r]
  // Pequenas faixas sobrepostas seguem o vinco. Um canino nasce de cada
  // lado da abertura e os dentes centrais são menores e desencontrados.
  for(let j=0;j<5;j++){
    const pontos=[]
    for(let x=-44;x<=44;x+=4){
      const q=x/44,t=j/4
      const y=base(x)*(1-t)+topo(x)*t
      pontos.push(curva(x,y,6.7-1.8*q*q,.24))
    }
    h.tubo(pontos,j===0||j===4?[0x392137,0x84293d,0x45223c]:noite,{eixo:[0,1,0],achatado:.6,andares:24,lados:6})
  }
  for(const x of [-34,-13,11,33]){
    const a=topo(x),b=base(x)
    const l=abs(x)>25?22:16
    h.tubo([curva(x,a+3,3,2),curva(x,a,9.8,4),curva(x,a-l*.46,7.3,7),
      curva(x+1,a-l*.84,3.8,7),curva(x+3,a-l,.25,9)],marfim,{lados:7,andares:5,brilho:.1})
    h.tubo([curva(x,b-2,5,2),curva(x,b+2,9,5),curva(x+1,b+8,7.8,7),
      curva(x-1,b+14,1,8)],marfim,{lados:7,andares:5,brilho:.1})
  }
  for(const s of lados){
    h.tubo([curva(9*s,202,.1),curva(30*s,203,2),curva(43*s,209,1.6),curva(52*s,222,.1)],
           [0xfdf5ef,0x8f81b0,0xfaf4ee],{eixo:[0,1,0],andares:6})
    // Garras fantasmagóricas no término das mangas rasgadas.
    for(let i=-1;i<=1;i++){
      const x=88+i*9
      p[s===1?3:6].tubo([[x,240,153,6],[x,228,163,7],[x+i*2,214,166,5],[x+i*4,201+6*i,174,.1]],
        nuvem,{s,lados:6,andares:5})
    }
    for(const [x,y,d,r] of [[78,203,64,10],[93,198,13,12],[79,194,-57,9],[41,196,-78,13]]){
      p[7].tubo([[x,y,d,r*.75],[x+5,y-23,d-1,r],[x+4,y-44,d-5,r*.65],[x+11,y-66+d*.13,d-8,.1]],
        nuvem,{s,lados:6,andares:6})
    }
  }
  if(!chapeu)return
  // Feltro, aba virada e fivela sobre a faixa vermelha de Soulmon.
  const banda=[0x561728,0xd03144,0x882238]
  for(const [r,y,esp,cor] of [[151,333,4,[0x20152d,0x605068,0x241933]],[69,344,4,banda],[66,359,3.5,banda]]){
    const linha=Array.from({length:29},(_,i)=>{
      const a=i*PI/14
      return [r*cos(a),y+sin(a*3)*1.8,44+r*sin(a),esp]
    })
    h.tubo(linha,cor,{eixo:[0,1,0],andares:38,lados:6})
  }
  const ouro=[0xbb6f36,0xffd168,0xf2a546]
  h.tubo([[-13,343,112,3],[-12,361,110,3],[12,361,110,3],[13,343,112,3],[-13,343,112,3]],
    ouro,{eixo:[0,0,1],lados:6,andares:20,brilho:.36})
  h.tubo([[0,351,115,2.6],[10,351,115,2.6],[18,351,114,1.3]],ouro,{eixo:[0,1,0]})
}

// O Whamon do encontro tem a tripla escala e já inicia submerso. As
// coordenadas da escultura são as da pose da espécie companheira.
function whamonGrande(pose){
  const padrao={
    1:[0,-.707107,.707107,0,1,0,0,0,0,.707107,.707107,0,0,210,0,1],
    2:[0,-.342661,.939459,0,1,0,0,0,0,.939459,.342661,0,0,197.2721,12.7279,1],
    3:[.582923,-.3716,-.722574,0,.812413,.281454,.510655,0,.013612,-.884702,.465959,0,66.221465,140.884899,-95.332808,1],
    4:[-.582923,-.3716,-.722574,0,.812413,-.281454,-.510655,0,-.013612,-.884702,.465959,0,-66.221465,140.884899,-95.332808,1],
    7:[0,.3642,-.9313,0,1,0,0,0,0,-.9313,-.3642,0,0,261.1087,-244.6481,1]
  }
  for(const k in padrao)pose[k]=new Matrix4().fromArray(padrao[k]).multiply(new Matrix4().makeScale(1/3,1/3,1/3))
}
function whamon(p){
  const h=p[1],z=frente(h)
  const casco=[0x373046,0x514353,0x967866,0xb69979]
  const dente=[0x403946,0x846e64,0xc09e86,0xffdeae]
  const azul=[0x3e3e81,0x6654c6,0x8d87ec,0xc3c5ff]
  // Frisos longitudinais do capacete. A cor varia da quilha até a testa.
  for(const s of lados){
    for(const [x,alto] of [[29,398],[73,348],[106,323]]){
      const curva=[]
      for(let i=0;i<15;i++){
        const t=i/14,y=214+(alto-214)*t
        const dx=x*(1+.085*sin(t*PI)-.37*t*t)
        const d=z(dx,y)
        if(d!==null)curva.push([dx,y,d-1.1,.65+3.2*sin(PI*t)])
      }
      if(curva.length>3)h.tubo(curva,casco,{s,andares:16,brilho:.33})
    }
    const borda=[]
    for(let x=0;x<=116;x+=4){
      const y=221-14*(x/115)**2
      borda.push([x,y,(z(x,y)??130)-1,5.5,4.5])
    }
    h.tubo(borda,casco,{s,eixo:[0,1,0],andares:22,lados:7,brilho:.28})
    for(const [x,y,d] of [[35,219,214],[83,216,183],[111,212,144]]){
      h.tubo([[x,y+11,d-9,10],[x,y,d-4,14],[x*1.06,y-17,d+1,11],
        [x*1.1,y-34,d+8,6],[x*1.13,y-48,d+11,.1]],dente,{s,andares:8,brilho:.22})
    }
    for(const [x,y,d] of [[16,155,162],[43,164,141],[63,174,100]]){
      p[2].tubo([[x,y-9,d-7,5],[x,y,d-1,12],[x,y+11,d+2,10],[x,y+23,d+2,.4]],
        marfim,{s,andares:6,lados:8,brilho:.21})
    }
    // As nervuras se movem com as juntas das nadadeiras.
    for(let k=0;k<3;k++){
      p[s===1?3:4].tubo([[76,142,-105,7],[110,121,-125-11*k,14],[154,95,-144-24*k,13],
        [186,73,-158-35*k,11],[210+4*k,53,-202-36*k,.3]],azul,
        {s,eixo:[1,0,.35],achatado:.39,lados:7,andares:9})
    }
    for(let i=0;i<2;i++)p[7].tubo([[8,277,-263,8],[45,285,-278-i*14,15],[100,292,-291-i*24,18],
        [144,301,-326-i*18,12],[174-i*10,311,-369-17*i,.4]],azul,
        {s,achatado:.37,eixo:[.34,0,1],andares:9})
  }
  h.tubo([[0,219,215,3],[0,218,223,9],[0,207,230,6],[0,197,232,.3]],dente)
}

function mono(rubro,p){
  const h=p[2],ponta=rubro?416:537
  const placa=rubro?[0x411d30,0x782539,0x9c3e43,0xcf6253]:[0x1c1928,0x373046,0x544963,0x797489]
  const risco=rubro?[0xab4626,0xffc746,0xffe47d]:[0x782032,0xf54327,0xff8262]
  const chifre=rubro?[0x53233c,0x983147,0xcb5850,0xea9976,0xffd398]:
      [0x362d44,0x454258,0x838192,0xaaa6ac,0xf4e7d6]
  // A barbatana plana da testa se recolhe dentro do novo chifre de seção oval.
  h.molde(q=>{
    if(q.y>279&&q.z>303){
      q.y=258+(q.y-279)*.03
      q.z=318
    }
  })
  const alt=ponta-234
  const a=(k,z,raio)=>[0,234+alt*k,z,raio,raio*1.18]
  h.tubo([a(0,316,26),a(.13,320,31),a(.33,325,26),a(.63,332,18),a(.86,347,10),
          a(1,rubro?368:378,.1)],chifre,{andares:14,lados:11,brilho:.3})
  for(const [j,r] of [[.16,31],[.23,29],[.31,27]]){
    h.tubo([a(j-.016,319+18*j,r-2),a(j,319+18*j,r+1.8),a(j+.016,319+18*j,r-3)],
      [placa[1],placa[3],placa[1]],{lados:10,andares:5})
  }
  for(const s of lados){
    // Duas pontas nas laterais da gola óssea, com três manchas em relevo.
    for(const [x,y,z] of [[95,306,77],[118,253,65]]){
      h.tubo([[x-26,y-26,z+18,22],[x,y,z,19],[x+9,y+22,z-20,13],[x+17,y+43,z-44,.3]],
        placa,{s,brilho:.24})
    }
    for(let i=0;i<3;i++){
      const x=59+6*i,y=344-14*i,z=85+16*i
      h.tubo([[x,y-3,z-6,6],[x,y+4,z,9],[x,y+6,z+9,6],[x,y,z+12,1]],risco,{s})
    }
    h.tubo([[24,307,158,10],[42,294,194,15],[52,289,224,13],[54,277,248,3]],
      placa,{s,andares:8})
    h.tubo([[33,223,342,1],[36,230,346,6],[36,239,344,5],[34,242,340,.2]],
      [0x342435,0x150f21,0x271524],{s,achatado:.68})
    // A junta da boca conserva o movimento do maxilar inferior.
    for(const [x,y,z] of [[51,171,302],[60,177,265],[64,177,235]]){
      h.tubo([[x-5,y+10,z,7],[x,y,z,9],[x,y-13,z,6],[x-3,y-21,z+2,.1]],marfim,{s})
    }
    for(const indice of (s===1?[6,16]:[9,19])){
      const pe=p[indice],d=indice>10?-153:0
      for(let i=-1;i<=1;i++){
        const x=88+34*i
        pe.tubo([[x,39,49+d,9],[x,29,65+d,19],[x+7*i,16,87+d,15],
          [x+20*i,7,118-abs(i)*8+d,7],[x+31*i,1,140-16*abs(i)+d,.3]],
          chifre,{s,base:.1,andares:8,achatado:.74})
      }
    }
  }
  for(const [indice,y,z,r] of [[0,280,-11,33],[10,262,-108,32],[11,182,-184,26],[12,125,-251,20],[13,103,-325,12]]){
    p[indice].tubo([[0,y-r*.54,z,r*.8],[0,y,z,r],[0,y+r*.72,z-r*.4,r*.8],
      [0,y+r*1.22,z-r*.81,r*.45],[0,y+r*1.55,z-r*1.2,.15]],placa,{achatado:1.45,andares:8})
  }
}

// Punhos arredondados em três placas, parafusos das luvas e do canhão.
function mamemon(metal,p){
  const h=p[0]
  const aco=[0x2c293b,0x696375,0xd1bec1,0xffefce]
  const bronze=[0x513042,0xb56b36,0xe2a85b,0xffe0a2]
  const vermelho=[0x8b1830,0xe42533,0xfb4e43,0xff8f65]
  function botao(o,x,y,z,r,s=1){
    o.tubo([[x,y,z-r,r*.68],[x,y,z,r],[x,y,z+r*.53,r*.87],[x,y,z+r*.66,r*.73]],
      aco,{s,lados:6,andares:4,brilho:.6})
    o.tubo([[x-r*.48,y-r*.29,z+r*.66,.52],[x+r*.48,y+r*.29,z+r*.66,.52]],
      [0x393043,0x34273a],{s,eixo:[0,1,0],lados:4,andares:2})
  }
  for(const s of lados){
    const pe=p[s===1?(metal?8:9):(metal?11:12)]
    const dz=s===1?0:10
    for(let i=0;i<3;i++){
      pe.tubo([[24+i*2,18,32+dz+i*8,2],[34+i*2,25.5,32+dz+i*8,2.4],
         [43+i*2,27.5,31+dz+i*8,2.4],[53+i*2,18,28+dz+i*8,2]],metal?bronze:vermelho,
         {s,eixo:[0,1,0],lados:5,andares:5,brilho:.21})
    }
    if(metal){
      // Duas presas e rebites sob o casco de aço.
      h.tubo([[23,111,59,6],[23,103,69,6],[22,95,70,4.5],[22,87,65,2],[21,83,61,.1]],
         marfim,{s,andares:6})
      botao(h,21,158,51,3.6,s)
      botao(h,42,151,38,3.1,s)
      h.tubo([[36,99,58,2],[52,103,43,3],[60,109,23,3],[58,115,2,2]],
          aco,{s,lados:6,brilho:.43})
      continue
    }
    const punho=p[s===1?3:6]
    punho.molde(q=>{if(q.z>40)q.z=40+(q.z-40)*.39})
    for(let i=-1;i<=1;i++){
      const x=72+i*19,y=29+i*5,z=74-i*6-abs(i)*2
      punho.tubo([[x,y+9,z-29,11],[x,y+10,z-14,16],[x,y+4,z-3,15],[x,y,z+2,12]],
        vermelho,{s,lados:8,andares:6,brilho:.39})
      botao(punho,x,y,z+2.2,7,s)
    }
    punho.tubo([[78,51,18,23],[77,56,18,25],[77,60,18,24],[76,64,18,21]],bronze,
      {s,andares:5,lados:11,brilho:.41,achatado:.86})
    h.tubo([[10,102,69,.23],[6,100,72,2.2],[0,99,72.3,3.6]],
      [0xaa384f,0xfe99aa],{s,eixo:[0,1,0],andares:4})
  }
  if(!metal)return
  botao(h,0,145,72,4.2)
  // Tubo concêntrico, boca escura e anéis polidos do canhão esquerdo.
  const canhao=p[2]
  const q=(k,r)=>[82+6*k,67-48*k,10+48*k,r]
  canhao.tubo([q(.31,18),q(.50,21),q(.56,23),q(.8,23),q(.83,30),q(1.03,31),q(1.16,28)],
     [0x302436,0x645b63,0xaaa4a0,0xccc5af,0x67647c],{brilho:.5,lados:12})
  canhao.tubo([q(1.15,24),q(1.18,23),q(1.2,21)],[0xcccac8,0x695567,0x211c32],{brilho:.05,lados:12})
  for(const [k,r] of [[.55,23],[.71,24],[.87,31]]){
     canhao.tubo([q(k-.05,r),q(k,r+2),q(k+.055,r)],k>.8?bronze:aco,{andares:4,lados:12,brilho:.5})
  }
  const garra=p[5]
  garra.molde(v=>{if(v.y<12 && v.z>64){v.y=50;v.z=48}})
  for(let i=-1;i<=1;i++){
    const x=-78+14*i
    garra.tubo([[x,53,49,6],[x-3,42,59,8],[x-9,23,76,6],[x-13,8,91,5],[x-13,-4-8*i,104,2.4],
      [x-8,-14-8*i,112,.2]],aco,{achatado:.56,brilho:.47,andares:9,lados:6})
  }
}

// Reforços discretos nas esculturas de origem. Manter as expressões da malha
// e os pivôs da boca, das antenas e das patas independentes.
function pequenos(id,p){
 const h=p[0]
 const gelo=[0x7ebde4,0xd9f9ff,0xffffff]
 const perola=[0xfda5c9,0xffe1e2,0xfffaf3]
 const pelo=[0xb17a42,0xffaf34,0xffdd72]
 if(id===1){
   // Flocos recortados acima da face e nas laterais de Botamon.
   for(const s of lados)for(let i=0;i<5;i++){
     const x=7+10*i
     h.tubo([[x,72,23,2],[x,80-i,25,4],[x+6,85-i,24,3.1],[x+13,91-i*2,19,.1]],
        [0x191936,0x282447,0x3f395f],{s,lados:5,andares:4,achatado:.46})
   }
 }else if(id===2||id===30){
   const tok=id===30
   for(const s of lados){
      const o=p[s===1?2:4],d=tok?49:0
      o.tubo([[56,171+tok*13,-51+d,1.8],[64,176+tok*18,-89+d,2.8],
         [66,171+tok*21,-120+d,2.2],[66,146+tok*22,-150+d,.13]],
       tok?[0xefd9eb,0xffeeed,0xe4cee4]:perola,{s,achatado:.56})
   }
 }else if(id===15){
   // Modelar o volume e o brilho gelatinoso nas três pontas vermelhas.
   for(let i=0;i<h.d.length;i+=8){
      const q=h.ler(i/8)
      if(q.y<85)continue
      const f=Math.min(1,(q.y-85)/31)
      h.d[i+2]+=f*f*3
      h.c[i/2+3]=.13+.2*f
   }
 }else if(id===16){
   h.tubo([[0,139,18,22],[0,148,17,24],[0,151,16,22],[0,155,16,19]],
    [0x483443,0x856467,0x4d4153],{lados:17,brilho:.23})
   for(const s of lados)for(let i=0;i<3;i++){
      const x=17+i*12
      h.tubo([[x,116-i*3,23,4],[x,129-i*4,25,6],[x+6,136-i*5,21,.2]],pelo,{s,lados:6,andares:5})
   }
 }else if(id===29){
   const proj=frente(h)
   for(const s of lados)for(const [x,y,r] of [[49,201,2.4],[44,196,1.6],[52,192,1.3]]){
      const z=proj(x,y)
      if(z!==null)h.tubo([[x,y,z-1,r],[x,y,z+.35,r],[x,y,z+1,r*.6]],gelo,{s,andares:4})
   }
 }else if(id===43){
   for(const s of lados)for(let j=-2;j<=2;j++){
      const x=s*(26+j*5)
      h.tubo([[x,181,12+j*7,6],[x,201,15+j*7,7],[x+s*5,211,12+j*7,4],[x+s*12,221+j,7+j*4,.1]],
        [0xdbc5af,0xfcead3,0xffffeb],{achatado:.5})
   }
 }else if(id===44){
   for(const s of lados){
     const l=p[s===1?2:3]
     l.tubo([[16,221,0,1],[44,240,0,3.2],[69,238,0,2.2],[107,216,0,1.72],[131,198,0,.18]],
       [0x7da433,0xd5ed5b,0x98cb35],{s,eixo:[0,1,0],andares:12})
     p[1].tubo([[9,207,7,4],[16,215,14,8],[27,219,16,7],[40,221,19,.2]],
       [0x7a9d30,0xa9c934,0xd1ee62],{s,achatado:.5})
   }
 }else{
   // Orelhas membranosas. A região dos pés não cruza o plano de contato.
   const escuro=id===96
   const pele=escuro?[0x503672,0x8357b7,0xb68bde]:[0xe37a15,0xffad27,0xffd550]
   for(const s of lados){
     for(let i=0;i<3;i++){
       const x=33+i*6
       p[1].tubo([[x,51,89,6],[x+10,60+i*5,102,8],[x+22,61+i*5,95,6],[x+35,58+i*4,85,.1]],
        escuro?[0x8b5bc1,0x9963c5,0xb379df]:pele,{s,eixo:[0,1,0],achatado:.59})
     }
     for(const base of (s===1?[10,17]:[13,20])){
       const d=base>=17?-97:0
       for(const i of [-1,0,1]){
         const x=50+i*8
         p[base].tubo([[x,11,85+d,3],[x,9,93+d,4],[x+i*1.3,6,99+d,3.1],[x+i*2,2,104+d,.25]],
          escuro?[0x62366e,0xae7eab,0xe7d0f3]:[0x41273c,0x714864,0x97768b],{s,lados:6,andares:5,base:.1})
       }
     }
   }
 }
}

function broca(id,objetos,nivel){
  // A malha da broca usa x como eixo longitudinal antes de montar os pivôs.
  const q=peca(objetos[2],new Matrix4(),nivel)
  const pal=id===79?[0x451449,0xa54691,0xe092be,0x823574]:
   [0x171727,0x51485e,0xa69baa,0x3f4052]
  q.tubo([[206,0,193,36.5],[209,0,194,37.7],[212,0,195,37.2],[215,0,196,35.3]],pal,
   {eixo:[0,1,0],lados:36,andares:5,brilho:.55})
  q.finalizar()
}

// Filetes, broches e costuras assentados sobre a peça. Os pontos de desenho
// estão no plano frontal da pose, a terceira coordenada é a da face externa.
const prata=[0x413949,0x938895,0xffecd5,0xb8bcc7]
const ouro=[0x7e3522,0xe59229,0xffdf65,0xfff099]
const preto=[0x20172d,0x38253d,0x231830]
const gema=[0x3b3048,0x1e889d,0x36eede,0xcffbff]
const rubi=[0x581635,0xb81930,0xff4051,0xffac6c]
const neve=[0x686393,0xbac4ef,0xfaf5ff,0xffffff]
function relevo(o){
  const z=frente(o)
  function ponto(x,y,r,pal,d=.65){
    const a=z(x,y)
    if(a===null)return
    o.tubo([[x,y,a-.66*r,r*.62],[x,y,a,r],[x,y,a+d*r*.77,r*.83],[x,y,a+d*r,r*.35]],
      pal,{lados:7,andares:4,brilho:.37})
  }
  function linha(pts,pal,r=1.4,esp=1){
    const q=pts.map(([x,y,k])=>{
      const d=z(x,y)
      return d===null?null:[x,y,d+.12*r,k??r]
    }).filter(Boolean)
    if(q.length<2)return
    o.tubo(q,pal,{lados:5,andares:q.length+1,achatado:esp,eixo:[0,0,1],brilho:.21})
  }
  return {ponto,linha,z}
}
function pastores(id,p){
 if(id===117){
   // Jijimon. Bigode partido, franja caindo no nariz e detalhes do cajado.
   const branco=[0x817787,0xb5acb6,0xe4dbdd,0xf2edec]
   for(const s of lados)for(let i=0;i<4;i++){
     const x=6+i*15,y=136-i*3,d=89-i*4
     p[1].tubo([[x,y,d-11,10],[x+6,y,d,13],[x+7,y-11,d+7,10],
       [x+12,y-18,d+8,6],[x+13,y-29-i,d+11,.1]],branco,{s,brilho:.065})
     const j=14*i
     p[0].tubo([[j,208-i*4,22,7],[j+7,189,58-i*5,17],[j+14,169,77-i*5,13],
       [j+15,154,87-i*6,9],[j+19,141-i*4,90-i*7,.1]],branco,{s,brilho:.075})
   }
   const cajado=relevo(p[7])
   for(const y of [185,197])cajado.linha([[-169,y],[-151,y],[-130,y],[-117,y]],ouro,2.7)
   cajado.ponto(-143,190,7.1,gema)
   return
 }
 if([52,78,170].includes(id)){
   const pelo=id===78?[0x523524,0x8d6649,0xb18768,0xdcb993]:[0x8576a7,0xcec6ef,0xeee8ff,0xe1dfff]
   for(const s of lados){
     for(let i=0;i<5;i++){
       const x=11+18*i,d=99-10*i,y=152-3*i
       p[0].tubo([[x,y+32,d-17,11],[x,y,d+2,20],[x+3,y-16,d+5,16],[x+8,y-27,d+8,10],[x+18,y-44+i,d+14,.1]],pelo,{s})
       if(i<3)p[2].tubo([[x,209,101,8],[x+3,212,118,12],[x+8,208,122,11],[x+21,194-i*3,126,.2]],pelo,{s})
       const o=p[s===1?3:6]
       o.tubo([[106,185,-42+i*9,14],[128,177,-46+i*13,16],[141,160,-49+i*14,10],[158,151,-50+i*14,.2]],pelo,{s})
     }
     p[1].tubo([[18,145,117,6],[18,134,124,7],[19,123,125,.2]],marfim,{s})
   }
   return
 }
 if([42,65,162].includes(id)){
   const metal=id===65,cor=metal?prata:[0xa55323,0xe99435,0xffcb5a]
   const h=relevo(p[1])
   for(let i=-2;i<=2;i++){
     const x=21+i*8
     h.linha([[x+5,215,1],[x,225,2.5],[x-2,233,3],[x-4,245,2],[x-6,254,.3]],cor)
   }
   const peito=relevo(p[0])
   for(let x=-26;x<=46;x+=8)peito.ponto(x,144+.012*(x-9)**2,3,metal?ouro:prata)
   for(const j of [15,18]){
     const t=relevo(p[j])
     for(const k of [-1,0,1])t.ponto((j===15?42:-35)+13*k,12,5,metal?prata:marfim)
   }
   return
 }
 if([53,171].includes(id)){
   const barba=[0x271d38,0x473852,0x85778b]
   const h=relevo(p[0])
   for(const s of lados){
     for(let i=0;i<4;i++){
       const x=20+i*8
       h.linha([[x*s,141,3],[(x+6)*s,134,5],[(x+3)*s,123,4],[(x+9)*s,115-i*4,.2]],barba)
       if(i===0)h.linha([[23*s,222,3],[35*s,227,4],[45*s,231,3],[59*s,237,.2]],barba)
     }
     const luva=relevo(p[s===1?3:6])
     for(let i=-1;i<=1;i++)luva.linha([[(84+i*12)*s,65],[(80+i*12)*s,74],[(78+i*12)*s,80]],rubi,2.4)
     const bota=relevo(p[s>0?9:12])
     for(let i=0;i<2;i++)bota.linha([[25*s,15+i*7],[43*s,17+i*7],[62*s,15+i*7]],ouro,2.6)
   }
   return
 }
 if([55,173].includes(id)){
   const fada=[0x77407b,0xec79b2,0xffcdee,0xf9faff]
   for(const s of lados){
     const a=p[s===1?8:9]
     for(let i=0;i<3;i++){
       const linha=[]
       for(let j=0;j<=7;j++){
         const q=j/7
         linha.push([36+q*(109-i*17)+sin(q*PI)*(i-1)*12,274+q*(197-i*27),-18-76*q,1.5+3*sin(PI*q)])
       }
       relevo(a).linha(linha.map(([x,y,,r])=>[s*x,y,r*.71]),fada)
     }
     const t=relevo(p[s===1?12:15])
     t.ponto(s*45,181,6,ouro)
   }
   const h=relevo(p[0])
   for(let i=-2;i<=2;i++)h.ponto(i*8,206+i*i*2,3.5,ouro)
   h.ponto(0,201,6,rubi)
   return
 }
 // Ninjamon. Dobras atadas à máscara e ao cabo da espada.
 const h=relevo(p[0])
 const faixa=[0x64122d,0xd31c32,0xf44142]
 for(const s of lados){
    h.linha([[s*12,157,2],[s*32,157,3],[s*44,149,3],[s*58,138,2],[s*63,133,.2]],faixa)
    h.linha([[s*4,166,1],[s*11,181,2],[s*13,189,.25]],faixa)
    const mao=relevo(p[s>0?3:6])
    for(let i=-1;i<=1;i++)mao.linha([[s*(70+i*8),39],[s*(74+i*8),49],[s*(78+i*7),57]],[0x713023,0xdf833f],1.9)
 }
 h.ponto(0,160,5.4,ouro)
 h.ponto(0,160,3.1,rubi,1.6)
}

function guardioes(id,p){
  if([6,100,130].includes(id)){
    const frio=id===100,pele=frio?[0x244675,0x76b4dc,0xbffbff]:[0x150f27,0x30213c,0x66527b]
    const metal=frio?gema:prata
    const h=relevo(p[1])
    for(const s of lados){
      const asa=relevo(p[s>0?2:3])
      asa.linha([[s*15,297],[s*44,347],[s*75,393],[s*94,414],[s*113,365],[s*131,295]],pele,4)
      for(let i=0;i<3;i++){
        const x=69+i*13
        asa.linha([[s*77,355,4],[s*x,298,4],[s*(x+i*7),243,3],[s*(x+i*8),190,2],[s*(x+i*9),118,.3]],pele)
      }
      p[1].tubo([[97,335,-32,7],[116,336,-39,10],[130,347,-43,8],[135,368,-49,4],[139,390,-57,.14]],pele,{s,brilho:.29})
      for(let i=0;i<3;i++)h.ponto(s*(53+i*11),338,2.9,metal)
      h.linha([[s*9,348,1],[s*23,355,3],[s*34,363,1]],pele)
      const cano=relevo(p[s>0?14:17])
      for(let y=46;y<86;y+=12)cano.ponto(s*16,y,3.4,metal)
    }
    const peito=relevo(p[0])
    for(let i=-4;i<=4;i++)peito.ponto(i*9,218+i*2,2.5,metal)
    return
  }
  if([20,85,142].includes(id)){
    const rosa=id===85
    const listra=rosa?rubi:ouro
    const pal=rosa?[0x7e5d94,0xcc9dc8,0xfee9fb]:neve
    const h=relevo(p[1])
    for(const s of lados){
      // A parte superior das asas é mais longa e aponta para trás.
      for(const [j,x,y,z,dx,dy] of [[2,69,298,-87,94,96],[4,67,260,-99,102,-50],[5,44,217,-77,73,-108]]){
        if(rosa&&j!==2)continue
        const asa=p[s===1?j:j+4]
        for(let i=0;i<4;i++){
          const u=dx-i*7,v=dy-(j===2?i*13:i*5)
          asa.tubo([[x,y,z,4],[x+.42*u,y+.36*v,z-i*4,12],
            [x+.74*u,y+.72*v,z-6-i*4,9],[x+u+9,y+v,z-17-i*5,.13]],pal,
            {s,eixo:[0,1,0],achatado:.4,lados:6})
        }
      }
      h.linha([[9*s,318],[18*s,326],[26*s,327],[35*s,326],[41*s,323]],prata,2.17)
      h.ponto(34*s,330,3.2,listra)
      const joelho=relevo(p[s===1?19:22])
      joelho.ponto(34*s,77,8,listra)
      joelho.ponto(34*s,78,4,prata,1.6)
    }
    h.ponto(0,339,6,listra)
    h.ponto(0,339,3,rosa?rubi:gema,1.7)
    const cinto=relevo(p[16])
    cinto.ponto(0,173,9,ouro)
    cinto.ponto(0,173,5,rosa?rubi:gema,1.55)
    return
  }
  if([66,177].includes(id)){
    const k=id===177?1.39:1
    const h=relevo(p[1])
    const capa=[0x431632,0x9d223a,0xcf463a]
    for(const s of lados){
      const gola=relevo(p[s>0?2:3])
      for(let i=0;i<2;i++){
        gola.linha([[s*42*k,324*k,2],[s*66*k,(351+i*9)*k,4],[s*93*k,(381+i*13)*k,3.2],
          [s*118*k,(403+i*17)*k,1.5],[s*137*k,(430+i*8)*k,.2]],capa)
      }
      const x=s*13*k
      h.linha([[x,347*k,3.5],[x,341*k,3.4],[x+1,334*k,.13]],marfim)
      h.linha([[s*11*k,382*k],[s*23*k,389*k],[s*38*k,397*k]],capa,2.7)
    }
    const peito=relevo(p[0])
    for(const s of lados)for(let i=0;i<4;i++)peito.ponto(s*(17+3*i)*k,(232+19*i)*k,4*k,ouro)
    peito.ponto(0,313*k,9*k,rubi)
    return
  }
  // Centarumon. Viseira e crista articuladas com o elmo.
  const h=relevo(p[1])
  h.ponto(1,361,6,rubi)
  h.linha([[0,381],[0,391],[0,404],[0,417]],prata,2.1)
  for(let i=0;i<4;i++)p[1].tubo([[0,398,83-9*i,7],[0,418,74-10*i,11],[0,426,64-11*i,8],[0,440-i*6,49-13*i,.18]],
    [0x30283b,0x69536a,0xffcad0],{achatado:.49})
  const canhao=relevo(p[6])
  for(const y of [98,120,147,166])canhao.linha([[-102,y],[-91,y],[-73,y],[-55,y],[-48,y]],prata,3.7)
  for(const s of lados)for(const j of (s>0?[10,18]:[13,22])){
    const pata=relevo(p[j])
    pata.linha([[s*9,12],[s*22,13],[s*34,13],[s*47,12]],ouro,3)
    pata.ponto(s*29,24,5,prata)
  }
}

// Formas orgânicas. As mandíbulas, hastes, patas e conchas são peças
// independentes no disco. Prender cada detalhe à sua peça evita cruzar juntas.
const folha=[0x164930,0x4e9337,0xa8d446,0xe5f384]
const coral=[0x923247,0xd56b74,0xffb594,0xffdac0]
const chifre=[0x605265,0xc1b6a2,0xfff4d2]
const osso=[0x68505a,0xbfb19a,0xe1d9bd,0xfffceb]
function criaturas(id,p){
 if(id===7||id===131){
   const h=relevo(p[0])
   for(const s of lados){
     // Coroa de plumas do pescoço recuada para não cobrir os olhos.
     for(let i=0;i<4;i++){
       const y=248+18*i
       p[0].tubo([[28,y,-5,7],[57,y+6,-23,13],[76-i*6,y+19,-46,10],[99-i*7,y+29,-76,.1]],
         [0x611c32,0xca2226,0xff672a,0xffdc3d],{s,achatado:.58,eixo:[0,1,0]})
     }
     h.linha([[21*s,285,1],[35*s,308,6],[48*s,322,7],[55*s,335,1]],osso)
     h.linha([[47*s,260,5],[46*s,250,5],[45*s,235,.2]],marfim)
     for(let i=2;i<=6;i++){
       const [x,y,z]=[[4,284,-28],[16,278,-83],[33,250,-130],[32,203,-155],[8,162,-156]][i-2]
       p[i].tubo([[x+s*19,y+15,z,6],[x+s*27,y+23,z-7,9],[x+s*38,y+37,z-21,.1]],ouro)
     }
   }
   return
 }
 if([25,77,99,147].includes(id)){
   const verde=id===77?coral:id===99?[0x273241,0x146e55,0x66b13f,0x99ea54]:folha
   const folhaFina=relevo(p[0]), h=relevo(p[2])
   for(const s of lados){
     for(let i=0;i<4;i++){
       const x=10+16*i
       folhaFina.linha([[x*s,18,1],[(x+4)*s,39,4],[(x-3)*s,66,4],[x*s,82,.15]],verde)
       h.ponto(s*x,188+i*5,3.4,verde)
     }
     // Folhas curvas e achatadas brotando das têmporas e dos cipós.
     for(let i=0;i<3;i++)p[2].tubo([[31,199,29,6],[56,217-i*13,34,15],
       [73,237-i*19,36,14],[88+i*3,254-i*24,25,.1]],verde,{s,eixo:[0,1,0],achatado:.3})
     p[s>0?5:10].tubo([[149,133,-48,5],[163,153,-40,12],[185,168,-36,9],[210,170,-36,.1]],verde,{s,achatado:.3})
   }
   return
 }
 if(id===26||id===148){
   const cabeca=relevo(p[2]),queixo=relevo(p[3])
   for (const s of lados){
     cabeca.linha([[5*s,402,1],[27*s,419,8],[49*s,439,10],[72*s,465,4],[84*s,477,.2]],osso)
     for(let i=0;i<3;i++){
       const x=29+i*17,y=356+i*12
       const z=cabeca.z(s*x,y+12)
       if(z!==null)p[2].tubo([[x,y+18,z-10,7],[x,y+6,z-6,8],[x,y-7,z-9,5],[x-3,y-21,z-15,.1]],marfim,{s})
       queixo.linha([[x*s,213,4],[x*s,220,7],[(x+4)*s,232,.1]],chifre)
     }
     const costelas=relevo(p[0])
     for(let i=0;i<4;i++)costelas.linha([[17*s,300+i*28,2],[55*s,307+i*28,8],[110*s,334+i*28,.2]],osso)
   }
   return
 }
 if(id===28||id===150){
   const cerebro=relevo(p[3]), nave=relevo(p[0])
   for(const s of lados){
     for(let i=0;i<5;i++){
       const y=294+18*i
       cerebro.linha([[s*3,y,1],[s*12,y+7,5],[s*24,y+3,5],[s*37,y+9,4],[s*49,y+10,.1]],coral)
     }
     for(let i=1;i<=5;i++)nave.ponto(i*14*s,122,3.1,i%2?gema:rubi)
   }
   nave.linha([[-73,119],[-45,119],[-20,119],[0,119],[20,119],[45,119],[73,119]],prata,2.6)
   nave.ponto(0,132,6,gema)
   return
 }
 if([35,91,155].includes(id)){
   const verde=id===91
   const pele=verde?folha:[0x783459,0xc55b76,0xf68ca9,0xffc7e0]
   const cabeca=relevo(p[3]),concha=relevo(p[0])
   for(const s of lados){
     for(let i=0;i<3;i++){
       const y=220+i*40
       concha.ponto(s*(112+i*12),y,13,verde?gema:ouro)
       cabeca.ponto(s*(47+i*12),201+i*6,5,pele)
       const j=s>0?5:8
       p[j].tubo([[86+i*14,154,75,6],[87+i*14,170,77,11],[90+i*15,188,68,.1]],verde?ouro:neve,{s})
     }
     p[3].tubo([[20,298,157,12],[39,337,157,14],[63,362,176,13],[95,368,179,9],[116,354,175,.1]],verde?coral:folha,{s})
   }
   return
 }
 if([39,73,159,120].includes(id)){
   const rei=id===120,k=rei?2.75:1,cor=id===73?prata:ouro
   const topete=relevo(p[2]),lingua=relevo(p[10])
   for(const s of lados){
     for(let i=0;i<2;i++)topete.linha([[s*(12+i*9)*k,195*k,3*k],[s*(29+i*8)*k,222*k,4*k],
       [s*(14+i*7)*k,245*k,3*k],[s*5*k,265*k,.1]],cor)
     const luva=relevo(p[s===1?5:8])
     for(let i=-1;i<=1;i++)luva.ponto(s*(169+12*i)*k,38*(k-1)+87,5*k,rei?rubi:prata)
   }
   lingua.linha([[21*k,66*k,1],[28*k,63*k,3*k],[31*k,56*k,1]],coral)
   if(rei){
     const coroa=relevo(p[1])
     for(let i=-3;i<=3;i++){
       coroa.ponto(56*i,623,20,ouro)
       coroa.ponto(56*i,624,12,i%2?gema:rubi,1.45)
     }
   }
   return
 }
 if(id===49||id===167){
   const cranio=relevo(p[2])
   for(const s of lados){
     cranio.linha([[s*20,321,1],[s*31,340,4],[s*46,361,6],[s*54,367,.1]],chifre)
     for(let i=0;i<3;i++){
       const y=242+21*i
       p[0].tubo([[28,y,-20,6],[49,y+12,-34,12],[60,y+24,-63,11],[66,y+24,-110,.2]],neve,{s,achatado:.32,eixo:[0,1,0]})
       const braco=relevo(p[s>0?5:7])
       braco.linha([[s*94,198,2],[s*(110+i*8),165,4],[s*(122+i*9),122,1]],prata)
     }
   }
   for(let i=0;i<3;i++)p[8].tubo([[0,389,-29-13*i,3],[0,409,-51-18*i,6],
      [0,430,-69-20*i,6],[0,438,-92-i*22,.12]],neve,{achatado:1.85})
   return
 }
 if(id===56||id===174){
   const casca=relevo(p[0])
   for(const s of lados){
     casca.linha([[s*57,127,1],[s*67,114,2.3],[s*64,108,1.8],[s*77,104,.2]],preto)
     casca.linha([[s*32,84,1],[s*30,76,2.1],[s*40,69,1.8],[s*36,59,.1]],prata)
     const pe=relevo(p[s===1?6:9])
     for(let i=0;i<3;i++)pe.linha([[s*(52+i*18),28,1],[s*(51+i*18),19,4],[s*(49+i*18),9,.3]],folha)
   }
   return
 }
 if(id===67||id===102){
   const olho=relevo(p[1]),cor=id===67?ouro:coral
   for(const s of lados){
     olho.ponto(38*s,288,4.4,neve)
     olho.ponto(44*s,281,1.9,neve)
     p[1].tubo([[11,298,104,3],[19,326,92,4],[35,342,76,3],[54,348,56,1.5]],cor,{s})
     for(const j of [5,7]){
       const asa=relevo(p[s===1?j:j+1])
       const y=j===5?337:267
       for(let i=-1;i<=1;i++)asa.linha([[42*s,y-20,2],[91*s,y-4+i*7,2],[157*s,y+6+i*11,1.8],
           [231*s,y+12+i*8,1.3],[269*s,y+17,.1]],cor)
     }
   }
   return
 }
 if([69,101,127].includes(id)){
   const chama=id===101?[0x150d27,0x211839,0x4b375b,0x966398]:[0xca2115,0xff510c,0xff9913,0xffec46]
   for(const s of lados)for(let i=0;i<4;i++){
     const x=18*i
     if(id===127){
       const k=i*4+s*5+13*sin(i*4)
       p[0].tubo([[x,176,-18,9],[x,198-i*3,-34,18],[x+4,211-i*4,-53,12],
         [x-4,213-i*7,-76,6],[x+2,234-i*9-k,-112+k,.1]],chama,{s})
     }else{
       const y=160+i*21
       p[0].tubo([[27,y,-33,10],[44,y+23,-48,20],[46,y+48,-71,12],[31,y+67,-84,8],[36,y+95,-105,.2]],chama,{s})
       p[11].tubo([[27,117,-16-8*i,17],[51,150,-14-9*i,15],[67,163,-22-8*i,9],[73,199,-29-9*i,.12]],chama,{s})
       if(i===0){
         const h=relevo(p[3])
         for(let k=0;k<4;k++)h.ponto(s*(14+10*k),227-k*3,3.8,id===101?ouro:prata)
       }
     }
   }
   return
 }
 if(id===121){
   // Frutos presos às próprias folhas, nas três copas articuladas.
   for(let j=1;j<=3;j++){
     const a=p[j],n=a.d.length/8
     for(let i=0;i<11;i++){
       const {x,y,z}=a.ler(Math.floor((i+.5)*n/11))
       a.tubo([[x,y,z,5],[x+2,y-29,z+5,4],[x+4,y-49,z+9,3]],folha)
       a.tubo([[x+3,y-44,z+9,10],[x+4,y-55,z+9,19],[x+5,y-73,z+10,18],[x+5,y-82,z+11,6]],
         [0x9e4827,0xff7246,0xb82640,0x6d1842],{brilho:.39})
     }
   }
   const tronco=relevo(p[0])
   for(const s of lados)for(let i=0;i<4;i++){
     const x=s*(21+i*31)
     tronco.linha([[x,126,2],[x+s*17,176,12],[x,221,8],[x,246,1]],[0x352537,0x745141,0x876858])
     tronco.linha([[x,433,3],[x+s*15,502,12],[x,559,9],[x+s*5,681,1]],[0x392835,0x685343,0x886553])
   }
   return
 }
 // Brachiomon. Placas do longo pescoço e sulcos nos pés.
 for(const s of lados){
   const h=relevo(p[6])
   h.linha([[14*s,1203,4],[33*s,1233,10],[60*s,1251,11],[83*s,1265,.2]],osso)
   h.ponto(40*s,1162,9,preto)
   for(const j of (s>0?[9,13]:[11,15])){
     const pe=relevo(p[j])
     for(let k=-1;k<=1;k++)pe.linha([[s*(129+33*k),64,3],[s*(130+k*36),37,13],[s*(132+k*46),12,1]],chifre)
   }
 }
 for(let i=1;i<=5;i++){
   const y=[0,567,717,837,964,1082][i]
   const placa=relevo(p[i])
   for(const d of [-31,23])placa.linha([[-65,y+d,2],[-40,y+d-16,6],[0,y+d-25,9],[40,y+d-16,6],[65,y+d,2]],osso)
 }
}

// Para carcaças metálicas usamos rebites com dois níveis de profundidade e
// lentes assentes sobre a armadura. O contorno acompanha a projeção da peça.
const aco=[0x211f35,0x434358,0x797893,0xb6c8d7]
const cobre=[0x543332,0x975f38,0xe99953,0xffd498]
function lente(h,x,y,r,cor){
   h.ponto(x,y,r,aco,.52)
   h.ponto(x,y,r*.76,cor,1.27)
}
function aro(h,x,y,rx,ry,esp,cor){
   const pts=Array.from({length:25},(_,i)=>[x+rx*cos(i*PI/12),y+ry*sin(i*PI/12)])
   h.linha(pts,cor,esp)
}
function maquinas(id,p){
 if(id===40||id===160){
   const h=relevo(p[1]), peito=relevo(p[0])
   for(const s of lados){
     const x=5+27*s
     h.linha([[x-9*s,377,1],[x,380,4],[x+10*s,378,2],[x+12*s,368,.4]],aco)
     h.ponto(x+5*s,354,3,prata)
     const braco=relevo(p[s>0?3:6]), ombro=relevo(p[s>0?2:5])
     for(let i=0;i<3;i++){
       const y=130+i*14
       braco.linha([[70*s,y],[87*s,y+3],[98*s,y+3],[118*s,y]],aco,2.6)
     }
     lente(ombro,s*89,272,7,rubi)
     for(let i=0;i<3;i++)peito.ponto(4+s*(30+i*8),259,3.3,prata)
   }
   lente(peito,6,261,13,rubi)
   return
 }
 if(id===41||id===90||id===161){
   const h=relevo(p[0]), sabre=id===90
   const liga=sabre?prata:[0x362457,0x7762c8,0x9c85fa,0xdccfff]
   for(let i=0;i<4;i++)h.ponto(4,192+i*19,3.4,prata)
   for(const s of lados){
     h.linha([[s*6,201,1],[s*21,208,3],[s*39,217,4],[s*55,230,.1]],liga)
     if(!sabre)h.linha([[s*61,224,2],[s*79,230,4],[s*99,240,5],[s*106,260,.15]],liga)
     const braco=relevo(p[s>0?2:5])
     for(let i=0;i<2;i++)braco.linha([[s*88,144+i*7],[s*100,136+i*7],[s*115,132+i*7]],prata,2)
   }
   const arma=relevo(p[6])
   if(sabre){
     arma.linha([[-126,91],[-111,96],[-93,97]],ouro,3)
   }else{
     for(let i=0;i<3;i++)arma.ponto(-126+i*14,48,3,aco)
   }
   return
 }
 if([54,64,172].includes(id)){
   const h=relevo(p[2]),liga=id===64?prata:aco
   const cor=id===64?gema:rubi
   for(const s of lados){
     for(let i=0;i<4;i++)h.ponto(s*(38+i*5),417+i*15,5.1,liga)
     h.linha([[8*s,389,1],[23*s,423,4],[37*s,456,4],[47*s,501,1]],liga)
     const punho=relevo(p[s>0?5:10]), ombro=relevo(p[s>0?4:9])
     for(let i=0;i<2;i++){
       const y=155+i*63
       punho.linha([[108*s,y],[131*s,y+2],[163*s,y+4],[201*s,y]],liga,6)
     }
     lente(ombro,s*119,319,13,cor)
     for(let i=0;i<4;i++)punho.ponto(s*(129+i*16),147,4.6,cobre)

   }
   return
 }
 if(id===76){
   const corpo=relevo(p[1]), canhao=p[3]
   // A boca do canhão fica na ponta do tubo, afastada da torre.
   canhao.tubo([[0,412,310,16],[0,415,324,19],[0,417,333,20],[0,417,337,19]],aco,{brilho:.26})
   canhao.tubo([[0,417,334,14],[0,417,338,15]],[0x281c21,0x120e1d])
   for(const s of lados){
     const rolo=relevo(p[s>0?9:11])
     for(let j=0;j<5;j++){
       const y=16+18*j
       rolo.linha([[s*121,y,3],[s*141,y,5],[s*177,y,5],[s*202,y,3]],aco)
     }
     lente(corpo,s*88,84,8,ouro)
     const municao=relevo(p[s>0?6:8])
     for(let i=0;i<3;i++)municao.ponto(s*(102+i*14),203,5,ouro)
   }
   return
 }
 if(id===84||id===98){
   // Abertura da boca entre blocos e relevo do encaixe circular de plástico.
   const transparente=id===98
   const luz=transparente?[0x658bb0,0xbcefff,0xffffff]:[0xdf7313,0xffce21,0xffff8c]
   const h=relevo(p[1]), boca=relevo(p[2])
   for(const s of lados){
     h.ponto(24*s,198,4.1,[0x863330,0x783321,0x582631])
     const mao=relevo(p[s>0?6:9])
     for(let i=0;i<3;i++)mao.ponto(s*(68+12*i),74-i*10,4,transparente?gema:prata)
     for(const [x,z] of [[25,94],[25,44],[25,-11]]){
       const y=z===94?226:269
       const pal=z===94?luz:transparente?[0xc22f52,0xffbfc9]:[0xc32621,0xff5d4c]
       p[1].tubo([[x,y-5,z,10],[x,y,z,10.7],[x,y+1,z,10],[x,y+1.4,z,8.5]],pal,{s,brilho:.31,lados:13})
     }
   }
   boca.linha([[-48,172],[-30,171],[0,171],[30,171],[48,172]],[0x8c3319,0x5c2119],1.65)
   return
 }
 if(id===92){
   const h=relevo(p[0])
   aro(h,0,168,36,33,3.6,aco)
   lente(h,0,168,13,rubi)
   for(const s of lados){
     const ombro=relevo(p[s>0?4:7]),braco=relevo(p[s>0?5:8])
     for(let i=0;i<3;i++){
       h.ponto(s*(10+i*17),293,4.8,cobre)
       const y=126+i*12
       braco.linha([[s*87,y],[s*112,y+5],[s*131,y+7],[s*161,y+9]],aco,2.9)
     }
     lente(ombro,s*120,210,14,rubi)
     const bota=relevo(p[s>0?12:15])
     bota.linha([[s*25,14],[s*51,16],[s*74,14]],aco,3.2)
   }
   return
 }
 if(id===108){
   // Rockmon é a figura de linhas verdes do disco. Conservar seu aspecto
   // de grade, dando corpo a arestas e nós em vez de lhe inventar um rosto.
   const verde=[0x176541,0x43dc70,0xb9ffd1,0xeafff3]
   const cubo=relevo(p[0]),cima=relevo(p[1])
   for(const s of lados){
     for(const [o,x,y,dy] of [[cubo,50,119,53],[cima,23,264,36]]){
       o.linha([[x*s,y,3],[x*s,y+dy,3],[x*s,y+dy*2,3]],verde)
       for(let i=0;i<=2;i++)o.ponto(x*s,y+i*dy,5,verde)
     }
     const mao=relevo(p[s>0?4:7])
     mao.linha([[s*92,122],[s*130,129],[s*169,146]],verde,3.6)
   }
   return
 }
 if(id===115){
   const h=relevo(p[4])
   for (const s of lados){
     h.linha([[s*10,338,2],[s*23,368,6],[s*27,398,6],[s*30,438,2]],aco)
     const canhao=relevo(p[s>0?6:9])
     lente(canhao,s*109,535,38,preto)
     aro(canhao,s*109,535,46,42,5,prata)
     const braco=relevo(p[s>0?13:16])
     const joelho=relevo(p[s>0?25:28])
     for(let i=0;i<3;i++){
       braco.linha([[s*187,170+i*35],[s*230,179+i*33],[s*263,188+i*33],[s*293,190+i*34]],aco,6)
       h.ponto(s*(40+i*4),367+i*13,5.4,prata)
     }
     lente(joelho,s*127,137,14,rubi)
   }
   return
 }
 if(id===122){
   const h=relevo(p[0])
   aro(h,0,202,69,70,2.2,cobre)
   for(let i=0;i<12;i++){
     const t=i*PI/6
     h.ponto(65*sin(t),202+65*cos(t),3.1,prata)
   }
   for(const s of lados){
     const d=relevo(p[s>0?1:2])
     lente(d,111*s,156,8,ouro)
     aro(d,111*s,156,23,23,2,prata)
   }
   return
 }
 const h=relevo(p[1]),barriga=relevo(p[0])
 aro(barriga,0,86,65,44,3.2,prata)
 for(const s of lados){
   for(let j=0;j<3;j++)h.ponto(s*76,241+57*j,5,aco)
   lente(barriga,s*72,164,13,ouro)
   h.linha([[60*s,334,2],[39*s,324,3],[0,316,3]],rubi)
 }
 for(let i=-2;i<=2;i++) h.linha([[20*i,229],[20*i,247],[20*i,264]],aco,2.8)
}

export function artepc(id,m,nivel,objetos){
  if([38,79,158].includes(id))return broca(id,objetos,nivel)
  if(![40,160,41,90,161,54,64,172,76,84,98,92,108,115,122,123,7,131,25,77,99,147,26,148,28,150,35,91,155,39,73,159,120,49,167,56,174,67,102,69,101,121,126,127,6,100,130,20,85,142,66,177,42,65,162,52,78,170,53,171,55,173,58,175,36,156,117,1,2,15,16,29,30,43,44,31,96,151,9,104,133,37,107,157,24,146,47,88,165,13,137,27,149].includes(id))return
  const pose=repouso(m)
  if(id===146)whamonGrande(pose)
  const p=objetos.map((o,i)=>peca(o,pose[i],nivel))
  if([1,2,15,16,29,30,43,44,31,96,151].includes(id))pequenos(id,p)
  if([9,104,133].includes(id))meramon(id===104,p)
  if([37,107,157].includes(id))bakemon(id===107,p,m)
  if([24,146].includes(id))whamon(p)
  if([47,88,165].includes(id))mono(id===88,p)
  if([13,137,27,149].includes(id))mamemon(id===27||id===149,p)
  if([6,100,130,20,85,142,66,177,36,156].includes(id))guardioes(id,p)
  if([42,65,162,52,78,170,53,171,55,173,58,175,117].includes(id))pastores(id,p)
  if([7,131,25,77,99,147,26,148,28,150,35,91,155,39,73,159,120,49,167,56,174,67,102,69,101,121,126,127].includes(id))criaturas(id,p)
  if([40,160,41,90,161,54,64,172,76,84,98,92,108,115,122,123].includes(id))maquinas(id,p)
  p.forEach(o=>o.finalizar())
}
