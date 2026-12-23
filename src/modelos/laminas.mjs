// Nervuras, ráquis e pontas sobre os planos móveis do MMD. Cada lâmina
// é ligada à junta original e traz a própria cor nas duas faces.
import {Vector3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
const {cos,sin,PI}=Math
const rgb=n=>[(n>>16)/255,(n>>8&255)/255,(n&255)/255]
const lerp=(a,b,t)=>a.map((n,i)=>n+(b[i]-n)*t)
export function laminas(forma,m,objetos,bind,nivel){
  const copa=forma===121,fenix=forma===59,sombra=forma===106
  if(!copa&&!fenix&&!sombra&&forma!==21)return
  let seed=6889
  const rnd=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296)
  const V=(x,y,z)=>new Vector3(x,y,z)
  for(const i of copa?[1,2,3]:fenix?[4,5,6,7,8,9,10,11,12,13,14,15]:[4,5,6,7,8,9]){
    const o=objetos[i],inv=bind[i].clone().invert()
    const d=Array.from(o.dados),c=Array.from(o.cores),ix=Array.from(o.indices)
    function blade(root,tip,across,width,bow,c0,c1){
      const along=tip.clone().sub(root)
      const out=along.clone().cross(across).normalize()
      const side=out.clone().cross(along).normalize()
      const len=along.length(),steps=(copa?4:7)+2*nivel
      const ink=rgb(c0),light=rgb(c1)
      const ripple=(rnd()-.5)*.54
      for(const s of [1,-1])for(let j=0;j<=steps;j++){
        const t=j/steps,arch=sin(t*PI),curve=copa?arch**.79:(.32+.68*arch**.58)*(1-t**5)
        for(let l=-1;l<=1;l++){
          const p=root.clone().addScaledVector(along,t)
            .addScaledVector(side,width*(l*s*curve+ripple*arch*sin(t*PI*2)))
            .addScaledVector(out,arch*(bow-width*.29*l*l))
          const n=out.clone().multiplyScalar(s).addScaledVector(side,l*.37)
            .addScaledVector(along,-s*PI*bow*cos(t*PI)/(len*len)).normalize()
          d.push(...p.applyMatrix4(inv).toArray(),...n.transformDirection(inv).toArray(),0,0)
          c.push(...lerp(ink,light,.6*t+.18*arch+.19*(1-l*l)),-(copa?.075:.19))
          if(j&&l!==-1){
            const k=d.length/8-1
            ix.push(k-4,k-1,k,k-4,k,k-3)
          }
        }
      }
    }
    if(copa){
      const leaves=m.objetos[i]
      for(let f=0;f<leaves.length;f+=2){
        const [a,b,c]=leaves[f].map(v=>new Vector3().fromArray(v).applyMatrix4(bind[i]))
        for(let j=0;j<6+nivel;j++){
          const u=(j%3+.15+.65*rnd())/3,v=(Math.floor(j/3)+rnd())/3
          const root=a.clone().lerp(b,u).addScaledVector(c.clone().sub(a),v)
          root.y+=14
          const angle=Math.atan2(root.z,root.x)+1.7*(rnd()-.5)
          const r=68+65*rnd()
          const tip=root.clone().add(V(r*cos(angle),-8-rnd()*47,r*sin(angle)))
          const bright=rnd()>.43
          blade(root,tip,V(sin(angle),0,-cos(angle)),19+19*rnd(),18+19*rnd(),
            bright?0x565139:0x394138,bright?0xcac66c:0x90a457)
        }
      }
    }else{
      const q=(i-4)%6,s=q>=3?-1:1,section=q%3,rear=i>=10
      // Laços na borda anterior da asa. A envergadura acompanha o disco.
      const track=rear?[[30,316,-84],[110,334,-130],[183,342,-180],[207,168,-289]]
        :[[35,320,2],[122,339,-13],[223,337,-6],[278,210,9]]
      const count=section===2?12:9
      for(let j=0;j<count;j++){
        const t=(j+.35)/count
        const p=new Vector3(...track[section]).lerp(new Vector3(...track[section+1]),t)
        p.x*=s
        const fall=section===2?t:0
        const tip=p.clone().add(V(s*(24+54*fall),-24-107*fall-rnd()*23,-(134+38*rnd())*(1-.42*fall)))
        const across=section===2?V(-.44,1*s,0):V(1,0,0)
        const hot=rnd()>.47
        const colors=fenix?[0x94512a,hot?0xffdf78:0xffedb0]:sombra?[0x1c172b,hot?0x473652:0x735166]:[0xbc3517,hot?0xffbd28:0xff6823]
        blade(p,tip,across,11+6*rnd(),s*(section===2?-25:-19),...colors)
      }
    }
    if(d.length/8>=65536)throw Error('Superfície excedeu os índices de 16 bits')
    o.dados=new Float32Array(d)
    o.cores=new Float32Array(c)
    o.indices=new Uint16Array(ix)
  }
}
