// As peças são desenhadas na pose do disco e voltam ao respectivo osso.
// Betamon, ModokiBetamon, Seadramon, MegaSeadramon e WaruSeadramon.
import {Vector3,CatmullRomCurve3,Matrix4,Euler} from '../../local/vale-do-vento/node_modules/three/build/three.module.js'
import {repouso} from '../modelos/acabamento.mjs'

const V=(...p)=>new Vector3(...p)
const {PI,sin,cos,min,max,abs,floor}=Math
const sat=t=>max(0,min(1,t))
const tinta=c=>Array.isArray(c)?c:[(c>>16)/255,(c>>8&255)/255,(c&255)/255]
const misturar=(a,b,f)=>{const p=tinta(a),q=tinta(b);return p.map((v,i)=>v+(q[i]-v)*sat(f))}
const rampa=(cores,t)=>{
  const k=sat(t)*(cores.length-1),i=min(floor(k),cores.length-2)
  return misturar(cores[i],cores[i+1],k-i)
}
const osso=[0x805450,0xc48868,0xffe5b3,0xfff8e2,0xfffffb]
const boca=[0x351b36,0x43192d,0x571d34,0x290f28]

// Cada peça possui índices locais. A geração do volume não altera a ordem
// dos vértices dos olhos, controlados pelo clipe de expressão do disco.
export function oficina(o,mat,nivel,substituir=false){
  const d=substituir?[]:Array.from(o.dados)
  const c=substituir?[]:Array.from(o.cores)
  const i=substituir?[]:Array.from(o.indices)
  const inv=mat.clone().invert()
  function pele(pos,n,m,pintar,brilho=.16,leque=false){
    const start=d.length/8
    const grid=[]
    for(let y=0;y<=m;y++)for(let x=0;x<n;x++)grid.push(pos(y/m,x/n*PI*2))
    for(let y=0;y<=m;y++)for(let x=0;x<n;x++){
      const k=y*n+x
      const P=grid[k]
      const a=grid[y*n+(x+1)%n].clone().sub(grid[y*n+(x+n-1)%n])
      const b=grid[min(y+1,m)*n+x].clone().sub(grid[max(y-1,0)*n+x])
      const N=a.cross(b).normalize()
      if(N.lengthSq()===0)N.set(0,1,0)
      const tinta=pintar(y/m,x/n*PI*2,P)
      d.push(...P.clone().applyMatrix4(inv).toArray(),...N.transformDirection(inv).toArray(),0,0)
      c.push(...tinta,-brilho)
      const j=start+k, q=x===n-1?j+1-n:j+1
      if(y<m)i.push(j,q,j+n,q,q+n,j+n)
      if(leque && (y===0||y===m)){
        const base=start+y*n
        const a=base+x,b=base+x+1,c=base+(n-x)%n,f=base+n-x-1
        if(x<n/2){
          if(x>0)i.push(...(y?[a,b,c]:[a,c,b]))
          if(x<n/2-1)i.push(...(y?[b,f,c]:[b,c,f]))
        }
        continue
      }
      if(x>=2 && y===0)i.push(start,j,j-1)
      if(x>=2 && y===m)i.push(start+y*n,j-1,j)
    }
  }
  function veio(pts,paleta,op={}){
    const {lado=1, eixo=[1,0,0],brilho=.17,passos=5,arcos=8, chao=false}=op
    const f=new CatmullRomCurve3(pts.map(([x,y,z])=>V(x*lado,y,z)),false,'catmullrom',.45)
    const n=arcos+4*nivel,m=passos+3*nivel
    let eixoA=V(...eixo),u=-1,centro,A,B
    pele((t,a)=>{
      if(t!==u){
        u=t
        const k=t*(pts.length-1),j=min(floor(k),pts.length-2),v=k-j
        const r=l=>{
          const x=pts[j][l]??pts[j][3],y=pts[j+1][l]??pts[j+1][3]
          return max(.04,x+(y-x)*v)
        }
        centro=f.getPoint(t)
        const dir=f.getTangent(t)
        B=dir.clone().cross(eixoA)
        if(B.lengthSq()<1e-8)B=dir.clone().cross(V(0,1,0))
        B.normalize()
        eixoA=B.clone().cross(dir).normalize()
        A=eixoA.clone().multiplyScalar(r(3))
        B.multiplyScalar(r(4))
      }
      const p=centro.clone().addScaledVector(A,cos(a)).addScaledVector(B,sin(a))
      if(chao&&p.y<.5)p.y=.5+.05*(p.y-.5)
      return p
    },n,m,typeof paleta==='function'?paleta:t=>rampa(paleta,t),brilho)
  }
  function fechar(){
    if(d.length/8>=65536)throw new RangeError('Peça aquática excede 16 bits')
    o.dados=new Float32Array(d)
    o.cores=new Float32Array(c)
    o.indices=new Uint16Array(i)
  }
  return {pele,veio,fechar}
}

