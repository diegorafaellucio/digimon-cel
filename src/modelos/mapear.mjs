// Projeta coordenadas medidas nas folhas de contato sobre a geometria do disco.
import {lerDisco} from './disco.mjs'
import {animacao,abrir,refinar} from './malha.mjs'
import {repouso} from './acabamento.mjs'
import * as T from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const registros=lerDisco()
const pontos=JSON.parse(process.argv[2])
for(const [id,x,y,w=197] of pontos){
 const m=abrir(registros.find(a=>a.id===id)),bind=repouso(m)
 const cam=new T.OrthographicCamera(-1,1,1,-1,.1,50000)
 cam.position.setFromSphericalCoords(10000,Math.PI/2-.118,-.61)
 cam.lookAt(0,0,0);cam.updateMatrixWorld()
 const box=new T.Box3(),tris=[]
 for(const [i,faces]of refinar(m.objetos,1).entries())if(bind[i])for(const f of faces){
   const tri=f.map(p=>new T.Vector3(...p.slice(0,3)).applyMatrix4(bind[i]).applyMatrix4(cam.matrixWorldInverse))
   tri.forEach(v=>box.expandByPoint(v));tris.push({tri,i,f})
 }
 const c=box.getCenter(new T.Vector3()),s=box.getSize(new T.Vector3()),span=Math.max(s.x,s.y)*1.13
 const ray=new T.Ray(new T.Vector3(c.x+(x%w/w-.5)*span,c.y-(y%w/w-.5)*span,0),new T.Vector3(0,0,-1))
 let best=-Infinity,linha='?'
 for(const {tri,i,f} of tris){
   const hit=ray.intersectTriangle(...tri,true,new T.Vector3())
   if(!hit||hit.z<best)continue
   best=hit.z
   const bar=T.Triangle.getBarycoord(hit,...tri,new T.Vector3()).toArray()
   const p=f[0].map((v,j)=>f.reduce((acc,u,t)=>acc+u[j]*bar[t],0))
   const uv=[p[6]*m.tex.w,p[7]*m.tex.altura]
   const offset=4*(Math.floor(uv[0])+Math.floor(uv[1])*m.tex.w)
   linha=[i,...uv.map(t=>+t.toFixed(2)),+(span/w).toFixed(2),p.slice(0,3).map(Math.round).join('/'),Array.from(m.tex.rgba.slice(offset,offset+3)).join('/')]
 }
 console.log(id,linha.toString())
}
