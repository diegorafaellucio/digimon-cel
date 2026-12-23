import {criar as disco} from '../modelos/catalogo.mjs'
import {greymon} from '../modelos/greymon.mjs'
import {forma} from '../modelos/materiais.mjs'
import {lobos} from './lobos.mjs'
import {agua} from './agua.mjs'
import {flora} from './flora.mjs'
import {repteis} from './repteis.mjs'
import {aves} from './aves.mjs'
import {anfibios} from './anfibios.mjs'
import {felinos} from './felinos.mjs'
import {ogros} from './ogros.mjs'
import {insetos} from './insetos.mjs'
import {alados} from './alados.mjs'
import {ursinos} from './ursinos.mjs'
import {minerais} from './minerais.mjs'
import {artepc} from './artepc.mjs'

// As pontas de mechas e placas podem conter dois vértices coincidentes.
// Descartar só a face colapsada. Manter os dois vértices para preservar UV e pivôs.
function limpar(o,original){
 const idx=o.indices, v=o.dados, t=o.cores
 const normais=new Float32Array(v.length/8*3),contorno=new Uint8Array(v.length/8)
 let n=0
 for(let i=0;i<idx.length;i+=3){
    const a=idx[i]*8,b=idx[i+1]*8,c=idx[i+2]*8
    const ux=v[b]-v[a],uy=v[b+1]-v[a+1],uz=v[b+2]-v[a+2]
    const vx=v[c]-v[a],vy=v[c+1]-v[a+1],vz=v[c+2]-v[a+2]
    const x=uy*vz-uz*vy,y=uz*vx-ux*vz,z=ux*vy-uy*vx
    const aresta=Math.max(1,ux*ux+uy*uy+uz*uz,vx*vx+vy*vy+vz*vz,(vx-ux)**2+(vy-uy)**2+(vz-uz)**2)
    if(x*x+y*y+z*z<=(1e-9*aresta)**2 && !original)continue
    if(t[a/2+3]<0 || t[b/2+3]<0 || t[c/2+3]<0){
       for(let j=i;j<i+3;j++)idx[n++]=idx[j]
       continue
    }
    for(let j=i;j<i+3;j++){
      const k=idx[j],p=k*8
      idx[n++]=k
      const nx=v[p+3],ny=v[p+4],nz=v[p+5]
      const d=Math.sqrt(x*x+y*y+z*z)
      const dot=(x*nx+y*ny+z*nz)/d
      if(!d)continue
      if(Math.abs(dot)<.75 && Math.hypot(nx,ny,nz)>.1)contorno[k]=1
      else{
        const f=Math.sign(dot)/Math.sqrt(d)
        normais[k*3]+=x*f;normais[k*3+1]+=y*f;normais[k*3+2]+=z*f
      }
    }
 }
 o.indices=idx.slice(0,n)
 for(let k=0;k<contorno.length;k++){
    const p=k*8+3,j=k*3,mat=Math.floor(t[k*4]+.5)
    const r=Math.hypot(v[p],v[p+1],v[p+2])
    if(Math.abs(r-1)>.001){
      if(r>1e-6)for(let i=0;i<3;i++)v[p+i]/=r
      else{
        const norma=Math.hypot(normais[j],normais[j+1],normais[j+2])
        if(norma>1e-6)for(let i=0;i<3;i++)v[p+i]=normais[j+i]/norma
        else v[p+1]=1
      }
    }
    if(original||contorno[k]||t[k*4+3]<0)continue
    const peso=[3,7,9,16,17,18].includes(mat)?.42:.23
    const inv=peso/(Math.hypot(normais[j],normais[j+1],normais[j+2])||1)
    let len=0
    for(let q=0;q<3;q++){v[p+q]=v[p+q]*(1-peso)+normais[j+q]*inv;len+=v[p+q]**2}
    if(len>0)for(let q=0;q<3;q++)v[p+q]/=Math.sqrt(len)
 }
}
export function criar(id,m,nivel){
 if(id===93)m={...m,regiaoOlho:[1,21,780.7,15,16,0xffb41d,.3]}
 const p=disco(id,m,nivel)
 if(!p.modo)return p
 if(forma(id)===5)greymon(id,m,nivel,p.objetos)
 if([17,139,82,22,144,105].includes(id))lobos(id,m,nivel,p.objetos)
 if([4,83,128,10,134,61,112].includes(id))agua(id,m,nivel,p.objetos)
 if([45,163,46,164,86].includes(id))flora(id,m,nivel,p.objetos)
 if([3,71,8,132,124,12,136,179].includes(id))repteis(id,m,nivel,p.objetos)
 if([57,176,93,50,168,95].includes(id))aves(id,m,nivel,p.objetos)
 if([109,110,119,11,135,87].includes(id))anfibios(id,m,nivel,p.objetos)
 if([18,140,48,166,63].includes(id))felinos(id,m,nivel,p.objetos)
 if([34,154,72,89,80,125,97,103].includes(id))ogros(id,m,nivel,p.objetos)
 if([19,141,51,169,60,111,32,152,74].includes(id))insetos(id,m,nivel,p.objetos)
 if([21,143,106,59,33,153,75].includes(id))alados(id,m,nivel,p.objetos)
 if([14,138,70,23,145,81].includes(id))ursinos(id,m,nivel,p.objetos)
 if([68,94,113].includes(id))minerais(id,m,nivel,p.objetos)
 artepc(id,m,nivel,p.objetos)
 for(const o of p.objetos)limpar(o,p.modo===1||[3,71].includes(id))
 return p
}