function betamon(id,of,nivel){
  const claro=id===83
  const pele=claro?[0x789c3e,0x9fcb47,0xc6e75b,0xa8cf45]:[0x2e8a41,0x51b553,0x81d662,0x64c44e]
  const escuro=claro?0x426e59:0x294b42
  const marfim=claro?0xfff7cb:0xfff1de
  const risca=claro?0x49599c:0x473667
  // A lâmina tem dois ossos. As duas seções se encaixam no pivô da crista.
  const secoes=[
    [[102,112,-86,2],[122,110,-87,5],[144,108,-82,8],[159,109,-78,9],[171,111,-75,9]],
    [[167,110,-76,9],[187,112,-61,9],[207,120,-36,8],[225,132,1,6],[238,142,32,4],[245,144,105,.65]]
  ]
  for(let h=0;h<2;h++){
    const {pele:volume,veio,fechar}=of(6+h,true)
    const rows=secoes[h]
    volume((t,a)=>{
      const r=t*(rows.length-1),j=min(rows.length-2,floor(r))
      const [y,frente,tras,g]=rows[j].map((v,k)=>v+(rows[j+1][k]-v)*(r-j))
      const z=tras+(frente-tras)*(.5-.5*sin(a))
      const canal=1+.072*cos(.19*z+.087*y)
      const x=cos(a)*g*canal
      return V(x,y,z)
    },38+18*nivel,(rows.length-1)*(4+nivel*2),(t,a,p)=>{
      const cor=rampa([0x7a272f,0xb42b2c,0xe23d2d,0xff5633,0xff7943],(p.y-114)/133)
      const sulco=(1+sin(p.z*.19+.087*p.y))*.082
      return misturar(misturar(cor,0x9b1f39,sulco),0xffbf77,.56*abs(sin(a))**16)
    },.26)
    if(h){
      veio([[0,169,108,3],[0,188,112,3.4],[0,210,122,3.6],[0,229,136,2.7],[0,244,144,.3]],
        [0xc2322b,0xf65730,0xff9d52,0xffd687])
    }
    fechar()
  }
  // Um único esporão de marfim em cada pata, com bainha e apoio plantar.
  for(const s of [-1,1])for(const frente of [true,false]){
    const k=(frente?8:10)+(s<0?4:0)
    const o={lado:s,eixo:[0,1,0],arcos:13,passos:11,chao:true}
    const braco=of(k,true)
    braco.veio(frente?
      [[65,60,1,8],[76,61,4,19],[90,56,6,22],[104,46,12,18],[109,38,15,15],[106,32,16,5]]:
      [[42,50,-75,10],[52,51,-79,21],[65,47,-86,22],[72,37,-89,18],[71,29,-87,6]],pele,o)
    braco.fechar()
    const {veio,fechar}=of(k+1,true)
    const patinha=frente?
      [[93,34,14,7],[101,32,14,15],[106,23,16,22],[112,17,24,20,26],[124,15,33,16,24],[135,15,38,14,15],[141,14,42,7]]:
      [[59,33,-87,6],[69,30,-90,16],[74,21,-91,21],[83,15,-93,18,25],[95,15,-97,16,22],[104,14,-100,13,15],[108,13,-102,7]]
    veio(patinha,(t,a,p)=>misturar(rampa(pele,t),escuro,.36*sat((12-p.y)/13)),o)
    const unha=frente?
      [[123,14,33,8],[134,15,38,15,17],[144,15,44,14],[159,13,55,9],[174,6,68,3],[181,1,74,0]]:
      [[93,14,-97,7],[103,15,-100,15,16],[114,15,-104,13],[131,11,-112,8],[144,5,-119,3],[149,1,-123,0]]
    veio(unha,osso,{...o,brilho:.24})
    fechar()
  }
  // Pontas redondas, semicobertas pelo segmento anterior nas curvas da cauda.
  const cauda=[
    [[0,61,-65,19],[0,61,-88,41],[0,60,-109,42],[0,60,-128,34],[0,60,-143,23],[0,60,-149,12]],
    [[0,60,-113,15],[0,60,-128,31],[0,62,-147,30],[0,67,-163,24],[0,72,-179,13]],
    [[0,68,-154,11],[0,71,-166,21],[0,74,-182,18],[0,78,-200,13],[0,85,-217,6],[0,94,-232,0]]
  ]
  for(let j=0;j<3;j++){
    const {veio,fechar}=of(3+j,true)
    veio(cauda[j],(t,a)=>{
      const y=-sin(a)
      let cor=misturar(pele[1],pele[2],.4*(y+1))
      cor=misturar(cor,risca,.85*sat(1.4-abs(t-.56-y*.19)*9)*sat(2*y))
      return misturar(cor,marfim,sat((-y-.12)*7))
    },{arcos:22,passos:16})
    fechar()
  }
  const mandibula=of(2,true)
  mandibula.veio([[0,40,34,34,18],[0,37,53,67,27],[0,31,69,78,25],
    [0,26,88,65,20],[0,25,103,49,15],[0,23,119,23,10],[0,23,127,.2,.2]],
    (t,a)=>misturar(marfim,0xe4aea0,.27*sat(-sin(a))+.13*sat(cos(4*PI*t))),
    {passos:18,arcos:28,brilho:.11})
  mandibula.fechar()
  const rosto=of(1)
  for(const s of [-1,1]){
    const lado={lado:s}
    rosto.veio([[0,35,133,2],[17,36,126,2.3],[37,38,115,2],
      [58,42,102,2.8],[72,48,91,2.3],[80,51,84,.4]],boca,{lado:s,eixo:[0,1,0]})
    rosto.veio([[51,50,105,1.1],[52,43,104,5],[53,37,104,3],[54,31,103,0]],osso,lado)
    rosto.veio([[20,48,125,1],[24,41,122,5],[25,32,121,4],[24,24,120,0]],osso,lado)
    rosto.veio([[8,67,122,.6],[11,62,125,2.55],[14,57,128,.3]], [escuro,0x242036,escuro],lado)
  }
  rosto.fechar()
}

