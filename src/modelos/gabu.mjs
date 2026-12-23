// GABU, EGAB e PSYC. A estampa segue os dois recortes da CLUT 4 da TIM.
// Cada metade mantém sua junta. A faixa lisa dá folga à dobra da cintura.
import { Vector3, Matrix4, Matrix3 } from '../../local/vale-do-vento/node_modules/three/build/three.module.js'

const {abs,cos,sin,sqrt,min,max,exp,PI}=Math, tau=PI*2
const sat=t=>max(0,min(1,t))
const smooth=t=>(3-2*sat(t))*sat(t)**2
const rgb=c=>[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const mix=(a,b,t)=>a+(b-a)*sat(t)
function color(a,b,t){
  return (mix(a>>16,b>>16,t)+.5<<16)|(mix(a>>8&255,b>>8&255,t)+.5<<8)|(mix(a&255,b&255,t)+.5|0)
}
function sample(row,t){
  const k=sat(t)*(row.length-1),i=min(row.length-2,k|0),q=k-i
  const a=row[max(0,i-1)],b=row[i],c=row[i+1],d=row[min(i+2,row.length-1)]
  return b.map((x,j)=>{
    const ab=(c[j]-a[j])*.5,cd=(d[j]-x)*.5,h=c[j]-x
    return x+q*(ab+q*(3*h-2*ab-cd+q*(ab+cd-2*h)))
  })
}
export function gabu(id,m,objetos,bind,nivel){
  if(![17,82,139].includes(id))return
  const psyche=id===82,density=[.54,.76,1][nivel]
  const skin=psyche?0xec6c95:0xefaf42
  const outline=psyche?0x614849:0x53354a
  const base=psyche?0xfff59a:0x57ded4
  const shade=psyche?0xc8d467:0x17788a
  const stroke=psyche?0x80c446:0xe83768
  const accent=psyche?0x4a8a39:0xa72a56
  const pos=new Vector3(),norm=new Vector3()
  let part,data,colors,indices,inv,first
  const uvPage=(i)=>Math.floor(data[i*8+7]*m.tex.altura/m.tex.h)
  function open(i){
    part=i
    data=Array.from(objetos[i].dados)
    colors=Array.from(objetos[i].cores)
    indices=Array.from(objetos[i].indices)
    inv=bind[i].clone().invert()
    first=data.length/8
  }
  function write(){
    if(data.length/8>65535)throw Error('Excesso de vértices na pintura de Gabumon')
    objetos[part].dados=new Float32Array(data)
    objetos[part].cores=new Float32Array(colors)
    objetos[part].indices=new Uint16Array(indices)
  }
  function put(p,n,c,gloss=.05){
    const k=data.length/8
    pos.copy(p).applyMatrix4(inv)
    norm.copy(n).transformDirection(inv)
    data.push(pos.x,pos.y,pos.z,norm.x,norm.y,norm.z,0,0)
    colors.push(...rgb(c),-gloss)
    return k
  }
  function grid(nx,ny,draw){
    const X=max(2,Math.round(nx*density)),Y=max(2,Math.round(ny*density))
    for(let j=0;j<=Y;j++)for(let i=0;i<=X;i++){
      const k=draw(i/X,j/Y)
      if(i&&j)indices.push(k-X-2,k-X-1,k-1,k-1,k-X-1,k)
    }
  }
  // Casca contínua ajustada ao perfil das duas peças do modelo. A cor
  // substitui somente os texels do desenho antigo, sem refazer o tronco.
  // A margem estende-se pelo interior da outra metade seguindo o raio
  // do pivô comum. Assim o movimento rígido também conserva a faixa azul.
  const shell=(x,y,d=0)=>{
    const falda=part===0?smooth((92-y)/10):smooth((y-93)/10)
    const z=56.4-.0109*x*x-.0039*(y-93)**2-.0054*max(0,75-y)**2
    const raio=62.3-.0108*x*x
    const aro=sqrt(max(0,raio*raio-(y-100)**2))-5
    return new Vector3(x,y,mix(z,aro,smooth((y-65)/21)*smooth((126-y)/18))-.95*falda+d)
  }
  const normal=(x,y)=>new Vector3(.0218*x,.0078*(y-93)-.0108*max(0,75-y),1).normalize()
  const paint=(x,y,d,c)=>put(shell(x,y,d),normal(x,y),c)
  function width(y){
    const q=(y-89)/40
    return 37.6*max(0,1-abs(q)**3.06)**.43*(1-.055*q)
  }
  function badge(top){
    const bottom=top?79:49,high=top?129:111
    // Contorno de espessura constante nas laterais e nas duas calotas.
    const latitude=v=>mix(bottom,high,top?sin(v*PI/2):1-cos(v*PI/2))
    grid(54,54,(u,v)=>{
      const y=latitude(v),x=(2*u-1)*width(y)
      const c=color(shade,base,.87+.21*(y-89)/40-.69*(x/38)**2)
      return paint(x,y,top?.07:0,c)
    })
    for(const s of [-1,1])grid(4,54,(u,v)=>{
      const a=s>0?u:1-u
      const y=latitude(v)
      const d=1.65*(1-a)
      const h=y+d*(top?-1:1)*smooth((abs(y-89)-21)/18)
      const x=s*(1-d/37.6)*width(y)
      return paint(x,h,.23+(top?.04:0),color(outline,shade,.14*a))
    })
  }
  function dot(x,y,r,c,d){
    grid(9,32,(u,v)=>paint(x+r*u*cos(tau*v),y+r*u*sin(tau*v),d,c))
  }
  function line(points,size,count=88){
    for(const [r,c,d] of [[size+.58,accent,.45],[size,stroke,.63]]){
      grid(6,count,(u,v)=>{
        const [x,y]=sample(points,v)
        const [x0,y0]=sample(points,v-.0001),[x1,y1]=sample(points,v+.0001)
        const t=r*(1-u*2)/(Math.hypot(x1-x0,y1-y0)||1)
        return paint(x-t*(y1-y0),y+t*(x1-x0),d,c)
      })
      for(const p of [points[0],points.at(-1)])dot(...p,r,c,d)
    }
  }
  const ranges=[]
  for(const i of [0,3]){
    open(i)
    for(let k=0;k<first;k++)if(uvPage(k)===4){
      pos.fromArray(data,k*8).applyMatrix4(bind[i])
      const c=color(skin,psyche?0xdb4e7d:0xc99040,.42*sat((99-pos.y)/45))
      colors.splice(4*k,4,...rgb(c),-.05)
    }
    badge(i===0)
    if(i===0){
      line([[-25.5,97],[-25.3,103],[-21,109],[-11,116],[0,119.5],[11,116],[21,109],[25.3,103],[25.5,97]],3.45)
      dot(0,101.8,5.5,accent,.4)
      dot(0,101.8,4.65,stroke,.56)
    }else{
      line([[-27,85.5],[-27,80],[-23,75],[-18.5,74],[-11.5,78.4],[-6.3,74.7],[0,72],
        [6.3,74.7],[11.5,78.4],[18.5,74],[23,75],[27,80],[27,85.5]],3.44)
      line([[-30,65],[-26,59],[-17,56.3],[0,55.4],[17,56.3],[26,59],[30,65]],2.3)
      for(const s of [-1,1])line([[s*10.1,56.2],[s*10.1,61.2]],1.9,5)
    }
    ranges.push(first)
    write()
  }
  // Chifre cônico com sulco helicoidal. A base entra na touca. O vértice
  // superior continua no ponto de referência da animação de ataque.
  open(1)
  const clean=[]
  for(let i=0;i<indices.length;i+=3){
    const a=indices[i],b=indices[i+1],c=indices[i+2]
    if(uvPage(a)!==3)clean.push(a,b,c)
  }
  indices=clean
  const hornStart=new Vector3(0,219,58),axis=new Vector3(0,311.3,116.9).sub(hornStart)
  const right=new Vector3(1,0,0),forward=axis.clone().normalize(),side=forward.clone().cross(right)
  const gold=psyche?0xe584a1:0xffdd77,root=psyche?0x8a335e:0xbc7626
  grid(55,175,(u,t)=>{
    const a=tau*u,b=tau*(4.75*t+1.62*t*t)-a
    const band=smooth(t*7)*smooth((1-t)*8)
    const groove=exp(-6*(1-cos(b)))*band
    const ridge=exp(-3.5*(1-cos(b-1.25)))*band
    const r=18.8*(1-t)**.91*(1-.052*groove+.020*ridge)
    const out=right.clone().multiplyScalar(cos(a)).addScaledVector(side,sin(a))
    const p=hornStart.clone().addScaledVector(axis,t).addScaledVector(out,r)
    const n=out.addScaledVector(forward,.18-.55*sin(b)*groove).normalize()
    let c=color(root,gold,.41+.56*smooth(t*2.5)-.46*groove)
    c=color(c,psyche?0xffc9d8:0xfff1ab,.48*ridge+.22*t)
    c=color(psyche?0x732755:0x97522b,c,smooth((t-.05)*6))
    return put(p,n,c,.31)
  })
  write()
  // Lâmina de queratina e raiz. Separa a cor dos polígonos da unha e da pata,
  // arredondando só o trecho distal das três garras de cada mão.
  function claws(i){
    const hand=i<10
    const {dados:d,indices:ix}=objetos[i],faces=m.objetos[i]
    const count=3*4**(nivel+1)
    if(ix.length!==faces.length*count)return
    const mirror=i===6||i===12?1:-1
    const mark=new Map()
    open(i)
    for(const [f,tri] of faces.entries()){
      const nails=hand?tri.some(v=>pos.fromArray(v).applyMatrix4(bind[i]).z>100)
        :tri.some(v=>v[6]*m.tex.w<21 && (v[7]*m.tex.altura)%m.tex.h>118)
      if(!nails)continue
      const blade=hand?pos.fromArray(tri.find(v=>pos.fromArray(v).applyMatrix4(bind[i]).z>100)).applyMatrix4(bind[i]).y:0
      for(let k=f*count;k<(f+1)*count;k++){
        if(!mark.has(ix[k]))mark.set(ix[k],[first+mark.size,blade])
        indices[k]=mark.get(ix[k])[0]
      }
    }
    const toLocal=bind[i].clone().invert()
    const v=new Vector3(),u=new Vector3()
    const scales=psyche?0x8dc653:hand?0xa06388:0xf4eeeb
    const roots=psyche?0x244325:hand?0x47213d:0x796378
    for(const [k,[,blade]] of mark){
      const p=pos.fromArray(d,k*8).applyMatrix4(bind[i])
      const x=mirror*p.x
      let col
      if(hand){
        const [ax,ay,bx,by,bz]=blade>68.5?[83,77,88,75,125]
          :blade<48.3?[92,39,98,29,113]:[90,58,95,51,122.5]
        const t=sat((p.z-91)/(bz-91))
        const r=smooth(t*3.6)
        v.set((x-mix(ax,bx,t))*mirror,p.y-mix(ay,by,t),0).normalize()
        u.set(mirror*mix(ax,bx,t),mix(ay,by,t)+3.4*sin(t*PI),p.z)
        u.addScaledVector(v,9.2*(1-t)**.79)
        p.lerp(u,.46*r)
        norm.fromArray(d,k*8+3).transformDirection(bind[i])
        v.z=.32
        norm.lerp(v.normalize(),.56*r).normalize()
        const z=(p.z-73)/22
        col=color(color(0xd4cbd6,roots,smooth(z*1.95)),scales,.96*smooth(z-.32))
        col=color(col,psyche?0xc5f780:0xd19ab7,.29*t)
      }else{
        norm.fromArray(d,k*8+3).transformDirection(bind[i])
        const z=(p.z+.43*(x-34)-50)/14
        const toe=color(roots,scales,smooth(z*1.65-.39)*(.73+.27*sat(p.y/14)))
        col=color(skin,toe,smooth(z*4.5+.14))
      }
      data.push(...p.applyMatrix4(toLocal).toArray(),...norm.transformDirection(toLocal).toArray(),0,0)
      colors.push(...rgb(col),-.27)
    }
    write()
  }
  for(const i of [6,9,12,15])claws(i)
  // Transfere pesos nas peças que se encontram na cintura. A transformação
  // relativa dispensa mover pivôs. Fora do visor, as metades são rígidas.
  const upper=m.ossos.findIndex(([o])=>o===0),lower=m.ossos.findIndex(([o])=>o===3)
  const layers=[0,3].map((i,j)=>{
    const from=j?lower:upper,to=j?upper:lower
    const base=objetos[i].dados.slice(),ids=[],weights=[]
    for(let k=0;k<base.length;k+=8){
      const {x,y,z}=pos.fromArray(base,k).applyMatrix4(bind[i])
      const front=smooth((z-8)/20)*smooth((56-abs(x))/16)
      const w=smooth((y-68)/51)
      const alpha=(j?w:1-w)*(k/8>=ranges[j]?1:front)
      if(alpha>0){ids.push(k);weights.push(alpha)}
    }
    return {i,from,to,base,ids,weights,rest:bind[j?0:3].clone().invert().multiply(bind[i])}
  })
  const r=new Matrix4(),rot=new Matrix3(),offset=new Vector3()
  objetos.costurar=juntas=>{
    for(const {i,from,to,base,ids,weights,rest} of layers){
      const destino=objetos[i].dados
      r.copy(juntas[from].matrixWorld).invert().multiply(juntas[to].matrixWorld).multiply(rest)
      rot.getNormalMatrix(r)
      for(let j=0;j<ids.length;j++){
        const k=ids[j],t=weights[j]
        pos.fromArray(base,k).lerp(offset.copy(pos).applyMatrix4(r),t).toArray(destino,k)
        norm.fromArray(base,k+3).lerp(offset.copy(norm).applyMatrix3(rot),t).normalize().toArray(destino,k+3)
      }
      juntas[from].children[0].geometry.attributes.position.data.needsUpdate=true
    }
  }
}

