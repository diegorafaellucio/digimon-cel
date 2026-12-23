// As coordenadas de cada esboço vêm da pose de repouso do MMD do disco.
// A orientação das penas segue o cotovelo e o punho, inclusive no segundo
// par de asas de Phoenixmon. As faces animadas conservam o TIM e os olhos.
// Vistas em digimon-story.mtwildwood.net/digimon/{birdramon,phoenixmon,unimon}/
// e fichas das variantes em digimon.net/reference_en/.
import {atelie,ajustarOlhos} from './flora.mjs'
const {abs,sin,PI,min,max}=Math
const misturar=(a,b,t)=>a.map((x,i)=>x+(b[i]-x)*t)
const fogo=[0xb43512,0xf96615,0xffa216,0xffd845,0xffef98]
const rubro=[0xd03f12,0xf38512,0xffbd21,0xf96412]
const noite=[0x171329,0x282134,0x423649,0x5b455e,0x282334]
const ouro=[0xaa5d17,0xf0ad29,0xffdf64,0xfff6be]
const cetim=[0xadaced,0xf1f2ff,0xfffcf5,0xdfebff]
const neve=[0x716f93,0xb7c1dc,0xe5ebfa,0xffffff]
const osso=[0x9c7567,0xfee8cc,0xfffcf8,0xf9efff]
const sempre=()=>true

