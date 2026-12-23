// Volumes desenhados sobre os pivôs do MMD americano de Digimon World.
// A face continua usando o TIM e as trocas de expressão do disco.
// Referências de proporção e cor:
// https://digimon-story.mtwildwood.net/digimon/palmon/
// https://digimon-story.mtwildwood.net/digimon/biyomon/
// https://digimon.net/reference_en/detail.php?directory_name=alraumon
import {Vector3,CatmullRomCurve3} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {repouso} from '../modelos/acabamento.mjs'

const V=(...p)=>new Vector3(...p)
const {PI,abs,cos,sin,min,max,floor}=Math
const rgb=c=>[(c>>16)/255,((c>>8)&255)/255,(c&255)/255]
const mix=(a,b,t)=>a.map((v,i)=>v+(b[i]-v)*min(1,max(0,t)))
const grad=(cores,t)=>{
  const f=min(1,max(0,t))*(cores.length-1),i=min(floor(f),cores.length-2)
  return mix(rgb(cores[i]),rgb(cores[i+1]),f-i)
}

// Seções elípticas orientadas por transporte paralelo. O eixo menor pode
// formar o sulco da pena ou a dobra central de uma folha. Para não achatar
// as nervuras, calcular as normais depois de deformar as seções.
export function atelie(m,nivel,objetos){
  const bind=repouso(m)
  return function peca(i,manter=false){
    const alvo=objetos[i],inv=bind[i].clone().invert()
    const d=manter?Array.from(alvo.dados):[], c=manter?Array.from(alvo.cores):[], ind=[]
    if(manter){
      // Remover só as lâminas substituídas, sem deslocar índices dos olhos.
      let k=0
      const passo=3*4**(nivel+1)
      for(const f of m.objetos[i]){
        const [a,b,e]=f.map(p=>V(...p))
        if(!b.sub(a).cross(e.sub(a)).lengthSq())continue
        if(manter(f.map(p=>V(...p).applyMatrix4(bind[i])))){
          for(let j=0;j<passo;j++)ind.push(alvo.indices[k+j])
        }
        k+=passo
      }
      for(;k<alvo.indices.length;k++)if(alvo.cores[alvo.indices[k]*4+3]<0)ind.push(alvo.indices[k])
    }
    function curva(pontos,paleta,{eixo=[1,0,0],passos=8,lados=12,espelho=1,brilho=.041,vinco=0,piso=false,ajuste}={}){
      const n=passos+nivel*4,l=lados+nivel*4,primeiro=d.length/8
      const caminho=new CatmullRomCurve3(pontos.map(([x,y,z])=>V(espelho*x,y,z)))
      const raio=new CatmullRomCurve3(pontos.map(([x,y,z,a,b=a],j)=>V(a,b,j*10)),false,'catmullrom',.42)
      const anel=[],cores=[]
      let A=V(...eixo)
      A.x*=espelho
      for(let j=0;j<=n;j++){
        const t=j/n,base=caminho.getPoint(t),F=caminho.getTangent(t),r=raio.getPoint(t)
        const B=F.clone().cross(A).normalize()
        A=B.clone().cross(F).normalize()
        for(let k=0;k<l;k++){
          const a=2*PI*k/l,x=cos(a),y=sin(a)
          const v=x*x*vinco+vinco*.22*Math.exp(-x*x*32)
          const q=base.clone().addScaledVector(A,max(.09,r.x)*x).addScaledVector(B,max(.08,r.y)*(y+v))
          if(ajuste)ajuste(q,t,x,y,base)
          if(piso&&q.y<1.4)q.y=1.4/(1+1.4-q.y)
          anel.push(q)
          cores.push(typeof paleta==='function'?paleta(t,x,y,q):grad(paleta,t))
        }
      }
      for(let j=0;j<=n;j++)for(let k=0;k<l;k++){
        const h=j*l+k,idx=primeiro+h,a=j*l+(k+1)%l,b=j*l+(k+l-1)%l
        const t=anel[min(n,j+1)*l+k].clone().sub(anel[max(0,j-1)*l+k])
        const N=anel[a].clone().sub(anel[b]).cross(t).normalize().transformDirection(inv)
        d.push(...anel[h].clone().applyMatrix4(inv).toArray(),...N.toArray(),0,0)
        c.push(...cores[h],-brilho)
        if(j)ind.push(idx-l,primeiro+a-l,idx,primeiro+a-l,primeiro+a,idx)
      }
      // Tampas independentes, com uma só normal em cada extremidade.
      for(const j of [0,n]){
        const normal=caminho.getTangent(j/n).multiplyScalar(j?1:-1).transformDirection(inv)
        const start=d.length/8
        for(let k=0;k<l;k++){
          const h=j*l+k
          d.push(...anel[h].clone().applyMatrix4(inv).toArray(),...normal.toArray(),0,0)
          c.push(...cores[h],-brilho)
          if(k>1)ind.push(start,start+(j?k-1:k),start+(j?k:k-1))
        }
      }
    }
    function fim(){
      if(d.length>=8*65536)throw Error('Peça excedeu o limite de índices')
      alvo.dados=new Float32Array(d)
      alvo.cores=new Float32Array(c)
      alvo.indices=new Uint16Array(ind)
    }
    return {curva,fim}
  }
}

