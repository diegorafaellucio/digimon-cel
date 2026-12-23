import {Vector3,Matrix4,Quaternion,Euler} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {animacao} from './malha.mjs'
import {gabu} from './gabu.mjs'
import {olhar} from './olhos.mjs'
import {laminas} from './laminas.mjs'
import {perfilDe,nomes,forma} from './materiais.mjs'
const {max,min,abs,sqrt,sin,cos,PI}=Math
export function repouso(m){
  const frame=animacao(m,m.clipes[0]).quadros[0],j=[],r=[]
  const rad=PI/2048
  m.ossos.forEach(([obj,pai],i)=>{
    const g=i*9
    const a=new Matrix4().compose(new Vector3(...(i?frame.slice(g+6,g+9):[0,0,0])),
      new Quaternion().setFromEuler(new Euler(frame[g+3]*rad,frame[g+4]*rad,frame[g+5]*rad,'XYZ')),
      new Vector3(frame[g]/4096,frame[g+1]/4096,frame[g+2]/4096))
    j.push((pai<0?new Matrix4().makeRotationX(PI):j[pai].clone()).multiply(a))
    if(obj>=0)r[obj]=j[i]
  })
  return r
}
const V=p=>new Vector3(...p)
const mix=(a,b,t)=>a.clone().lerp(b,t)
const normal=(a,b,c)=>b.clone().sub(a).cross(c.clone().sub(a)).normalize()
const brilho=[.14,.026,.29,.81,.12,.20,.06,.54,.07,.67,.06,.54,.42,.065,.31,.58,.2,.13,.84,.035]
// Reconstrói a topologia sem fundir UVs ou normais de uma aresta dura.
// Volumes orgânicos recebem mais curvatura. Rebites, vincos e juntas ficam fixos.
function volume(faces,tipo,nivel){
  const pts=[],idx=new Map(),linhas=new Map(),tri=[]
  const rigido=[3,8,12,13,14,15,17,18].includes(tipo)
  const inserir=p=>{
    const key=p.slice(0,3).join('/')
    if(!idx.has(key)){
      idx.set(key,pts.length)
      pts.push({p:V(p.slice(0,3)),n:new Vector3(),v:new Set(),fix:false})
    }
    return idx.get(key)
  }
  for(const face of faces){
    const q=face.map(inserir)
    const n=normal(...q.map(t=>pts[t].p))
    if(!n.lengthSq())continue
    const t=[]
    for(let j=0;j<3;j++){
      const a=q[j],b=q[(j+1)%3],v=face[j],k=min(a,b)*65536+max(a,b)
      const N=V(v.slice(3,6))
      const e=linhas.get(k)
      if(e){ e.inc++; e.dot=min(e.dot,n.dot(e.n)) }
      else linhas.set(k,{a,b,n,dot:1,inc:1})
      pts[a].v.add(b);pts[b].v.add(a)
      pts[a].n.add(n)
      t.push({k:a,n:N.lengthSq()?N:n.clone(),u:v[6],v:v[7]})
    }
    tri.push(t)
  }
  const fixas=new Set()
  for(const [k,e] of linhas)if(e.inc!==2 || e.dot<(rigido?.75:.02)){
    fixas.add(k);pts[e.a].fix=true;pts[e.b].fix=true
  }
  for(const a of pts)a.n.normalize()
  const curvo=tipo===14||tipo===15?0:rigido?.43:.94
  for(const a of pts){
    a.nova=a.p
    if(a.fix||a.v.size<3)continue
    const media=new Vector3()
    for(const v of a.v)media.add(pts[v].p)
    media.multiplyScalar(1/a.v.size).sub(a.p)
    const d=media.dot(a.n)
    media.addScaledVector(a.n,-d*.74)
    a.nova=a.p.clone().addScaledVector(media,.43*curvo)
  }
  for(const a of pts)a.p=a.nova
  for(const t of tri)for(const v of t) {
    const a=pts[v.k]
    if(a.n.dot(v.n)>.40)v.n.lerp(a.n,(a.fix?.22:.6)*curvo).normalize()
  }
  let tris=tri
  for(let pass=0;pass<=nivel;pass++){
    const edges=new Map(),prox=[],hard=new Set()
    const meio=(a,b)=>{
      const key=min(a.k,b.k)*65536+max(a.k,b.k)
      let k=edges.get(key)
      if(k===undefined){
        const p=pts[a.k],q=pts[b.k],md=mix(p.p,q.p,.5)
        const aresta=q.p.clone().sub(p.p)
        if(!fixas.has(key)&&a.n.dot(b.n)>.05){
          const desl=b.n.clone().multiplyScalar(b.n.dot(aresta)).addScaledVector(a.n,-a.n.dot(aresta))
          md.addScaledVector(desl,curvo*min(.166,.122*aresta.length()/(desl.length()||1)))
        }
        k=pts.push({p:md})-1
        if(fixas.has(key)){hard.add(a.k*65536+k);hard.add(b.k*65536+k)}
        edges.set(key,k)
      }
      const n=mix(a.n,b.n,.5).normalize()
      return {k,n,u:(a.u+b.u)*.5,v:(a.v+b.v)*.5}
    }
    for(const [a,b,c] of tris){
      const x=meio(a,b),y=meio(b,c),z=meio(c,a)
      prox.push([a,x,z],[b,y,x],[c,z,y],[x,y,z])
    }
    fixas.clear()
    for(const k of hard)fixas.add(k)
    tris=prox
  }
  return {pts,tris}
}
function peca(faces,mat,perfil,tipo,rosto,nivel,unit,seed){
  const {pts,tris}=volume(faces,tipo,nivel)
  const dados=[],cores=[],indices=[],map=new Map()
  const rnd=()=>((seed=Math.imul(1664525,seed)+1013904223>>>0)/4294967296)
  const inv=mat.clone().invert()
  const down=new Vector3(0,-1,0).transformDirection(inv),back=new Vector3(0,0,-1).transformDirection(inv)
  const tangente=back.clone().addScaledVector(down,rosto?.33:.92).normalize()
  const put=(p,n,u,v,t,ao,especial=null)=>{
    const k=dados.length/8
    dados.push(p.x,p.y,p.z,n.x,n.y,n.z,u,v)
    if(especial)cores.push(...especial)
    else cores.push(t+perfil.id/512,ao,unit,brilho[t])
    return k
  }
  for(const tri of tris)for(const v of tri) {
    if(v.i===undefined){
      const k=[v.k,v.u,v.v,Math.round(32*v.n.x),Math.round(32*v.n.y),Math.round(32*v.n.z)].join('/')
      if(!map.has(k))map.set(k,put(pts[v.k].p,v.n,v.u,v.v,tipo,1))
      v.i=map.get(k)
    }
    indices.push(v.i)
  }
  const locks=[1,4,5,6,19].includes(tipo)
  const placas=[2,7,17].includes(tipo)
  const minP=new Vector3(Infinity,Infinity,Infinity),maxP=minP.clone().negate()
  for(const {p} of pts){
    const pt=p.clone().applyMatrix4(mat)
    minP.min(pt);maxP.max(pt)
  }
  const meio=mix(minP,maxP,.5),ext=maxP.clone().sub(minP).multiplyScalar(.5)
  const spec=perfil.intensidade
  // Cada mecha está ancorada na peça animada. A raiz continua abaixo da
  // epiderme e preserva a paleta do texel que lhe deu origem.
  const camadas=[2,3,5][nivel]
  const amostras=new Set()
  const dobra=(k,l,m,n)=>indices.push(k,l,m,l,n,m)
  if(locks||placas)for(const [a,b,c] of tris){
    const p=pts[a.k].p,q=pts[b.k].p,r=pts[c.k].p
    const area=q.clone().sub(p).cross(r.clone().sub(p)).length()*.5
    const peso=tipo===1?.78:tipo===19?.12:tipo===4?.58:tipo===6?.36:tipo===5?.21:.13
    if(area*peso*(.44+.28*nivel)*spec/(unit*unit)<rnd())continue
    const v=p.clone().add(q).add(r).multiplyScalar(1/3)
    const center=v.clone().applyMatrix4(mat).sub(meio)
    const n=a.n.clone().add(b.n).add(c.n).normalize()
    if(!n.lengthSq()||n.dot(normal(p,q,r))<.65)continue
    if(rosto && center.z>-.10*ext.z)continue
    if(ext.length()<unit*2.1||center.y+meio.y<unit*3)continue
    const f=tangente.clone().addScaledVector(n,-n.dot(tangente))
    if(f.length()<.32)continue
    f.normalize()
    const side=f.clone().cross(n).normalize()
    f.addScaledVector(side,(rnd()-.5)*.43).normalize()
    const len=min(ext.length()*.26,unit*(locks?.81+rnd()*.85:.59+rnd()*.24)*spec)
    const h=len*(placas?.070:tipo===19?.082:.118)
    const w=len*(placas?.68:tipo===4?.34:.26)
    const key=v.toArray().map(x=>Math.round(x/(unit*.71))).join('/')
    if(amostras.has(key))continue
    amostras.add(key)
    const u=(a.u+b.u+c.u)/3,y=(a.v+b.v+c.v)/3
    if(u<.004&&y>.996)continue
    for(let k=0;k<=camadas;k++)for(let j=-1;j<=1;j++){
      const t=k/camadas
      const curva=sin(PI*t)
      const lift=h*(-.59*(1-t)**2+.64*curva+.35*t-(j*j)*.53*curva)
      const width=w*(placas?sqrt(1-t*t):1-t*t)
      const at=v.clone().addScaledVector(f,len*t).addScaledVector(n,lift).addScaledVector(side,width*j)
      const norm=n.clone().addScaledVector(side,.29*j).addScaledVector(f,.12*(t-.5)).normalize()
      const i=put(at,norm,u,y,tipo,1-.16*(j===1?1:0)*curva-.16*t)
      if(k&&j!==-1)dobra(i-4,i-3,i-1,i)
    }
  }
  if(dados.length/8>=65536)throw Error('Peça com mais de 65 mil vértices')
  return {dados:new Float32Array(dados),cores:new Float32Array(cores),indices:new Uint16Array(indices)}
}
export function acabamento(id,m,nivel){
  const perf=perfilDe(id)
  if(!perf)throw Error('Falta material para '+id)
  const bind=repouso(m)
  const span=new Vector3(),lo=new Vector3(Infinity,Infinity,Infinity),hi=lo.clone().negate()
  for(const [i,faces] of m.objetos.entries())if(bind[i])for(const tri of faces)for(const v of tri){
    const p=V(v.slice(0,3)).applyMatrix4(bind[i]);lo.min(p);hi.max(p)
  }
  span.subVectors(hi,lo)
  const unit=max(1.3,span.length()/52)
  const perfil={...perf,id:forma(id)}
  const objetos=m.objetos.map((faces,i)=>{
    const t=Object.keys(perf.partes).find(k=>perf.partes[k].includes(i))
    const tipo=t===undefined?perf.tipo:Number(t)
    return peca(faces,bind[i]||new Matrix4(),perfil,tipo,i===perf.rosto,nivel,unit,i*13581+1986)
  })
  if([17,82,139].includes(id))gabu(id,m,objetos,bind,nivel)
  laminas(forma(id),m,objetos,bind,nivel)
  olhar(id,m,bind,nivel,objetos,animacao(m,m.clipes[0]))
  const lista=[perf.tipo,...Object.keys(perf.partes).map(Number)]
  return {objetos,modo:2,nome:[...new Set(lista)].map(i=>nomes[i]).join(' · ')}
}