// Curvatura contínua no corpo serpentino. Cada anel acompanha a mesma
// tangente no encaixe das duas peças, mas a animação continua independente.
function serpente(of,nivel,mega,waru){
  const dados=[
    [0,217,52,40],[0,160,0,48],[21,100,-31,53],[62,69,-79,50],
    [82,64,-139,46],[73,84,-197,37],[39,105,-230,28],[-5,101,-243,21],[-38,86,-244,14]
  ]
  const eixo=new CatmullRomCurve3(dados.map(p=>V(...p)),false,'catmullrom',.50)
  const {tangents,normals,binormals}=eixo.computeFrenetFrames(128,false)
  const ang0=V(1,0,0)
  const giro=Math.atan2(binormals[0].dot(ang0),normals[0].dot(ang0))
  const ref=(f,k)=>f[floor(k)].clone().lerp(f[min(128,floor(k)+1)],k-floor(k)).normalize()
  const frentes=tangents.map((t,i)=>normals[i].clone().applyAxisAngle(t,giro))
  const perfil=(j,t)=>{
    const x=sat(t),k=16*(j+x)
    const meio=eixo.getPoint((j+x)/8),dir=ref(tangents,k)
    const raio=dados[j][3]*(1-x)+x*dados[j+1][3]
    const r=raio*(1-.43*min(1,abs(t-x)/.15)**2)
    const A=ref(frentes,k),B=dir.clone().cross(A).normalize()
    meio.addScaledVector(dir,(t-x)*raio*1.68)
    return {meio,A,B,r}
  }
  for(let j=0;j<8;j++){
    const {pele,veio,fechar}=of((mega?2:4)+j,true)
    const ponto=(u,a,extra=0)=>{
      const {meio,A,B,r}=perfil(j,u)
      const v=sin(a)
      const sulco=sin((u+j)*PI*(mega?2:3))
      const raio=r*(1-(mega?.047:.019)*sat(1-abs(sulco)*3.5)*(mega?1:sat(3*v))) + extra
      return meio.addScaledVector(A,raio*cos(a)).addScaledVector(B,raio*v*.96)
    }
    const pintar=(u,a)=>{
      const cinta=(u+j)+(cos(a)*.025)
      const secoes=min(abs(cinta-.6),abs(cinta-2.6),abs(cinta-5.73))
      const onda=sin(PI*cinta*3)
      const linha=sat(1-abs(onda)*2.35)
      const v=sin(a)
      if(mega){
        const capa=waru?[0x422039,0x943050,0xd45264,0xff827d]:[0x4a1b33,0x963441,0xd7494a,0xf88563]
        const faixa=waru?[0x623526,0xad7335,0xffce74]:[0x192743,0x253152,0x404f68]
        let verso=rampa(capa,.18+.52*sat(v+.94)+.11*cos(a*10))
        verso=misturar(verso,rampa(faixa,.65+.22*sin(a*4)),sat((.147-secoes)*100))
        const contorno=sin(2*PI*(j+u))
        const vinco=sat(1-abs(contorno)*2.38)
        const peito=misturar(waru?0xa699a6:0xe7eaef,waru?0x635777:0x9da9c3,vinco*.55+.11)
        return misturar(verso,misturar(peito,0x3f3149,.24*vinco),sat(30*(v-.17)))
      }
      let cor=rampa([0x245780,0x368bb4,0x63b9e3,0x84d7ea],(v+1)*.87)
      const dorsal=sat(1-abs(cos(a))*11)*sat(-v*3)
      cor=misturar(cor,0x25557f,.61*dorsal)
      cor=misturar(cor,0xee2f48,sat((.145-secoes)*80))
      cor=misturar(cor,0xab2642,sat(1-abs(secoes-.143)*74))
      const barriga=misturar(misturar(0xfff6df,0xd6bdc3,.2+.64*linha),0xc2bbc7,.47*sat((.75-v)*4))
      return misturar(cor,barriga,sat(35*(v-.13)))
    }
    pele((t,a)=>{
      const u=t*1.25-.125
      const onda=mega?.067*sin(a*9)*sat((.47-abs(u-.5))*3):0
      return ponto(u+onda,a)
    },56+16*nivel,30+10*nivel,(t,a)=>pintar(t*1.25-.125,a),.22)
    if(mega){
      const cor=waru?[0x491728,0x8d2d46,0xce5e6a,0xf5a578]:[0x461d35,0x8d303d,0xd55b5a,0xfab17c]
      // As três fileiras de espículas seguem cada placa, até a base da nadadeira.
      if(j>0 && j<7)for(const lado of [-1,0,1]){
        const ang=1.5*PI+lado*.93
        const {r,A,B,meio}=perfil(j,.52)
        const trilha=perfil(j,.83).meio.clone().sub(perfil(j,.36).meio).normalize()
        const rad=A.clone().multiplyScalar(cos(ang)).addScaledVector(B,sin(ang))
        const teto=lado===0?1.30:.93
        const espora=[[.8,-.3,.22],[.96,-.15,.31],[1.13,.10,.25],[1.36,.39,.18],[1.54,.76,.10],[1.62,1.14,0]]
          .map(([v,z,w])=>[...meio.clone().addScaledVector(rad,(1+(v-1)*teto)*r)
            .addScaledVector(trilha,z*r*teto).toArray(),w*r*.71,w*r])
        veio(espora,cor,{passos:9,arcos:9,eixo:trilha.clone().cross(rad).normalize().toArray(),brilho:.33})
      }
      fechar()
      continue
    }
    // Quilha azul, como uma barbatana baixa. Não atravessa nenhum anel.
    const a=1.5*PI
    const quilha=[.018,.19,.44,.68,.89,.99].map((u,k)=>[
      ...ponto(u,a,[-1,0,1,1,0,-1][k]).toArray(),[.6,2,2.3,2.1,1.8,.6][k]
    ])
    veio(quilha,[0x2a638f,0x3a86ad,0x84d1e7,0x27597f],{eixo:perfil(j,0).A.toArray(),passos:8})
    if(j===4||j===7){
      for(const s of [-1,1]){
        const {meio,A,B,r}=perfil(j,.69)
        const origem=meio.addScaledVector(A,s*r*.77)
        const f=perfil(j,.93).meio.clone().sub(perfil(j,.57).meio).normalize()
        const pts=[[0,0,0,5,7],[.21,.12,0,7,13],[.46,.38,0,6,11],[.61,.62,.10,3,8],[.66,1,.22,.1,.1]]
          .map(([g,v,z,rx,ry])=>[...origem.clone().addScaledVector(A,g*s*r).addScaledVector(f,v*r).addScaledVector(B,z*r).toArray(),rx,ry])
        veio(pts,[0x2e7da6,0x5ab9dc,0x86d3eb,0xd0faf2],{eixo:B.toArray(),passos:9})
      }
    }
    fechar()
  }
}

