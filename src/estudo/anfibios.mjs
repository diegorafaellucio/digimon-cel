// Complementos na pose de referência de cada criatura. Conservam os pivôs
// de olhos, mãos, cauda, trompas e dos quatro segmentos de língua.
import {oficina} from './agua.mjs'
import {repouso} from '../modelos/acabamento.mjs'
import {Vector3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'

const {sin,cos,PI,min,max,abs,sqrt}=Math
const V=(...v)=>new Vector3(...v)
const rgb=c=>Array.isArray(c)?c:[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const mix=(a,b,t)=>{const p=rgb(a),q=rgb(b);return p.map((x,k)=>x+(q[k]-x)*min(1,max(0,t)))}
const pow=(x,p)=>Math.sign(x)*Math.pow(abs(x),p)
const marfim=[0x875254,0xc69e88,0xfff0cb,0xfff9eb]
const nanquim=0x191226

// Elipsoide local, com expoente opcional para incisivos e esparadrapos.
function bola(o,pos,r,cor,n=[0,0,1],exp=1,g=.15,d=16){
 const a=V(...n).normalize(),b=V(0,1,0).cross(a).normalize(),c=a.clone().cross(b)
 o.pele((t,v)=>{
   const h=(t-.5)*PI*.9996,s=pow(cos(h),exp)
   return V(...pos).addScaledVector(c,r[1]*pow(sin(h),exp))
     .addScaledVector(b,r[0]*s*pow(cos(v),exp)).addScaledVector(a,-r[2]*s*pow(sin(v),exp))
 },d,Math.ceil(d*.65),typeof cor==='function'?cor:()=>rgb(cor),g)
}

function olho(o,p,n,w,h,r,cor,nivel){
 const a=V(...n).normalize(),b=V(0,1,0).cross(a).normalize(),c=a.clone().cross(b)
 const pt=(x,y,z)=>V(...p).addScaledVector(a,z*r).addScaledVector(b,x*w).addScaledVector(c,y*h).toArray()
 const inicio=o.marcar()
 const camada=(z,l,m,d,col,br=.13)=>bola(o,pt(0,0,z),[w*l,h*m,r*d],col,n,1,br,28+8*nivel)
 if(cor!=='rosa')camada(-.13,1.055,1.055,.86,nanquim)
 camada(0,1,1,1,(t,v,x)=>mix(0xbbb4d3,0xfffef5,.66+(x.y-p[1])/h),.21)
 const iris=o.marcar()
 if(cor==='espiral'){
   camada(.79,.71,.51,.29,0x511722)
   camada(.815,.64,.46,.29,(t,v,x)=>mix(0xffda4d,0xf65317,.5+(x.y-p[1])/h))
   const pts=[]
   for(let i=0;i<=30;i++){
      const f=i/30,v=10.7*f
      pts.push([...pt(.55*f*cos(v),.39*f*sin(v),.82+.29*sqrt(1-.75*f*f)),1.15-.32*f])
   }
   o.veio(pts,[0x291525,0x6c2421],{passos:44,arcos:5,eixo:n})
 }else if(cor==='rosa'){
   camada(.75,.60,.63,.35,0x40152a)
   camada(.79,.54,.58,.33,(t,v,x)=>mix(0xff9fb2,0xb0105c,.54+(x.y-p[1])/h),.28)
   camada(.95,.31,.39,.20,0x160f22)
 }else camada(.77,.65,.73,.48,0x140f20)
 bola(o,pt(-.19,.23,cor?1.10:1.204),[w*.134,w*.16,r*.09],0xffffff,n)
 bola(o,pt(.18,-.18,cor?1.12:1.225),[w*.066,w*.064,r*.05],0xfff8ea,n)
 o.registrar(cor==='rosa'?iris:inicio,o.marcar(),p[1])
}

function lesma(of,nivel){
 for(const s of [1,-1]){
   const o=of(s===1?11:15,true)
   olho(o,[40*s,263,30],[-.17*s,-.145*s,1],37,37,36,'rosa',nivel)
   o.fechar()
 }
 const d=of(1)
 for(const s of [1,-1]){
   for(const [x,y,z,w,h,a] of [[14,131,99,13.6,15.4,.15],[36,130,88,10,14,.57],[50,127,71,9.2,13,.87],[56,126,55,6.8,11,1.8]]){
     bola(d,[x*s,y,z],[w,h,7.9],(t,v,p)=>mix(0xfffbee,0xd6a38e,(p.y-y)/h),[a*s,.04,1],.29,.17,20)
   }
 }
 d.fechar()
 const ling=[
  [[0,55,29,28,9],[0,65,48,34,12],[0,86,84,38,14],[0,95,113,39,14],[0,95,123,35,10]],
  [[0,94,102,34,10],[0,95,112,39,14],[0,96,133,39,14],[0,93,146,39,14],[0,90,153,34,10]],
  [[0,96,137,34,9],[0,93,145,39,14],[0,85,163,38,14],[0,72,179,36,13],[0,66,184,30,10]],
  [[0,79,172,30,10],[0,72,179,36,13],[0,53,193,34,13],[0,41,199,29,12],[0,35,202,21,9],[0,32,203,11,6],[0,31,204,.6,.3]]
 ]
 ling.forEach((p,i)=>{
   const o=of(16+i,true)
   o.veio(p,(t,a,x)=>{
     const f=sin(a),linha=Math.exp(-(x.x*x.x/29))
     const topo=mix(0xff8498,0xbf305c,linha*.68)
     return mix(0xa71d52,topo,.45+f*.6)
   },{passos:i===3?14:9,arcos:32,brilho:.45})
   o.fechar()
 })
}

function girino(of,nivel){
 const o=of(0,true)
 const pele=(t,a,p)=>mix(0x201637,0x523880,(p.y-28)/134)
 const pigmento=(t,a,p)=>mix(pele(t,a,p),mix(0xd8cae1,0xfff9e8,p.y/50),(67-p.y+.085*(p.z-172))*.45)
 bola(o,[-8,86,81],[87,86,96],pigmento,[0,0,1],.93,.22,48+16*nivel)
 for(const s of [-1,1]){
   olho(o,[-8+s*54,106,149],[.56*s,.24,1],19,25,10,null,nivel)
 }
 const z=x=>81+96*(1-Math.pow(abs(x)/87,2.15)-.018)**.464
 const pts=[]
 for(let i=-8;i<=8;i++){
    const x=8*i
    pts.push([x-8,70+.0009*x*x,z(x),1.55-.6*(i/8)**4])
 }
 o.veio(pts,[0x2e133c,0x180d21,0x30152e],{eixo:[0,1,0],passos:24})
 for(const s of [-1,1])for(const [x,d] of [[24,1],[43,-1],[58,1]]){
   const y=70+x*x*.0009,a=x*s-8
   o.veio([[a,y-2*d,z(x),5.7,4],[a,y+2*d,z(x)+2,5.5,4.4],[a-s,y+8*d,z(x)+3,3.1,2.4],[a-3*s,y+12*d,z(x)+2,.25] ],marfim)
 }
 o.fechar()
 const violeta=[0x2c1b4e,0x51377e,0x392557]
 for(const [k,pts] of [[1,[[65,62,94,9],[77,57,103,15],[89,52,110,17],[103,39,128,13]]],[3,[[-79,62,84,9],[-90,57,91,15],[-105,49,101,17],[-118,39,112,13]]],[5,[[0,55,38,39],[0,56,0,46],[-4,51,-35,30],[-8,52,-46,14]]],[6,[[-3,51,-22,23],[-4,51,-36,30],[-9,54,-50,24],[-14,61,-62,18],[-17,65,-71,8]]]]){
   const p=of(k,true);p.veio(pts,violeta,{arcos:18,passos:12});p.fechar()
 }
 for(const [k,base,palma,unhas] of [
    [2,[101,40,127],[120,27,156],[[101,25,166,103,-3,209],[123,22,164,137,0,201],[137,23,154,168,9,185]]],
    [4,[-118,39,112],[-141,26,139],[[-128,23,150,-131,-3,194],[-145,22,146,-163,-2,181],[-157,23,135,-192,7,160]]]
 ]){
   const p=of(k,true)
   const [x,y,z]=palma
   p.veio([[base[0],base[1]+2,base[2]-7,10],[...base,15],[.5*(x+base[0]),34,z-16,22,19],[...palma,31,19],[x,19,z+14,23,13]],violeta,{arcos:20,passos:13})
   for(const [a,b,c,u,v,w] of unhas){
     bola(p,[a,b,c],[13,14,15],0x362250)
     p.veio([[a,b,c,11],[a*.8+u*.2,b,c+10,12.5],[a*.38+u*.62,b-5,c*.35+w*.65,8],[u,v,w,.28]],marfim,{arcos:12,passos:9})
   }
   p.fechar()
 }
}

// Perfil contínuo da campana. A borda volta por dentro até a garganta
// escura da trompa. O brilho cobre tanto o tubo como o metal dobrado.
function corneta(o,centro,normal,r,curva,nivel){
 const ouro=[0x7c4021,0xb57125,0xffc04d,0xffdf77,0xe79e36]
 const A=V(...normal).normalize(),B=V(0,1,0).cross(A).normalize(),C=A.clone().cross(B)
 const ponto=(z,a=0,raio=0)=>V(...centro).addScaledVector(A,z*r).addScaledVector(B,cos(a)*raio*r).addScaledVector(C,sin(a)*raio*r)
 curva.push([...ponto(-1.22).toArray(),r*.431],[...ponto(-1.04).toArray(),r*.43])
 o.veio(curva,ouro,{brilho:.82,arcos:18,passos:curva.length*4})
 const perfil=[[-1.22,.433,0xeaa72c],[-1.04,.44,0xffde65],[-1.01,.45,0xe19d31],[-.988,.48,0xffea83],[-.96,.45,0xc18526],[-.939,.458,0xfabd42],[-.916,.49,0xffeb89],[-.89,.463,0xc58526],[-.86,.47,0xffd95e],[-.64,.54,0xffcd50],[-.38,.67,0xffcd50],[-.16,.84,0xd08220],[-.07,.96,0xa16322],[-.066,.99,0xedac32],[-.022,1.026,0xffd446],[.036,1.026,0xffeb76],[.069,.983,0xfffab6],[.049,.93,0xffdb64],[.009,.91,0xab631f],[-.105,.801,0xffc244],[-.35,.603,0xd07c23],[-.52,.47,0x86421a],[-.602,.44,0x4b1f1a],[-.665,.421,0x1c1119],[-.68,.01,0x180e19]]
 o.pele((t,a)=>{
   const [z,u]=perfil[Math.round(t*(perfil.length-1))]
   return ponto(z,a,u)
 },26+10*nivel,perfil.length-1,(t,a)=>mix(perfil[Math.round(t*(perfil.length-1))][2],0xfff9b5,.34*max(0,cos(4*a+1))**7*(1-t)),.73)
 o.fechar()
}

function sapo(of,nivel,cabeca){
 // Descartar apenas as duas íris sobrepostas do acabamento anterior.
 cabeca.indices=cabeca.indices.filter(k=>cabeca.cores[k*4+3]>=0)
 const rosto=of(2)
 for(const s of [1,-1]){
   const y=s>0?297:288
   olho(rosto,[22*s,y,71],[.23*s,.12,1],21.2,s>0?29:25,18.6,'espiral',nivel)
   const dedos=of(s>0?7:10,true)
   const verde=[0x387638,0x71bd38,0x91d951,0x4a9b3c]
   const dedosFim=[[60,103,80],[88,77,68],[108,67,33]]
   for(let j=0;j<2;j++){
     const v=dedosFim[j],u=dedosFim[j+1]
     const arcos=[]
     for(let i=0;i<6;i++){
       const f=i/5,g=.82-.1*sin(PI*f)
       const ponto=V(...v).lerp(V(...u),f).lerp(V(68,115,24),1-g)
       arcos.push([...ponto.toArray(),3.5,3])
     }
     // Membrana amarela entre os raios dos dedos.
     dedos.veio([[68,115,24,4,2],[...V(...arcos[0]).lerp(V(...arcos[5]),.5).lerp(V(68,115,24),.55).toArray(),11,3],[...arcos[2].slice(0,3),18,2],[...arcos[3].slice(0,3),13,1]],
       [0xd27a14,0xfac134,0xffe56d],{eixo:V(...u).sub(V(...v)).multiply(V(s,1,1)).toArray(),lado:s})
   }
   bola(dedos,[70*s,110,24],[12,12,13],0x72bd39)
   for(const [x,y,z] of dedosFim){
     dedos.veio([[68,115,24,7],[70+(x-69)*.41,116+(y-115)*.41,22+(z-22)*.39,6],[x,y,z,4]],verde,{lado:s})
     bola(dedos,[x*s,y,z],[7,6,7],0x8fcb3c)
   }
   dedos.fechar()
 }
 rosto.fechar()
 corneta(of(4,true),[-88,304,-12],[-.57,.12,.81],34,
    [[0,174,-18,9],[-34,174,-3,11],[-26,170,36,12],[27,177,47,15],[60,205,6,15],[42,251,-46,14],[-17,293,-65,14]],nivel)
}

function xogum(of,nivel){
 const corpo=of(0)
 for(const s of [-1,1]){
   corneta(of(s>0?4:5,true),[236*s,636,-232],[.132*s,.4,1],122,
     [[135*s,271,-230,20],[152*s,331,-368,25],[190*s,410,-424,31],[211*s,491,-426,43]],nivel)
   for(let j=0;j<4;j++){
     const a=(j+.49)*.554
     const x=s*sin(a),z=cos(a)
     const nervura=[[134*x,377,138*z-39,13,6],[221*x,371,231*z-39,55,15],[278*x,343,291*z-39,53,15],[334*x,306+(j%2)*18,351*z-39,2,1]]
     corpo.veio(nervura,(t,a)=>mix(0x42743a,0xd9e958,.32+abs(sin(a))*.47+.2*t),{eixo:[z,0,-x],arcos:10})
     corpo.veio(nervura.map(([x,y,z],k)=>[x,y+[4,13,18,0][k],z,k===3?1:4]),[0x8dba43,0xe8f567])
   }
 }
 // Bandagem dupla com extremidades curvas e furos em pares.
 for(const s of [1,-1]){
   const pos=(u,v)=>[u+v*s,149+u*s-v,315+s*5.5-(u+v*s)**2*.00141-(u*s-v)*.165-(u*s-v)**2*.0017]
   const linha=[]
   for(const [u,r] of [[-58,1],[-56,15],[-50,26],[-30,26],[0,26],[30,26],[50,26],[56,15],[58,1]])linha.push([...pos(u,0),r,5.7])
   corpo.veio(linha,(t,a)=>mix(0xde9c58,0xffedbc,.84*abs(sin(a))),{eixo:[s,-1,0],arcos:18,passos:24})
   for(const u of [-46,-34,34,46])for(const v of [-5.5,5.5]){
     const [x,y,z]=pos(u,v)
     bola(corpo,[x,y,z+4],[3.2,3.2,1.6],0x975133)
   }
 }
 corpo.fechar()
}

export function anfibios(id,m,nivel,objetos){
 const pose=repouso(m)
 const intervalos=[]
 function of(k,substituir=false){
   const obj=objetos[k]
   const o=oficina(obj,pose[k],nivel,substituir)
   o.marcar=()=>{o.fechar();return obj.dados.length}
   o.registrar=(inicio,fim,y)=>intervalos.push({obj,inicio,fim,y,mat:pose[k]})
   return o
 }
 if(id===110)sapo(of,nivel,objetos[2])
 if(id===119)xogum(of,nivel)
 if(id===109)girino(of,nivel)
 if([11,135,87].includes(id))lesma(of,nivel)
 if(intervalos.length){
   // A TIM troca as regiões de pálpebra conforme o clipe. Animar só as
   // camadas esculpidas, mantendo a esfera branca das lesmas no lugar.
   const mudancas=intervalos.map(({obj,inicio,fim,y,mat})=>{
     const original=obj.dados.slice(inicio,fim)
     const inv=mat.clone().invert().elements
     const a=mat.elements
     const offset=[]
     for(let j=0;j<original.length;j+=8){
       const h=a[1]*original[j]+a[5]*original[j+1]+a[9]*original[j+2]+a[13]
       offset.push(h-y)
     }
     return (f,deslocamento)=>{
       for(let j=0;j<original.length;j+=8){
         const delta=(f-1)*offset[j/8]+deslocamento
         for(let i=0;i<3;i++)obj.dados[inicio+j+i]=original[j+i]+inv[4+i]*delta
       }
     }
   })
   const dst=id===109?5680:0
   objetos.expressao=eventos=>{
     const v=eventos.filter(e=>e[2]===dst).at(-1)?.[0]
     const fechado=id===109?v===12320:id===110?v===9216:v===8192
     const parcial=id===109?v===10272:id===110?v===6144:v===4096
     const f=fechado?.074:parcial?.57:1
     mudancas.forEach(ajustar=>ajustar(f,parcial?-4:0))
   }
 }
}

