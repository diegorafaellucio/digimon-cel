// Coordenadas dos pivôs originais dos MMD em repouso. Paletas do disco,
// proporções revisadas com as vistas de Penmon e Muchomon da enciclopédia
// de Time Stranger e as fichas de Cockatrimon e Akatorimon do Digimon Web.
import {atelie,ajustarOlhos} from './flora.mjs'
const {abs,min,max,floor}=Math
const rgb=c=>[(c>>16)/255,((c>>8)&255)/255,(c&255)/255]
const mix=(a,b,t)=>a.map((v,i)=>v+(b[i]-v)*min(1,max(0,t)))
const grad=(cores,t)=>{
  const f=min(1,max(0,t))*(cores.length-1),i=min(floor(f),cores.length-2)
  return mix(rgb(cores[i]),rgb(cores[i+1]),f-i)
}
const ouro=[0xcb6425,0xffae22,0xffdb47,0xffb229]
const carvao=[0x292133,0x474254,0x30293c,0x15152b]
const coral=[0xad3041,0xff6c51,0xff9671,0xf05145]
const sempre=()=>true
function pinguim(peca,r,nivel){
  const plumagem=r?[0xb72835,0xe53537,0xf44a39]:[0x352599,0x4730ba,0x5c46d3]
  const branco=r?[0xf0a74c,0xffe588,0xfff7aa]:[0xbcb9ef,0xfff7fd,0xfffefe]
  const garras=r?carvao:coral, pes=r?carvao:ouro
  const corpo=peca(0)
  nivel=min(2,max(0,nivel))
  // Quatro chevrons no peito e as estrias das laterais.
  corpo.curva([[0,10,-6,27,29],[0,24,-6,66,72],[0,56,-6,90,100],[0,85,-6,93,103],
    [0,119,-6,82,86],[0,149,-6,64,69],[0,168,-6,53,57],[0,184,-6,29,34]],(t,u,v,q)=>{
    const a=abs(u),h=q.y, faixa=h-abs(q.x)*.53
    const roxo=grad(plumagem,t),claro=grad(branco,t*1.6)
    let cor=min((-v-.19-.068*Math.cos(h*.232))*6,(165-h-abs(q.x)*.15)*.45)
    for(const [y,w] of [[37,10],[68,8.5],[96,6.8],[119,4.7]]){
      cor=min(cor,.35*(abs(faixa-y)-w+19*a*a))
    }
    const riscas=1.78+Math.cos((h+a*29)*.276)*2.35-2.8*(a-.7)
    cor=min(cor,max((.702-a)*15,riscas))
    return mix(roxo,claro,cor+.41)
  },{passos:66+42*nivel,lados:84+48*nivel,ajuste:(q,t,u,v)=>{
    q.z+=4*t*t-10*Math.max(0,v)**2*Math.sin(Math.PI*t)
  }})
  corpo.fim()
  peca(1,sempre).fim()
  const superior=peca(2),inferior=peca(3)
  const achatar=s=>(q,t,u,v,c)=>{if(v*s<0)q.y=c.y+(q.y-c.y)*.085}
  superior.curva([[0,186,56,28,33],[0,190,69,24,28],[0,192,86,18,23],[0,194,103,17,19],[0,194,116,9,10],[0,192,121,.6]],
    (t,u,v)=>mix(grad(ouro,t),grad(r?[0xed8634,0xffd354,0xffdd78]:[0x161228,0x363249,0x161528],t),(t-.23)*23),{ajuste:achatar(1),brilho:.22,lados:28,passos:17})
  inferior.curva([[0,183,59,24,18],[0,186,75,21,19],[0,188,96,17,10],[0,190,110,11,6],[0,191,117,.5]],ouro,{ajuste:achatar(-1),brilho:.14,lados:20})
  for(const s of [-1,1]){
    const o={espelho:s}
    superior.curva([[9,209,84,.3],[10,210.9,87,2,1.35],[10,210,92,.2]],[0x171225,0x0f0c15],o)
    const a=peca(s>0?4:6),b=peca(s>0?5:7)
    a.curva([[20,220,41,6,3],[25,233,28,10,5],[41,257,-7,15,7],[36,250,-33,15,6],[35,244,-52,13,5]],plumagem,{...o,vinco:.25})
    b.curva([[35,244,-46,14,6],[43,254,-64,16,7],[57,266,-84,15,7],[55,250,-104,9,4],[51,219,-125,.15]],
      (t,u,v)=>mix(grad(plumagem,t),grad(branco,t),(t+.10*u*u-.31)*32),{...o,vinco:.28,passos:20})
    a.fim();b.fim()
    const raiz=peca(s>0?8:11),meio=peca(s>0?9:12),mao=peca(s>0?10:13)
    const asa={...o,eixo:[0,0,1]}
    // Fieira de plumas curvas cobre a articulação sem soldar os pivôs.
    for(const j of [-1,0,1]){
      const z=j*17+2
      raiz.curva([[60,160,z,6],[69,143,z,12,8],[78,126,z,11,6],[85,116+4*abs(j),z,.19]],plumagem,{...asa,vinco:.39})
      meio.curva([[79,124,z,5],[88,114,z,13,9],[102,100,z,12,8],[115,95-5*abs(j),z,.23]],plumagem,{...asa,vinco:.33})
    }
    raiz.curva([[49,178,3,7,4],[58,167,4,21,13],[69,136,2,29,12],[73,121,1,20,8]],plumagem,asa)
    meio.curva([[67,148,3,14,6],[70,136,1,28,12],[82,111,-1,33,11],[99,94,-3,33,13],[105,84,-3,23,7]],plumagem,asa)
    mao.curva([[86,106,-3,16,6],[99,95,-3,34,13],[117,81,-3,31,16],[125,71,-4,25,9]],plumagem,asa)
    for(let i=-1;i<=1;i++){
      const z=i*22-4,d=3*abs(i)
      mao.curva([[114,86,z,6],[123,77,z,11,9],[129,68,z,8,7]],plumagem,asa)
      mao.curva([[123,76,z,7],[129,70,z,7],[140-d,61,z,4],[147-d,53,z,.25]],garras,{...asa,brilho:.24})
    }
    raiz.fim();meio.fim();mao.fim()
    const calcanhar=peca(s>0?14:16),pe=peca(s>0?15:17)
    calcanhar.curva([[52,13,-39,2],[52,14,-23,20,15],[50,11,5,23,11]],pes,{...o,piso:true})
    pe.curva([[50,10,-7,14,10],[48,11,8,23,11],[40,7,39,32,8],[40,5,48,27,5]],pes,{...o,piso:true})
    for(const [x,z,x2,z2]of [[35,4,15,43],[48,7,38,51],[63,7,63,52]]){
      const fim=x2+(x2-x)*.35
      pe.curva([[x,10,z,10],[.5*(x+x2),11,.5*(z+z2),10,12],[x2,10,z2,10,11],[x2,10,z2+5,7]],pes,{...o,piso:true})
      pe.curva([[x2,11,z2-4,7],[x2,11,z2+3,8],[fim,7,z2+12,5],[fim,1,z2+18,.23]],garras,{...o,piso:true,brilho:.21})
    }
    calcanhar.fim();pe.fim()
  }
  superior.fim();inferior.fim()
}