// Leque branquial de três raios preso ao osso da bochecha. A membrana
// ocupa um volume fino com uma concavidade em cada vão, sem faces soltas.
function leque(of,nivel,s){
  const {pele,veio,fechar}=of(s<0?2:3,true)
  const base=[[59,197,71],[64,214,71],[65,234,71],[64,254,71],[57,266,67]]
  const fim=[[113,185,6],[98,214,9],[111,235,-6],[96,259,0],[109,302,-18]]
  const comp=(p,q,t)=>p.clone().lerp(q,t)
  const pos=(u,t,lado)=>{
    const f=sat(u)*4,j=min(3,floor(f)),g=f-j
    const a=comp(V(...base[j]),V(...base[j+1]),g)
    const b=comp(V(...fim[j]),V(...fim[j+1]),g)
    const p=comp(a,b,t)
    p.x+=sin(t*PI)*3+lado*(3.8-3.5*t)+1.5*cos(u*PI*4)
    p.y+=1.4*sin(PI*t)
    p.x*=s
    return p
  }
  const sol=[0xad622d,0xf5ad3b,0xffd958,0xfff19b]
  pele((t,a)=>pos(.5-.5*cos(a),t,-s*sin(a)),48+16*nivel,13+nivel*4,(t,a)=>{
    const y=.5-.5*cos(a)
    return misturar(rampa(sol,.21+t*.75),0xc17027,.32*sin(PI*2*y)**2)
  },.23,true)
  for(const u of [0,.5,1]){
    const pts=[0,.22,.58,.83,1,1.06].map((t,j)=>[...pos(u,t,.34).toArray(),[3.1,5,3.7,2.2,.95,0][j]])
    veio(pts,[0xd18a3e,0xffcb46,0xffeb92,0xffefb6],{eixo:[0,1,0],passos:8,brilho:.19})
  }
  fechar()
}

