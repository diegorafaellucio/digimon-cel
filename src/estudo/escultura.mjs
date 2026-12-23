// Curvas no espaço da pose de referência, com normais calculadas na própria
// superfície. Cada anel é compartilhado entre seus dois vizinhos.
import {Vector3 as V,CatmullRomCurve3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const rgb=n=>[(n>>16)/255,(n>>8&255)/255,(n&255)/255]
export function peca(o,pose,nivel){
 const inv=pose.clone().invert()
 const d=Array.from(o.dados),c=Array.from(o.cores),ix=Array.from(o.indices)
 const ler=i=>new V().fromArray(d,i*8).applyMatrix4(pose)
 function molde(f){
  for(let k=0;k<o.dados.length/8;k++){
   if(c[k*4+3]<0)continue
   const p=ler(k)
   f(p,k)
   p.applyMatrix4(inv).toArray(d,k*8)
  }
 }
 function tubo(linha,tintas,{s=1,eixo=[1,0,0],achatado=1,brilho=.13,andares=linha.length+1,lados=8,base=0}={}){
   const curva=new CatmullRomCurve3(linha.map(([x,y,z])=>new V(s*x,y,z)))
   const m=andares+2*nivel,n=lados+4*nivel,cores=tintas.map(rgb)
   let u=new V(...eixo)
   const ring=[]
   for(let i=0;i<=m;i++){
     const t=i/m, p=curva.getPoint(t),f=curva.getTangent(t)
     if(Math.abs(f.dot(u))>.985)u=Math.abs(f.y)<.8?new V(0,1,0):new V(0,0,1)
     const b=f.clone().cross(u).normalize()
     u=b.clone().cross(f).normalize()
     const k=(linha.length-1)*t,j=Math.min(linha.length-2,Math.floor(k))
     const r=(a)=>Math.max(.035,(linha[j][a]??linha[j][3])*(1-k+j)+(linha[j+1][a]??linha[j+1][3])*(k-j))
     const a=r(3),h=r(4)*achatado
     const g=t*(cores.length-1),q=Math.min(cores.length-2,Math.floor(g))
     const cor=cores[q].map((x,l)=>x+(cores[q+1][l]-x)*(g-q))
     const row=[]
     for(let l=0;l<n;l++){
        const theta=2*Math.PI*l/n
        const v=p.clone().addScaledVector(u,a*Math.cos(theta)).addScaledVector(b,h*Math.sin(theta))
        v.y=Math.max(v.y,base||-1e5)
        row.push(v)
        c.push(...cor,-brilho)
     }
     ring.push(row)
   }
   const first=d.length/8
   for(let i=0;i<=m;i++)for(let l=0;l<n;l++){
     const next=(l+1)%n
     const N=ring[i][next].clone().sub(ring[i][(l+n-1)%n])
      .cross(ring[Math.min(i+1,m)][l].clone().sub(ring[Math.max(i-1,0)][l])).normalize()
     if(!N.lengthSq())N.set(0,-1,0)
     const a=first+i*n+l,b=first+i*n+next
     d.push(...ring[i][l].clone().applyMatrix4(inv).toArray(),...N.transformDirection(inv).toArray(),0,0)
     if(i)ix.push(a-n,b-n,a,b-n,b,a)
     if(l>1&&(i===0||i===m))ix.push(a-l,i?a-1:a,i?a:a-1)
   }
 }
 function finalizar(){
   if(d.length/8>=65536||d.length!==2*c.length)throw Error('Formato incompatível com a partida')
   o.dados=new Float32Array(d);o.cores=new Float32Array(c);o.indices=new Uint16Array(ix)
 }
 return {d,c,ix,ler,molde,tubo,finalizar}
}