const marfim=[0xeab868,0xffe192,0xfff4ce,0xfffdf2]
const seda=[0xd09e67,0xffeabb,0xfff9de]
const rubi=[0x831831,0xc52628,0xee4a31,0xab152d]
function leque(peca,r){
  const cauda=peca(18)
  // Penas do leque, com raque, olho e losango dourado.
  const desenho=(t,u,v)=>{
    const a=abs(u)
    const haste=mix(grad(r?[0xd54b29,0xffaa36,0xfff397,0xfff4db]:[0xbc85ce,0xe6b8ff,0xffebac,0xfff6dc],t*1.65),rgb(0xfff9e9),(.073-a)*12)
    const ponta=mix(grad([0x7f2130,0xb43822,0xce572d,0xb02f1a],t),grad([0xe17327,0xffcc3e,0xffed84],(t-.70)*4),(t-.724-.130*a)*38)
    const mancha=Math.hypot(u*2.27,(t-.506)*20)
    const olho=mix(rgb(0x2d2440),rgb(0xfcba43),(mancha-.88)*7)
    const centro=mix(olho,haste,(mancha-1.25)*6)
    return mix(centro,ponta,(t-.645-.095*a)*36)
  }
  for(const [x,y,z,b,h] of [[0,392,-195,0,169],[84,357,-198,15,166],[150,310,-207,25,162],[189,238,-202,33,154],[197,172,-192,38,143],[197,113,-181,39,134]]){
    for(const s of x?[-1,1]:[1]){
      const dx=x-b,dy=y-h
      const pt=(t,w,d,e=0)=>[b+t*dx,h+t*dy+e,-49+t*(z+49)+17*Math.sin(t*3.14),w,d]
      const p={eixo:[dy,-dx,0],espelho:s,vinco:.38}
      cauda.curva([pt(0,10,6),pt(.19,14,7),pt(.38,21,8),pt(.57,27,8),pt(.72,24,7),pt(.86,10,4),pt(1,.15,.1)],desenho,{...p,passos:61,lados:34})
      // Duas barbas soltas, a favor do fluxo da pena.
      for(const k of [1,-1]){
        const ponto=(t,l,w)=>{const a=pt(t,w,w*.55);a[0]+=k*dy*l/220;a[1]-=k*dx*l/220;return a}
        cauda.curva([ponto(.47,11,5),ponto(.61,25,6),ponto(.74,31,.2)],(t,u)=>desenho(.47+t*.27,.91,0),{...p,passos:4,lados:6})
      }
    }
  }
  cauda.fim()
}
function galo(peca,r){
  const crista=r?[0x901927,0xd43420,0xfa6232]:[0x211b35,0x3a3549,0x41364c]
  const ponta=r?[0xffc42a,0xffea74]:[0x52246a,0x773395]
  const cabeca=peca(2,f=>!f.some(p=>p.y>339||p.z<0))
  // Cada pena da crista tem seu próprio arco e inclinação.
  for(const [y,z,Y,Z,x,h] of [[313,90,404,153,0,17],[323,75,422,77,0,19],[317,54,401,6,0,18],[302,40,349,-35,0,17],[281,37,270,-22,0,13]]){
    const pt=(t,w,a)=>[x*t,y+(Y-y)*t+10*Math.sin(t*3.14),z+(Z-z)*t,w,a]
    cabeca.curva([pt(0,8,10),pt(.22,12,h),pt(.57,10,h*.86),pt(.83,6,h*.53),pt(1,.2,.3)],(t,u,v)=>mix(grad(crista,t),grad(ponta,t),(t-.73+.14*abs(v))*32),{passos:16,vinco:.29})
  }
  // Narinas no bico curvo original.
  for(const s of [-1,1])cabeca.curva([[16,298,127,1],[17,299,133,3,1.4],[18,298,138,.3]],[0x9e521f,0x603023,0xc97126],{espelho:s})
  cabeca.fim()
  const peito=peca(0,sempre),barba=peca(3,sempre),papo=r?rubi:marfim
  peca(1,sempre).fim()
  barba.curva([[0,248,91,17,9],[0,225,110,23,12],[0,202,113,20,16],[0,175,106,11,8],[0,150,95,.25]],papo,{vinco:.7})
  for(const s of [-1,1]){
    const o={espelho:s}
    for(const [x,z,y]of [[13,107,164],[23,94,170],[30,78,182]]){
      barba.curva([[x*.55,247,93,6],[x,219,z,12],[x+2,196,z+5,12,9],[x-4,y,z-9,.2]],papo,{...o,vinco:.7})
    }
    for(let j=0;j<3;j++){
      const z=51-j*26
      peito.curva([[36,165,z,10],[46+j*5,146,z,14,10],[46+j*4,124,z-5,12,8],[43+j*5,112-j*6,z-15,.17]],seda,{...o,eixo:[0,0,1],vinco:.55})
    }
    const raiz=peca(s>0?4:7),braco=peca(s>0?5:8),asa=peca(s>0?6:9)
    raiz.curva([[34,181,17,10,15],[47,189,35,15,26],[57,197,53,14,24],[64,212,67,10,12],[66,215,69,4,6]],seda,o)
    braco.curva([[57,213,70,6,9],[62,206,60,13,21],[70,187,33,15,31],[72,179,11,13,25],[75,176,-5,7,16]],marfim,o)
    braco.curva([[60,218,66,6],[68,205,78,13,9],[77,191,94,8,6],[85,173,105,.3]],marfim,{...o,vinco:.44})
    const pluma=(t,u)=>mix(grad(marfim,t*1.4),grad(r?rubi:[0xcf93ed,0xf9cbff,0xbd82de],(t-.67)*3),(t-.69+.1*u*u)*26)
    // Fileiras de penas primárias, secundárias e coberturas.
    for(const [x,y,z,w]of [[118,169,-110,17],[127,143,-102,18],[136,121,-82,18],[141,101,-54,18],[139,87,-21,18],[126,89,10,16],[105,107,34,14]]){
      const pt=(t,d)=>[67+(x-67)*t,198+(y-198)*t-8*Math.sin(t*3.14),8+(z-8)*t,d,d*.49]
      const ajustes={...o,eixo:[0,-(z-8),y-198],vinco:.48}
      asa.curva([pt(0,12),pt(.35,w),pt(.63,w),pt(.85,w*.56),pt(1,.25)],pluma,{...ajustes,passos:15})
      const ponta=pt(.68,.14)
      ponta[0]+=10
      asa.curva([[68,202,8,9],[84,181,z*.22+7,14,10],[82+x*.23,y*.45+103,z*.45+4,13,9],ponta],marfim,ajustes)
    }
    for(let j=0;j<3;j++){
      const z=64-j*17
      braco.curva([[65,214,z,8],[74,191,z,14,9],[83,169,z+5,14,8],[98,140-j*3,z-4,.2]],marfim,{...o,eixo:[0,0,1],vinco:.4})
    }
    raiz.fim();braco.fim();asa.fim()
    const pe=peca(s>0?13:17),unha=r?coral:carvao
    const escama=r?[0x453440,0x86766a,0x675c54]:[0xc8752d,0xffcb62,0xe4a447]
    for(const [x,z,X,Z,p,q]of [[32,23,25,81,23,111],[47,24,57,81,65,113],[60,19,90,74,105,98],[70,10,107,40,131,57]]){
      const pt=(t,y,w,d)=>[x+t*(X-x),y,z+t*(Z-z),w,d]
      pe.curva([pt(-.21,14,9,10),pt(0,13,11,13),pt(.42,11,10,12),pt(.75,13,12,14),pt(.90,15,13,15),pt(1.04,12,11,12)],(t,u,v)=>grad(escama,.5+.24*Math.cos(t*22)),{...o,piso:true,passos:15})
      pe.curva([pt(.90,15,11,11),[X,15,Z,12,13],[(p+X)/2,12,(q+Z)/2,8,9],[p,1,q,.3]],unha,{...o,piso:true,brilho:.21})
    }
    pe.fim()
  }
  peito.fim();barba.fim()
  leque(peca,r)
}

export function aves(id,m,nivel,objetos){
  const peca=atelie(m,nivel,objetos)
  if([57,176,93].includes(id)){
    ajustarOlhos(objetos,m,1,1.07,1.08,.11,.39,.61,[0x662337,0xd75118,0xff9d08,0xffed67])
    pinguim(peca,id===93,nivel)
  }else if([50,168,95].includes(id)){
    ajustarOlhos(objetos,m,2,1.04,1.08,.07,.38,.29,[0x462036,0xaa3115,0xff6d16,0xffcf38])
    galo(peca,id===95)
  }
}
