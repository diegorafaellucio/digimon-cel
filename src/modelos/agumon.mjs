// AGUM.MMD e YKAG.MMD. Superfícies desenhadas sobre a pose de repouso do disco.
// Silhueta de referência: https://digimon-story.mtwildwood.net/digimon/agumon/
// Variante de neve: https://digimon.net/reference_en/detail.php?directory_name=yukiagumon
// Comprimento dos membros, articulações e quatro expressões seguem os dois MMD.
import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import { animacao } from './malha.mjs'
const {sin,cos,abs,sqrt,PI,min,max,exp}=Math, TAU=2*PI
const smooth=x=>x<0?0:x>=1?1:(3-2*x)*x*x
const sat=x=>min(1,max(0,x)), mix=(a,b,t)=>a+(b-a)*t
const plus=(p,v,k=1)=>[p[0]+k*v[0],p[1]+k*v[1],p[2]+k*v[2]]
const unit=(x,y,z)=>{const s=1/(Math.hypot(x,y,z)||1);return [x*s,y*s,z*s]}
const dir=(a,b)=>unit(a[0]-b[0],a[1]-b[1],a[2]-b[2])
const cross=([a,b,c],[x,y,z])=>unit(b*z-c*y,c*x-a*z,a*y-b*x)
const blend=(a,b,t)=> {
  t=sat(t)
  return (mix(a>>16,b>>16,t)+.5<<16)|(mix(a>>8&255,b>>8&255,t)+.5<<8)|(mix(a&255,b&255,t)+.5|0)
}
// Interpolação C¹ dos perfis anatômicos em estações igualmente espaçadas.
function curve(rows,t){
  const x=sat(t)*(rows.length-1),i=min(rows.length-2,x|0),u=x-i
  const a=rows[max(0,i-1)],b=rows[i],c=rows[i+1],d=rows[min(rows.length-1,i+2)]
  const p=new Array(b.length)
  for(let j=0;j<b.length;j++) {
    const ab=.5*(c[j]-a[j]),cd=.5*(d[j]-b[j]),bc=c[j]-b[j]
    p[j]=b[j]+u*(ab+u*(3*bc-2*ab-cd+u*(ab+cd-2*bc)))
  }
  return p
}
const X=[1,0,0],Y=[0,1,0],Z=[0,0,1]
function repouso(modelo){
  const a=animacao(modelo,modelo.clipes[0]).quadros[0], juntas=[],volta=[]
  const raiz=new T.Matrix4().makeRotationX(PI)
  for(const [obj,pai] of modelo.ossos){
    const i=juntas.length*9
    const p=new T.Vector3()
    if(i)p.fromArray(a,i+6)
    const q=new T.Quaternion().setFromEuler(new T.Euler(...a.slice(i+3,i+6).map(x=>x*PI/2048)))
    const s=new T.Vector3().fromArray(a,i).multiplyScalar(1/4096)
    const m=new T.Matrix4().compose(p,q,s).premultiply(juntas[pai]??raiz)
    juntas.push(m)
    if(obj>=0)volta[obj]=m.clone().invert()
  }
  return volta
}
export function agumon(id,modelo,nivel){
  const snow=id===71, density=[.45,.69,1][nivel]??1
  const skin=snow?0xe9fcff:0xffaf20, warm=snow?0xadd8ef:0xef8320, sun=snow?0xffffff:0xffd04b
  const amber=snow?0x708da8:0xab501c, ink=0x221528, dark=0x4c192f, gum=0xd35361
  const claw=snow?0xfffaf2:0xfff5de
  const pieces=modelo.objetos.map(()=>({p:[],i:[],c:[]})), bind=repouso(modelo)
  const w=new T.Vector3(),n=new T.Vector3()
  let part=1
  // As superfícies são esculpidas na pose de referência. Os buffers finais já
  // estão nos eixos de cada peça do disco, inclusive as duas arcadas.
  function patch(a,b,point,color,gloss=.034,flip=false,loop=true){
    const U=max(6,Math.round(a*density)),V=max(3,Math.round(b*density)),stride=U+1
    const {p,c,i}=pieces[part], start=p.length/8, M=bind[part]
    const grid=new Array(stride*(V+1))
    for(let y=0;y<=V;y++)for(let x=0;x<=U;x++)grid[y*stride+x]=point(x/U,y/V)
    for(let y=0;y<=V;y++)for(let x=0;x<=U;x++){
      const k=y*stride+x, g=grid[k]
      const j=(y===0?1:y===V?V-1:y)*stride
      const u=dir(grid[j+(x===U?(loop?1:U):x+1)],grid[j+(x===0?(loop?U-1:0):x-1)])
      const v=dir(grid[min(y+1,V)*stride+x],grid[max(y-1,0)*stride+x])
      const norm=flip?cross(v,u):cross(u,v)
      w.fromArray(g).applyMatrix4(M)
      n.fromArray(norm).transformDirection(M)
      p.push(w.x,w.y,w.z,n.x,n.y,n.z,0,0)
      const col=typeof color==='function'?color(x/U,y/V,g):color
      c.push((col>>16&255)/255,(col>>8&255)/255,(col&255)/255,gloss)
      if(x && y){
        const d=start+k,l=d-1,r=d-stride,h=r-1
        if(flip)i.push(h,l,r,r,l,d)
        else i.push(h,r,l,r,d,l)
      }
    }
  }
  function oval(p,r,col,gloss=.034,steps=28,axes=[X,Y,Z]){
    patch(steps,steps/2,(u,v)=>{
      const t=TAU*u,a=PI*(v-.5)
      return plus(plus(plus(p,axes[0],r[0]*cos(a)*cos(t)),axes[1],r[1]*cos(a)*sin(t)),axes[2],r[2]*sin(a))
    },col,gloss)
  }
  function sweep(rows,col,up=Y,gloss=.034,rings=24,count=rows.length*4){
    let current=-1,p,f,h
    patch(rings,count,(u,v)=>{
      if(v!==current){
        const tangent=dir(curve(rows,v+.0001),curve(rows,v-.0001))
        f=cross(up,tangent);h=cross(tangent,f);p=curve(rows,v);current=v
      }
      const a=TAU*u
      return plus(plus(p,f,p[3]*cos(a)),h,(p[4]??p[3])*sin(a))
    },col,gloss)
  }
  // O topo plano do focinho desce da testa até a ponta. Os dois lados
  // da boca compartilham a mesma curva de referência na pose 0.
  // Cada estação indica profundidade, meia largura, base, topo e arco frontal.
  const skull=[
    [-22,0,204,204,0],[-20,16,183,218,0],[-14,29,165,232,0],
    [-3,39,153,242,1],[9,46,146,248,4],[19,49,145,251,7],
    [28,49,151,253,9],[35,47.5,169,253,10],[40,45,181,253,11],
    [46,42,182,253,12],[53,38.6,175,252,14],[60,35,172,247,14],
    [68,32,170,240,12],[74,30,168,234,9],[77,29,167,230,7],
    [79,28,166,222,3],[84,27,165,217,1],[95,26.5,162,211,0],
    [109,26,158,203,0],[120,25,155,197,0],[126,22,156,193,0],
    [129,19,163,191,0],[130,12,175,189,0],[130.5,0,184,184,0]]
  const jaw=[
    [5,0,156,156],[10,26,144,170],[21,39,138,179],[31,44,137,181],
    [40,44,137,181],[46,41,137,180],[53,38,137,174],[60,34,138,171],
    [68,31,139,169],[74,29,140,167],[84,26,141,164],[95,25.5,141,161],
    [106,25,142,158],[113,23.5,144,156],[118,20,147,154],[120,12,149,153],[121,0,151,151]]
  const frac=s=>.5+.5*s*(1+.43*(1-s*s)+.22*(1-s*s)**2)
  const xx=s=>sqrt(max(0,1-s*s))*(1+.37*s*s+.095*s**4)
  function profile(rows){
    return (u,v)=>{
      const [z,w,b,t,r=0]=curve(rows,v), a=TAU*u,s=sin(a),c=cos(a)
      const x=Math.sign(c)*w*xx(s),y=mix(b,t,frac(s))-r*max(0,s)**18
      return [x,y,z]
    }
  }
  // Avaliação inversa na bochecha. As pálpebras e a íris ficam a uma
  // fração de unidade da pele, inclusive nas vistas frontais e em movimento.
  function cheek(z,y){
    let lo=0,hi=1
    for(let i=0;i<16;i++){
      const t=(lo+hi)*.5
      if(curve(skull,t)[0]<z)lo=t
      else hi=t
    }
    const [,w,b,t]=curve(skull,lo)
    lo=-1;hi=1
    for(let i=0;i<16;i++) {
      const s=(lo+hi)/2
      if(mix(b,t,frac(s))<y)lo=s
      else hi=s
    }
    return w*xx(lo)
  }
  const cranium=profile(skull),chin=profile(jaw)
  patch(112,152,cranium,(u,v,[x,y,z])=>{
    const shade=exp(-((y-216)**2/220+(z-49)**2/330))
    const cheek=exp(-((y-181)**2/66+(z-44)**2/196))
    const col=blend(skin,warm,sat((173-y)/56)*.37+.43*shade+.45*cheek)
    const base=blend(col,sun,sat((y-214)/40)*.44+sat((z-66)/42)*sat((y-175)/24)*.34)
    return blend(base,blend(dark,gum,.42*sat((z-60)/56)),smooth((-sin(TAU*u)-.55)*12)*smooth((z-35)/6)*smooth((124-z)/5))
  })
  part=2
  patch(94,91,chin,(u,v,[x,y,z])=>{
    const wet=smooth((sin(TAU*u)-.49)*11)*smooth((z-33)/5)*smooth((117-z)/5)
    return blend(blend(skin,warm,.38*sat((151-y)/22)),blend(dark,gum,.64*sat((z-40)/66)),wet)
  })
  oval([0,174,41],[34,11,18],dark,.018)
  sweep([[0,175,32,0,0],[0,175,46,18,5],[0,169,58,20,7],[0,165,73,20,6],[0,162,87,18,5],
         [0,160,99,14,3],[0,158,105,8,2],[0,157,106,0,0]],
    (u,v,[x])=>blend(0x952843,0xff8188,v-.18*exp(-x*x/2)),Y,.14,32)
  // Somente as quatro presas mais altas passam da borda do lábio.
  function teeth(bottom){
    part=bottom?2:1
    const side=bottom?1:-1
    const row=bottom?[[27,170,61,4],[22,165,76,3],[22,161,92,4],[20,158,106,3],[11,155,113,4]]
      :[[31,174,58,6],[26.8,169,73,7],[24,164,91,5],[23.2,159,109,7],[12,157,119,3]]
    for(const s of [-1,1]) for(const [x,y,z,l] of row){
      const r=l*.45
      sweep([[s*(x-.8),y-side*6,z,r*.44],[s*x,y-side*1.3,z,r],[s*x,y+side*l*.31,z,r*.85],
             [s*(x+.5),y+side*l*.69,z-.45,r*.44],[s*(x+1),y+side*l,z-1.4,0]],
             (u,v)=>blend(0xe1bea4,0xfffae8,v*2.4),Z,.2,18,13)
    }
  }
  teeth(true);teeth(false)
  // Marcas caladas na superfície do crânio. Usar o próprio perfil evita que
  // a narina ou o pequeno ouvido se descolem ao girar em torno do focinho.
  function stamp(u0,v0,du,dv,skew,color,relief,gloss=.032) {
    patch(32,9,(u,v)=>{
      const x=cos(u*TAU)*v,y=sin(u*TAU)*v
      const a=u0+du*x+skew*y,b=v0+dv*y,k=.0002
      const h=dir(cranium(a+k,b),cranium(a-k,b)),l=dir(cranium(a,b+k),cranium(a,b-k))
      return plus(cranium(a,b),cross(h,l),relief(v))
    },color,gloss,du>0)
  }
  for(const s of [-1,1]){
    const U=x=>s===1?x:.5-x
    stamp(U(.114),20.31/23,s*.021,.022,-s*.024,
      (u,v)=>v<.66?ink:v<.8?amber:blend(warm,sun,.57+.4*sin(u*TAU)),r=>.32+1.15*exp(-((r-.73)**2)/.034))
    stamp(U(.047),4.25/23,s*.005,.026,-s*.011,
      (u,v)=>v<.58?dark:v<.73?amber:skin,r=>.3+.55*exp(-((r-.72)**2)/.04))
  }

  // Colo e tronco seguem as duas peças móveis do MMD. O perfil ventral
  // atravessa o quadril e termina na ponta da cauda.
  const torso=[
    [30,0,-3,-3],[32,12,14,-19],[39,25,29,-34],[54,36,39,-42],[70,40,42,-45],
    [84,39,40,-44],[93,36,36,-42],[101,32,31,-39],[111,30,27,-34],
    [120,31,26,-31],[127,30,25,-29],[136,25,24,-24],[149,24,26,-20],
    [157,19,24,-15],[161,0,5,5]]
  function trunk(top){
    const rows=top?[[79,0,-2,-2],[83,21,17,-25],[90,33,32,-38],...torso.slice(7)]
      :[...torso.slice(0,8),[107,29,27,-34],[114,21,18,-24],[118,0,-2,-2]]
    const section=(u,v)=>{
      let [y,width,front,back]=curve(rows,v),a=TAU*u
      const x=width*cos(a),s=-sin(a)
      let z=mix(back,front,.5+.5*s)
      if(!top && s<0){
        const d=Math.hypot(x/28,(y-86)/(y<86?39:9.8),.07)
        z-=55*exp(-1.16*d**1.55)*s**4
        y+=4.6*exp(-1.2*d**2)*s**4
      }
      if(top && s>0){
        const muscle=exp(-(((abs(x)-14)/14)**2+((y-116-.35*abs(x))/10)**2))
        z+=6.4*muscle*s
      }
      return [x,y,z]
    }
    patch(96,80,section,(u,v,[x,y,z])=>{
      const shade=blend(skin,warm,.35*sat((53-y)/28)+.38*sat((-z-33)/60)+.41*sat((y-115)/26))
      return blend(shade,sun,.37*sat((z-8)/36))
    })
    return section
  }
  part=0
  const chest=trunk(true)
  part=3
  const belly=trunk(false)
  // Garras de base larga e ponta curva, três por extremidade.
  function talon(start,end,r,bend,ground=false) {
    const profile=[[0,.67],[.12,.93],[.24,1],[.46,.86],[.74,.54],[.91,.22],[1,0]]
    const f=dir(end,start),x=cross(Y,f),y=cross(f,x)
    patch(26,22,(u,v)=>{
      const [t,h]=curve(profile,v),taper=h*r,arc=sin(t*PI)
      const center=start.map((a,i)=>mix(a,end[i],t)+arc*bend[i])
      const p=plus(plus(center,x,taper*cos(u*TAU)),y,taper*sin(u*TAU))
      if(ground)p[1]=max(.12,p[1])
      return p
    },(u,v)=>blend(0xaf9294,claw,sat((v-.1)*4)),.28)
  }
  for(const s of [-1,1]){
    const limb=(rows,axis=Y,col=skin,r=30)=>sweep(rows.map(([x,...rest])=>[x*s,...rest]),col,axis,.034,r)
    const warmJoint=(u,v)=>blend(warm,skin,.48+.52*sin(v*PI))
    part=s===1?4:7
    limb([[23,143,4,0],[26,141,5,9],[31,133,5,15],[38,121,4,15],[44,111,4,13],
          [51,98,4,12],[54,90,4,11],[55,82,4,6],[55,80,4,0]],Z,warmJoint)
    part++
    limb([[49,97,-2,0,0],[52,93,0,10,11],[55,89,4,13,14],[59,83,15,16,17],
          [65,77,28,17,19],[72,71,39,16,19],[75,69,49,11,14],[76,68,53,0,0]],Y,warmJoint)
    part++
    limb([[69,72,26,0,0],[72,70,34,13,16],[76,67,45,17,22],[79,63,58,17,27],
          [80,61,70,15,24],[80,61,77,10,19],[80,61,81,0,0]],Y,warmJoint,40)
    for(const d of [-1,0,1]){
      const x=81-3*d*d,y=61+17*d,z=d===0?84:d===1?81:76
      limb([[77-3*d*d,y+4,48,0],[x,y+1,60,10],[x,y,70,12],[x,y,z-2,11.6],
            [x-1,y-1,z+4,9],[x-2,y-1,z+7,0]],Y,(u,v)=>blend(skin,warm,.45*sat((v-.65)*3)))
      talon([s*x,y,z-5],[s*(x-13),y-8+d*7,z+32-3*d*d],9.3,[4*s,4,1])
    }
    part=s===1?10:13
    limb([[21,81,-24,0],[26,74,-20,15],[30,64,-12,20],[34,55,-2,19],
          [38,47,6,15],[41,40,12,9],[42,37,15,0]],X,warmJoint)
    part++
    limb([[42,48,13,0],[40,45,7,12],[36,40,0,14],[32,34,-12,14],
          [30,30,-18,12],[29,26,-25,0]],X,warmJoint)
    part++
    limb([[26,19,-36,0,0],[28,19,-32,14,15],[31,19,-22,21,20],[35,18,-10,23,20],
          [42,17,5,25,18],[51,16,20,31,16.5],[55,15,34,33,14.5],[58,15,48,24,12],[59,16,52,0,0]],Y,warmJoint,44)
    for(const d of [-1,0,1]){
      const x=55+21*d,z=56-7*d-3*d*d
      limb([[41+14*d,15,9,0,0],[48+16*d,14,23-5*d,13,12],[x-3,14,36-6*d,15,14],
            [x+1,14,z-5,14,14],[x+3,14,z+2,12,12],[x+4,14,z+6,0,0]],Y,
            (u,v)=>blend(skin,warm,.51*sat((v-.6)*3)),32)
      talon([s*(x+2),14,z-6],[s*(x+17+5*d),.5,z+36-5*d],12,[s*1.4,4.6,3],true)
    }
  }
  // As trocas da TIM nº 32 controlam o recorte real da íris, das pálpebras
  // e dos reflexos. Os quatro perfis partilham a mesma topologia.
  part=1
  function eyes(state){
    const closed=state===6176, half=state===4128,angry=state===2080
    for(const s of [-1,1]){
      function area(rx,ry,cx,cy,col,depth,gloss,edge=false){
        patch(rx>12?44:rx>5?28:16,ry>12?16:ry>5?10:7,(u,v)=>{
          const q=sin(PI*(u-.5)),x=cx+rx*q,w=ry*cos(PI*(u-.5))
          const r=min(1,abs(x/13.8)),h=sqrt(1-r*r)
          const bottom=-14.8*h-.05*x
          const top=closed?bottom+.01:half?-1.5*h-.05*x:angry?(12-.71*x)*h-.05*x:15.4*h-.05*x
          const a=edge?bottom-1.35*h:max(bottom,min(cy-w,top))
          const b=edge?top+1.55*h:max(bottom,min(cy+w,top))
          const y=215+mix(a,b,v),z=49+x
          return [s*(cheek(z,y)+depth+.72*h*(1-4*(v-.5)**2)*(edge?.1:.1)),y,z]
        },col,gloss,s>0,false)
      }
      area(13.8,16,0,0,0x201624,.29,.012,true)
      area(11.9,14.45,.45,0,(u,v)=>blend(snow?0x71cdfa:0x9ddd35,snow?0x142359:0x14551f,v*1.22),.53,.024)
      area(7.1,10,.9,1.5,0x0c1220,.77,.032)
      area(2.8,3.2,4.5,6.8,0xffffff,.96,.024)
      area(1,1.15,-3.7,-6.2,0xfffee3,1.12,.024)
      for(const d of [-1,1]){
        patch(10,4,(u,v)=>{
          const z=49+d*(12+6*u),y=215-1.6*d+3*u+mix(-3.5,2.4,v)*(1-u)
          return [s*(cheek(z,y)+.3),y,z]
        },ink,.012,s*d>0,false)
      }
    }
  }
  const start=pieces[1].p.length,states=new Map()
  for(const mode of [8224,4128,6176,2080]){
    const head=pieces[1],begin=head.i.length
    eyes(mode)
    states.set(mode,new Float32Array(head.p.slice(start)))
    if(mode!==2080){
      head.p.length=start;head.i.length=begin;head.c.length=start/2
    }
  }
  const result=pieces.map(({p,i,c})=>{
    if(p.length/8>65535)throw Error('Índice fora da faixa do MMD')
    return {dados:new Float32Array(p),indices:new Uint16Array(i),cores:new Float32Array(c)}
  })
  let last
  result.expressao=eventos=>{
    let eye=8224
    for(const [src,,dst] of eventos)if(dst===32&&states.has(src))eye=src
    if(eye!==last)result[1].dados.set(states.get(eye),start)
    last=eye
  }
  result.expressao([])
  return result
}

