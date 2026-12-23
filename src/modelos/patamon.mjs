// PATA, EPAT e TUKA. Pivôs, pose e atlas de expressões do disco US.
// Patamon tem uma orelha em três partes de cada lado. Cada uma recebe
// uma membrana fechada, uma borda convexa e uma nervura até o recorte.
// Referências de aparência:
// https://digimon-story.mtwildwood.net/digimon/patamon/
// https://digimon.net/reference_en/detail.php?directory_name=tukaimon
import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {animacao} from './malha.mjs'

const {sin,cos,PI,sqrt,hypot,abs,max,min,exp}=Math,tau=2*PI
const add=(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]]
const sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]]
const mul=(a,b)=>[a[0]*b,a[1]*b,a[2]*b]
const mix=(a,b,t)=>add(mul(a,1-t),mul(b,t))
const unit=a=>mul(a,1/(hypot(...a)||1))
const cross=([x,y,z],[i,j,k])=>[y*k-z*j,z*i-x*k,x*j-y*i]
const clamp=x=>min(1,max(0,x))
const soft=t=>clamp(t)**2*(3-2*clamp(t))
const peak=x=>exp(-x*x)
const pigmento=(a,b,t)=>{
  const v=clamp(t)
  const channel=k=>Math.round((a>>k&255)*(1-v)+(b>>k&255)*v)
  return channel(16)<<16|channel(8)<<8|channel(0)
}
const bezier=(a,b,c,d)=>t=>{
  const s=1-t
  return add(add(mul(a,s*s*s),mul(b,3*s*s*t)),add(mul(c,3*s*t*t),mul(d,t*t*t)))
}
const novo=()=>({p:[],i:[],c:[]})
const lados=[-1,1]

// Reconstruir o quadro de repouso com os mesmos eixos XYZ do visor.
// A escultura é desenhada no espaço comum e entregue no espaço da junta.
function matrizes(modelo){
  const pose=animacao(modelo,modelo.clipes[0]).quadros[0], r=PI/2048
  const origem=new T.Matrix4().makeRotationX(PI), pais=[], inversas=[]
  for(const [i,[obj,pai]] of modelo.ossos.entries()){
    const j=9*i
    const m=new T.Matrix4().makeRotationFromEuler(new T.Euler(pose[j+3]*r,pose[j+4]*r,pose[j+5]*r))
    m.setPosition(pose[j+6],pose[j+7],pose[j+8])
    pais.push(m.premultiply(pais[pai]??origem))
    if(obj>=0)inversas[obj]=m.clone().invert().elements
  }
  return inversas
}

