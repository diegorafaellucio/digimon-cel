// Bebês do disco US. As proporções, articulações e expressões seguem o
// primeiro quadro e as trocas de TIM dos oito MMDs. Galerias em
// referencias.json (Time Stranger e, para Yuramon, Digimon Encyclopedia).
// A pelagem, os sulcos do chifre, as folhas e os olhos são superfícies
// paramétricas originais, sem texturas externas ou alteração do esqueleto.
import { animacao } from './malha.mjs'

const {cos,sin,PI,hypot,abs,max,min,sqrt,exp}=Math, tau=2*PI
const scale=(a,s)=>[a[0]*s,a[1]*s,a[2]*s]
const add=(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]]
const sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]]
const cross=([x,y,z],[i,j,k])=>[y*k-z*j,z*i-x*k,x*j-y*i]
const unit=a=>scale(a,1/(hypot(...a)||1))
const clamp=t=>max(0,min(1,t))
const soft=x=>{const t=clamp(x);return t*t*(3-2*t)}
const hump=t=>exp(-t*t)
const color=(a,b,t)=>{
  t=clamp(t)
  const c=k=>Math.round(((a>>k)&255)*(1-t)+((b>>k)&255)*t)
  return c(16)<<16|c(8)<<8|c(0)
}
const curve=(a,b,c,d)=>t=>{
  const s=1-t
  return add(add(scale(a,s**3),scale(b,3*s*s*t)),add(scale(c,3*s*t*t),scale(d,t**3)))
}
const ink=0x26152f, pearl=0xfff9e9, sides=[-1,1]
const blank=()=>({p:[],i:[],c:[]})

// Origem e orientação de cada peça no repouso. Estas oito armações têm
// rotação inicial apenas em X, inclusive os três gomos de cada antena.
function repouso(m){
  const q=animacao(m,m.clipes[0]).quadros[0], frames=[], result=[]
  for (const [i,[obj,pai]] of m.ossos.entries()){
    const [x,y,z,a]=frames[pai]||[0,0,0,PI]
    const j=i*9,u=q[j+7],v=q[j+8]
    const rot=a+q[j+3]*PI/2048
    const pos=[x+q[j+6],y+cos(a)*u-sin(a)*v,z+sin(a)*u+cos(a)*v]
    frames.push([...pos,rot])
    if(obj>=0) result[obj]=[...pos,cos(rot),sin(rot)]
  }
  return result
}

// Fontes de cada expressão no atlas TIM. O último envio para o destino
// correspondente substitui só os olhos ou só a boca.
const eventos={
  1:[520,[3072,4608,6144,7680,9216],24,[7696,6160,4624]],
  2:[512,[3584,6144,8704,11264,13824],32,[6176,3616]],
  15:[516,[3072,5120,7168,9216,11264],40,[2080,3104,4128,5152]],
  16:[520,[3584,5632,7680,9728,11776],32,[4640,3104]],
  29:[0,[2048,4096,6144,-1,8192],24,[4120,2072]],
  30:[0,[],0,[9216,4608]],
  43:[0,[1536,3072,4608,6144,7680],0,[10752,9216]],
  44:[0,[2560,4608,6656,-1,8704],24,[3608,5144,6680]]
}