function nadadeiras(of,nivel,mega,waru){
  const escama=mega?(waru?0x8e243c:0x932339):0x277394
  const luz=mega?(waru?0xe15468:0xde5b62):0x69cef0
  const sombra=mega?0x422338:0x193459
  for(const s of [-1,1]){
    const k=mega?(s>0?11:12):(s>0?14:13)
    const {veio,fechar}=of(k,true)
    const p=s>0?
      [[33,152,7,7,8],[48,149,4,13,17],[69,133,-4,11,23],[93,106,-9,8,25],[110,82,-12,6,19],[118,60,-17,3,10],[119,50,-22,0,0]]:
      [[33,147,-19,6,7],[41,137,-24,13,17],[55,112,-38,11,21],[67,88,-43,8,26],[76,64,-50,6,22],[80,42,-59,4,12],[79,22,-70,0,0]]
    if(mega)for(let j=2;j<p.length;j++){
      p[j][0]+=2.2*(j-2)
      p[j][1]-=2.9*(j-2)
      p[j][4]*=1.16
    }
    veio(p,(t,a)=>{
      const cor=misturar(escama,luz,.31+.4*sin(PI*t)+.16*cos(4*a)+.10*sin(12*a+.3*t))
      return misturar(cor,sombra,.58*sat(1-t*3)+.22*sin(3*a)**4)
    },{lado:s,eixo:[1,.45,0],passos:15,arcos:18,brilho:.26})
    fechar()
  }
  const cauda=of(mega?10:12,true)
  const p=[[28,89,-244,10,7],[42,84,-244,17,12],[61,73,-243,13,10],[80,58,-242,17,8],[109,48,-239,26,6],[140,29,-238,19,4],[166,12,-238,7,1.5],[179,0,-236,0,0]]
  const op={lado:-1,eixo:[.45,-1,0],arcos:24,passos:20,brilho:.21}
  const cor=mega?(waru?[0x80563d,0xd0a859,0xfaf3a0]:[0x253836,0x4e6232,0xadb453]):[0x5a1b3e,0xe53652,0xff685e]
  cauda.veio(p,(t,a)=>{
    const base=rampa(cor,.24+.6*t+.16*cos(4*a))
    if(mega)return misturar(base,cor[0],sat(abs(cos(a))-.66)*1.9)
    const azul=misturar(0x276889,0x85dceb,.77-.36*cos(4*a))
    return misturar(azul,base,sat((t-.34-.16*sin(a)**2)*20))
  },op)
  for(const lado of [-1,1]){
    const nervo=p.slice(2,7).map(([x,y,z,rx,rz],k)=>[x,y,z+lado*rz*.95,[2.2,2,1.5,.91,.05][k]])
    cauda.veio(nervo,[escama,cor[0],cor[1]],{...op,arcos:6,passos:9})
  }
  if(mega){
    for(const s of [-1,1])for(let j=0;j<3;j++){
      const x=103+23*j,y=50-14*j,z=-236,largura=21-j*3
      const cabelo=[[x-8,y,z,8,3],[x,y+s*largura*.53,z+.6,9,3],[x+10,y+s*largura,z,6,2],
        [x+26,y+s*largura*1.17-4,z+1,3,1],[x+36,y+s*largura*1.09-8,z+2,0,0]]
      cauda.veio(cabelo,cor,{...op,arcos:9,passos:8})
    }
  }
  cauda.fechar()
}