export function patamon(id,modelo,nivel=2){
  if(![31,96,151].includes(id))return null
  const tsuka=id===96
  const pele=tsuka?0x594386:0xff9226, sombra=tsuka?0x392b66:0xe9741f
  const luz=tsuka?0x9271be:0xffbe51, gola=tsuka?0xe8e3f7:0xfff4de
  const escuro=0x25172c, escama=tsuka?0x342643:0x47364c
  const d=[.42,.68,1][nivel], inv=matrizes(modelo)
  const pecas=modelo.objetos.map(novo)
  let obj,saida
  function usar(i){obj=i;saida=pecas[obj]}
  function superficie(w,h,point,cor,gloss=.036,flip=false,normais=null){
    const a=max(4,Math.round(w*d)),b=max(3,Math.round(h*d)),e=.00022
    const {p,c,i}=saida, base=p.length/8, m=inv[obj]
    const salvar=(x,y,z,t)=>p.push(
      m[0]*x+m[4]*y+m[8]*z+m[12]*t,
      m[1]*x+m[5]*y+m[9]*z+m[13]*t,
      m[2]*x+m[6]*y+m[10]*z+m[14]*t)
    for(let j=0;j<=b;j++)for(let k=0;k<=a;k++){
      const u=k/a,v=j/b,x=clamp(u)*(1-3*e)+1.5*e,y=clamp(v)*(1-3*e)+1.5*e
      const pos=point(u,v)
      const du=sub(point(x+e,y),point(x-e,y)),dv=sub(point(x,y+e),point(x,y-e))
      const n=unit(flip?cross(dv,du):cross(du,dv))
      const tinta=typeof cor==='function'?cor(u,v,pos):cor
      salvar(...pos,1)
      salvar(...(normais?normais(n,pos,u,v):n),0)
      p.push(0,0)
      c.push((tinta>>16)/255,(tinta>>8&255)/255,(tinta&255)/255,gloss)
      if(k&&j){
        const s=base+j*(a+1)+k, r=s-a-1
        if(flip)i.push(r-1,s-1,r,s-1,s,r)
        else i.push(r-1,r,s-1,s-1,r,s)
      }
    }
  }
  function oval([x,y,z],[w,h,d],c,g=.034,r=28){
    superficie(r,r/2,(u,v)=>{
      const q=tau*u,t=PI*(v-.5)
      return [x+w*sin(q)*cos(t),y+h*sin(t),z+d*cos(q)*cos(t)]
    },c,g)
  }
  function tubo(linha,largura,altura,col,ref=[0,1,0],g=.035,n=16,k=16,normais=null){
    superficie(n,k,(u,t)=>{
      const f=unit(sub(linha(t+.0001),linha(t-.0001)))
      const b=unit(cross(ref,f)),a=cross(f,b)
      return add(linha(t),add(mul(b,largura(t)*cos(tau*u)),mul(a,altura(t)*sin(tau*u))))
    },col,g,false,normais)
  }
  function tufo(linha,w,h,c,ref){
    tubo(linha,t=>w*(1-t*t)**1.35,t=>h*(1-t*t)**1.28,c,ref,.024,11,9,
      n=>unit(mix(n,ref,.58)))
  }
  // O padrão claro atravessa as duas peças do tronco e segue até o focinho.
  const tinta=(u,v,[x,y,z])=>{
    const limite=77-10*soft((z-82)/67)+2.6*sin(z*.064)+1.4*cos(x*.13)
    const topo=pigmento(sombra,luz,.4+.48*soft((y-83)/72)+.022*sin(.14*z+.48*x))
    return pigmento(gola,topo,soft(.49+(y-limite)*.19))
  }
  for(const atras of [false,true]){
    usar(atras?14:0)
    // As duas metades se sobrepõem numa região cilíndrica. A barriga
    // continua pela gola, sem a ranhura de duas esferas tangentes.
    const perfil=(a,z)=>{
      const tampa=atras ? max(0,z-1)/23 : max(0,-z)/24
      const r=sqrt(max(0,1-(max(0,-z-8)/71)**2-(max(0,z-63)/23)**2-tampa*tampa))
      const x=68.1*r*cos(a), y=85+(60+2.8*soft(z/55))*r*sin(a)
      return [x,y,z]
    }
    superficie(104,45,(u,v)=>{
      return perfil(tau*u,atras?-79+103*v:86-110*(1-v))
    },tinta)
    // As mechas seguem o arco do flanco e escondem a dobra do quadril.
    for(const s of lados)for(let i=0;i<13;i++){
      const elev=.018+i*.090+.05*sin(16*i)
      const a=s<0?PI-elev:elev
      const dir=[cos(a),sin(a),0]
      const z=(atras?-12:39)+11*sin(i*3.7)
      const ponto=t=>add(perfil(a+.12*t,z-t*(26+8*cos(i*7))),mul(dir,-.58+1.39*soft(t)))
      tubo(ponto,t=>2.4*(1-t*t),t=>.63*(1-t*t),
         (u,v,p)=>pigmento(tinta(u,v,p),luz,.12+.07*cos(i*7)),dir,.02,10,7,
         n=>unit(mix(n,dir,.81)))
    }
    if(atras){
      tufo(bezier([0,85,-58],[0,88,-75],[0,93,-84],[0,102,-91]),15.8,13.6,pele,[0,1,0])
    }
  }
  // Bochechas arredondadas, focinho alongado e transição até o pescoço.
  usar(1)
  const contorno=t=>sqrt(max(0,1-t*t))*(1-.115*t)
  const focinho=(x,y)=>9*peak(x/29)*peak((y-68)/18)+3.8*peak((abs(x)-46)/16)*peak((y-69)/16)
  const face=(x,y,z=0)=>[x,y,91+65*sqrt(max(.001,contorno((y-85)/65)**2-(x/71)**2))+focinho(x,y)+z]
  superficie(140,86,(u,v)=>{
    const a=tau*u,t=sin(PI*(v-.5)),k=contorno(t),x=71*k*sin(a),y=85+t*65
    return [x,y,91+65*k*cos(a)+focinho(x,y)*soft(cos(a)*3)]
  },tinta)
  // Pelos curtos na transição da testa e nas laterais. Manter livre a
  // silhueta dos olhos e o volume principal da testa.
  for(const s of lados){
    for(let i=0;i<9;i++){
      const x=46+i*2.62,y=76+2.8*sin(i*1.77)
      const a=face(x*s,y,-2),b=face(x*s,y,.86)
      const c=face((x+1.7)*s,y-5,.78),fim=face((x+3.1)*s,y-6.4+1.86*cos(i*93),1.13)
      tufo(bezier(a,b,c,fim),3.3,1.1,pele,[s*.76,0,.67])
    }
    for(let i=0;i<7;i++){
      const y=69+i*6.3, z=73+6*sin(i*1.2)
      const x=71*sqrt(max(.03,contorno((y-85)/65)**2-((z-91)/65)**2))
      const a=[s*(x-4),y,z+6],b=[s*(x+1),y-1,z-7]
      const c=[s*(x+4),y-4,z-14],f=[s*(x+4.75),y-5+i%3,z-17-5*sin(i*2.3)]
      tufo(bezier(a,b,c,f),4.5,1.2,i<2?gola:pele,[s,0,0])
    }
  }
  // Olhos, boca e cílios animados pela mesma sequência de retângulos da TIM.
  const callbacks=[]
  function expressivo(dest,desenho){
    const inicio=saida.p.length
    desenho(0)
    const neutro=new Float32Array(saida.p.slice(inicio))
    const cache=new Map([[0,neutro]])
    let anterior=0
    callbacks.push((eventos,dados)=>{
      const origem=eventos.findLast(q=>q[2]===dest)?.[0]
      const escolha=(dest===1032?[3072,5120,7168,9216]:[1576,2600,3624,4648]).indexOf(origem)+1
      if(escolha===anterior)return
      if(!cache.has(escolha)){
        obj=1
        saida=novo()
        desenho(escolha)
        if(saida.p.length!==neutro.length)throw Error('Expressão de Patamon incompleta')
        cache.set(escolha,Float32Array.from(saida.p))
        saida=null
      }
      dados.set(cache.get(escolha),inicio)
      anterior=escolha
    })
  }
  const disco=(cx,cy,w,h,alto,c,g=.14,n=32,fn=face)=>{
    superficie(n,Math.ceil(n/4),(u,v)=>{
      const b=1-v,t=u*tau
      return fn(cx+w*cos(t)*b,cy+h*sin(t)*b,alto)
    },c,g)
  }
  function risco(cx,w,y,r,l,c){
    superficie(38,4,(u,v)=>{
      const t=2*u-1
      return face(cx+w*t,y(t)+(2*v-1)*r*sqrt(max(.001,1-t**6)),l)
    },c,.03)
  }
  expressivo(1032,estado=>{
    for(const s of lados){
      const fechar=estado===3||estado===4
      const altura=fechar ? .032 : estado===2 ? .61 : estado===1 ? .83 : 1
      const x=s*37,y=94,w=17.25,h=20.2
      const curva=t=>fechar ? (estado===3?-1:1)*6.8*(1-t*t) : t*s*(estado===1?6:estado===2?-4:tsuka?2.9:.40)
      const projeta=(px,py,pz)=>{
        const u=(px-x)/w,v=(py-y)/h
        const rel=1.97*(1-u*u-v*v)+pz
        return face(px-u*v*1.68,y+v*h*altura+curva(u),.69+rel*altura)
      }
      const camada=(u,v,a,b,l,c,g=.15,n=42)=>disco(x+u*w,y+v*h,a*w,b*h,l,c,g,n,projeta)
      camada(0,0,1.085,1.082,.18,escuro,.019)
      camada(0,-.018,1,1,.42,(_,v,p)=>pigmento(0xfff9ea,0xdbd1ce,soft((p[1]-y+2)/18)))
      camada(-s*.067,-.018,.883,.945,.65,tsuka?0x803848:0x133865)
      camada(-s*.084,.017,.834,.867,.875,(_,v,p)=>
         pigmento(tsuka?0xffbc29:0x44d6fb,tsuka?0xb84520:0x1b419c,soft(.50+(p[1]-y)/21)),.25)
      camada(-s*.105,.155,.589,.715,1.12,tsuka?0x2a1627:0x111c42,.29)
      camada(-.25,.50,.246,.218,1.41,0xfffcf5,.24,28)
      camada(.35,-.35,.134,.125,1.59,0xfaf8ff,.17,22)
      camada(.14,.37,.063,.069,1.53,0xfbf8ff,.21,16)
      camada(-.14,-.65,.268,.074,1.46,tsuka?0xffe58d:0xadeaff,.34,22)
      risco(x,w*1.08,t=>y+curva(t),fechar?1.73:.01,fechar?1.35:-4,escuro)
      risco(x,8.8,t=>y+23.7+2.2*(1-t*t)+t*s*(tsuka?3:-.72),.91,.91,tsuka?0x271541:0xb95721)
      const mancha=tsuka?0xc896bf:0xffac75
      disco(s*53,72,7.65,3.18,.57,mancha,.06,24)
      for(let i=-1;i<=1;i++)risco(s*53+4*i,.88,t=>72+1.64*t,.5,.86,gola)
    }
  })
  expressivo(48,estado=>{
    const aberto=estado===1||estado===2
    const w=aberto?15:11
    const f=t=>sqrt(max(0,1-t*t))
    const sorriso=t=>65+(estado===3?0:estado===4?4*t*t:estado===0?2.44-2.93*t*t:2*t*t)
    function faixa(top,base,z,c){
      superficie(44,7,(u,v)=>{
        const t=2*u-1
        return face(w*t,top(t)*v+base(t)*(1-v),z)
      },c,.028)
    }
    const hi=t=>sorriso(t)+f(t)*(aberto?3:0)
    const lo=t=>sorriso(t)-f(t)*(estado===1?18:estado===2?11:0)
    faixa(t=>hi(t)+1.43*f(t),t=>lo(t)-1.5*f(t),.72,escuro)
    faixa(hi,lo,1.04,(_,v)=>pigmento(0xb8384b,0x541932,v))
    faixa(t=>lo(t)+(hi(t)-lo(t))*.44*f(t),lo,1.34,0xf26d76)
    if(tsuka){
      superficie(18,9,(u,v)=>{
        const x=w*.62,t=tau*u,r=3.12*(1-v)**.61
        return face(x+cos(t)*r,hi(.62)-6.52*v,1.84+sin(t)*r*.62)
      },0xfff9eb,.15)
    }
  })
  for(const s of lados)disco(s*4.4,73.75,.98,.65,.78,tsuka?0x271543:0x9b4126,.02,14)

  // A orelha forma uma asa contínua, com três nervuras que obedecem aos
  // pivôs da base, da dobra central e da ponta. Os arcos da borda livre
  // são independentes da curva espessa que percorre o bordo de ataque.
  function orelha(s){
    const espelho=([x,y,z])=>[s*x,y,z]
    const traj=(...p)=>bezier(...p.map(espelho))
    const topo=[
      traj([19,131,111],[23,149,94],[29,161,66],[36,175,49]),
      traj([36,175,49],[40,189,32],[42,201,17],[51,206,4]),
      traj([51,206,4],[70,225,-37],[106,214,-94],[154,180,-126])
    ]
    const borda=[
      traj([36,118,108],[54,131,99],[62,145,62],[81,118,30]),
      traj([81,118,30],[75,151,23],[97,158,-8],[112,136,-33]),
      traj([112,136,-33],[106,176,-35],[124,189,-78],[154,180,-126])
    ]
    const base=(s>0?2:5)
    const membrana=tsuka?0x9b83ca:0xffc34c
    const bordaEscura=tsuka?0x493475:0xe87b26
    const a=espelho([27,130,103])
    usar(base)
    oval(a,[13,12,15],pele,.034)
    for(let j=0;j<3;j++){
      usar(base+j)
      const A=topo[j],B=borda[j]
      const final=j===2
      const afina=t=>final?max(0,1-t*t)**.64:1
      const normal=unit(espelho([.79,.32,.53]))
      // A dobra cobre a pequena separação dos gomos na batida da asa.
      function ponto(q,t,r=0){
        const curva=sin(q*PI)
        const desl=(j>0?-.079*(1-t):0)+(final?0:.087*t)
        const k=t+desl*(.3+.7*curva)
        const centro=mix(A(k),B(k),q)
        const altura=(2.6+3.7*curva)*sin(t*PI)+r
        return add(centro,mul(normal,altura*afina(t)))
      }
      superficie(50,32,(u,t)=>{
        const q=(1-cos(u*tau))*.5
        const curvatura=sin(u*tau)*(j===0?8.8:6)
        return ponto(q,t,curvatura)
      },(u,t)=>{
        const q=(1-cos(tau*u))*.5
        const crest=soft((q-.045)/.39)*(1-soft((q-.82)/.18))
        const calor=.27+.18*sin(t*tau*.5)+.16*sin(tau*u)+.23*crest
        return pigmento(bordaEscura,membrana,calor)
      },.044,s<0)
      // Costura arredondada superior da asa.
      const raio=t=>(j===0?10.2-2.6*t:j===1?7.6-1.16*t:6.44*(1-t)**.68)
      tubo(A,raio,t=>raio(t)*.88,(u,t)=>pigmento(pele,luz,.28+.21*sin(tau*u)),[0,1,0],.046,23,32)
      if(!final)oval(A(1),[raio(1),raio(1)*.93,raio(1)],pele,.035)
      const guia=t=>ponto(t,.84+.16*t,(j===0?8.4:5.76)*sqrt(max(0,1-(2*t-1)**2)))
      tubo(guia,t=>3.25*(1-t),t=>2.6*(1-t),luz,normal,.032,14,24)
      const bordo=t=>ponto(.996,t)
      const largura=t=>(j===0?3.1:2.6)*sqrt(max(0,1-t**3))*(j===0?1:soft(t/.2))
      tubo(bordo,largura,largura,pele,normal,.04,14,24)
    }
  }
  for(const s of lados)orelha(s)

  // Cada pata conserva ombro, punho e dedos independentes. O acolchoado
  // claro recobre as juntas e deixa visíveis as pontas escuras no chão.
  function pata(s,frontal){
    const base=(frontal?8:15)+(s<0?3:0)
    const pos=(x,y,z)=>[x*s,y,z]
    const a=frontal?pos(44,49,61):pos(40,54,-10)
    const b=frontal?pos(50,26,72):pos(48,23,-20)
    const c=frontal?pos(52,9,75):pos(51,10,-23)
    const tom=(u,v,p)=>pigmento(gola,tsuka?0xbcb3d5:0xf3c793,.62*soft((p[1]-20)/39))
    usar(base)
    oval(a,[22.7,26.8,23],tom,.035,27)
    const curva=bezier(a,mix(a,b,.32),mix(a,b,.65),b)
    tubo(curva,t=>22-5*t,t=>22-4.8*t,tom,[0,0,1],.033,24,10)
    usar(base+1)
    oval(b,[17,17.3,16.8],gola,.04,24)
    const canela=t=>mix(b,c,t)
    tubo(canela,t=>16.8-t*2.1,t=>16.4-t*2,gola,[0,0,1],.035,21,11)
    usar(base+2)
    oval(c,[15.2,9.3,13.8],gola,.037,24)
    oval(add(c,[0,-8,-3]),[9,2.2,6],tsuka?0x796597:0xb67b6a,.027,16)
    for(const i of [-1,0,1]){
      const f=add(c,[s*i*9.5,-2,7.5-abs(i)])
      oval(f,[6.3,7.2,8.7],gola,.066,18)
      const arranque=add(f,[0,.9,2])
      const garra=bezier(arranque,add(f,[s*i*1.2,2,8]),add(f,[s*i*2,1,13]),add(f,[s*i*2.5,-3.5,15-abs(i)]))
      const raio=t=>5.44*sqrt(max(0,1-t**2.9))
      tubo(garra,raio,t=>raio(t)*1.12,(u,t)=>pigmento(escama,0x948797,.29*t),[0,1,0],.22,18,11)
    }
  }
  for(const s of lados)for(const f of [false,true])pata(s,f)
  const geos=pecas.map(o=>{
    if(o.p.length/8>65535)throw Error('Estouro de índice em PATA')
    return {dados:new Float32Array(o.p),indices:new Uint16Array(o.i),cores:new Float32Array(o.c)}
  })
  pecas.length=0
  saida=null
  geos.expressao=eventos=>{
    for(const fn of callbacks)fn(eventos,geos[1].dados)
  }
  return geos
}
