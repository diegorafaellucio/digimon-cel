// NISE.MMD • as 22 superfícies usam os pivôs do esqueleto original.
// Os detalhes acompanham as juntas. Os olhos usam o evento de troca da TIM.
const {sin,cos,PI,sqrt,pow,abs,max,min}=Math, tau=2*PI
const add=(a,b)=>a.map((x,i)=>x+b[i]), sub=(a,b)=>a.map((x,i)=>x-b[i])
const mul=(a,b)=>a.map(x=>x*b)
const unit=v=>mul(v,1/(Math.hypot(...v)||1))
const dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
const cross=([x,y,z],[i,j,k])=>[y*k-z*j,z*i-x*k,x*j-y*i]
const rgb=(c,g)=>[(c>>16)/255,((c>>8)&255)/255,(c&255)/255,g]
const plum=0x763db4, purple=0x9251d1, fur=0xffe3ab, cream=0xffefd0, dark=0x251333
export function esculpir(nivel,nise=true){
  const plum=nise?0x754a9e:0x73639a
  const fur=0xf9e6ba,cream=0xfff1cb
  const objects=Array.from({length:22},()=>({p:[],c:[],i:[],blink:[],jaw:[]}))
  const density=[.48,.72,1][nivel]
  let o, blinking=false
  // A superfície paramétrica mantém a normal analítica em cada costura.
  function surface(a,b,evalPos,cor,gloss=.12,reverse=false,weight=null){
    const nu=max(4,Math.round(a*density)),nv=max(2,Math.round(b*density)),base=o.p.length/8
    const step=.0002
    for(let k=0;k<=nv;k++) for(let j=0;j<=nu;j++){
      const u=j/nu,v=k/nv, p=evalPos(u,v)
      const s=max(.0004,min(.9996,v))
      const du=sub(evalPos(u+step,s),evalPos(u-step,s))
      const dv=sub(evalPos(u,s+step),evalPos(u,s-step))
      const n=unit(reverse?cross(dv,du):cross(du,dv))
      o.p.push(...p,...n,0,0)
      o.c.push(...rgb(typeof cor==='function'?cor(u,v,p):cor,gloss))
      if(blinking)o.blink.push(o.p.length/8-1)
      if(weight)o.jaw[o.p.length/8-1]=weight(u,v)
      if(j && k){
        const d=base+k*(nu+1)+j,c=d-1,b=d-1-nu,a=b-1
        if(reverse)o.i.push(a,c,b,c,d,b)
        else o.i.push(a,b,c,c,b,d)
      }
    }
  }
  function orb(c,r,col,gloss=.1,n=20,axis=null) {
    const [f,y,z]=axis||[[1,0,0],[0,1,0],[0,0,1]]
    surface(n,max(7,n/2),(u,v)=>{
      let a=tau*u,b=PI*(v-.5)
      return add(c,add(mul(f,r[0]*sin(b)),add(mul(y,r[1]*cos(a)*cos(b)),mul(z,r[2]*sin(a)*cos(b)))))
    },col,gloss,dot(cross(f,y),z)<0)
  }
  function tube(path,radius,col,gloss=.1,steps=16,n=10,up=[0,0,1]){
    surface(n,steps,(u,v)=>{
      const f=unit(sub(path(v+.0001),path(v-.0001))), y=unit(cross(up,f)),z=cross(f,y)
      const r=radius(v)
      return add(path(v),add(mul(y,r*cos(tau*u)),mul(z,r*sin(tau*u))))
    },col,gloss)
  }
  function spike(p,q,w,col,curve=0,gloss=.14,n=20){
    const f=sub(q,p)
    tube(t=>add(add(p,mul(f,t)),[0,0,curve*sin(t*PI)]),t=>w*pow(max(0,1-t),.7)*(1+.12*sin(t*PI)),col,gloss,10,n,abs(unit(f)[2])>.8?[0,1,0]:[0,0,1])
  }
  // Eixo longitudinal, semi-largura, dorso e ventre. A base da cauda,
  // espáduas e arco das sobrancelhas têm seções próprias.
  const rows=[
   [-239,0,72,72],[-218,28,106,82],[-193,55,151,76],[-169,76,177,60],
   [-134,96,211,46],[-84,114,238,38],[-24,120,248,36],[21,117,249,44],
   [57,112,255,60],[87,110,271,75],[116,106,275,93],[143,97,271,117],
   [170,86,255,132],[190,74,231,124],[210,63,209,124],[225,44,186,129],[233,0,154,154]
  ]
  const spline=(r,t)=>{
    const at=i=>r[min(r.length-1,max(0,i))]
    const h=min(1,max(t,0))*(r.length-1),k=Math.floor(h),f=h-k
    return at(k).map((b,i)=>{
      const a=at(k-1)[i],c=at(k+1)[i],d=at(k+2)[i]
      return b+f*.5*(c-a+f*(2*a-5*b+4*c-d+f*(3*(b-c)+d-a)))
    })
  }
  const section=t=>spline(rows,t)
  function coord(x){
    let l=0,r=1
    for(let k=0;k<14;k++){const m=(l+r)/2;if(section(m)[0]<x)l=m;else r=m}
    return section((l+r)/2)
  }
  const head=(x,z)=>{
    const [,w,hi,lo]=coord(x)
    return w*sqrt(max(.001,1-((2*z-hi-lo)/(hi-lo))**2))
  }
  const lift=(x,c,r)=>Math.exp(-(((x-c)/r)**2))
  const split=x=>max(.0001,1.62+.19*lift(x,-95,52)-.18*lift(x,-175,31)-.21*lift(x,12,44)+.065*lift(x,61,33)-.51/(1+Math.exp((116-x)*.3))-.11*lift(x,153,37)-1.17/(1+Math.exp((194-x)*.14)))
  function skin(u,v,back){
     const [x,w,hi,lo]=section(v)
     const b=split(x)
     const a=PI/2-b+(back?2*u*b:2*b+2*u*(PI-b))
     const y=w*cos(a)
     const cheek=lift(x,205,32)*lift(abs(y),31,20)*pow(max(0,-sin(a)),1.4)
     return [x+4*cheek,y,(hi+lo+(hi-lo)*sin(a))*.5-cheek*9]
  }
  // Uma só superfície ventral passa do peito ao queixo, volta para
  // dentro da garganta e sai pelo lábio superior. As extremidades das
  // seções se unem nas comissuras. Não há placas independentes na boca.
  // Centro longitudinal e altura, comissura X Z, semi-largura, peso do maxilar.
  const boca=[
    [57,60,57,87,75,0],[77,65,75,89,74,.05],[96,70,87,92,73,.15],
    [119,71,95,93,71,.44],[141,69,100,94,69,.68],[155,66,104,95,68,.81],
    [164,69,109,96,66,.95],[169,74,112,98,65,1],[170,79,114,100,64,1],
    [168,84,116,102,63,1],[162,87,118,104,63,1],[154,89,120,105,62,.96],
    [144,92,121,106,61,.87],[131,95,122,107,60,.70],[121,103,123,108,60,.45],
    [120,112,124,110,60,.18],[133,124,126,112,61,.07],[152,130,128,114,61,0],
    [166,129,130,116,62,0],[176,126,132,118,63,0],[180,123,134,120,64,0],
    [185,121,138,122,65,0],[191,121,145,123,65,0],[198,122,154,125,65,0],
    [205,123,165,127,63,0],[212,124,177,129,59,0],[218,125,193,132,55,0],
    [222,127,208,140,49,0],[225,128,225,156,39,0]
  ]
  const smooth=x=>{const a=max(0,min(1,x));return a*a*(3-2*a)}
  const quadrante=(u,t)=>[2*u-1,64*t-32]
  function inferior(u,t){
    const [du,b]=quadrante(u,t),ridge=abs(du)
    const v=skin(u,t,false)
    if(b<=0 || b>=28 || ridge>=.92)return v
    const [x,z,c,d,w]=spline(boca,b/28),f=ridge/.5
    const lateral=min(f,1)
    const offset=(x-c)*(lateral*lateral*(2-lateral))
    const curva=(d-z)*(lateral*lateral*(2-lateral))
    const queixo=lift(b,5,3)*6*lateral*(1-lateral)
    const join=smooth(b/2)*smooth((28-b)/2)*(1-smooth((ridge-.5)/.42))
    const cheek=lift(b,22,3)*lift(lateral,.48,.31)
    const dest=[x-offset+3*cheek,Math.sign(du)*(w*lateral+86*max(0,ridge-.5)),z+curva-3*cheek-queixo+64*max(0,ridge-.5)]
    return v.map((q,i)=>q+(dest[i]-q)*join)
  }
  function interior(u,t){
    const [a,b]=quadrante(u,t)
    const lip=abs(a)*2
    if(b<9.8 || b>20.2 || lip>.985)return fur
    if(b<10.35 || b>19.7 || lip>.935)return 0x5a242b
    if(b<11.4 || b>18.6)return 0xa92e35
    if(b<14.2 && lip<.73)return b<13?0xe84a54:0xc2353c
    return b<15?0x621b2b:0x441227
  }
  const jawMix=(u,t)=>{
    const [a,b]=quadrante(u,t)
    if(b<=0 || b>=28 || abs(a)>=.8)return 0
    return spline(boca,b/28)[5]*(1-smooth((abs(a)-.21)/.59))
  }
  o=objects[1]
  surface(48,116,(u,v)=>skin(u,v,true),plum,.035)
  const begin=o.p.length/8
  surface(100,192,inferior,interior,.045,false,jawMix)
  // Projeta os bigodes e a base dos olhos sobre a bochecha acabada.
  const depth=new Float32Array(256*256)
  for(let i=0;i<o.i.length;i+=3){
    const a=o.i[i]*8,b=o.i[i+1]*8,c=o.i[i+2]*8
    const u=o.p, x=u[a],z=u[a+2]
    if(x<66 || z<96 || u[a+1]<0)continue
    const h=u[b]-x,j=u[b+2]-z,k=u[c]-x,l=u[c+2]-z
    const div=h*l-j*k
    if(abs(div)<.0001)continue
    for(let elev=Math.floor(min(z,u[b+2],u[c+2]));elev<=min(255,max(z,u[b+2],u[c+2]));elev++)
      for(let px=Math.floor(min(x,u[b],u[c]));px<=max(x,u[b],u[c]);px++){
        const u1=((px-x)*l-(elev-z)*k)/div,u2=((elev-z)*h-(px-x)*j)/div
        if(u1<-.0001 || u2<-.0001 || u1+u2>1.0001)continue
        const p=elev*256+px
        depth[p]=max(depth[p],(1-u1-u2)*u[a+1]+u1*u[b+1]+u2*u[c+1])
      }
  }
  const bochecha=(x,z)=>{
    const xx=Math.floor(x),zz=Math.floor(z),u=x-xx,v=z-zz
    const line=j=>depth[j*256+xx]*(1-u)+depth[j*256+xx+1]*u
    return max(line(zz)*(1-v)+line(zz+1)*v,head(x,z)-2)
  }
  // Preserve a continuidade da luz ao longo das duas laterais do focinho.
  for(let k=begin*8;k<o.p.length;k+=8){
    const [x,y,z]=o.p.slice(k,k+3)
    o.p[k+6]=x
    o.p[k+7]=600+z
    const amount=smooth((abs(y)-51)/16)*smooth((x-65)/45)*smooth((221-z)/59)
    if(amount===0)continue
    const approx=unit([.63*(x-111)/86,y/90,(z-168)/123])
    const n=unit(approx.map((a,i)=>a*amount+o.p[k+3+i]*(1-amount)))
    o.p.splice(k+3,3,...n)
  }
  // Pelagem. As coordenadas seguem a curvatura do dorso em repouso.
  // A faixa escura na base das mechas se move com os mesmos ossos.
  let seed=123
  const rnd=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296)
  const deep=nise?0x4e2d72:0x473663
  const blend=(a,b,t)=>{
    const ch=k=>Math.round(((a>>k)&255)*(1-t)+((b>>k)&255)*t)
    return (ch(16)<<16)|(ch(8)<<8)|ch(0)
  }
  const edgeColor=t=>blend(plum,deep,.47*smooth((t-.65)/.37))
  for(let k=0;k<begin;k++){
    const [x,y,z]=o.p.slice(k*8,k*8+3)
    const [,w,hi,lo]=coord(x)
    const ang=Math.atan2(abs(y)/max(.02,w),(2*z-hi-lo)/max(.02,hi-lo))
    const r=ang/split(x)
    const c=edgeColor(r)
    o.c.splice(4*k,4,...rgb(c,.025))
    o.p[k*8+6]=x
    o.p[k*8+7]=300+100*r
  }
  // Mechas rasas da orla. Cada uma nasce debaixo do manto e se afila
  // sobre a barriga. A inclinação das pontas muda na altura dos ombros.
  const lut=Array.from({length:477},(_,i)=>coord(i-241))
  const forma=x=>{
    const i=Math.floor(x+241),f=x+241-i
    return lut[i].map((q,k)=>q*(1-f)+lut[i+1][k]*f)
  }
  function mecha(s,x0,d,l,h,w,altura,curva=0){
    if(x0+l < -164)return
    const [,larg,top,low]=forma(x0),r=(top-low+larg*2)*.25
    const a0=split(x0)-d/r
    const z0=(top+low+(top-low)*cos(a0))*.5
    const sinal=Math.sign(l)
    const point=(u,v)=>{
      const t=2*u-1
      const ancho=w*(1-v**1.38)*(1+.09*sin(v*PI))
      const a=t*ancho
      const xx=x0+l*v+a*h/(Math.hypot(l,h)||1)*sinal
      const [,larg,top,low]=forma(xx)
      const zz=z0+v*h+curva*sin(v*PI)-a
      const q=Math.acos(min(.999,max(-.999,(2*zz-top-low)/(top-low))))
      const raise=-1.65*(1-v)**3+altura*(.1+.9*(1-t*t))*sin(PI*v)+v**2*.93
      return [xx,(larg+raise)*sin(q)*s,(top+low)*.5+((top-low)*.5+raise)*cos(q)]
    }
    const base=edgeColor(1-d/(r*max(.01,split(x0))))
    const shade=(u,v)=>blend(base,deep,min(.93,.72*u**3+.3*v**3))
    // O sentido do eixo X se inverte nas têmporas.
    surface(4,6,point,shade,.018,l*s>0)
  }
  for(const s of [-1,1]){
    for(let x=-189;x<107;){
      const l=13+rnd()*15
      const drop=x<-153?-12:x<-85?-7:x<-20?-12:x<41?-5:-9
      mecha(s,x,6+rnd()*4,-l,drop-rnd()*8,4.6+rnd()*4,1.4+rnd()*1.8,1.2+rnd()*3)
      x+=6+rnd()*7
    }
    for(let x=-196;x<105;x+=9+rnd()*13){
      mecha(s,x,14+rnd()*14,-10-rnd()*16,-3-rnd()*7,3+rnd()*3,1.0+rnd(),2)
    }
    for(const [x,d,l,h,w] of [[-60,12,-22,-19,8],[-82,14,-29,-21,10],[-86,11,-20,-26,8],[-90,11,-16,-25,7],[-131,9,-29,-6,7],[55,8,-21,-14,7],[91,10,-25,-14,8],[106,6,-24,-9,7]]){
      mecha(s,x,d,l,h,w,3.2,3)
    }
    // Pontas ao redor dos olhos
    for(const [x,d,l,h,w] of [[97,7,31,5,8],[96,16,26,5,8],[98,23,33,8,7],[98,32,28,4,6],[96,36,34,8,7],[93,48,36,11,8],[88,53,30,10,5]]){
      mecha(s,x,d,l,h,w,2.4,1.6)
    }
    // De frente, a linha da pelagem se fecha sobre a base da broca.
    // Use a tangente do próprio contorno para passar pela testa inclinada.
    function franja(x,l,out,w,d=9){
      const shape=(u,v)=>{
        const a=2*u-1
        const xx=x+l*v+a*w*(1-v**1.3)
        const [,r,hi,lo]=forma(xx)
        const phi=split(xx)+((out+d)*v-d+2*sin(PI*v))/r
        const k=-1.65*(1-v)**3+1.6*(1-a*a)*sin(v*PI)+.85*v
        return [xx,(r+k)*sin(phi)*s,(hi+lo)*.5+((hi-lo)*.5+k)*cos(phi)]
      }
      surface(5,6,shape,(u,v)=>blend(plum,deep,min(1,.35+.34*v+.35*u**4)),.02,s<0)
    }
    for(let x=-207;x<111;x+=6+rnd()*6)franja(x,-6-rnd()*9,2+rnd()*11,5+rnd()*5)
    for(let x=131;x<187;x+=4+rnd()*4)franja(x,4+rnd()*6,2+rnd()*8,5+rnd()*3)
    for(let x=187;x<201;x+=2.4+rnd()*1.9)franja(x,1+rnd()*2,4+rnd()*7,3+rnd()*1.4,7)
  }
  // Feixes com seção elíptica fechada para o topete e as costeletas.
  function tufo(root,tip,width,thick,out,curva,col,sombra,jaw=0){
    const f=sub(tip,root)
    const side=unit(cross(out,f)),n=unit(cross(f,side))
    surface(10,9,(u,v)=>{
      const t=tau*u, curve=mul(curva,sin(PI*v))
      const raio=(1-v)**.87*(.51+.98*sin(PI*v)**.83)
      return add(add(add(root,mul(f,v)),curve),add(mul(side,width*raio*cos(t)),mul(n,thick*raio*sin(t))))
    },(u,v)=>blend(col,sombra,min(.91,.64*(1-max(0,sin(tau*u)))**2+.22*v)),.024,false,()=>jaw)
  }
  for(const s of [-1,1]){
    for(let k=0;k<3;k++){
      const y=6+13*k
      tufo([103,s*y,264-k*3],[40+k*6,s*(y+3),266-4*k],14-k,9,[0,0,1],[0,s*2,-5],plum,deep)
    }
    for(const [b,r,l,h,w] of [[6,.285,12,6,5],[6,.345,18,8,8],[5.5,.395,14,9,7],[6.5,.465,24,14,11],[6,.515,20,17,9],[8,.53,23,11,10],[9,.59,25,16,10],[11,.595,20,11,8],[11.5,.62,25,10,9],[12,.665,14,9,5],[14,.665,16,7,6],[14,.685,10,8,4]]){
      const u=.5+s*r*.5,t=(32+b)/64
      const [x,y,z]=inferior(u,t)
      const dir=unit([.14,.38*s+r*s,-1.15+r])
      const p=sub([x,y,z],mul(dir,4.8))
      const ponta=add([x-l,y,z-h],mul(dir,5.7))
      tufo(p,ponta,w,w*.7,dir,[-1,s*5.18,1.33],fur,0x92643e,jawMix(u,t))
    }
  }
  o.lengthSkin=o.p.length/8
  for(const s of [-1,1]){
    // Eye construction follows the curved cheek, including a dark inset,
    // a lacquered ruby iris and two separate pinpoints of light.
    const pos=(x,z,h)=>[x+max(0,h-4)*.24,(bochecha(x,z)+h*.89)*s,z]
    const px=155,pz=204
    const dir=unit([.74,s,.13]), up=unit([-.26,0,.97]),side=unit(cross(up,dir))
    const axes=[dir,side,cross(dir,side)]
    const eye=(x,z,h,a,b,c,ink,g=.14)=>orb(pos(x,z,h),[a,b,c],ink,g,24,axes)
    blinking=true
    eye(px,pz,0,7.5,22,22,0x271735)
    eye(px+1,pz,2,7.8,19.2,19.5,0xfff3d7)
    eye(px+4,pz,5,8.0,15.4,18.6,nise?0x5e1736:0x283b4c,.43)
    eye(px+5,pz-2,7.1,6.9,13.8,15.3,nise?0xf04846:0x766b9c,.42)
    eye(px+6,pz+2,10.5,5.1,9.2,11.1,0x200f2c,.45)
    eye(px+2,pz+9,14,3.4,5.3,5.1,0xfffff9,.42)
    eye(px+11,pz-3,14,2.3,2.3,2.3,0xffe1cb)
    blinking=false
    tube(t=>pos(px-29+t*47,pz+17+sin(PI*t)*5-t*10,2.7),t=>max(.2,3.8*sin(PI*t)**.5),dark,.08,24,10,[0,1,0])
    // The cheek stripe curls back on itself, just above the fur surface.
    if(!nise) {
      for(let k=0;k<3;k++){
        const line=t=>pos(166+33*t,150+k*10+t*2+3*Math.asin(sin(t*PI*4)),2)
        tube(line,t=>1.6-.65*t,dark,.12,18,8,[0,1,0])
      }
      continue
    }
    const curl=t=>{
      const a=PI*(.83+3.02*t),r=1.2+17*t
      return pos(163+r*cos(a),166+r*sin(a),2.4)
    }
    tube(curl,t=>1.47+1.14*t,0x2d193c,.18,46,10,[0,1,0])
    const end=curl(1)
    tube(t=>pos(end[0]+23*t,end[2]+22*t+2*sin(t*PI),2.4),t=>2.6*(1-.99*t*t),0x2d193c,.15,24,8,[0,1,0])
  }

  // As raízes ficam sob a superfície. Os dentes acompanham a arcada.
  for(let j=-3;j<=3;j++){
    const t=j/3,y=t*37,x=173-30*t*t
    spike([x+3,y,135],[x-5,y,111+2*t*t],6.3,0xfff8d7,0,.14,16)
  }
  o=objects[3]
  for(let j=-3;j<=3;j++){
    const t=j/3,y=t*37,x=154-25*t*t
    spike([x,y,83+5*t*t],[x-2,y,99+6*t*t],6,0xfff5d3,0,.18,16)
  }
  // Hélice usinada, com o canal formando parte da seção circular.
  function metal(p,q,r,revs,n){
    const d=sub(q,p), len=Math.hypot(...d), F=unit(d)
    const Y=unit(cross([0,0,1],F)),Z=cross(F,Y)
    const dark=nise?0x331237:0x171724,caseC=nise?0x873f86:0x565563
    const phase=(u,t)=>.5+.5*cos(tau*(u+revs*t))
    surface(n,n*2,(u,t)=>{
      const h=phase(u,t)
      const R=r*(1-t)**.91*(1-.125*h**7-.054*h)
      return add(add(p,mul(d,t)),add(mul(Y,cos(tau*u)*R),mul(Z,sin(tau*u)*R)))
    },(u,t)=>phase(u,t)>.83?dark:caseC,.79)
    orb(p,[r*.2,r,r],dark,.2,24,[F,Y,Z])
  }
  o=objects[2]
  metal([207,0,193],[406,0,247],37,3.18,72)
  // Antebraços e pernas são superfícies contínuas de raio variável.
  // Vermelho e cinza de oclusão são incorporados só nas bases das garras.
  function limb(points,up,steps=32) {
    surface(30,steps,(u,t)=>{
      const [x,y,z,b,c]=spline(points,t)
      const f=unit(sub(spline(points,t+.0002).slice(0,3),spline(points,t-.0002).slice(0,3)))
      const side=unit(cross(up,f)),n=cross(f,side)
      return add([x,y,z],add(mul(side,b*cos(tau*u)),mul(n,c*sin(tau*u))))
    },fur,.025)
  }
  for(const s of [-1,1]){
    let i=s===1?4:9
    const P=(x,y,z)=>[x,s*y,z]
    o=objects[i]
    limb([[18,s*74,136,1,1],[15,s*88,137,36,35],[8,s*111,120,41,38],[6,s*136,92,39,38],[6,s*142,82,26,31],[12,s*143,72,1,1]],[1,0,0])
    o=objects[i+1]
    limb([[-24,s*135,94,2,2],[-8,s*137,86,30,33],[18,s*139,75,36,35],[55,s*145,48,39,41],[81,s*151,36,36,49],[97,s*154,29,29,51],[113,s*158,27,19,41],[123,s*160,27,1,1]],[0,1,0])
    for(const [k,offset] of [[2,0],[3,-1],[4,1]]){
      const root=P(118-21*abs(offset),158+offset*37,30)
      const tip=P(185-32*abs(offset),167+offset*64,4)
      const start=add(root,[-28,0,11])
      limb([[...start,9,8],[...add(root,[-18,0,5]),24,24],[...root,22,21],[...add(root,[11,0,-3]),16,15],[...add(root,[13,0,-4]),0,0]],[0,1,0],14)
      o=objects[i+k];metal(add(root,[4,0,-2]),tip,18,1.86,20);o=objects[i+1]
    }
    i=s>0?16:19
    o=objects[i]
    limb([[-161,s*59,126,4,2],[-143,s*78,114,43,37],[-118,s*92,92,45,38],[-99,s*103,73,36,33],[-87,s*105,64,22,22],[-83,s*104,63,1,1]],[0,1,0])
    o=objects[i+1]
    limb([[-90,s*103,83,4,4],[-101,s*108,68,29,30],[-118,s*111,48,23,24],[-140,s*114,29,20,22],[-143,s*112,22,2,3]],[0,1,0])
    o=objects[i+2]
    orb(P(-116,114,20),[53,39,20],fur,.045,28)
    for(let k=-1;k<=1;k++){
      orb(P(-85,114+22*k,18),[22,15,16],fur,.035,17)
      metal(P(-76-7*abs(k),114+22*k,18),P(-37-10*abs(k),121+36*k,3),13,1.22,16)
    }
  }
  const ids=[null,null,null,[45,0,168],[210,0,193],[101,0,104],null,[13,98,130],[7,140,87],[118,158,30],[97,121,30],[97,195,30],null,[13,-98,130],[7,-140,87],[118,-158,30],[97,-121,30],[97,-195,30],[-100,0,126],[-163,0,117],null,[-147,78,114],[-100,105,68],[-128,114,34],null,[-147,-78,114],[-100,-105,68],[-128,-114,34]]
  const result=objects.map(o=>({
    dados:new Float32Array(o.p),indices:new Uint16Array(o.i),cores:new Float32Array(o.c),blink:o.blink,skin:o.lengthSkin,jaw:o.jaw
  }))
  result.pivos=ids
  return result
}