function botanica(peca,arurau){
  const raiz=arurau?[0x697e39,0xb9ca55,0x8da23b,0x526335]:[0x638433,0xabcf45,0x889d28,0x687128]
  const folha=arurau?[0xaab945,0x72ae55,0x6c9949,0x456240]:[0xadb942,0x94bc36,0x728d30,0x4f632b]
  const garra=arurau?[0x607f3e,0x98b786,0xf7efe4,0xd0c9fc]:[0x826d8d,0x9c58a4,0x865fa4,0x84b954,0x5aa047]
  const luz=rgb(arurau?0xfffbf4:0xffdf86)
  const baseFlor=arurau?[0x53477f,0x8582bf,0xdadaff,0xfaf6ff,0xaca0db]:[0xaa4325,0xff9c41,0xf43e89,0xed4199,0x96206e]
  const polen=arurau?[0x494981,0x7c88c7,0xd9daef]:[0xad5028,0xffb728,0xfff377]
  const haste=arurau?[0x4b3775,0x8478be,0xb4b0f8]:[0xcd482c,0xff7934,0xffb748]
  // As cinco pétalas têm juntas independentes. A mancha amarela em estrela
  // acompanha o desenho do disco com estrias que irradiam do cálice.
  for(const [i,x,y,z] of [[10,103,192,23],[11,64,185,-88],[12,-64,185,-88],[13,-103,192,23],[14,0,183,96]]){
    const p=peca(i),w=Math.hypot(x,z+10),a=x/w,b=(z+10)/w
    const ponto=(t,h,r,f)=>[x*t,h,-10+(z+10)*t,r,f]
    const g=(t,u,v)=>{
      const lateral=abs(u),estria=.5+.5*cos(PI*6*u)
      const borda=.365+.10*cos(PI*3*u)-.13*lateral
      let cor=grad(baseFlor,t)
      cor=mix(cor,grad(polen,.25+t),min(1,(borda-t)*42))
      cor=mix(cor,luz,.38*Math.exp(-u*u*78)+.09*estria*(1-lateral))
      return cor.map(c=>c*(.93+.07*v-.105*lateral**3))
    }
    p.curva([ponto(.045,211,5,3),ponto(.25,219,19,4),ponto(.51,224,28,5),
      ponto(.73,219,29,4),ponto(.90,y+16,20,3),ponto(1,y,.1,.1)],g,
      {eixo:[b,0,-a],lados:32,passos:19,vinco:.76})
    // Nervura adaxial, mais fina junto da ponta.
    p.curva([ponto(.15,218,1.8,1),ponto(.30,224,1.6,1),ponto(.51,229.6,1,.85),
      ponto(.71,224,.5,.5),ponto(.82,y+27,.1,.1)],arurau?[0x9898d5,0xfbfaff,0xe6daff]:[0xffe06b,0xffed77,0xff72b3],
      {eixo:[b,0,-a],lados:7})
    p.fim()
  }
  const cabeca=peca(1,f=>!f.some(p=>p.y>216))
  cabeca.curva([[0,192,-10,14],[0,201,-10,20],[0,215,-10,15]],folha)
  cabeca.fim()
  const copo=peca(2)
  copo.curva([[0,202,-10,10],[0,215,-10,14],[0,224,-10,12],[0,237,-10,17],[0,239,-10,14],[0,236,-10,6]],polen,{lados:26,passos:16})
  for(let k=0;k<9;k++){
    const a=2*PI*k/9,u=sin(a),v=cos(a)
    copo.curva([[10*u,219,10*v-10,2.4],[14*u,233,14*v-10,3.2],[17*u,241,17*v-10,1]],
      [polen[0],polen[1],polen[2]],{eixo:[v,0,-u],passos:4,lados:6})
  }
  copo.fim()
  const pinha=peca(3)
  pinha.curva([[0,226,-10,7],[0,242,-10,6.3],[0,253,-10,6.6],[0,263,-10,4.8]],polen)
  pinha.curva([[0,250,-10,5,4],[0,258,-10,17,7],[0,277,-10,22.5,9],[0,294,-10,17,7],[0,303,-10,.2,.2]],haste,{lados:25,passos:19,brilho:.138})
  for(const s of [-1,1]){
    const espiral=[]
    for(let j=0;j<=25;j++){
      const t=j/25,k=-PI*.5-PI*3.68*t,r=20*(1-t)+1
      espiral.push([s*r*cos(k),277+r*sin(k),-10+s*(5.15+3.83*t**.5),1.3-.56*t])
    }
    pinha.curva(espiral,arurau?[0x4f427e,0x573d97,0x7767b9]:[0x992729,0x9c2d20,0xc3412a],{eixo:[0,0,1],lados:8,passos:45})
  }
  pinha.fim()
  for(const s of [-1,1]){
    const ramo=peca(s>0?4:7),caule=peca(s>0?5:8),mao=peca(s>0?6:9),pe=peca(s>0?16:18)
    const opt={espelho:s,eixo:[0,0,1],vinco:.32}
    for(const k of [-1,1]){
      caule.curva([[34,90,-11+4*k,3],[42,90,-8+8*k,11,7],[54,83,3+11*k,10,6],[70,74,12+20*k,.1,.1]],
        [0xa1b54b,0xb2cb4f,0x8dab44,0x66803b],{...opt,vinco:.45})
    }
    ramo.curva([[21,100,-6,8,8],[32,97,-13,12,11],[39,84,-19,8,9],[40,81,-17,5,5]],folha,opt)
    caule.curva([[34,90,-18,7],[42,86,-12,11],[53,78,5,17,13],[64,69,11,19,11],[78,54,0,.2,.2]],folha,{...opt,eixo:[0,1,0]})
    mao.curva([[53,79,9,15,8],[61,72,16,23,13],[70,56,27,21,11],[73,42,30,11,6],[75,35,36,.2,.2]],folha,opt)
    for(const j of [-1,0,1]){
      const y=17+j*11,z=62+j*19
      mao.curva([[57,75,15+j*13,7,6],[65,66+7*j,24+15*j,10,8],[73-7*j,46+12*j,37+15*j,8,7],
        [77-8*j,y+9,z-13,4.6,4],[76-10*j,y,z,.2,.18]],(t,x)=>mix(grad(garra,t),luz,.17*Math.exp(-x*x*48)),opt)
    }
    // Raízes salientes. O calcanhar arredondado oculta a junção.
    pe.curva([[30,36,-9,9],[30,27,-9,16],[30,12,-9,20],[30,2,-9,22]],raiz,{espelho:s,piso:true})
    for(let j=0;j<6;j++){
      const a=j*PI/3,u=sin(a),v=cos(a),comp=j===0?51:j===3?43:36
      const pt=(t,y,r,h)=>[30+u*t,y,-9+v*t,r,h]
      pe.curva([pt(5,26,8,8),pt(13,16,12,11),pt(22,8,10,9),pt(comp*.86,4,4.5,4),pt(comp,1,.3,.2)],raiz,
          {espelho:s,eixo:[v,0,-u],piso:true,vinco:.35})
    }
    for(const p of [ramo,caule,mao,pe])p.fim()
  }
}