export function bebe(id,modelo,nivel=2) {
  if(!eventos[id]) return null
  const dens=[.46,.71,1][nivel], origens=repouso(modelo)
  const blocos=modelo.objetos.map(blank), mudancas=[]
  let parte=0, out=blocos[0]
  const use=i=>{ parte=i;out=blocos[i] }
  function malha(w,h,point,pigment,shine=.06,flip=false){
    const m=max(4,Math.round(w*dens)),n=max(2,Math.round(h*dens)),start=out.p.length/8
    const [ox,oy,oz,C,S]=origens[parte]
    const e=.00025
    for(let j=0;j<=n;j++)for(let i=0;i<=m;i++){
      const u=i/m,v=j/n,p=point(u,v)
      const t=min(.9994,max(.0006,v)),s=min(.9994,max(.0006,u))
      const du=sub(point(s+e,t),point(s-e,t))
      const dv=sub(point(s,t+e),point(s,t-e))
      const a=unit(flip?cross(dv,du):cross(du,dv))
      const col=typeof pigment==='function'?pigment(u,v,p):pigment
      const y=p[1]-oy,z=p[2]-oz
      out.p.push(p[0]-ox,C*y+S*z,C*z-S*y,a[0],C*a[1]+S*a[2],C*a[2]-S*a[1],0,0)
      out.c.push((col>>16)/255,((col>>8)&255)/255,(col&255)/255,shine)
      if(j&&i){
        const d=start+j*(m+1)+i,b=d-m-1,c=d-1,a=b-1
        if(flip) out.i.push(a,c,b,c,d,b)
        else out.i.push(a,b,c,c,b,d)
      }
    }
  }
  function esfera([x,y,z],[a,b,c],col,g=.14,n=24){
    malha(n,n/2,(u,v)=>{
      const h=PI*(v-.5)
      return [x+a*sin(tau*u)*cos(h),y+b*sin(h),z+c*cos(tau*u)*cos(h)]
    },col,g)
  }
  // Seções elípticas de um filamento sobre uma curva espacial.
  function fio(path,larg,prof,col,g=.08,n=12,k=10,ref=[0,0,1]){
    malha(n,k,(u,t)=>{
      const d=unit(sub(path(t+.0002),path(t-.0002)))
      const b=unit(cross(ref,d)),a=cross(d,b)
      return add(path(t),add(scale(b,larg(t)*cos(tau*u)),scale(a,prof(t)*sin(tau*u))))
    },col,g)
  }
  function ponta(a,b,c,d,w,r,col,g=.03,ref=[0,0,1],n=10){
    const perfil=t=>max(0,1-t)**.8*(.85+.55*sin(t*PI))
    fio(curve(a,b,c,d),t=>w*perfil(t),t=>r*perfil(t),col,g,n,7,ref)
  }

  // A projeção frontal usa o mesmo contorno do corpo. As camadas dos olhos,
  // dos dentes e dos lábios acompanham a curvatura inclusive de perfil.
  let face,perfilPelo
  function corpo(y,w,h,d,conic,col,brilho=.09){
    const largura=t=>sqrt(max(0,1-t*t))*(1-conic*t)
    perfilPelo={y,w,h,d,conic}
    face=(x,z,l=0)=>{
      const r=largura((z-y)/h)
      return [x,z,d*sqrt(max(.001,r*r-(x/w)**2))+l]
    }
    if(!col)return
    malha(128,76,(u,v)=>{
      const a=u*tau,b=sin(PI*(v-.5)),k=largura(b)
      return [w*k*sin(a),y+h*b,d*k*cos(a)]
    },col,brilho)
  }
  function oval(x,y,w,h,l,depth,col,g=.12,n=32,warp=null){
    malha(n,max(4,n/4),(u,v)=>{
      const a=tau*u,b=1-v,dx=b*cos(a),dy=b*sin(a)
      const p=[x+w*dx,y+h*dy,l+depth*(1-b*b)]
      return warp?warp(...p,dx,dy):face(...p)
    },col,g)
  }
  function faixa(w,low,high,l,col,g=.04,n=40,k=5,mid=0){
    malha(n,k,(u,v)=>{
      const s=u*2-1
      return face(mid+s*w,low(s)*(1-v)+high(s)*v,l)
    },col,g)
  }
  function risco(x,w,path,r,l,col=ink){
    const h=t=>r*sqrt(max(.0002,1-t**8))
    faixa(w,t=>path(t)-h(t),t=>path(t)+h(t),l,col,.02,36,3,x)
  }
  function bochechas(x,y,w,h){
    for(const s of sides){
      oval(x*s,y,w,h,.26,.18,(_,v)=>color(0xffb7ba,0xf58390,v*.75),.02,34)
      for(let i=-1;i<=1;i++)risco(x*s+i*w*.38,w*.09,t=>y+h*.38*t,.57,.64,0xffdad2)
    }
  }
  function animar(indice,desenhar){
    const inicio=out.p.length
    desenhar(0)
    const cache=new Map([[0,Float32Array.from(out.p.slice(inicio))]])
    let estado=0
    mudancas.push((eventos,geos)=>{
      const [dest,ordem]=indice
      const fonte=eventos.findLast(e=>e[2]===dest)?.[0]
      const atual=ordem.indexOf(fonte)+1
      if(estado===atual)return
      if(!cache.has(atual)){
        use(0);out=blank()
        desenhar(atual)
        if(out.p.length!==cache.get(0).length)throw Error('Expressão incompatível')
        cache.set(atual,Float32Array.from(out.p));out=blocos[0]
      }
      geos[0].dados.set(cache.get(atual),inicio)
      estado=atual
    })
  }
  function olhos(x,y,w,h,pal,estilo='redondo'){
    animar(eventos[id].slice(0,2),estado=>{
      const fechado=estado===3||estado===5
      const abrir=fechado ? .045 : estado===4 ? .56 : estado ? .78 : 1
      const inclina=estado===1 ? .37 : estado===2 ? -.28 : id===2 ? .15 : 0
      for(const s of sides){
        const cx=x*s
        const curva=t=>(fechado?(estado===3?-1:1)*.38*h*(1-t*t):0)+inclina*t*h*s
        const pos=(a,b,l)=>{
          const t=(a-cx)/w
          const r=((a-cx)/w)**2+((b-y)/h)**2
          const relevo=1.8*(1-r)+l*.12
          const angulo=id===2 ? .16*((b-y)/h)*s : 0
          return face(a+w*angulo*abrir,y+(b-y)*abrir+curva(t),.56+(relevo+.18)*abrir)
        }
        const camada=(dx,dy,rx,ry,l,dep,c,g,n=36)=>oval(cx+dx*w,y+dy*h,w*rx,h*ry,l,dep,c,g,n,pos)
        const borda=estilo==='luz'?0xffb628:ink
        camada(0,0,1.08,1.08,.4,2.2,borda,.015,42)
        camada(0,0,1,1,1.02,2.6,(_,v,p)=>color(pal[0],pal[1],soft((p[1]-y)/h*.75+.56)),.23,42)
        if(estilo==='luz'){
          camada(0,0,.79,.84,2.9,1.35,0xffef3a,.46)
          camada(0,.03,.39,.52,4.4,.3,0xfffe98,.5)
        } else if(estilo==='rubi'||estilo==='claro'){
          const claro=estilo==='claro'
          camada(-s*.13,.13,claro ? .66 : .85,claro ? .80 : .88,3.9,.96,
            (_,v,p)=>color(pal[2],pal[3],soft((p[1]-y)/h+.52)),.26)
          camada(-s*.12,.25,.52,.62,5,.64,0x24142e,.4)
          if(!claro)camada(-s*.18,-.53,.29,.085,5.35,.12,0xffad73,.36,18)
        }
        if(estilo!=='luz'){
          camada(-.28,.44,.235,.22,6.1,.38,0xfffff7,.43,24)
          camada(.36,-.38,.117,.105,6,.35,0xffeff6,.35,18)
          camada(.13,.34,.074,.068,6,.22,0xfff6dc,.35,14)
        }
        const tilt=estilo==='rubi'||estilo==='claro'
        if(tilt){
          malha(22,4,(u,v)=>{
            const t=.28+u*1.03
            return pos(cx+s*w*t,y+h*(.66+.28*(1-u)+v*.18*(1-u)),1.52)
          },ink,.02,s<0)
        }
        risco(cx,w*1.07,t=>y+curva(t),fechado?1.56:.01,fechado?1.4:-3,borda)
      }
    })
  }
  // A distância entre os lábios vem dos eventos do MMD. O número de
  // vértices permanece estável para reutilizar o buffer do visor.
  function boca(y,w,estilo='gato'){
    animar(eventos[id].slice(2),etapa=>{
      const koro=estilo==='presa',toko=estilo==='dupla', gota=estilo==='gota'
      const cheio=etapa===1, abertura=etapa===0 ? 0 : cheio ? 1 : etapa===2 ? .56 : .14
      const largura=toko?w+abertura*16:w
      const fundo=(t)=>max(.002,1-abs(t)**(toko?4:2))**.56
      const centro=t=>y+(koro ? 5*t*t+1.1*sin(PI*t*1.4) : gota ? 2*t*t : 4*cos(PI*abs(t)*1.54)+2*t*t)
      const alta=t=>centro(t)+fundo(t)*(toko?22*abertura:koro?6*abertura:.5)
      const dist=toko ? 32*abertura : koro ? 21*abertura : gota ? (etapa===2 ? .32 : 8) : id===16 ? 5+10*abertura : 18*abertura
      const baixa=t=>centro(t)-fundo(t)*dist
      const esp=t=>1.38*sqrt(max(.001,1-t**12))
      const tom=gota?0xaf475e:ink
      faixa(largura,t=>baixa(t)-esp(t),t=>alta(t)+esp(t),.67,tom,.008,72,8)
      faixa(largura*.96,t=>baixa(t*.96),t=>alta(t*.96),1.06,
         (_,v)=>gota?color(0xff9a9f,0xe4687d,v):color(0xc83455,0x440f30,v),.02,70,10)
      faixa(largura*.64,t=>baixa(t*.64),t=>{
        const l=baixa(t*.64)
        return l+(alta(t*.64)-l)*.41*sqrt(max(0,1-t*t))
      },1.35,gota?0xffbfb4:0xef6174,.12,40,6)
      function presa(x,base,largura,altura,arriba){
        const d=arriba?1:-1
        malha(18,10,(u,t)=>{
          const a=u*tau,b=largura*max(0,1-t**1.65)**.66
          return face(x+b*sin(a),base+d*altura*t,1.5+b*.53*cos(a))
        },(_,t)=>color(0xffefd5,pearl,t),.17,!arriba)
        esfera(face(x,base,1.65),[largura,1,largura*.53],pearl,.13,12)
      }
      for(const s of sides){
        if(koro) {
          presa(34*s,baixa(34/largura),6,10,true)
          presa(54*s,alta(54/largura),5.5,9,false)
        }
        if(toko){
          for(let i=0;i<6;i++){
            const x=(i+.5)*6.4
            const b=abertura>0?x:25
            const r=abertura>0?3.12:i===4?4.4:.012
            presa(s*b,alta(b/largura),r,abertura>0?7+i*.58:i===4?8:.03,false)
            presa(s*b,baixa(b/largura),abertura>0?3.12:.012,abertura>0?8.5:.03,true)
          }
        }
      }
      if(gota)risco(0,largura*.57,t=>baixa(t*.57)+1.9,.64,1.62,0xffefe7)
    })
  }
  function orelha(y,z,base,tip,side,clara=false){
    const [bx,by,bz]=base, [tx,ty,tz]=tip, s=side
    const raiz=[s*(bx-30),y,z],meio=[s*bx,by,bz]
    const cor=clara?0xfff4ef:0xffc5da
    const escuro=clara?0xe8afbf:0xda719c
    const ref=[0,1,0]
    use(s>0?1:3)
    const linha=curve(raiz,[s*(bx-16),by-10,bz+61],[s*(bx-7),by+2,bz+34],meio)
    fio(linha,t=>8+9*t,t=>7.7+1.6*t,
      (u,t)=>color(escuro,cor,.83+.25*sin(tau*u)),.13,28,28,ref)
    esfera(meio,[17,9.4,10],cor,.07)
    use(s>0?2:4)
    const longo=curve(meio,[s*(bx+9),by-2,bz-37],[s*(tx+6),ty+56,tz+31],[s*tx,ty,tz])
    fio(longo,t=>(17+5*sin(t*PI))*max(0,1-t**2.25)**.75,
     t=>9.3*max(0,1-t**1.5)**.65,
     (u,t)=>color(escuro,cor,.88+.23*sin(tau*u)-.23*t),.12,32,36,ref)
    const risca=t=>add(longo(.16+t*.45),[s*4,8.83-2.48*t,0])
    fio(risca,t=>1.6*sin(PI*t),t=>.52*sin(PI*t),0xffefe9,.11,9,14,ref)
    use(0)
  }
  // Mechas penteadas na superfície do corpo. A direção radial é
  // recalculada durante o percurso, para o pelo acompanhar a curvatura.
  function cacho(p,q,tam,largo,cor,curva=2,n=10){
    const {y,w,h,d,conic}=perfilPelo
    const base=unit([p[0]/w,(p[1]-y)/h,p[2]/d])
    const lado=unit(cross(base,q)), frente=cross(lado,base)
    const curvaX=sin(p[0]*32+p[1])*largo*.53
    const longo=id===43
    const origem=out.p.length
    malha(n,10,(u,t)=>{
      const a=tau*u, r=(1-t)**.95*(1+.16*sin(PI*t))
      const k=(largo*r*cos(a)+curvaX*t*t)/w
      const dir=unit(add(base,add(scale(frente,t*tam/w),scale(lado,k))))
      const h0=1-conic*dir[1]
      const subida=-2.7*(1-t)**3+curva*(.64*soft(t/.77)+.49*t**3)
      const offset=subida+largo*(longo ? .28 : .19)*r*sin(a)
      const pos=[dir[0]*w*h0,dir[1]*h+y,dir[2]*d*h0]
      return add(pos,scale(dir,offset))
    },(u,t)=>color(cor,0xfff3e1,(.45+.29*cos(tau*u*3)+.18*cos(tau*u*5))*(id===1 ? .057 : .20)*sin(t*PI)),.022)
    // Mesclar as normais na raiz evita contornos escuros entre mechas.
    const [ox,oy,oz,C,S]=origens[parte]
    for(let j=origem;j<out.p.length;j+=8){
      const local=unit([(out.p[j]+ox)/w,(out.p[j+1]+(oy-y)*C+oz*S)/h,(out.p[j+2]+oz*C-(oy-y)*S)/d])
      const normal=unit(add(local,scale(out.p.slice(j+3,j+6),longo ? .48 : .28)))
      out.p.splice(j+3,3,...normal)
    }
  }
  function apoio(verde){
    const c=verde?0xd7d89b:0xffddd7
    for(const s of sides)for(const frente of [true,false]){
      const x=s*(verde?53:47),y=frente?40:-42
      use((verde?4:5)+(s<0?1:0)+(frente?0:2))
      esfera([x,20,y],[verde?23:18,20,verde?25:20],c,.1,34)
      for(let i=-1;i<=1;i++){
        const a=s*(.5+.47*i)+(frente?0:PI*.76*s)
        const d=[sin(a),0,cos(a)]
        const v=add([x,11.4,y],scale(d,verde?19:12.4))
        esfera(v,[7,9,8],c,.12,20)
        if(verde){
          const f=add(v,scale(d,17))
          ponta(add(v,[0,4,0]),add(v,add(scale(d,8),[0,3,0])),add(f,[0,-2,0]),
            add(f,[0,-8,0]),6.8,6.2,(_,t)=>color(0xb99168,0xffefc2,soft(t)),.26,[0,1,0],16)
        }
      }
    }
    use(0)
  }

  if(id===1){
    // Botamon: felpa grafite, orelhas curtas e olhos de luz.
    const pelo=(u,v,p)=>color(0x161627,0x373550,soft((p[1]+p[2]*.12-8)/102))
    corpo(47,70,46,68,.20,pelo,.023)
    for(const s of sides){
      const linha=curve([s*35,54,-4],[s*39,85,1],[s*48,97,1],[s*51,105,1])
      fio(linha,t=>30*sqrt(max(0,1-t*t)),t=>27*sqrt(max(0,1-t*t)),pelo,.023,38,26)
      for(let i=0;i<4;i++){
        const x=43+i*4
        ponta([s*x,85,6],[s*(x+3),96,4],[s*(x+6),101,-2],[s*(x+8),108-i*1.85,-6],5,3.3,0x302e46,.022)
      }
    }
    for(let j=0;j<7;j++)for(let i=0;i<18;i++){
      const a=tau*(i+.37*j+.15*cos(i+j))/18,b=-.56+j*.29+.096*sin(17*i+5*j)
      const y=sin(b),k=cos(b)*(1-.20*y)
      const p=[70*k*sin(a),47+46*y,68*k*cos(a),47]
      if(p[2]>28 && abs(p[0])<49&&p[1]>32&&p[1]<78)continue
      const q=[.5*sin(a*3),-1+.1*sin(i*31),-.36]
      cacho(p,q,23+6*sin(7*i+41*j),7+1.3*sin(i),color(pelo(0,0,p),0x4c4569,.04+.06*cos(j+i)),3.2)
    }
    olhos(30,58,9.5,10,[0xff872e,0xffdf40],'luz')
    animar(eventos[id].slice(2),k=>{
      const r=k?13:0
      oval(0,37,r,k?9/k:0,1,.9,0xfce247)
      oval(0,37,r*.79,k?6/k:0,2,.64,0xfff4cb)
    })
  }
  if(id===2){
    corpo(69,88,69,93,.14,(_,v,p)=>color(0xffabc5,0xffd5e4,soft((p[1]-9)/117)),.105)
    for(const s of sides)orelha(105,44,[54,164,-38],[65,135,-153],s)
    olhos(44,86,20,19,[0xe24456,0x692344,0xf35546,0x4b102e],'rubi')
    boca(50,68,'presa')
  }
  if(id===15){
    const tom=(_,v,p)=>color(0xcb2635,0xff4a4c,soft((p[1]+.23*p[2])/110))
    corpo(46,71,45,71,.18,tom,.20)
    for(const s of [-1,0,1]){
      const z=s?23:-36
      const f=curve([s*33,56,z],[s*35,75,z],[s*41,93,z],[s*46,s?116:126,z+2])
      fio(f,t=>23.8*sqrt(max(0,1-t**2.9)),t=>22*sqrt(max(0,1-t**2.9)),tom,.26,38,24)
    }
    olhos(36,50,14.8,14.5,[0xffebc5,0xffffe8,0x553339,0x201527],'claro')
    animar(eventos[id].slice(2),k=>{
      const h=[0,9,6,4,1.3][k]
      oval(0,26,k?17:0,h+1,.72,.2,0x92142e,.04)
      oval(0,26,k?15:0,h,1.3,.3,0x381832,.02)
    })
  }
  if(id===16){
    // Tsunomon: rosto recortado como um coração e chifre de queratina.
    const creme=0xfff0bc
    const tom=(_,v,p)=>{
      const [x,y,z]=p
      const borda=101+21*hump((abs(x)-44)/25)-21*hump(x/14)
      const mascara=min((borda-y)*.21,(z-29+14*soft((70-y)/34))*.26)
      return color(color(0xf47c23,0xffb345,v),creme,soft(mascara+.45))
    }
    corpo(72,82,71,87,.12,tom,.032)
    for(let j=0;j<7;j++)for(let i=0;i<16;i++){
      const a=1.19+((i+j*.37+.13*cos(19*i))%16)/16*(tau-2.38)
      const b=-.48+j*.272+.11*sin(i*23+j),k=cos(b)*(1-.12*sin(b))
      const p=[82*k*sin(a),72+71*sin(b),87*k*cos(a),72]
      const q=[cos(a)*sin(a),-.86+.28*cos(17*i),-(sin(a)**2)-.33]
      cacho(p,q,28+8*sin(j+2*i),8.2+2.6*cos(i),cos(i*45)>0?0xf99736:0xee8729,3.3)
    }
    for(const s of sides){
      for(let i=0;i<6;i++){
        const x=8+i*7,y=99+20*sin(PI*i/8)
        const p=face(s*x,y,.43)
        const q=face(s*(x+3),y-7+sin(7*i)*4,1.38)
        ponta(add(p,[0,3,-1]),p,add(q,[0,4,1]),q,4,2,0xffa136,.026)
      }
    }
    const chifre=curve([0,121,14],[0,167,21],[0,214,39],[0,246,77])
    const anel=t=>1+.044*(1-soft((t-.18)/.34))*sin(tau*t*8)
    fio(chifre,t=>28*(1-t)**.82*anel(t),t=>32*(1-t)**.84*anel(t),
      (u,t)=>color(0x3d364d,0xb2ab9b,clamp(.19+.62*t+.072*cos(13*tau*u)
        -.097*hump((t-.21)/.17)*cos(tau*t*8))),.29,72,72)
    bochechas(56,52,12,7)
    olhos(38,78,17.5,17.6,[0xffefaf,0xfff5d5,0xf3413d,0x511734],'rubi')
    boca(48,27)
  }
  if(id===29){
    // Poyomon flutua. As ondulações da borda juntam-se a uma concavidade
    // azulada, dando leitura à parte de baixo mesmo na vista de topo.
    corpo(197,66,65,66,0,null)
    malha(132,65,(u,t)=>{
      const a=u*tau,b=sin(PI*(t-.5)),k=cos(PI*(t-.5))
      const queda=max(0,-b),dedo=.5+.5*cos(a*11)
      const raio=66*k*(1+queda*queda*(.34+.24*dedo))
      const onda=(queda/.8)**2*(12-13*dedo)*soft(k*3)
      const base=197+65*b+onda+46*soft((queda-.78)/.22)
      return [raio*sin(a),base,raio*cos(a)]
    },(u,t,p)=>color(0x83ccda,0xe9f6ff,soft((p[1]-136)/80)),.135)
    olhos(32,226,9.7,9,[0x51406c,0x140f27])
    boca(208,20,'gota')
    oval(-14,251,6,2.4,1,.55,0xffffff,.48)
    oval(-25,245,2.4,1.5,.65,.6,0xffffff,.38)
  }
  if(id===30){
    corpo(79,88,73,86,.10,(_,v,p)=>color(0xfad0cd,0xffefed,soft((p[1]+.12*p[2])/133)),.105)
    apoio(false)
    for(const s of sides)orelha(105,55,[54,174,6],[64,161,-101],s,true)
    bochechas(65,70,10.4,8.4)
    olhos(44,97,16,18,[0x634675,0x1a1126])
    boca(60,34,'dupla')
  }
  if(id===43){
    const marfim=0xffedce, roxo=0x935fbe
    const tom=(u,v,[x,y,z])=>{
      const r=((abs(x)-23)/29)**2+((y-152)/24.5)**2
      const borda=1+.07*sin(1.37*x+.13*y)+.09*cos(x*.59+.62*y)
      return color(marfim,roxo,soft((borda-r)*3.4)*soft(z*.1))
    }
    corpo(154,62,53,62,.04,tom,.024)
    // Mechas irradiam da máscara para a nuca como uma semente de dente-de-leão.
    for(let j=0;j<6;j++)for(let i=0;i<28;i++){
      const a=(i+.44*j)*tau/28, b=.40+.53*abs(cos(a))+j*.364+.052*sin(i*77+j)
      const p=[62*sin(b)*cos(a),154+53*sin(b)*sin(a),62*cos(b),154]
      const q=[cos(b)*cos(a)-.04,cos(b)*sin(a)+.17*cos(i),-sin(b)]
      const c=color(0xd8c8aa,0xfff0db,.52+.32*cos(i*82+j))
      cacho(p,q,37+9*cos(j+i*43),9.2+2.6*sin(i),c,7.7+3.1*cos(j-i),13)
    }
    for(const s of sides){
      const a=[s*31,186,45],b=[s*47,213,-3],c=[s*45,211,-60],d=[s*30,183,-96]
      const seg=[
        curve(a,[s*41,202,43],[s*44,212,14],b),
        curve(b,[s*50,221,-25],[s*51,215,-43],c),
        curve(c,[s*42,207,-71],[s*36,193,-88],d)]
      for(let j=0;j<3;j++){
        use((s>0?1:4)+j)
        const w=t=>15*(j===2?(1-t)**.72:1)
        const col=(u,t)=>color(0x66428e,0xb78bd8,.57+.23*sin(t*4*PI)+.2*cos(u*tau))
        fio(seg[j],w,t=>w(t)*.73,col,.07,26,23,[0,1,0])
        if(j<2)esfera(seg[j](1),[14,10.5,10],roxo,.06,18)
        for(const h of sides)for(const l of [.18,.45,.72]){
          const ra=seg[j](l), dir=unit(sub(seg[j](l+.06),ra))
          const p=add(ra,[h*w(l)*.74,0,0])
          const fim=add(p,add(scale(dir,15),[h*w(l)*.64,0,0]))
          ponta(p,add(p,[h*1.4,0,0]),add(fim,scale(dir,-8)),fim,4.2,2.4,roxo,.045,[0,1,0])
        }
      }
      use(0)
    }
    olhos(28,153,13.8,13.5,[0x63417d,0x160b29])
    animar(eventos[id].slice(2),k=>{
      const r=k?7:0
      for(const s of sides)oval(5*s,137,r,k===1?r:r*.6,1,1,pearl)
    })
  }
  if(id===44){
    const tom=(_,v,[x,y,z])=>{
      const topo=118+20*hump((abs(x)-47)/30)-10*hump(x/13)
      const a=min((topo-y)*.24,(z-24+14*soft((90-y)/44))*.20)
      return color(color(0x529440,0xadd351,v),0xffefbd,soft(a+.56))
    }
    corpo(85,92,82,87,.13,tom,.04)
    apoio(true)
    use(1)
    fio(t=>[0,146+78*t,0],t=>17+18*(1-t)**3,t=>17+18*(1-t)**3,
      (u,t)=>color(0x428238,0xb6d964,.49+.22*sin(9*u*tau)+.22*t),.06,64,36)
    esfera([0,218,0],[19,13,19],0x8ebc41,.04)
    for(const s of sides){
      const base=[s*22,227,0]
      const ramo=curve([0,206,0],[s*4,217,0],[s*7,224,0],base)
      fio(ramo,t=>12-4*t,t=>12-4*t,0x89b735,.1,20,17)
      use(s>0?2:3)
      const folha=(t,v,down=0)=>{
        const w=56*max(0,sin(PI*t))**.64
        const y=227+21*sin(PI*t)-46*t*t - 22*abs(v)**1.3*sin(PI*t)
        return [s*(18+t*122-13*v*v*sin(PI*t)),y-down,v*w]
      }
      for(let lado=0;lado<=1;lado++){
        malha(40,44,(u,t)=>folha(t,2*u-1,lado*2),
          (u,t)=>color(0x367b34,0x9ace4e,.47+.22*sin(t*4)+.13*cos(u*12)+.13*sin(t*4*PI+u*7)-lado*.24),.095,(s<0)!==!!lado)
      }
      for(const h of sides)malha(44,3,(u,t)=>folha(u,h,2*t),0x80ae38,.05,s===h)
      const central=t=>add(folha(t,0),[0,.1,0])
      fio(central,t=>4*(1-t),t=>2*(1-t),0xc9e460,.08,12,28)
      for(const h of sides)for(let k=0;k<6;k++){
        const trecho=t=>folha(.055+k*.111+t*(.2-.012*k),h*.91*t)
        fio(trecho,t=>1.45*(1-t),t=>1.32*(1-t),k%2?0xa7cc4a:0xa3cf4a,.08,9,15,[0,1,0])
      }
      use(1)
    }
    use(0)
    bochechas(65,69,13.4,10)
    olhos(46,95,18.6,18.2,[0xac4130,0x341129])
    boca(65,31)
  }
  const geos=blocos.map(o=>{
    if(o.p.length/8>65535)throw Error('Superfície maior que o índice de 16 bits')
    return {dados:new Float32Array(o.p),indices:new Uint16Array(o.i),cores:new Float32Array(o.c)}
  })
  // Libera os arranjos de construção. Somente os trechos mutáveis da
  // face têm uma cópia para retornar à expressão neutra.
  blocos.length=0
  out=null
  geos.expressao=ev=>{for(const ajustar of mudancas)ajustar(ev,geos)}
  return geos
}
