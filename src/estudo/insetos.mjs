// Remates articulados no espaço da pose inicial de cada modelo do disco.
// Cada parte regressa à junta de origem antes de entrar na animação.
import {Vector3,CatmullRomCurve3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {repouso} from '../modelos/acabamento.mjs'
import {oficina} from './agua.mjs'
const {PI,sin,cos,abs,min,max,sqrt,exp}=Math
const V=(...x)=>new Vector3(...x)
const rgb=c=>Array.isArray(c)?c:[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const misturar=(a,b,f)=>{const p=rgb(a),q=rgb(b);return p.map((v,k)=>v+(q[k]-v)*max(0,min(1,f)))}
const marfim=[0x854244,0xcb9e75,0xffe8c3,0xfffced]
const aco=[0x4a354b,0x77627a,0xf2dbdd,0xd6d9f0,0x8081a8,0xfff7ea]
const ouro=[0x693224,0xe2881f,0xffdd61,0xffbb37,0xfff8c1]
const carmim=[0x622035,0xb4283c,0xed4954,0xd81e39,0x771535]
function gota(o,centro,raios,cor,n=[0,0,1],gloss=.24,q=18){
 const a=V(...n).normalize(),b=V(0,1,0).cross(a).normalize(),c=a.clone().cross(b)
 o.pele((t,v)=>{
   const ang=(t-.5)*PI*.9995
   return V(...centro).addScaledVector(a,raios[2]*sin(ang))
    .addScaledVector(b,raios[0]*cos(ang)*cos(v)).addScaledVector(c,raios[1]*cos(ang)*sin(v))
 },q,Math.ceil(q*.62),typeof cor==='function'?cor:()=>rgb(cor),gloss)
}

// Bordos anterior e posterior de cada asa. Pontos de inserção e envergadura
// vêm dos perfis do disco. As nervuras acompanham a curvatura da membrana.
const perfis=[
 [ [[17,269,-35],[48,260,-39],[178,316,-76],[250,360,-110],[274,382,-125]],
   [[17,272,-35],[106,406,-65],[176,432,-97],[214,428,-105],[274,382,-125]] ],
 [ [[16,247,-22],[39,226,-29],[165,195,-97],[224,190,-145],[264,189,-177]],
   [[16,251,-22],[68,283,-58],[155,319,-110],[230,269,-166],[264,189,-177]] ],
 [ [[20,273,-35],[70,271,-33],[102,270,-52],[150,338,-89],[158,392,-139],[125,421,-163]],
   [[20,276,-35],[22,296,-46],[39,343,-71],[80,386,-89],[110,408,-143],[125,421,-163]] ],
 [ [[15,248,-22],[48,244,-26],[139,271,-118],[168,315,-233],[148,341,-270]],
   [[15,251,-22],[16,260,-36],[74,311,-150],[121,331,-233],[148,341,-270]] ],
 [ [[20,273,-35],[96,270,-32],[142,269,-62],[214,372,-115],[227,453,-191],[178,494,-227]],
   [[20,276,-35],[22,308,-52],[52,384,-97],[110,442,-118],[155,473,-202],[178,494,-227]] ],
 [ [[15,248,-22],[60,242,-27],[183,278,-152],[221,339,-307],[195,373,-357]],
   [[15,251,-22],[16,264,-41],[94,333,-196],[163,359,-308],[195,373,-357]] ]
]
function asa(o,tipo,s,nivel){
 const dura=tipo===2||tipo===4,azul=tipo<2
 const pal=azul?[0x443274,0xffd43b,0xfff38e,0x26203a]:
    tipo===2?[0x75202e,0xdc3224,0xff8653,0x26172a]:
    tipo===4?[0x955020,0xffb72d,0xfff17c,0x301727]:[0x493869,0xaac4f4,0xf2f7ff,0x392656]
 const [baixa,alta]=perfis[tipo].map(arr=>new CatmullRomCurve3(arr.map(([x,y,z])=>V(s*x,y,z)),false,'catmullrom',.37))
 function ponto(t,u,f){
   const a=baixa.getPoint(t),b=alta.getPoint(t)
   const n=alta.getTangent(t).add(baixa.getTangent(t)).cross(b.clone().sub(a)).normalize()
   const p=a.lerp(b,u)
   const esp=dura?14:2.5
   return p.addScaledVector(n,((dura?4:1)*s+esp*f)*(.08+.92*sin(t*PI)**.65))
 }
 o.pele((t,a)=>ponto(t,.5+.5*cos(a),sin(a)),28+nivel*8,20+nivel*7,(t,a)=>{
   const u=.5+.5*cos(a)
   const tom=misturar(pal[1],pal[2],.21+.62*abs(sin(a))**2+.09*cos(5*t))
   const m=misturar(tom,pal[0],.65*abs(cos(a))**14+.57*(1-t)**4)
   const manchas=dura?[[.61,.41,.056,.075],[.867,.46,.055,.106],[.265,.52,.04,.106]]:
      [[.22,.41,.067,.09],[.8,.544,.075,.092],[.905,.43,.072,.117]]
   let tinta=m
   for(const [x,y,rx,ry] of manchas){
     const d=((t-x)/rx)**2+((u-y)/ry)**2
     tinta=misturar(tinta,pal[3],(1.25-d)*3)
   }
   return tinta
 },dura?.58:.16,true)
 function nervura(inicio,fim,u,v,r,sign,cor){
   const pts=[]
   for(let k=0;k<=9;k++){
     const f=k/9,t=inicio+(fim-inicio)*f,q=u+(v-u)*f
     const xyz=ponto(t,q,sign*sqrt(max(0,4*q*(1-q))))
     pts.push([...xyz.toArray(),r*(.99-.71*f)])
   }
   o.veio(pts,cor,{eixo:[0,1,0],passos:12,arcos:5,brilho:.34})
 }
 nervura(0,1,1,1,dura?5:4.7,0,[pal[0],azul?0x8263ac:pal[1],pal[0]])
 nervura(0,1,0,0,dura?4:2.6,0,[pal[0],pal[0]])
 for(const sign of [-1,1]){
   if(dura)nervura(.05,.96,.5,.75,2.65,sign,[pal[0],pal[2],pal[1]])
   else{
     const tinta=[pal[0],azul?0x926342:0x686288,pal[0]]
     nervura(.04,.95,.63,.82,2.45,sign,tinta)
     nervura(.06,.83,.29,.26,1.82,sign,tinta)
     for(let k=0;k<3;k++)nervura(.19+.184*k,.46+.18*k,.66+.037*k,.05,1.6,sign,tinta)
   }
 }
 o.fechar()
}

// Falanges nos quatro referenciais locais do Kabuterimon. O segundo par
// possui a palma girada no eixo longitudinal no modelo original.
function mao(o,tras,s){
 const rotacao=tras?.75:0
 const map=p=>p.map(([x,y,z,r,h])=>[x,y*cos(rotacao)-z*sin(rotacao),s*(z*cos(rotacao)+y*sin(rotacao)),r,h])
 const armadura=[0x302148,0x484281,0x8a83bf,0x504987,0x302046]
 const unha=[0x30204a,0x51446b,0x8c7fbd,0xe9dcfa]
 const op={eixo:[0,1,0],arcos:10,passos:11,brilho:.38}
 o.veio(map([[-9,0,0,15],[-2,0,0,22],[18,4,2,25],[38,6,9,37,22],[54,5,12,36,18],[63,7,14,22,11]]),armadura,op)
 const dedos=[
   [[42,30,-4],[67,39,-19],[84,45,-39],[106,30,-59]],
   [[48,21,6],[80,28,3],[100,31,-9],[126,17,-29]],
   [[54,6,14],[81,8,19],[112,9,22],[138,-2,4]],
   [[43,-14,15],[69,-21,26],[102,-21,38],[128,-35,19]],
   [[28,-16,11],[34,-38,15],[51,-61,10],[78,-76,9]]
 ]
 for(const [a,b,c,d] of dedos){
   o.veio(map([[...a,11],[...b,14],[...c,11]]),armadura,op)
   const meio=V(...c).lerp(V(...d),.57);meio.y+=3
   o.veio(map([[...V(...c).lerp(V(...b),.26).toArray(),10],[...c,13],[...meio.toArray(),7],[...d,.1]]),unha,op)
 }
 o.fechar()
}
function besouro(id,of,nivel){
 const ku=id===51||id===169,h=id===60
 for(const s of [-1,1]){
   const j=(ku?5:3)+(s<0?1:0),tipo=ku?2:h?4:0
   asa(of(j,true),tipo,s,nivel)
   asa(of(j+2,true),tipo+1,s,nivel)
 }
 const cabeca=of(1),boca=of(2)
 if(ku){
   for(const s of [1,-1]){
     // Cada mandíbula tem pivô próprio. As duas serrilhas se cruzam ao morder.
     const p=of(s===1?3:4,true)
     const cor=[0x982834,0xfc813b,0xea4923,0xf66426,0xff9946,0x763034]
     p.veio([[49,301,143,15,19],[62,299,174,29,24],[103,284,209,23,20],[103,255,254,19,15],
       [102,252,291,17,14],[119,251,337,24,17],[91,240,360,12,10],[54,225,391,.18]],
       cor,{lado:s,arcos:16,passos:24,brilho:.43})
     for(let i=0;i<2;i++){
       const z=258+i*42
       p.veio([[103,253,z+4,15],[84,252,z+3,13],[68,252,z,7],[i?47:56,249,z-3,.33]],
        [0xb03821,0xf57b3c,0xa12721,0x4a1423],{lado:s,eixo:[0,1,0],arcos:11,brilho:.44})
     }
     p.veio([[67,320,177,1],[101,303,209,4],[104,268,256,3],[106,267,298,2],[120,267,339,3],[91,249,359,.1]],
       [0x8f2221,0xffad62,0xfc8b4c,0xb43326],{lado:s,eixo:[0,1,0],passos:18})
     p.fechar()
     cabeca.veio([[10,353,65,1],[36,353,101,6],[54,339,136,7],[52,320,176,4],[41,310,191,.4]],
        [0x8f2232,0xc93e28,0xfa7233,0xff944a],{lado:s,arcos:10,passos:14})
   }
   for(let i=-3;i<=3;i++){
     const x=i*10
     const y=abs(i)*1.24
     cabeca.veio([[x,270,182-y,3],[x,260,182-y,5.5],[x,249,182-y,4],[x,245+y,181-y,.35]],marfim)
     boca.veio([[x,165,177-y,3],[x,172,177-y,5.4],[x,179,177-y,4],[x,185-y,176-y,.3]],marfim)
   }
 }else{
   if(h){
     // As três pontas da coroa são independentes da arcada inferior.
     cabeca.veio([[0,323,104,11],[0,330,151,25],[0,323,197,25],[0,316,242,23],[0,284,304,20],
        [0,251,351,17],[0,251,379,12],[0,260,415,.18]],ouro,{brilho:.73,arcos:18,passos:27})
     for(const s of [-1,1]){
       const o={lado:s,brilho:.69,arcos:16,passos:20}
       cabeca.veio([[71,315,24,28],[109,330,88,34],[148,344,139,29],[171,350,210,25],
          [146,336,290,20],[106,316,313,11],[54,286,331,.4]],ouro,o)
       cabeca.veio([[149,343,161,4],[137,345,175,10],[116,339,189,5],[108,334,191,.24]],ouro,{...o,eixo:[0,1,0]})
       cabeca.veio([[12,258,301,7],[26,270,309,8],[43,285,315,5],[59,301,315,.33]],ouro,{...o,eixo:[0,1,0]})
     }
   }else{
     cabeca.veio([[0,297,132,25],[0,296,165,29],[0,317,187,22],[0,352,200,20],
       [0,390,226,28],[0,419,244,21],[0,459,245,13],[0,520,242,.18]],aco,{brilho:.69,passos:27,arcos:18})
     cabeca.veio([[0,344,11,8],[0,365,26,17],[0,421,29,16],[0,473,68,.12]],aco,
       {brilho:.52,arcos:13,passos:15})
   }
   for(const s of [1,-1]){
     const lado={lado:s}
     const cor=h?ouro:aco
     cabeca.veio([[24,343,47,2],[55,329,74,7],[74,293,98,8],[59,274,112,7],[35,254,144,2]],
       cor,{...lado,arcos:12,passos:14,brilho:.55})
     // Os dentes de Kabuterimon ficam expostos nos dois lados da língua.
     for(let j=0;j<4;j++){
       const y=261-9*j,z=121+10*j,x=53-j*4
       cabeca.veio([[x,y+5,z,3],[x-2,y,z,6],[x-8,y-5,z+5,4],[x-15,y-8,z+9,.1]],marfim,lado)
     }
   }
   for(let i=-2;i<=2;i++){
     const x=i*12,z=(h?149:172)-abs(i)*.55
     boca.veio([[x,207,z,4],[x,217,z,7],[x,226,z,5],[x*.86,235,z+2,.12]],marfim)
   }
 }
 cabeca.fechar()
 boca.fechar()
 // Sobrecapas das articulações. Manter os punhos e as garras colados aos
 // respectivos ossos, inclusive nos golpes em que eles giram para trás.
 const braco=h?ouro:ku?[0x802431,0xf06a2d,0xfe8646,0xb72920]:[0x261a4e,0x5c57a9,0x8c8bda,0x433360]
 for(const s of [-1,1]){
   const k=(ku?9:7)+(s===1?0:h?2:3)
   const b=of(k)
   const x=s>0?118:126,y=s>0?211:227
   b.veio([[83,249,48,13],[93,244,48,24],[x-6,y+7,47,20],[x,y,47,14]],braco,
     {lado:s,eixo:[0,0,1],arcos:14,passos:9,brilho:.43})
   b.fechar()
 }
}

function tentomon(of,nivel){
 const rosto=of(6),casco=of(0)
 const latão=[0x70372d,0xffab21,0xffd529,0xfffc7f]
 for(const s of [1,-1]){
   // Córnea convexa em tons de esmeralda. A variação local de cor marca
   // as pequenas facetas do olho composto sem uma textura suplementar.
   const normal=[.87*s,.07,1]
   const n=V(...normal).normalize()
   const b=V(0,1,0).cross(n).normalize(),c=n.clone().cross(b)
   const centro=(x,y,z)=>V(49*s,167,122).addScaledVector(b,x).addScaledVector(c,y).addScaledVector(n,z).toArray()
   gota(rosto,centro(0,0,-3),[36.2,39,31],0x301631,normal,.21,28)
   gota(rosto,centro(0,0,0),[35,38,34],(t,a,p)=>{
     const h=(p.y-167)/36
     const k=cos(21*a)*cos(42*PI*t)
     const base=misturar(0x08634f,0x36d567,.64-.45*h+.048*k)
     return misturar(base,0xb8ff7e,.59*exp(-(((h+.62)*4)**2)))
   },normal,.69,40+16*nivel)
   gota(rosto,centro(-9,16,29.2),[5.7,7.7,2.2],0xe5fff0,normal)
   gota(rosto,centro(-1,21,28),[2.15,2.4,1.5],0xfcffdf,normal)
   gota(rosto,centro(7,-21,26.7),[2.2,2.1,1.7],0xc0ffd4,normal)
   // Máculas simétricas em alto-relevo sobre os élitros.
   gota(casco,[79*s,145,-61],[28,26,9],0x3c2338,[.62*s,-.11,-.77],.48,24)
   gota(casco,[80*s,203,22],[27,25,9],0x3a2133,[.72*s,.70,.08],.5,22)
   const raio=of(s>0?9:11,true),ponta=of(s>0?10:12,true)
   const spec={lado:s,brilho:.3,arcos:10,passos:16}
   raio.veio([[21,196,133,3,2],[24,209,131,6,3],[34,236,115,7.4,4],[44,247,110,15,5],
    [42,249,98,14,4],[40,251,75,10,3],[39,251,65,6,2]],latão,spec)
   ponta.veio([[39,251,75,7,2],[42,253,68,10,4],[54,275,49,13,5],[58,283,41,14,5],
    [58,276,27,8,3],[55,257,-10,.15]],latão,spec)
   raio.fechar();ponta.fechar()
   const face=of(s>0?7:8)
   face.veio([[50,114,109,7],[53,115,132,13],[48,112,147,11],[37,107,155,7],[22,109,156,.16]],aco,
      {lado:s,brilho:.55,arcos:14,passos:11})
   face.fechar()
   const ante=of(s>0?14:16,true)
   const lado={lado:s,arcos:15,passos:14}
   ante.veio([[100,65,48,10],[103,65,59,14],[116,59,78,23],[136,67,105,24],[140,69,125,27],[144,69,135,25]],
     carmim,{...lado,brilho:.5})
   ante.veio([[106,65,52,11],[108,61,65,17],[109,60,68,16]],aco,lado)
   ante.veio([[137,70,120,21],[141,69,130,29],[153,66,151,21],[170,54,176,9],[181,38,195,.2]],
     [0x3b263a,0x725575,0xa0a7c1,0xf1f0fa,0xfffafa],{...lado,brilho:.66})
   ante.fechar()
   const pe=of(s>0?22:24)
   for(const [x,z] of [[90,42],[114,-72],[36,-99],[2,-30]]){
     const a=59*.64+.36*x,b=-46*.64+.36*z
     pe.veio([[a,19,b,9],[(a+x)*.5,16,(b+z)*.5,13],[x*.83+a*.17,7,z*.83+b*.17,5],[x,0,z,.12]],
       aco,{lado:s,eixo:[0,1,0],arcos:10,passos:10,chao:true,brilho:.38})
   }
   pe.fechar()
 }
 rosto.fechar();casco.fechar()
}

// As listras em forma de raio do rosto são alteradas pelas cópias da TIM.
// Mantemos os UVs originais e modelamos o bico articulado, ferrão e patas.
function larva(id,of,nivel){
 const verde=id===74
 const pele=verde?[0x355020,0x619342,0x94ba4e,0x78bc3e]:[0xb25a15,0xf2ad15,0xffda1e,0xffff76]
 const bico=verde?[0x42123c,0x852165,0xda4e95,0x9d347c,0xf585b0]:
    [0x302349,0x374994,0x7998d1,0x4666ab,0xa3c7ed]
 const tinta=verde?0x3d1237:0x242453
 const cabeca=of(0),maxila=of(1),queixo=of(2)
 for(const s of [1,-1]){
    const lado={lado:s}
    const antena=of(s>0?3:4,true)
    antena.veio([[29,198,51,5],[30,207,53,7],[39,256,55,7,4],[53,253,54,11,6],
      [51,272,48,11,6],[57,306,37,10,6],[65,317,31,11,5],[69,331,22,5,3],[71,353,7,.1]],
      pele,{...lado,arcos:16,passos:28,brilho:.24})
    for(const [x,y,z,k] of [[48,255,54,1],[63,316,32,-1]]){
      antena.veio([[x-k*4,y-3,z,7],[x+k*4,y,z,8],[x+k*12,y+2,z+2,.11]],pele,{...lado,eixo:[0,1,0]})
    }
    antena.fechar()
    gota(cabeca,[30*s,205,53],[10,9,10],pele[1])
    // Dobra da bochecha e linha de fechamento do bico.
    maxila.veio([[10,154,106,1],[20,147,105,5],[27,135,98,6],[30,124,92,3],[31,117,89,.11]],
      bico,{...lado,arcos:12,passos:11,brilho:.42})
    maxila.veio([[1,117,115,.4],[12,121,110,1.6],[22,123,104,1.5],[29,120,93,.25]],
      [tinta,tinta],{...lado,eixo:[0,1,0]})
    gota(maxila,[s*13,142,112.6],[1.7,3.3,1.5],tinta,[s*.56,.3,1])
    queixo.veio([[2,110,95,3],[9,112,95,5],[20,115,91,4],[26,120,87,.3]],
       bico,{...lado,eixo:[0,1,0]})
    for(const [k,x,y,z,u,v,w] of [[6,25,87,43,37,78,74],[9,19,56,27,31,36,52],[12,18,30,1,29,4,16]]){
      const pata=of(k+(s>0?0:1),true)
      const q=[x+(u-x)*.5,y+(v-y)*.37,z+(w-z)*.5]
      pata.veio([[x-4,y,z-3,6],[x,y,z,9],[x+3,y-1,z+4,11],[...q,8]],pele,{...lado,arcos:12})
      pata.veio([[x+4,y-2,z+4,5],[...q,10],[u-1,v+5,w-4,5.5],[u,v,w,.1]],bico,
        {...lado,arcos:14,passos:9,brilho:.43})
      pata.fechar()
    }
 }
 cabeca.fechar();maxila.fechar();queixo.fechar()
 const ferrão=of(17,true)
 ferrão.veio([[0,26,-84,8],[0,34,-93,16],[0,42,-103,16],[0,65,-112,12],[1,86,-117,6],[2,104,-119,.1]],
   bico,{arcos:18,passos:18,brilho:.44})
 ferrão.fechar()
}
export function insetos(id,m,nivel,objetos){
 const pose=repouso(m)
 if(id===19||id===141)for(const k of [9,12,15,18])mao(oficina(objetos[k],pose[k].clone().identity(),nivel,true),k>12,[9,15].includes(k)?1:-1)
 const of=(k,trocar=false)=>oficina(objetos[k],pose[k],nivel,trocar)
 if([19,141,51,169,60].includes(id))besouro(id,of,nivel)
 else if(id===111)tentomon(of,nivel)
 else if([32,152,74].includes(id))larva(id,of,nivel)
}

