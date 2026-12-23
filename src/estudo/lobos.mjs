// Famílias GABU/GARU. Todas as coordenadas de desenho são medições nas
// peças TMD na pose de repouso. Cada acréscimo volta ao osso da sua peça.
// O manto de Gabumon e o focinho preservam as juntas e expressões do disco.
import {Vector3,CatmullRomCurve3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {repouso} from '../modelos/acabamento.mjs'
const {abs,sin,cos,PI,max,min,floor,round}=Math
const V=(...p)=>new Vector3(...p)
const rgb=c=>[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const sat=t=>min(1,max(0,t))
const smooth=t=>sat(t)**2*(3-2*sat(t))
const mix=(a,b,t)=>a.map((v,j)=>v+(b[j]-v)*sat(t))
const tinta=pal=>{
  const c=pal.map(rgb)
  return t=>{
    const k=sat(t)*(c.length-1),j=min(c.length-2,floor(k))
    return mix(c[j],c[j+1],k-j)
  }
}
const marfim=tinta([0x916379,0xe4cde1,0xfff6e5,0xfffcf1])
const focinho=tinta([0x201524,0x251f30,0x433749,0x262230])
const escuro=tinta([0x23182c,0x100d16,0x181221])
const brilho=tinta([0x534357,0xb391a6,0x6b5b73])
const rosa=tinta([0x6c2748,0xba405b,0xe8657c,0xcc5977])
const ameixa=tinta([0x402035,0x86204c,0xc43167,0xf67ba0])
const violeta=tinta([0x251f42,0x413167,0x72559c,0xb79bd6])
const pistache=tinta([0x2e4b32,0x567e36,0x9ad453,0xe5ff8e])

export function lobos(id,m,nivel,objetos){
  if(![17,82,139,22,105,144].includes(id))return
  const gabu=[17,82,139].includes(id),psy=id===82,guru=id===105
  const bind=repouso(m),bloco=3*4**(nivel+1)
  const pelo=gabu?tinta([0x696294,0xb2abd9,0xe3dcf6,0xfbf7ff]):
    guru?tinta([0x827989,0xb4acbb,0xe7e2e5,0xfff7f4]):
         tinta([0x65568d,0xada0df,0xefeaff,0xfffaff])
  const listras=gabu?(psy?tinta([0x3b2655,0x66448e,0x9260c6,0xcca3e1]):tinta([0x332c60,0x413e82,0x5967b2,0x8a97d5])):
    guru?tinta([0x26202d,0x413a4a,0x605763,0x807986]):tinta([0x30204f,0x442a78,0x6c4ca4,0x9074bd])
  const pele=psy?tinta([0x9e375e,0xe15e91,0xf984aa,0xffbec7]):tinta([0xa75422,0xe89b2c,0xffcb58,0xffe58d])
  // GARU e EGAR usam o vinho do acabamento entregue no PC.
  const unha=psy?pistache:guru?violeta:(id===22||id===144)?tinta([0x43213b,0x662542,0x973e56,0xc58097]):ameixa
  const azul=psy?listras:tinta([0x30245c,0x454485,0x646bb4,0x898ad8])
  function pintar(k,cor,verniz=.038){
    c[k*4]=cor[0];c[k*4+1]=cor[1];c[k*4+2]=cor[2];c[k*4+3]=-verniz
  }
  let d,c,ix,inv,obj,parte
  function abrir(i){
    obj=objetos[i];parte=i;inv=bind[i].clone().invert()
    d=Array.from(obj.dados);c=Array.from(obj.cores);ix=Array.from(obj.indices)
  }
  function fechar(){
    if(d.length/8>=65536)throw Error('Excesso de vértices na peça '+parte+' do Digimon '+id)
    obj.dados=new Float32Array(d)
    obj.cores=new Float32Array(c)
    obj.indices=new Uint16Array(ix)
  }
  // Retirar apenas as lâminas substituídas. O acabamento do chifre já
  // suprimiu a página 3 da cabeça. As expressões indexam o vetor original.
  function aparar(filtro=()=>false){
    const manter=[]
    let ini=0
    for(const t of m.objetos[parte]){
      const [p,q,r]=t.map(v=>V(...v))
      if(!q.sub(p).cross(r.sub(p)).lengthSq())continue
      const pagina=floor(t[0][7]*m.tex.altura/m.tex.h)
      if(gabu && parte===1 && pagina===3)continue
      const vert=t.map(v=>V(...v).applyMatrix4(bind[parte]))
      if(!filtro(vert,pagina))for(let j=ini;j<ini+bloco;j++)manter.push(ix[j])
      ini+=bloco
    }
    // Os pelos avulsos da versão inicial eram pequenos triângulos isolados.
    // As camadas negativas contêm o bordado, o chifre e os olhos animados.
    for(let j=ini;j<ix.length;j+=3)if(c[ix[j]*4+3]<0)
      manter.push(ix[j],ix[j+1],ix[j+2])
    ix=manter
  }
  function put(p,n,cor,reflexo){
    const k=d.length/8
    d.push(...p.applyMatrix4(inv).toArray(),...n.transformDirection(inv).toArray(),0,0)
    c.push(...cor,-reflexo)
    return k
  }
  // Quartos de seção elíptica ao longo de curvas de controle. A normal
  // acompanha a variação de raio. A orientação é transportada de anel a
  // anel, evitando que a parte interna da orelha rode ao curvar a ponta.
  function volume(pontos,cor,s=1,op={}){
    const {eixo=[1,0,0],passos=7,faces=12,verniz=.038,piso=null}=op
    const n=max(4,round(passos*[.57,.8,1][nivel])),u=max(6,2*round(faces*[.58,.78,1][nivel]*.5))
    const linha=new CatmullRomCurve3(pontos.map(([x,y,z])=>V(s*x,y,z)),false,'catmullrom',.4)
    let A=V(...eixo);A.x*=s
    const inicio=d.length/8
    const raio=(v,j)=>max(.045,v[j]??v[3])
    const perfil=(t,j)=>{
      const k=sat(t)*(pontos.length-1),a=min(pontos.length-2,floor(k)),f=k-a
      const [p,q,r,w]=[-1,0,1,2].map(l=>raio(pontos[max(0,min(pontos.length-1,a+l))],j))
      return max(.045,q+.5*f*(r-p+f*(2*p-5*q+4*r-w+f*(3*(q-r)+w-p))))
    }
    for(let l=0;l<=n;l++){
      const t=l/n,O=linha.getPoint(t),F=linha.getTangent(t)
      if(abs(A.dot(F))>.999)A=abs(F.y)<.95?V(0,1,0):V(0,0,1)
      const B=F.clone().cross(A).normalize()
      A=B.clone().cross(F).normalize()
      const a=perfil(t,3),b=perfil(t,4),delta=.012
      const len=max(.01,linha.getPoint(sat(t-delta)).distanceTo(linha.getPoint(sat(t+delta))))
      const da=(perfil(t-delta,3)-perfil(t+delta,3))/len
      const db=(perfil(t-delta,4)-perfil(t+delta,4))/len
      for(let j=0;j<u;j++){
        const w=2*PI*j/u,x=cos(w),y=sin(w)
        const P=O.clone().addScaledVector(A,x*a).addScaledVector(B,y*b)
        if(piso!==null)P.y=max(piso,P.y)
        const N=A.clone().multiplyScalar(x/a).addScaledVector(B,y/b)
          .addScaledVector(F,da*x*x/a+db*y*y/b).normalize()
        const k=put(P,N,cor(t,x,s*y,N),verniz)
        if(l===0&&j>1)ix.push(inicio,k,k-1)
        if(l===n&&j>1)ix.push(k-j,k-1,k)
        if(l){
          const q=j===u-1?k-u+1:k+1
          ix.push(k-u,q-u,k,q-u,q,k)
        }
      }
    }
  }
  function mecha(p,s,escura=false,op={}){
    const pigmento=escura?listras:pelo
    volume(p,(t,x,y,N)=>{
      const luz=.37+.22*N.y+.36*smooth(t*2.8)-.13*abs(x)
      const curva=.5+.5*cos(8*x+1.4*t)
      const c=pigmento(luz+.088*curva)
      return op.ponta?mix(c,listras(.51+.19*N.y),smooth((t-.61+.084*x+.045*curva)*6)):c
    },s,op)
  }
  function nariz(x0,y,z,tam){
    const p=(x,h,f,a,b=a)=>[x0+x*tam,y+h*tam,z+f*tam,a*tam,b*tam]
    volume([p(0,-4,-20,13,8),p(0,1,-9,24,13),p(0,1,2,23,13),p(0,-1,10,16,9),p(0,-4,13,4,3)],
      (t,x,v,n)=>focinho(.54+.25*n.y-.12*abs(x)),1,{passos:11,faces:24,verniz:.28})
    for(const s of [-1,1]){
      const a=(x,h,f,r,b)=>[x0+s*x*tam,y+h*tam,z+f*tam,r*tam,b*tam]
      volume([a(8,-4,11,.2,.1),a(11,-1.4,11.4,2.7,1.55),a(15,.8,9,2,1.45),a(18,1.5,6,0,0)],escuro,1,{eixo:[0,1,0],faces:8,passos:6})
    }
    volume([p(-14,9,5,0),p(-8,11.7,4,2,1.3),p(-1,12,4,1.1,.88),p(7,11,4,0)],brilho,1,{eixo:[0,1,0],faces:8})
  }
  function dentes(coords,s,baixo=false){
    for(const [x,y,z,r,h] of coords){
      const f=baixo?1:-1
      volume([[x,y-f*4,z,r*.72],[x+.5,y,z,r],[x+.7,y+f*h*.43,z-1,r*.72],[x+.3,y+f*h*.78,z-2,r*.37],[x-1,y+f*h,z-3,0]],marfim,s,{verniz:.2,faces:10,passos:6})
    }
  }
  if(gabu){
    abrir(1)
    aparar((vs,pag)=>pag===1&&vs.some(p=>p.z< -52||p.y<160&&p.z>62))
    // A hélice original ganha os seis vincos escuros da frente do chifre.
    const eixo=V(0,92.3,58.9).normalize()
    for(let k=0;k<d.length/8;k++){
      if(abs(c[4*k+3]+.31)>.001)continue
      const p=V().fromArray(d,8*k).applyMatrix4(bind[1]).sub(V(0,219,58))
      const h=p.dot(eixo),t=h/109.4
      const q=p.addScaledVector(eixo,-h).normalize()
      const fase=6.83*t-.29*abs(q.x)-.03
      const friso=smooth((.085-abs(fase-round(fase)))*23)*smooth(6*q.z)*smooth((.955-t)*22)
      const pigmento=psy?[.3,.095,.22]:[.28,.13,.09]
      pintar(k,mix(c.slice(4*k,4*k+3),pigmento,friso*.9),.24)
    }
    // O preto do olho TIM aparecia sob a íris ao olhar de perfil. Pintar
    // a própria máscara com base na posição da mecha e na direção do pelo.
    const manto=psy?tinta([0x6868a1,0x9e9ecc,0xd2d4fe,0xfbf4ff]):
      tinta([0x656090,0xa7a5d5,0xd8daef,0xf9f7ff])
    const listra=psy?tinta([0x442760,0x5d418f,0x9a5dc7,0xbb85ed]):
      tinta([0x22204a,0x3a3a78,0x5359ac,0x828ed3])
    const padrao=(p,n,frente,corpo=false)=>{
      const a=abs(p.x),b=p.y,h=p.z
      // Duas barras saem do canto do focinho. A faixa traseira pode
      // continuar na nuca pois a pintura atravessa a costura da textura.
      const luz=.525+.14*n.y+.045*n.z-.055*cos(.161*b-.077*h)
      const pena=.85*cos(b*.27+h*.056)+.68*sin(.239*a+.166*b)
      let f=0
      if(frente){
        const q=a+.52*(b-185)+.22*pena
        f=max(smooth((3.4-abs(q-33))*.59),smooth((3.7-abs(q-43.5))*.48))
        f*=smooth((h-66)*.055)*.18
      }else if(!corpo){
        const lateral=smooth((a-31)*.1)*smooth((192-b+h*.76)*.08)
        for(const [y,z,l] of [[171,8,5],[190,29,5.4],[210,44,5.1]]){
          const eixo=y-abs(h+14)*.23+max(0,h-1)*.58+pena
          f=max(f,smooth((l+1.2-abs(b-eixo))*.37)*smooth((z-h)/10)*lateral)
        }
        const v=abs(b-217-.71*a)+.34*pena
        f=max(f,smooth((6-v)*.52)*smooth((h-44)*.11))
        const nuca=b-.18*a+pena
        for(const y of [156,177,196,215])
          f=max(f,smooth((6.08-abs(nuca-y))*.81)*smooth((-h-18)*.06))
      }else{
        const j=b+pena-.3*a+.155*h
        for(const y of [48,70,92,114,136])
          f=max(f,smooth((5.99-abs(j-y))*.82))
      }
      return mix(manto(luz-.026),listra(luz-.127),f)
    }
    function banhar(corpo=false){
      // Amostrar as listras em arestas compartilhadas, conservando os
      // índices que a costura do emblema usa durante a animação.
      if(nivel<2){
        const cache=new Map(),tris=[]
        function meio(a,b){
          const key=min(a,b)*65536+max(a,b)
          if(cache.has(key))return cache.get(key)
          const k=d.length/8
          for(let j=0;j<8;j++)d.push(.5*(d[8*a+j]+d[8*b+j]))
          c.push(...c.slice(a*4,a*4+4))
          cache.set(key,k)
          return k
        }
        for(let j=0;j<ix.length;j+=3){
          const a=ix[j],b=ix[j+1],f=ix[j+2]
          if(c[a*4+3]<0){tris.push(a,b,f);continue}
          const r=meio(a,b),t=meio(b,f),u=meio(f,a)
          tris.push(a,r,u,r,b,t,u,t,f,r,t,u)
        }
        ix=tris
      }
      const pos=V(),nr=V()
      for(let k=0;k<d.length/8;k++){
        if(c[4*k+3]<0)continue
        const pg=floor(d[k*8+7]*m.tex.altura/m.tex.h)
        pos.fromArray(d,8*k).applyMatrix4(bind[parte])
        nr.fromArray(d,8*k+3).transformDirection(bind[parte])
        if(!corpo&&pg===5){
          pintar(k,mix(rgb(0x39192f),pele(.45),smooth((173-pos.y)*.15)))
        }else pintar(k,padrao(pos,nr,!corpo&&pos.z>68&&pos.y<207,corpo))
      }
    }
    banhar()
    // Focinho arredondado, dobra sob o nariz e cavidade por trás das presas.
    nariz(0,200,121,.73)
    const canto=tinta([0x29132a,0x55223d,0x431728,0x261329])
    volume([[-44,182,94,1],[-36,181,106,4],[-20,179,119,4.7],[0,177,122,5.4],[20,179,119,4.7],[36,181,106,4],[44,182,94,1]],canto,1,{eixo:[0,1,0],passos:24,faces:10})
    for(const s of [-1,1]){
      volume([[0,193,126,.65],[.3,188,127.3,1.1],[6,185,127.7,1.1],[11,185.2,125.3,.83],[18,187,122,.2]],
        escuro,s,{eixo:[0,0,1],passos:11,faces:8})
      // Dois vincos azul-escuros na máscara, finos junto à base do chifre.
      for(const i of [0,1]){
        const pts=[[20+i*6,204,114,.18],[24+i*6,200,113,2.2],[28+i*6,194,112,2.8],[32+i*6,188,111,2.2],[35+i*6,183,107,.15]]
        for(const p of pts)p[2]-=i*(p[1]<190?8:6)
        volume(pts,(t,x,y,n)=>listra(.39+.25*n.y),s,{eixo:[1,0,0],passos:13,faces:8})
      }
      // Franja da testa e costeletas do capuz.
      mecha([[7,225,63,5],[20,236,50,9,6],[35,237,32,5,5],[46,239,4,0]],s,false,{ponta:true})
      mecha([[41,218,43,6],[51,210,42,9,7],[59,203,32,9,5],[72,196,17,0]],s,false,{ponta:true})
      mecha([[44,198,44,8],[56,187,42,11,9],[62,176,34,8,7],[70,167,20,0]],s)
    }
    for(const s of [-1,1]){
      // Orelha dobrada para trás. A borda clara envolve o forro cor de uva.
      volume([[24,225,20,9,7],[43,226,-10,17,11],[62,223,-44,23,13],[78,222,-78,22,11],[90,231,-104,13,8],[98,253,-119,0]],
        (t,x,y,n)=>{
          const mancha=smooth((t-.31+.035*x)*13)*smooth((.48-t-.035*x)*13)
          const centro=smooth((n.y-.22)*2.1)*smooth((t-.42)*7)
          return mix(pelo(.59+.22*n.y),azul(.27+.39*t),max(centro,mancha,smooth((t-.68)*9)))
        },s,{passos:19,faces:22})
      mecha([[53,220,-51,7,4],[72,217,-70,9,4],[84,213,-95,0]],s,false,{ponta:true})
      mecha([[33,193,6,12,8],[50,181,8,12,10],[58,160,-9,5,6],[61,150,-23,0]],s,false,{ponta:true})
      mecha([[32,178,29,11,9],[47,157,23,11,9],[49,133,4,0]],s)
      dentes([[9,179,125,4.8,8],[20,180,119,5.3,11],[32,182,112,7.1,22],[40,182,98,5.4,13],[43,180,82,5.4,10]],s)
    }
    fechar()
    abrir(2)
    for(let k=0;k<d.length/8;k++){
      const p=V().fromArray(d,k*8).applyMatrix4(bind[2])
      const n=V().fromArray(d,k*8+3).transformDirection(bind[2])
      const pg=floor(d[k*8+7]*m.tex.altura/m.tex.h)
      pintar(k,pg===5?canto(.41):pele(.53+.14*n.y+.064*n.z-.17*smooth((p.y-163)/13)))
    }
    volume([[-37,170,84,2],[-28,166,94,4],[-16,165,103,6],[0,164,109,6],[16,165,103,6],[28,166,94,4],[37,170,84,2]],
       (t,x,y,n)=>pele(.56+.24*n.y+.15*n.z),1,{eixo:[0,1,0],passos:24,faces:14})
    fechar()
    for(const s of [-1,1]){
      abrir(s>0?4:7);aparar();banhar(true)
      mecha([[35,137,6,13],[48,122,-1,19,16],[65,102,-1,11],[78,89,-2,0]],s,false,{ponta:true})
      mecha([[39,126,19,8],[52,111,22,12],[68,96,21,0]],s)
      fechar()
      abrir(s>0?5:8);aparar();banhar(true)
      mecha([[53,88,4,11],[68,74,20,17],[78,58,25,12],[86,35,19,0]],s,false,{ponta:true})
      mecha([[58,90,14,9],[81,79,28,13],[99,62,27,0]],s)
      fechar()
      abrir(s>0?6:9)
      // A antiga luva e os espigões formavam um único bloco. Separar
      // a palma amarela, a manga, os três dedos de pelo e as unhas curvas.
      d=[];c=[];ix=[]
      volume([[72,62,35,15,17],[77,63,52,20,28],[82,60,71,20,28],[78,57,80,12,22],[76,55,86,2,14]],
        (t,x,v,n)=>manto(.51+.17*n.y+.05*t),s,{passos:14,faces:24})
      for(const j of [-1,0,1]){
        const y=59+17*j,z=-4*abs(j),a=3*abs(j)
        volume([[79,y+4,60,5],[82,y+2,74,12,11],[82,y,84,10,9],[79,y-2,91,8,8],[76,y-2,95,4,5]],
          (t,x,v,n)=>manto(.44+.16*n.y+.28*t),s,{passos:10,faces:16})
        volume([[77,y,85,5],[76,y-1,91,7.8,7.25],[73,y-3,103+z,6.1,5.2],[67,y-6,115+z,3.3,3.0],[59+a,y-11,125+z,0]],
          (t,x,v,n)=>unha(.23+.41*t+.19*n.y+.14*abs(v)),s,{passos:14,faces:14,verniz:.36})
        volume([[78,y,51,6],[64,y,55,9],[56,y-1,67,9.3,9],[58,y-3,77,9,7.8],[66,y-4,82,6.6],[71,y-4,82,2]],
          (t,x,v,n)=>pele(.46+.21*n.y+.12*t),s,{eixo:[0,1,0],passos:12,faces:14})
      }
      volume([[78,79,48,5],[67,81,54,11],[56,79,60,10],[51,75,67,9],[55,68,69,1]],(t,x,v,n)=>pele(.47+.19*n.y+.11*t),s,{eixo:[0,1,0]})
      for(let j=0;j<2;j++){
        const y=52+j*21
        mecha([[88,y,69,6],[97,y,62,9,7],[106,y-4,52,6],[110,y-16,46,0]],s,false,{ponta:true})
      }
      fechar()
      abrir(s>0?12:15)
      // Sombra contínua da pele antes das garras esculpidas.
      for(let k=0;k<d.length/8;k++){
        const p=V().fromArray(d,k*8).applyMatrix4(bind[parte])

        const n=V().fromArray(d,k*8+3).transformDirection(bind[parte])
        pintar(k,pele(.40+.23*n.y+.075*smooth((p.z+5)/38)))
        const recuo=max(0,p.z+.38*abs(p.x)-59)*.45
        p.z-=recuo;p.x-=s*.27*recuo
        p.applyMatrix4(inv).toArray(d,k*8)
      }
      for(const [x,z,h,desvio] of [[37,51,23,5],[58,44,24,12],[74,31,22,17]]){
        volume([[x-8,14,z-29,7],[x-3,15,z-17,19,18],[x,14,z-6,16,17],[x+2,12,z+4,9,12]],(t,x,v,n)=>pele(.5+.2*n.y+.05*t),s,{piso:.63,faces:15})
        volume([[x-5,13,z-14,7],[x,12,z,12,15],[x+desvio*.4,10,z+11,10,13],[x+desvio*.8,6,z+h,5,7],[x+desvio,1,z+h+8,0]],
          psy?pistache:marfim,s,{piso:.52,verniz:.16,faces:16})
      }
      fechar()
    }
    abrir(0);banhar(true)
    for(const s of [-1,1]){
      for(let i=0;i<3;i++){
        const y=129-i*26
        mecha([[28,y,-36,9],[40,y-5,-49,14,13],[46,y-12,-63,10,8],[54,y-23,-76,0]],s,false,{ponta:true})
        mecha([[2,y,-44,5],[11,y-7,-59,19,12],[19,y-14,-70,11,8],[23,y-24,-83,0]],s,false,{ponta:true})
      }
      mecha([[35,127,-24,12],[51,109,-40,16],[60,87,-56,0]],s,false,{ponta:true})
      for(let j=0;j<3;j++){
        const x=44+j*7,z=-44+j*11
        volume([[x,58,z,4],[x,49,z,5],[x+1,42,z-1,4],[x,35,z-5,0]],unha,s,{faces:8,passos:5,verniz:.18})
      }
    }
    fechar()
    abrir(3)
    for(let k=0;k<d.length/8;k++){
      if(c[4*k+3]<0)continue
      const p=V().fromArray(d,k*8).applyMatrix4(bind[3])
      if(p.z< -54){
        p.z=-54+(p.z+54)*.5
        p.x*=.71
        p.y+=.12*(80-p.y)
        p.applyMatrix4(inv).toArray(d,k*8)
      }
      pintar(k,pele(.46))
    }
    volume([[0,76,-39,24,27],[0,80,-65,28,30],[0,90,-89,21,20],[0,100,-112,12,12],[0,110,-136,0]],
      (t,x,y,n)=>pele(.42+.21*n.y+.13*t),1,{faces:24,passos:15})
    fechar()
    return
  }
  // Garurumon e Gururumon.
  // A cabeça original tem lâminas independentes para as orelhas, dentes,
  // costeletas e topete. Os mapas transparentes deixam de definir o perfil.
  abrir(2)
  aparar((v,pag)=>v.some(p=>p.y>301||p.z<86||p.y<182&&p.z>195))
  nariz(.3,236,280,1.1)
  for(const s of [-1,1]){
    // A face interna da orelha fica mais escura deixando uma borda clara.
    volume([[28,263,121,10,6],[41,279,104,19,15],[57,308,78,20,12],[74,329,52,13,8],[85,342,25,0]],
      (t,x,y,n)=>{
        const dentro=smooth((n.z-.38)*3.6)*smooth((t-.17)*12)*smooth((.91-t)*12)
        const borda=mix(pelo(.73+.16*n.y),listras(.61+.15*n.y),smooth((t-.74-.094*x)*11))
        return mix(borda,listras(.31+.46*t),dentro)
      },s,{faces:22,passos:14})
    mecha([[35,268,111,7],[49,283,106,10],[56,306,90,0]],s)
    mecha([[37,270,121,9],[55,279,115,9],[76,293,90,0]],s,false,{ponta:true})
    // Leque, do alto da orelha até os pelos das faces e da garganta.
    const leque=[
      [[35,254,113,13,12],[54,263,98,18,16],[74,275,76,12,8],[92,286,49,0]],
      [[35,233,119,18,16],[57,240,104,20,17],[85,250,89,13,10],[110,259,60,0]],
      [[38,219,126,19,17],[64,216,111,22,19],[89,213,98,15,12],[122,207,72,0]],
      [[36,208,134,15,17],[62,194,122,20,17],[87,182,103,13,11],[108,178,76,0]],
      [[29,189,138,16,15],[47,176,129,19,16],[67,158,114,14,11],[83,139,88,0]],
      [[23,181,117,13,12],[33,160,111,15,13],[46,136,100,10,9],[58,119,80,0]]]
    for(const [j,p] of leque.entries())mecha(p,s,false,{ponta:j!==5,eixo:[0,1,0],faces:14,passos:10})
    mecha([[43,233,144,11],[55,231,132,14],[81,239,105,0]],s,true)
    mecha([[44,214,146,9],[58,207,140,13],[75,204,122,0]],s)
    mecha([[32,187,149,9],[47,184,139,12],[73,168,116,0]],s,true)
    mecha([[14,264,140,9],[17,275,113,15],[19,292,80,13],[16,309,54,0]],s,true)
    // Os dentes da arcada superior acompanham a cabeça.
    dentes([[9,193,281,5.3,10],[21,193,277,5.6,13],[31,194,269,8,25],[35,196,251,7,15],[34,198,232,6.8,17],[34,200,213,7.2,22]],s)
    volume([[34,201,201,3],[34,197,229,3],[36,195,255,3],[30,194,274,2],[7,192,286,2]],(t,x,y,n)=>pelo(.26+.16*n.y),s,{passos:9,faces:8})
  }
  mecha([[0,259,138,9],[0,277,113,19],[0,298,88,12],[0,318,61,0]],1,true)
  fechar()
  abrir(3)
  for(const s of [-1,1]){
    dentes([[7,164,258,4,8],[18,165,253,5,11],[26,169,247,6,14],[29,174,231,5,12],[28,180,211,5,12]],s,true)
    volume([[0,162,262,5],[20,166,258,6],[31,168,247,7],[31,175,228,6],[27,180,206,3]],
        (t,x,y,n)=>pelo(.41+.22*n.y),s,{eixo:[0,1,0]})
    mecha([[28,191,151,7],[49,177,143,13],[67,161,119,0]],s)
  }
  // Língua presa à maxila inferior. Evita espaços vazios na animação de uivo.
  volume([[0,180,187,8,4],[0,178,205,21,5],[0,172,232,23,6],[0,167,250,17,5],[0,165,256,6,2]],rosa,1,{verniz:.18})
  fechar()
  abrir(1);aparar()
  for(const s of [-1,1]){
    mecha([[14,184,92,14],[25,171,89,18],[36,137,96,13],[40,110,104,0]],s)
    mecha([[15,170,88,16],[29,147,86,17],[42,119,82,0]],s,true)
  }
  mecha([[0,179,105,19,14],[0,144,103,27,21],[0,121,104,19,14],[0,95,99,0]],1,false,{ponta:true})
  fechar()
  abrir(0)
  aparar(v=>v.some(p=>abs(p.x)>68))
  for(const s of [-1,1]){
    const ombro=[
      [[27,211,25,10],[48,243,12,16,12],[74,274,0,11,7],[93,298,-8,0]],
      [[34,206,20,12],[64,238,13,16,12],[94,267,7,11,7],[124,285,-3,0]],
      [[31,201,17,10],[69,226,13,16,12],[103,245,6,12,7],[144,254,-10,0]],
      [[29,203,14,12],[66,215,3,12,10],[100,224,-9,10,6],[132,222,-23,0]]]
    for(const [j,p] of ombro.entries()){
      volume(p,(t,x,y,n)=>{
        const f=.39+.25*n.y+.25*t
        return mix(listras(f),pelo(.67+.16*n.y),smooth(11*(.37-.43*abs(x)-abs(y)*.14))*smooth(10*(t-.13))*smooth(12*(.88-t)))
      },s,{eixo:[0,1,0],faces:14,passos:11})
    }
    mecha([[26,198,29,13],[55,212,27,17,13],[80,230,22,14,10],[104,241,13,0]],s,false,{ponta:true,eixo:[0,1,0]})
    mecha([[27,198,14,11],[43,222,-3,14],[58,245,-25,0]],s,true)
  }
  fechar()
  abrir(10);aparar()
  for(const s of [-1,1]){
    mecha([[13,163,-16,12],[21,175,-31,12],[28,188,-59,0]],s,false,{ponta:true})
    mecha([[13,165,-51,12],[21,174,-62,12],[27,187,-86,0]],s,false)
  }
  fechar()
  for(const s of [-1,1]){
    abrir(s>0?11:14)
    aparar(v=>v.some(p=>p.y>195||abs(p.x)>75))
    const z=s>0?-100:-105
    for(let k=0;k<3;k++){
      mecha([[40,147,z,9],[53+3*k,175-4*k,z-1-8*k,11,10],[62+6*k,201-7*k,z-9-11*k,9,7],[69+11*k,226-12*k,z-18-16*k,0]],
        s,k===1,{ponta:true})
    }
    mecha([[41,135,z+9,13],[56,146,z+6,15],[74,165,z-5,0]],s,false,{ponta:true})
    fechar()
    for(const [i,y,z0] of [[s>0?4:7,178,47],[s>0?5:8,92,37],[s>0?12:15,87,s>0?-133:-111]]){
      const x=i===4||i===7?62:i===5||i===8?78:48
      abrir(i);aparar()
      mecha([[x-6,y-5,z0,9],[x+9,y-14,z0-12,13],[x+20,y-25,z0-25,0]],s,false,{ponta:true})
      mecha([[x-10,y-12,z0+1,8],[x+7,y-27,z0-9,12],[x+15,y-41,z0-18,0]],s)
      fechar()
    }
    // As almofadas recebem uma cor quente. As unhas partem de
    // três dedos articulados à respectiva pata, não ao osso da perna.
    for(const frente of [true,false]){
      const dz=frente||s>0?0:61
      abrir(frente?(s>0?6:9):(s>0?13:16))
      for(let k=0;k<d.length/8;k++){
        const p=V().fromArray(d,8*k).applyMatrix4(bind[parte])
        const n=V().fromArray(d,8*k+3).transformDirection(bind[parte])
        const x=abs(p.x)
        const avanco=frente?p.z+.41*(x-100)-72:p.z-dz+128
        const recuo=max(0,avanco)*.51
        if(p.y<7||avanco>0){
          p.z-=recuo
          p.x-=s*((frente?.37:0)*recuo+.095*(x-(frente?93:52)))
          p.applyMatrix4(inv).toArray(d,8*k)
        }
        const u=d[8*k+6]*m.tex.w
        if(u<130)pintar(k,pelo(.62+.19*n.y))
        else pintar(k,mix(pelo(.26),[.81,.47,.54],smooth((p.z-(frente?20:-156+dz))/42)))
      }
      const dedos=frente?[[76,95,-5,22],[104,104,11,26],[128,80,22,14]]:
        [[25,-118,-10,18],[53,-99,1,25],[78,-119,12,16]]
      for(const [x,z,dx,df] of dedos){
        const p=(t,h,a,b=a)=>[x+dx*t,h,z+dz+df*t,a,b]
        volume([p(-.8,21,8),p(-.3,19,21,22),p(.36,17,21,21),p(.81,14,13,14),p(.93,11,5)],
          (t,x,v,n)=>pelo(.66+.18*n.y+.11*t),s,{piso:-1.8,faces:16})
        volume([p(.14,16,11),p(.52,16,14,16),p(.9,13,13,13),p(1.13,9,9,9),p(1.4,4,5,4),p(1.56,1,0)],
          (t,x,y,n)=>unha(.12+.53*t+.18*n.y),s,{piso:-1.65,verniz:.37,faces:14,passos:10})
      }
      fechar()
    }
  }
  // A ponta em pincel segue o terceiro segmento da cauda do disco.
  abrir(17);aparar();fechar()
  abrir(18);aparar();fechar()
  abrir(19)
  ix=[]
  volume([[-8,206,-187,6],[-12,220,-201,14],[-20,238,-223,10],[-30,248,-244,12],[-37,259,-263,18],[-43,272,-281,10],[-44,292,-292,0]],
    (t,x,y,n)=>mix(pelo(.7+.12*n.y),listras(.55+.18*n.y),max(smooth((.23-t)*21),smooth((t-.45)*25)*smooth((.59-t)*18),smooth((t-.82-.05*x)*10))),
    1,{faces:18,passos:24})
  mecha([[-26,245,-238,5],[-35,251,-265,13],[-47,260,-284,9],[-56,272,-305,0]],1,false,{ponta:true})
  mecha([[-31,249,-248,4],[-41,246,-267,9],[-49,245,-284,6],[-54,250,-298,0]],1,true)
  fechar()
}