// Dentes superiores e inferiores seguem mandíbulas diferentes. A viseira
// de WaruSeadramon fica fechada. Apenas os rebites recebem o acabamento ouro.
function rostoMarinho(of,mega,waru){
  const cabeca=of(0),baixo=of(1)
  const prata=[0x625570,0xe1dcee,0xfdfafc,0xcdd2ed]
  const ouro=[0x7a492e,0xd98a2e,0xffce58,0xfff4af,0xfeb542]
  const escuro=[0x292431,0x644f63,0x99828f,0x625574,0x353046]
  const chapa=waru?escuro:ouro
  for(const s of [-1,1]){
    const lado={lado:s}
    if(!mega){
      // Narinas suavemente chanfradas na face frontal do focinho.
      cabeca.veio([[22,230,221,1],[25,226,224,5.8,4.1],[29,221,226,4.8,3],[31,218,226,0]],
        [0xb98439,0xffe16e,0xe19d29],lado)
      cabeca.veio([[23,229,224,.1],[26,225,227.5,3,1.5],[29,221,229,2],[31,218,227,0]],
        [0x794333,0x391b2c,0x5b3127,0x9b562d],lado)
      cabeca.veio([[61,203,106,1],[52,197,138,2],[58,193,181,3],[47,191,214,3],[36,189,232,2],[10,187,246,2],[0,185,250,1]],boca,lado)
      for(const [x,y,z,r,h]of [[52,202,170,5,16],[56,199,186,6,19],[51,197,201,6,16],
        [46,195,215,5,20],[34,195,227,5,17],[19,195,239,4,14]]){
        cabeca.veio([[x-1,y+3,z,1],[x,y-3,z,r],[x,y-h*.62,z, r*.8],[x-2,y-h,z-2,.05]],osso,lado)
      }
      // O arco supraorbital acompanha a lateral da carapaça dourada.
      cabeca.veio([[55,248,54,2],[61,257,73,4],[59,264,92,5],[55,263,108,5],[47,252,124,3],[43,243,131,0]],
        [0xb27427,0xfec53b,0xffe775,0xffd956,0xcb8f36],lado)
    }else{
      // Remates ao redor da máscara, rebites e friso no chifre em zigue-zague.
      cabeca.veio([[42,219,64,2],[63,212,42,10],[72,207,24,12],[97,198,-5,5],[114,190,-22,0]],
        chapa,{lado:s,eixo:[0,1,0],brilho:.6,passos:12})
      cabeca.veio([[50,240,61,1],[61,232,72,5],[58,226,89,4],[56,217,103,2.8],[52,213,112,0]],
        chapa,{lado:s,eixo:[0,0,1],brilho:.5})
      for(const [x,y,z,r]of [[60,210,80,8],[56,207,105,4],[66,225,66,4]]){
        const o={lado:s,eixo:[0,1,0],brilho:.65}
        cabeca.veio([[x-7,y,z,r*.4],[x-2,y,z,r],[x+4,y,z,r],[x+6,y,z,r*.8]],escuro,o)
        cabeca.veio([[x+5,y,z,r*.8],[x+7,y,z,r*.69],[x+9,y,z,r*.38],[x+10,y,z,0]],waru?ouro:prata,o)
      }
      const luz=waru?ouro:prata
      cabeca.veio([[5,280,129,.4],[12,301,151,3.9],[12,301,180,3.2],[10,316,214,3.2],[6,328,257,2],[0,343,344,.2]],
        luz,{lado:s,brilho:.53,passos:16})
      // Fecho da guarnição voltado para os lados da lâmina nasal.
      cabeca.veio([[28,244,184,.1],[37,226,192,3],[44,208,197,3.7],[49,195,205,3.2],[44,188,215,.1]],
        chapa,{lado:s,brilho:.52})
      cabeca.veio([[28,239,203,.3],[26,238,218,2.3],[22,227,246,2.2],[10,204,278,1.2],[0,188,301,0]],
        chapa,{lado:s,brilho:.51})
      for(const [x,y,z,r,h]of [[46,200,122,5,21],[43,198,136,4,19],[39,197,151,5,21],[40,194,170,4,17],[41,193,187,5,18]]){
        cabeca.veio([[x-2,y+9,z,0],[x,y+2,z,r],[x+2,y-7,z,r*.75],[x-1,y-h,z-3,0]],
          waru?prata:osso,lado)
      }
      for(const [x,y,z]of [[34,175,177],[31,174,193]]){
        baixo.veio([[x-3,y-4,z,2],[x,y+1,z,5],[x,y+8,z,4],[x-2,y+18,z+1,.05]],
          waru?prata:osso,lado)
      }
    }
  }
  cabeca.fechar()
  baixo.fechar()
}
// O gigante (134) começa em mergulho. Seu esqueleto é o do registro 10,
// com unidades locais em dobro. Convertemos o desenho na pose neutra de
// Seadramon para esses eixos locais, sem alterar os seis clipes do gigante.
function referenciaGigante(m){
  // Rotações do disco em 1/4096 de volta e translações da pose de desenho.
  const juntas=[
    [0,0,0,0,0,0],[0,0,-1024,0,-150,0],[0,469,0,10,0,0],
    [0,1582,0,77,0,0],[0,-894,0,20,0,0],[-683,-474,1058,-15,67,21],
    [683,-475,-1058,-16,-67,20],[-130,-1707,130,10,0,0],[-20,322,195,71,0,0],
    [69,290,-185,70,0,0],[96,319,-263,64,0,0],[69,178,-368,62,0,0],
    [-55,-121,-441,52,0,0],[-28,-99,-249,46,0,0],[-5,-37,-81,37,0,0],
    [573,144,231,12,45,-1],[-529,177,-354,12,-46,-1]
  ]
  const rad=PI/2048,matrizes=[],pose=[]
  for(const [i,[k,pai]] of m.ossos.entries()){
    const [a,b,c,x,y,z]=juntas[i]
    const local=new Matrix4().makeRotationFromEuler(new Euler(a*rad,b*rad,c*rad)).setPosition(x,y,z)
    const base=pai<0?new Matrix4().makeRotationX(PI):matrizes[pai].clone()
    matrizes[i]=base.multiply(local)
    if(k>=0)pose[k]=matrizes[i].clone().scale(V(.5,.5,.5))
  }
  return pose
}
export function agua(id,m,nivel,objetos){
  const pose=id===134?referenciaGigante(m):repouso(m)
  const of=(k,substituir=false)=>oficina(objetos[k],pose[k],nivel,substituir)
  if([4,83,128].includes(id))betamon(id,of,nivel)
  else if([10,134,61,112].includes(id)){
    const mega=id===61||id===112,waru=id===112
    serpente(of,nivel,mega,waru)
    if(!mega){
      for(const s of [1,-1])leque(of,nivel,s)
    }
    nadadeiras(of,nivel,mega,waru)
    rostoMarinho(of,mega,waru)
  }
}

