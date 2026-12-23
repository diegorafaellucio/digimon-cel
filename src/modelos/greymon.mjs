// Greymon. As peças seguem o modelo na pose de repouso do disco. Depois
// de esculpidas, voltam ao espaço local de cada junta, inclusive a mandíbula.
import {Vector3, CatmullRomCurve3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {repouso} from './acabamento.mjs'
const V=(...p)=>new Vector3(...p)
const rgb=h=>[(h>>16)/255,(h>>8&255)/255,(h&255)/255]
const mix=(a,b,t)=>a.map((v,i)=>v+t*(b[i]-v))
const {sin,cos,PI,abs,max,min,floor}=Math
export function greymon(id,m,nivel,objetos) {
  if(![5,129,178].includes(id))return
  objetos.cauda=true
  // Alongamento progressivo após a última junta, sem deslocar a raiz.
  const ponta=objetos[19].dados
  for(let i=0;i<ponta.length;i+=8){
    const x=ponta[i]
    if(x<5)continue
    const k=1+.41*Math.min(1,(x-5)/71)
    ponta[i]=5+(x-5)*k
    ponta[i+3]/=k
  }
  const pose=repouso(m)
  // No couro liso ficam apenas as escamas da pintura. As placas avulsas
  // geradas no acabamento genérico se destacavam das listras nos membros.
  for(const [i,obj] of objetos.entries())if(i!==2){
    const faces=m.objetos[i].filter(f=>{
      const [a,b,c]=f.map(p=>V(...p))
      return b.sub(a).cross(c.sub(a)).lengthSq()>0
    })
    obj.indices=obj.indices.slice(0,faces.length*3*4**(nivel+1))
  }
  const osso=[0x382632,0x442e2f,0x4c332e,0x785340,0x916044]
  const dente=[0xa16a59,0xe6bfa1,0xfff4d3,0xfff6e1]
  const unha=[0x925543,0xd7a57e,0xffedc4,0xfff4dd,0xfffbee]
  const couro=[0x502c2b,0x714333,0xa86e52,0x96583d,0x562d2c]
  const preto=[0x402132,0x1b101f,0x1b101f,0x422132]
  for(const i of [2,3,6,9,12,15]){
    const obj=objetos[i],inv=pose[i].clone().invert()
    const dados=Array.from(obj.dados),cores=Array.from(obj.cores),indices=[]
    const pe=i===9||i===15, mao=i===6||i===12
    // A ordem das faces persiste na subdivisão. Retira só os cones antigos
    // para manter as costuras da carapaça e os índices usados nas piscadas.
    let k=0
    const bloco=3*4**(nivel+1)
    for(const face of m.objetos[i]){
      const [a,b,c]=face.map(p=>V(...p))
      if(!b.sub(a).cross(c.sub(a)).lengthSq())continue
      if(i===2 && face.some(p=>p[1]<-210)){
        // A superfície original fecha a ponte do nariz sob o novo chifre.
        for(let l=0;l<bloco;l++){
          const v=obj.indices[k+l]*8
          if(obj.dados[v+1]<-146)dados[v+1]=-146
        }
      }
      if(!face.some(([x,y,z])=>i===2?abs(z)>115:mao?x>89:pe?y< -130||abs(z)>115:false))
        for(let l=0;l<bloco;l++)indices.push(obj.indices[k+l])
      k+=bloco
    }
    // Preserva os olhos. As pontas da mão e do pé agora têm superfície lisa.
    if(!mao&&!pe)for(;k<obj.indices.length;k++)indices.push(obj.indices[k])
    function escultura(pontos,paleta,{s=1,eixo=[1,0,0],achatado=1,passos=6,verniz=.13,piso=false}={}){
      // Ombro arredondado e fechado, inclusive quando a garra é vista por trás.
      const base=dados.length/8
      const linha=new CatmullRomCurve3(pontos.map(([x,y,z])=>V(s*x,y,z)))
      const n=passos+3*nivel,u=8+4*nivel
      let A=V(...eixo)
      for(let l=0;l<=n;l++){
        const t=l/n,f=t*(pontos.length-1),j=min(floor(f),pontos.length-2)
        const meio=linha.getPoint(t),F=linha.getTangent(t)
        const B=F.clone().cross(A).normalize()
        A=B.clone().cross(F).normalize()
        const r=max(.055,pontos[j][3]+(pontos[j+1][3]-pontos[j][3])*(f-j))
        const g=t*(paleta.length-1),h=min(floor(g),paleta.length-2)
        const cor=mix(rgb(paleta[h]),rgb(paleta[h+1]),g-h)
        const inclinacao=(pontos[j][3]-pontos[j+1][3])/max(1,linha.getPoint((j+1)/(pontos.length-1)).distanceTo(linha.getPoint(j/(pontos.length-1))))
        for(let a=0;a<u;a++){
          const ang=2*PI*a/u
          const C=meio.clone().addScaledVector(A,r*cos(ang)).addScaledVector(B,r*achatado*sin(ang))
          const N=A.clone().multiplyScalar(cos(ang)).addScaledVector(B,sin(ang)/achatado).addScaledVector(F,inclinacao).normalize()
          if(piso&&C.y<1)C.y=1
          const idx=dados.length/8
          dados.push(...C.applyMatrix4(inv).toArray(),...N.transformDirection(inv).toArray(),0,0)
          cores.push(...cor,-verniz)
          if(l===0 && a>1)indices.push(base,idx,idx-1)
          if(l===n && a>1)indices.push(idx-a,idx-1,idx)
          if(l){
            const q=idx+(a===u-1?1-u:1)
            indices.push(idx-u,q-u,idx,q-u,q,idx)
          }
        }
      }
    }
    if(i===2){
      // Chifre nasal com base em relevo, ponta recurvada e sulco na raiz.
      escultura([[0,300,278,18],[0,317,293,29],[0,321,300,26],[0,326,305,15]],couro,{passos:7})
      escultura([[0,299,276,12],[0,316,300,25],[0,325,309,21],[0,351,334,15],[0,380,352,8],[0,409,360,0]],osso,{passos:12,verniz:.18})
      for(const s of [-1,1]){
        escultura([[20,374,132,12],[56,378,131,28],[83,381,125,23],[131,390,111,19],[154,399,107,15],[172,419,102,10],[183,453,95,0]],
          [0x3c2a28,0x553831,0x62453c,0x342534,0x54392e,0x724c37,0x624333,0x2e2030,0x49312a,0x634032,0x764d3d],
          {s,eixo:[0,0,1],passos:18,verniz:.16})
        // Cavidades na lateral do focinho, abaixo da raiz do chifre.
        escultura([[38,295,291,1],[38,300,295,4],[35,307,298,4],[32,312,301,.1]],preto,{s,achatado:.62})
        // Gengiva e pequenos caninos superiores ancorados no céu da boca.
        escultura([[40,288,186,2],[46,285,217,7],[42,272,254,7],[34,269,278,7],[18,268,290,6],[0,268,293,5]],preto,{s})
        for(const [x,y,z,r,h] of [[42,288,214,6,17],[42,284,229,7,19],[41,279,244,8,19],[41,276,261,8,26],[34,274,275,7,20],[23,272,286,6,17],[9,270,291,6,16]]){
          escultura([[x,y,z,r],[x+1,y-h*.43,z,r*.8],[x+1,y-h*.74,z-1,r*.47],[x,y-h,z-4,0]],dente,{s,passos:4})
        }
      }
    }
    if(i===3)for(const s of [-1,1]){
      for(const [x,y,z,r,h] of [[40,253,246,4,10],[38,248,258,4,8],[28,244,268,5,11],[15,242,275,5,10],[5,241,278,4,9]])
        escultura([[x,y-4,z,r],[x+2,y+4,z+1,r*.91],[x+1,y+h,z-1,0]],dente,{s,passos:4})
    }
    if(mao){
      const s=i===6?1:-1
      for(const [x,y,z,dx] of [[86,142,145,5],[124,166,165,-1],[148,140,146,1]]){
        escultura([[x,y+7,z-30,4],[x,y+6,z-19,15],[x,y+3,z-6,17],[x,y,z+5,12],[x,y-2,z+9,3]],
        [0xfaa42a,0xffbd2e,0xffb528,0xd57921],{s,verniz:.04})
        escultura([[x,y,z-9,9],[x,y,z+2,14],[x+dx*.5,y-1,z+13,11],[x+dx,y-8,z+24,7],[x+dx,y-25,z+35,0]],unha,{s})
      }
    }
    if(pe){
      const s=i===9?1:-1
      for(const [x,z,dx,dz] of [[70,114,24,81],[106,101,46,84],[137,81,56,66]]){
        escultura([[x-dx*.34,19,z-43,6],[x-dx*.17,19,z-26,26],[x,19,z-5,26],[x+dx*.12,18,z+10,23],[x+dx*.25,14,z+19,5]],
          [0xe99220,0xffc52e,0xffbf26,0xd57d22],{s,verniz:.04,piso:true})
        escultura([[x,18,z-5,14],[x,18,z+4,22],[x+dx*.29,16,z+dz*.29,21],[x+dx*.61,10,z+dz*.61,15],[x+dx,1,z+dz,0]],unha,{s,achatado:.96,piso:true})
      }
    }
    if(dados.length/8>=65536)throw Error('Greymon excede os índices de 16 bits')
    obj.dados=new Float32Array(dados)
    obj.cores=new Float32Array(cores)
    obj.indices=new Uint16Array(indices)
  }
}