function ave(peca){
  const rosa=[0xba527c,0xee84a7,0xffaccb,0xf98fb2]
  const rosaLuz=[0xeb8eab,0xffc6d9,0xffadc7,0xe3719d]
  const azul=[0x342c69,0x655baf,0x847dde,0x4b4890]
  const canela=[0xce6a36,0xffc445,0xffdd5e,0xf1a036]
  const unha=[0x853236,0xdc5d46,0xff926d,0xa33745]
  const prata=[0x35495a,0x93b0c3,0xf1fafc,0x8296ae,0x354760]
  const pena=(t,u,v)=>mix(grad(rosaLuz,t),grad(azul,(t-.58)*2.3),.5+(t-.63-.07*cos(u*4))*38)
  const peito=peca(0,()=>true)
  // Gola em duas alturas, com pontas mais claras sobre o papo.
  for(let i=0;i<13;i++){
    const a=2*PI*i/13,u=sin(a),v=cos(a),alto=(i%2)*4
    const q=(y,r,x,z)=>[u*r,y,-10+v*r,x,z]
    peito.curva([q(115,19,6,4),q(107,28,11,6),q(99,32,9,5),q(88+alto,38,.22,.2)],
      [0xad5279,0xf582a3,0xffc1d1,0xffccd6],{eixo:[v,0,-u],passos:6,lados:8,vinco:.3})
  }
  peito.fim()
  // A crista na malha do disco era uma tira de duas faces. A curva nova
  // conserva a dobra para trás e a alternância das faixas índigo.
  const cabeca=peca(1,f=>!f.some(p=>p.y>206||p.z>55))
  cabeca.curva([[0,108,24,24,12],[0,115,26,34,22],[0,136,26,28,23],[0,153,27,19,21],[0,163,19,12,12]],
     [0xc8648a,0xf693b1,0xff9fbe,0xffb5ce],{lados:26,passos:13})
  cabeca.curva([[0,174,2,9,5],[0,188,-10,13,5],[0,200,-41,14,6],[0,211,-62,15,7],
    [0,228,-70,15,8],[0,244,-56,15,7],[0,243,-37,14,6],[0,231,-30,13,5],
    [0,220,-37,11,4],[0,220,-49,7,2.8],[0,227,-51,.2,.2]],(t,u,v)=>{
      const x=.5+.5*cos(PI*11*t-.6+.32*u*u)
      return mix(grad(rosaLuz,.35+.2*v),grad(azul,.4+.13*v),.5+(x-.45)*16)
    },{lados:22,passos:67,vinco:.24,brilho:.084})
  for(const s of [-1,1]){
    const opt={espelho:s,eixo:[1,0,0],vinco:.28}
    // Tufos na lateral da cabeça. O menor acompanha a nuca.
    cabeca.curva([[22,169,-14,10,8],[34,181,-33,15,11],[41,193,-54,11,9],[46,204,-76,.2,.18]],pena,opt)
    for(const [j,ext] of [[0,72],[1,61]]){
      const y=142-j*22
      cabeca.curva([[30,y+4,-19,13,7],[46,y,-31,16,10],[ext-10,y-1,-49,9,6],[ext,y-3,-63,.25,.16]],rosaLuz,
        {espelho:s,eixo:[0,1,0],vinco:.32})
    }
  }
  // Maxilar superior e mandíbula articulam separadamente. A valva inferior
  // segue a abertura do disco, com uma linha escura no encontro das duas.
  cabeca.curva([[0,108,23,18,24],[0,110,42,26,41],[0,111,58,23,30],[0,113,76,14,17],[0,112,90,.45,.75]],
    (t,x,y)=>mix(grad([0xb0313b,0xf35e50,0xff8370,0xdf504c],t),rgb(0x65212e),.1-y*2),
    {passos:22,lados:36,brilho:.25,ajuste:(q,t,x,y,base)=>{if(y<0)q.y=base.y+(q.y-base.y)*.047}})
  for(const s of [-1,1]){
    cabeca.curva([[s*7,147,50,.4],[s*8,145,53,1.8],[s*8.6,142,57,.3]],[0x8e3a28,0x62272b,0x9b4030],
      {lados:7,passos:4,brilho:.18})
  }
  cabeca.fim()
  const mandibula=peca(2)
  mandibula.curva([[0,109,30,18,5],[0,109,46,24,7],[0,109.5,61,19,6],[0,112,77,10,4],[0,113,84,.15,.15]],
    (t,u,v)=>mix(grad([0xb3343b,0xe86558,0xff7768],t),rgb(0x4f1d2a),.28+v),{lados:24,brilho:.17})
  mandibula.fim()
  const cauda=peca(9)
  for(let j=-1;j<=1;j++){
    const u=abs(j)
    cauda.curva([[8*j,77,-48,11,10],[17*j,88,-69,18,12],[32*j,106,-93,20,13],
      [47*j,121-7*u,-119,14,7],[58*j,129-8*u,-141+8*u,.2,.2]],pena,{lados:24,passos:17,vinco:.46})
    cauda.curva([[11*j,81,-57,6,5],[21*j,95,-74,15,10],[34*j,109,-93,13,7],[43*j,119,-110,.2,.2]],rosa,
      {lados:16,passos:11,vinco:.44})
  }
  cauda.fim()
  for(const s of [-1,1]){
    const ombro=peca(s>0?3:6),asa=peca(s>0?4:7),ponta=peca(s>0?5:8)
    const anel=peca(s>0?10:12),pe=peca(s>0?11:13)
    const opt={espelho:s,eixo:[0,0,1],vinco:.2}
    ombro.curva([[26,101,-10,7,8],[34,93,-10,15,13],[42,78,-11,20,14],[45,68,-10,16,9],[47,61,-10,8,6]],rosa,opt)
    asa.curva([[39,80,-7,11,7],[44,69,-4,17,13],[50,57,10,24,14],[54,46,15,23,14],[55,35,9,14,9],[57,29,4,2,2]],rosa,opt)
    ponta.curva([[50,56,19,15,10],[56,47,24,23,14],[61,36,24,24,14],[66,26,19,19,12],[67,19,13,9,9]],rosa,opt)
    for(let j=-1;j<=1;j++){
      const z=j*16,y=j*8
      // Penas sobrepostas, distribuídas pelos três pivôs da asa.
      ombro.curva([[34,97,-8+z*.45,4,4],[44,88,-8+z*.6,8,7],[54,78,-9+z*.7,8,6],[55,66,-9+z*.8,.1,.1]],rosaLuz,opt)
      asa.curva([[48,71,5+z*.6,4,5],[56,63,10+z*.7,10,8],[64,53,14+z*.85,9,8],[68,37+y*.6,18+z,.2,.2]],rosaLuz,opt)
      const x=72-j*4
      ponta.curva([[51,50+y*.4,19+z,7,6],[61,42+y*.8,21+z,12,11],[x,34+y,23+z,12,11],[x+3,23+y,28+z,6,6],[x+4,19+y,32+z,.2,.2]],rosaLuz,opt)
      ponta.curva([[x-4,34+y,21+z,6,6],[x,28+y,25+z,10,9],[x+2,20+y,32+z,8,8],[x+1,14+y,38+z,5,4],[x-3,9+y,44+z,.2,.2]],
        unha,{...opt,eixo:[1,0,0],brilho:.22})
    }
    const eixo={espelho:s,lados:20,passos:8}
    anel.curva([[20,23,-17,6],[20,34,-17,8.5],[20,47,-17,7]],canela,eixo)
    if(s>0)anel.curva([[20,23,-17,9],[20,25,-17,11],[20,31,-17,11],[20,33,-17,9]],prata,{...eixo,brilho:.6})
    pe.curva([[22,1,-11,15,18],[22,7,-11,19,22],[21,18,-12,17,19],[20,27,-15,9,10]],canela,{...eixo,piso:true})
    for(let j=-1;j<=1;j++){
      const x=38+16*j,z=28-j*6-j*j*2
      const pt=(k,y,w,h)=>[22+(x-22)*k,y,-11+(z+11)*k,w,h]
      const toes={espelho:s,eixo:[1,0,-.53-j*.45],piso:true}
      pe.curva([pt(.05,10,7,8),pt(.52,11,11,12),pt(.9,10,12,11),pt(1.14,9,10,9),pt(1.28,8,6,7)],canela,toes)
      pe.curva([pt(.94,8,6,6),pt(1.08,9,10,9),pt(1.26,8,8,7.8),pt(1.45,6,5,5),pt(1.64,2.2,.2,.2)],unha,{...toes,brilho:.21})
    }
    for(const p of [ombro,asa,ponta,anel,pe])p.fim()
  }
}
// A esclera e as íris já foram modeladas pelo visor. Ajustar o eixo do
// olhar sem afetar a expressão armazenada no atlas ou deslocar a cabeça.
export function ajustarOlhos(objetos,m,indice,largura,altura,angulo,normal,frente=0,iris=null,ocultar=false){
  const alvo=objetos[indice],blink=objetos.expressao
  if(!blink||objetos.olhos!==2)return
  const inicio=alvo.cores.findIndex((v,i)=>i%4===3&&v<0)
  if(inicio<0)return
  const offset=(inicio-3)*2,original=alvo.dados.slice(offset)
  const mat=repouso(m)[indice],inv=mat.clone().invert(),eixo=V(0,1,0)
  const p=i=>V(...original.subarray(i,i+3)).applyMatrix4(mat)
  const n=i=>V(...original.subarray(i+3,i+6)).transformDirection(mat)
  for(const raiz of [0,original.length/2]){
    const meio=p(raiz),N=n(raiz),s=Math.sign(meio.x)
    for(let i=raiz;i<raiz+original.length/2;i+=8){
      const v=p(i).sub(meio)
      v.multiply(V(largura,altura,largura)).applyAxisAngle(eixo,-s*angulo).add(meio).addScaledVector(N,normal)
      v.z+=frente
      if(ocultar) v.addScaledVector(N,5.4*max(0,(v.z-meio.z)/19)**1.45)
      const camada=floor((i-raiz)*14/original.length)
      if(iris&&camada===3){
        const tom=grad(iris,.45-(v.y-meio.y)/22)
        alvo.cores.set(tom,(offset+i)/2)
      }
      alvo.dados.set(v.applyMatrix4(inv).toArray(),i+offset)
      alvo.dados.set(n(i).applyAxisAngle(eixo,-s*angulo).transformDirection(inv).toArray(),i+offset+3)
    }
  }
  const ajuste=alvo.dados.slice(offset),uv=[]
  if(ocultar)for(let i=0;i<offset;i+=8){
    const u=alvo.dados[i+6]*m.tex.w,v=alvo.dados[i+7]*m.tex.altura
    if(u<40 && v>=128 && v<=167)uv.push([i+7,alvo.dados[i+7],(128.6+(v-128)*.086)/m.tex.altura])
  }
  const pintar=aberto=>{
    if(aberto)alvo.dados.set(ajuste,offset)
    for(const [i,a,b]of uv)alvo.dados[i]=aberto?b:a
  }
  pintar(true)
  objetos.expressao=eventos=>{
    blink(eventos)
    pintar(alvo.dados[offset]||alvo.dados[offset+1]||alvo.dados[offset+2])
  }
}
export function flora(id,m,nivel,objetos){
  if(![45,46,86,163,164].includes(id))return
  const peca=atelie(m,nivel,objetos)
  if(id===45||id===163){
    ajustarOlhos(objetos,m,1,1.13,1.1,.17,.44,1,[0x172553,0x1a70b3,0x16d2ef,0xa2fffa],true)
    ave(peca)
  }
  else {
    if(id!==86)ajustarOlhos(objetos,m,1,1,1,.05,.1,0,[0x12322b,0x007139,0x43bd65,0xe2ff9e])
    botanica(peca,id===86)
  }
}