// Uma seção achatada com vinco forma a lâmina. O côncavo da nervura e as
// coberturas curtas são vistos tanto do dorso como do ventre da ave.
function pena(p,s,a,b,l,cor,eixo=[1,0,0],arco=[0,9,0],chama=false){
  const q=(t,r,d)=>[...misturar(a,b,t).map((v,i)=>v+arco[i]*sin(t*PI)),r,d]
  const o={espelho:s,eixo,passos:7,lados:8,vinco:.54}
  p.curva([q(0,l*.49,l*.32),q(.29,l,l*.39),q(.62,l*.88,l*.29),q(.86,l*.38,l*.17),[...b,.14]],cor,o)
  if(chama){
    const ponta=q(.91,.13,.1),anel=q(.7,l*.3,l*.14)
    for(let i=0;i<3;i++){
      ponta[i]+=eixo[i]*l*.83
      anel[i]+=eixo[i]*l*.55
    }
    p.curva([q(.4,l*.35,l*.15),anel,ponta],cor,{...o,passos:4,lados:6})
  }
}
function asa(peca,s,i,a,b,c,d,e,f,pontas,paleta,cobertura,chama){
  const cor=chama?fogo:paleta
  for(const [idx,ini,fim,atras1,atras2,n]of [[i,a,b,d,e,5],[i+1,b,c,e,f,6]]){
    const p=peca(idx)
    const eixo=[.92,(fim[1]-ini[1])/105,(fim[2]-ini[2])/129]
    p.curva([[...misturar(ini,fim,-.11),6],[...ini,14],[...misturar(ini,fim,.46),13],[...fim,13],[...misturar(ini,fim,1.1),4]],cobertura,{espelho:s,eixo:[0,1,0]})
    for(let k=0;k<n;k++){
      const t=k/(n-1),l=idx===i?14:16
      const r=misturar(ini,fim,t),q=misturar(atras1,atras2,t)
      q[2]+=9*sin(k*4.13)
      const u=misturar(r,q,.56)
      u[1]+=11;u[0]+=5
      pena(p,s,r,q,l,k%2?paleta:cor,eixo,[0,8,-6],chama&&k%2===1)
      pena(p,s,r,u,l*.96,cobertura,eixo,[0,12,0])
      // Ombro arredondado e recoberto, sem cilindro exposto na frente.
      const v=misturar(r,q,.33)
      v[0]+=17;v[1]-=18
      pena(p,s,[r[0]-5,r[1]+10,r[2]+6],v,18,k%2?cobertura:paleta,eixo,[3,-3,24])
    }
    p.fim()
  }
  const p=peca(i+2),l=pontas.length
  const ref=misturar(c,pontas[0],.48)
  const eixo=i>=10?[0,-.54,.85]:[0,.13,1]
  p.curva([[...c,14],[...misturar(c,ref,.4),12],[...ref,8],[...misturar(c,pontas[0],.78),.3]],cobertura,{espelho:s,eixo})
  for(let j=0;j<l;j++){
    const t=j/(l-1)
    const r=misturar(c,f,t*.84),fim=pontas[j],q=misturar(r,fim,.61)
    q[0]+=14
    pena(p,s,r,fim,22-j*.55,j%2?paleta:cor,eixo,[12,7,-5],chama)
    pena(p,s,r,q,20-j*.35,cobertura,eixo,[13,1,0])
    if(j%2===0){
      const u=misturar(r,fim,.38)
      u[0]-=12
      pena(p,s,r,u,19,paleta,eixo,[-9,-8,0])
    }
  }
  p.fim()
}
function planar(peca,fenix,escuro){
  const cor=fenix?[0xb46527,0xf6c966,0xffe998,0xffffd6]:escuro?noite:rubro
  const cob=fenix?ouro:escuro?[0x312639,0x504358,0x413955]:[0xa83414,0xfc7110,0xffb41f]
  for(const s of [-1,1]){
    const i=s>0?4:7
    if(fenix){
      asa(peca,s,i,[46,318,-11],[111,350,-38],[218,339,-9],
        [32,325,-116],[121,377,-179],[217,368,-154],
        [[356,40,1],[359,63,-38],[351,78,-79],[339,105,-113],[333,137,-144],[320,179,-169],[299,218,-192],[272,266,-195]],cor,cob,false)
      asa(peca,s,i+6,[43,298,-50],[76,305,-112],[162,271,-158],
        [4,323,-136],[30,351,-208],[138,365,-237],
        [[227,89,-449],[231,123,-446],[220,161,-437],[212,201,-426],[201,238,-411],[182,273,-396],[177,310,-365],[155,342,-309]],cor,cob,false)
    }else{
      asa(peca,s,i,[52,323,10],[124,339,-22],[222,334,6],
        [31,312,-118],[139,343,-175],[226,344,-144],
        [[333,72,54],[347,76,20],[338,84,-16],[339,106,-46],[328,119,-78],[319,133,-102],[300,164,-139],[280,206,-161],[256,254,-172]],cor,cob,!escuro)
    }
    const torso=peca(fenix?(s>0?16:18):(s>0?14:18),sempre)
    for(let j=0;j<4;j++){
      const x=fenix?57:66
      pena(torso,s,[x-17,246,-44+j*14],[x+j*2,211+j*9,-119+j*18],14,cob,[0,1,0],[8,0,4])
    }
    torso.fim()
  }
}
function garra(p,s,a,b,c,r,pele,unha){
  const q=misturar(a,b,.54)
  q[1]+=6
  const o={espelho:s,passos:7,lados:10}
  p.curva([[...a,r*.76],[...q,r],[...misturar(q,b,.72),r*1.09],[...b,r*.88]],pele,o)
  const t=misturar(b,c,.53)
  t[2]+=8
  p.curva([[...misturar(b,a,.14),r*.76],[...b,r*.87],[...t,r*.55],[...c,.17]],unha,{...o,brilho:.23})
}
function pes(peca,fenix){
  const pele=fenix?[0x982b40,0xf17973,0xbc3441,0xf59784]:[0xc27546,0xfdd89c,0xe9a876,0xffca98]
  const unha=fenix?[0x673029,0xd65a16,0xffab22]:[0x736072,0xc2bece,0xfffcf7]
  for(const s of [-1,1]){
    if(fenix){
      const p=peca(s>0?17:19)
      p.curva([[46,198,-77,9],[46,170,-88,14],[46,140,-92,17],[46,126,-87,11]],pele,{espelho:s})
      for(const j of [-1,1]){
        garra(p,s,[46+j*7,145,-83],[46+j*24,110,-41],[46+j*39,75,-21],14,pele,unha)
      }
      garra(p,s,[46,151,-89],[46,140,-109],[46,133,-140],12,pele,unha)
      p.fim()
    }else{
      const i=s>0?15:19
      const tornozelo=peca(i),pe=peca(i+1),g=peca(i+2)
      tornozelo.curva([[46,219,-39,17],[45,192,-41,13],[45,173,-34,13],[45,158,-33,16]],pele,{espelho:s})
      pe.curva([[45,160,-57,12,9],[45,160,-46,22,14],[45,155,-30,24,14],[45,151,-19,15,10]],pele,{espelho:s})
      for(const j of [-1,1])garra(pe,s,[45+j*8,155,-43],[45+j*20,163,-71],[45+j*33,161,-101],11,pele,unha)
      for(const j of [-1,0,1]){
        garra(g,s,[45+j*14,155,-24],[45+j*30,108+5*abs(j),-3],[45+j*44,61+7*abs(j),-14],12,pele,unha)
      }
      tornozelo.fim();pe.fim();g.fim()
    }
  }
}
function drago(peca,escuro){
  const paleta=escuro?noite:fogo,cor=escuro?[0x191528,0x41334e,0x665470,0x282338]:rubro
  // Remoção das lâminas alfa da crista e dos cones de três faces. Dentes
  // superiores e inferiores ficam em juntas distintas ao abrir a boca.
  const topo=peca(2,f=>!f.some(q=>q.y>380||q.y<249||abs(q.x)>52))
  const maxilar=peca(3,f=>!f.some(q=>q.z>279))
  for(const s of [-1,1]){
    const o={espelho:s}
    topo.curva([[31,336,128,13],[40,367,119,14,19],[45,404,82,11,15],[63,432,44,13,12],[53,454,2,9,12],[60,477,-27,5,5],[45,501,-65,.17]],paleta,{...o,vinco:.54,passos:23})
    for(const [x,y,z,X,Y,Z,l]of [
      [35,341,139,64,389,92,13],[45,376,109,35,433,80,9],[43,395,94,76,435,42,8],
      [55,426,53,37,464,24,9],[60,434,28,79,464,5,7],[55,460,-3,72,492,-33,5],
      [59,472,-22,47,503,-42,4],[29,325,171,57,370,125,12],[39,309,163,54,331,91,14],
      [36,297,159,58,305,113,14],[37,293,165,46,274,116,11]
    ])pena(topo,s,[x,y,z],[X,Y,Z],l,y>362?paleta:cor,[1,0,0],[2,6,0])
    // Narina escura encaixada em relevo.
    topo.curva([[11,301,256,.4],[13,298,260,3.6,2.8],[14,292,267,1.4]], [0x6a3730,0x452030,0x9e5341],o)
    for(const [x,y,z,X,Y,Z,l]of [[13,266,261,21,236,286,11],[28,272,250,48,244,265,11],[34,278,233,55,255,230,9]]){
      topo.curva([[x,y,z,l],[x+3,y-7,z+6,l],[.5*(X+x)+4,.5*(y+Y)-3,.5*(z+Z)+2,l*.64],[X,Y,Z,.17]],osso,{...o,brilho:.17})
    }
    maxilar.curva([[19,249,246,10],[24,255,257,10],[32,268,277,7],[33,287,293,.1]],osso,{...o,brilho:.17})
  }
  maxilar.curva([[0,244,255,11],[0,252,270,11],[0,265,293,6],[0,284,303,.18]],osso,{brilho:.17})
  topo.fim();maxilar.fim()
  // Fogo e fuligem em leques sobre os três segmentos móveis da cauda.
  const nos=[[0,232,-85],[0,231,-200],[0,283,-282],[0,365,-344]]
  for(let j=0;j<3;j++){
    const p=peca(11+j),a=nos[j],b=nos[j+1]
    const q=(t,r,d)=>[...misturar(a,b,t),r,d]
    p.curva([q(-.07,14,8),q(.18,20,12),q(.65,17,10),q(1.08,j<2?11:.15,j<2?7:.1)],cor,{vinco:.5})
    for(const s of [-1,1]){
      for(const [t,w,d,h]of [[.13,27,.57,15],[.45,23,.55,8],[.64,13,.48,17]]){
        const ini=misturar(a,b,t),fim=misturar(a,b,t+d)
        ini[0]=7;fim[0]=w;fim[1]+=h
        pena(p,s,ini,fim,11,paleta,[1,0,0],[5,10,6],true)
      }
    }
    p.fim()
  }
}
function fenixReal(peca){
  const topo=peca(2,f=>!f.some(q=>q.z<129||q.z>277))
  const arco=[0xe4861a,0xffde58,0xf54432,0x683878,0x203c8e,0x3484db]
  const bico=[0x863e19,0xcc6413,0xfa9518,0xffb324,0xcf5e0d]
  // Tampa arredondada e gancho. O maxilar inferior continua independente.
  topo.curva([[0,350,204,33,16],[0,345,234,38,33],[0,335,265,31,36],[0,321,285,25,28],[0,292,295,15,14],[0,270,289,.35]],bico,{passos:19,lados:24,brilho:.24})
  for(const s of [-1,1]){
    topo.curva([[16,372,257,1],[18,367,265,4,2],[18,361,271,.45]],[0x803216,0x482133,0xac5515],{espelho:s})
    for(const [x,y,z,X,Y,Z,w]of [
      [7,392,147,14,494,31,12],[23,389,144,48,479,47,14],[32,386,146,79,450,58,14],
      [41,376,144,92,418,50,13],[45,364,145,101,387,59,14],[48,353,148,100,354,65,13],
      [46,338,148,100,325,84,12],[48,328,147,90,298,111,10],[40,321,153,63,280,121,9]
    ]){
      const eixo=x<32?[1,0,0]:[0,1,0]
      pena(topo,s,[x,y,z],[X,Y,Z],w,arco,eixo,[6,10,-2])
      pena(topo,s,[x,y,z+3],misturar([x+12,y,z+15],[X,Y,Z],.54),w*.75,ouro,eixo,[7,4,0])
    }
  }
  topo.fim()
  const torso=peca(0,f=>!f.some(p=>p.y>365)),cauda=peca(20)
  for(const s of [-1,1]){
    for(let j=0;j<6;j++){
      pena(torso,s,[9,328,-j*16],[25+j*3,410-j*12,-55-j*15],14,arco,[1,0,0],[2,8,2])
    }
    for(let j=0;j<6;j++){
      const d=j*15
      pena(cauda,s,[j*2.9,258,-80],[5+d,232-j*10,-329+j*4],24,ouro,[1,0,0],[0,35,0])
      pena(cauda,s,[j*2.9,246,-80],[4+d,106+j*10,-239-j*4],24,ouro,[1,0,0],[0,-15,4])
    }
  }
  torso.fim();cauda.fim()
  // Correntes em elos losangulares com faces metálicas, não cartões alfa.
  for(const [idx,s,a,b,c]of [
    [21,1,[4,252,-104],[98,246,-272],[217,140,-456]],
    [23,1,[0,260,-102],[42,258,-295],[91,152,-509]],
    [25,-1,[0,255,-103],[42,254,-295],[91,146,-509]],
    [27,-1,[4,245,-98],[98,241,-272],[217,134,-456]]
  ]){
    for(const [i,ini,fim,n]of [[idx,a,b,3],[idx+1,b,c,4]]){
      const p=peca(i)
      const dx=fim[0]-ini[0],dz=fim[2]-ini[2],d=Math.hypot(dx,dz)
      for(let j=0;j<n;j++){
        const q=(t,h)=>{const v=misturar(ini,fim,(j+t)/n);v[0]-=dz*h/d;v[2]+=dx*h/d;return v}
        const largura=i===idx?14:18
        for(const k of [-1,1]){
          p.curva([[...q(-.04,0),3.7],[...q(.41,k*largura),4.7],[...q(.55,k*largura),4.7],[...q(1.04,0),3.8]],i===idx?ouro:[0x9f2b29,0xff7241,0xffa459,0xbd3825],{espelho:s,eixo:[0,1,0],brilho:.38,lados:6,passos:7})
        }
      }
      p.fim()
    }
  }
}
function asasEquinas(peca,s){
  const p=peca(s>0?4:5)
  p.curva([[30,258,25,11],[51,282,22,20],[82,341,13,19],[106,380,-5,12],[130,414,-26,5]],neve,{espelho:s,eixo:[0,0,1]})
  const pontas=[[170,495,-54],[169,465,-73],[157,437,-96],[150,408,-105],[139,375,-119],[129,344,-124],[112,316,-120],[96,291,-111],[81,267,-94],[63,248,-66]]
  for(let j=0;j<pontas.length;j++){
    const a=[95-6*j,365-11*j,7-j*3],b=pontas[j]
    const eixo=[0,.3+.055*j,1]
    pena(p,s,a,b,19-j*.46,j%2?neve:[0x8884aa,0xbfcce3,0xfafaff,0xf2f7ff],eixo,[6,12,10])
    // Coberturas dos dois lados das rêmiges.
    for(const k of [-1,1]){
      const q=misturar(a,b,.49)
      q[0]+=k*10
      pena(p,s,[a[0]-.5,a[1]-10,a[2]+4],q,14,k===1?cetim:neve,eixo,[k*10,7,5])
    }
  }
  for(let j=0;j<5;j++){
    const a=[40+j*10,265+j*17,26-j*3]
    pena(p,s,a,[a[0]+37,a[1]+33,a[2]-17],14,cetim,[0,0,1],[12,2,6])
  }
  p.fim()
}
function cavalo(peca,zebra){
  const crina=zebra?[0x4d1930,0x93232a,0xd6432b,0xfb7642]:[0xb75722,0xffa02d,0xffd44c,0xfff69a]
  const aco=[0x191c2c,0x454855,0x827e87,0x3c4050]
  const visor=zebra?[0x9d111c,0xff3a2a,0xff8071,0xff3626]:[0x0087de,0x00deff,0xb5fffe,0x6ef5ff]
  const elmo=zebra?aco:[0x712039,0xaf2239,0xff6365,0xa82737]
  const cabeca=peca(2,f=>!f.some(p=>p.y>382))
  const pesco=peca(1,f=>!f.some(p=>p.y>372||p.z<28))
  // Testa, chifre cônico dividido em anéis e visor luminoso.
  cabeca.curva([[0,341,181,12],[0,358,198,11],[0,396,232,6],[0,450,270,.19]],elmo,{brilho:.32,lados:18})
  for(const t of [0,.18,.33,.47]){
    const y=350+100*t,z=190+t*82,l=13*(1-t)
    cabeca.curva([[0,y-1,z-1,l-1],[0,y+1,z+1,l],[0,y+4,z+4,l-1]],elmo,{brilho:.33,lados:18,passos:3})
  }
  for(const s of [-1,1]){
    const o={espelho:s}
    cabeca.curva([[28,339,137,9,12],[41,362,139,9,14],[61,393,137,7,14],[79,421,135,4,7],[90,444,133,.2]],
      [...cetim,crina[2]],{...o,eixo:[0,0,1],vinco:.38})
    cabeca.curva([[39,356,149,.15],[56,387,150,5,2.6],[80,427,142,.13]],zebra?[0x5a2636,0xff9782,0x9b2b2b]:[0xd59fa3,0xffccaf,0xffd967],o)
    const vidro=[[41,328,142,3.8,4],[39,333,160,5.2,5],[30,333,184,5.2,5],[12,330,198,4.1,5],[0,328,202,4.2,5]]
    const perfil={...o,eixo:[0,1,0],brilho:.44,lados:12,passos:14}
    cabeca.curva(vidro.map(([x,y,z,l,w])=>[x*.97,y,z-1,l+2.7,w+.5]),[0x272337,0x311727],perfil)
    cabeca.curva(vidro,visor,perfil)
    // Narinas e dobradiças do maxilar permanecem no atlas da máscara.
    // Mecanismo redondo na lateral do capacete.
    cabeca.curva([[38,314,135,11],[45,314,135,11],[48,314,135,8]],elmo,{...o,eixo:[0,0,1],brilho:.42})
    cabeca.curva([[47,314,135,5],[50,314,135,4]],aco,{...o,eixo:[0,0,1],brilho:.3})
    for(let j=0;j<7;j++){
      const r=[5,348-j*10.5,103-j*11]
      const t=[9+4*sin(j*2),417-j*13,86-j*12]
      pena(pesco,s,r,t,14,crina,[0,0,1],[6,6,5])
      if(j%2===0)pena(pesco,s,[12,r[1]-4,r[2]],[22,t[1]-26,t[2]-7],10,crina,[0,0,1],[4,10,3])
    }
    pena(cabeca,s,[8,354,135],[7,431,157],16,crina,[0,0,1],[5,9,11])
    pena(cabeca,s,[10,355,116],[13,416,105],14,crina,[0,0,1],[9,0,7])
    if(!zebra)asasEquinas(peca,s)
    // ShimaUnimon não possui asas visíveis no atlas original.
    for(const [i,cx,z]of [[s>0?9:13,36,0],[s>0?18:22,35,-175]]){
      const casco=peca(i),perna=peca(i-1,f=>!f.some(p=>p.z<z+17))
      const base={...o,eixo:[1,0,0],lados:20,passos:10,piso:true}
      for(const h of [0,17,31]){
        perna.curva([[cx,56+h,z+40,7,8],[cx,64+h,z+25,6.5,10],[cx,73+h,z+7,4,7],[cx,86+h,z,.22]],crina,{...o,vinco:.4})
      }
      casco.curva([[cx,17,z+65,22,25],[cx,28,z+61,22,24],[cx,45,z+54,17,18],[cx,57,z+53,11,12]],neve,base)
      casco.curva([[cx,1,z+71,24,30],[cx,5,z+71,25,31],[cx,18,z+68,23,28],[cx,25,z+64,20,25]],aco,{...base,brilho:.21})
      for(const k of [-1,0,1]){
        const x=cx+17*k,d=z+98-abs(k)*8
        casco.curva([[x,12,d-6,4],[x,12,d,5.5],[x+k*3,12,d+5,2.6]],[0x626879,0xd1e1ef,0x858999],{...o,brilho:.4,lados:10,passos:5})
      }
      perna.fim();casco.fim()
    }
  }
  cabeca.fim();pesco.fim()
  const raiz=peca(23),cauda=peca(24)
  raiz.curva([[0,242,-117,10],[0,237,-141,13],[0,207,-146,15]],crina)
  for(let j=-3;j<=3;j++){
    const h=abs(j)
    cauda.curva([[j*2,217,-145,6],[j*3,186,-157+h*4,10,13],[j*5,148,-165+h*4,11,12],[j*5,114+h*5,-165,7,8],[j*4,84+12*h,-176-j*4,.21]],crina,{vinco:.47,passos:12})
  }
  raiz.fim();cauda.fim()
}
export function alados(id,m,nivel,objetos){
  const peca=atelie(m,nivel,objetos)
  if([21,143,106,59].includes(id)){
    const fenix=id===59,escuro=id===106
    planar(peca,fenix,escuro)
    pes(peca,fenix)
    const iris=fenix||escuro?[0x4e1731,0xc3370f,0xff6b16,0xffdb5a]:[0x180d51,0x243ebb,0x119cff,0xaaf9ff]
    ajustarOlhos(objetos,m,2,1.08,1.09,.05,.16,.19,iris)
    if(fenix)fenixReal(peca)
    else drago(peca,escuro)
  }else if([33,153,75].includes(id))cavalo(peca,id===75)
}
