// MGEN99, TEND01/02, TWNA. O plano usa ciclos de 20 Hz, com a câmera
// de 225 calculada sobre o chão do MAP. As marcas de som são de DG.SCN
// e dos comandos 3xxx dos próprios MMD. As etapas só leem o estado.
const SALA_FD:Pe=(150.,-1443.);
const SALA_FC:Pe=(-250.,-1443.);
const SALA_K:Pe=(-5.,-200.);
const SALA_A:[Pe;7]=[(-5.,200.),(780.,530.),(1984.,1681.),(1022.,881.),(915.,774.),(738.,597.),(592.,574.)];
const SALA_B:[Pe;3]=[(-1500.,893.),(-808.,124.),(-358.,124.)];

fn piso_muge((x,z):Pe)->Pe{
 let k=927./(0.50619609*3240.+0.86241841*(z+6912.));
 (384.+k*(x-46.),256.+k*(0.86241841*3240.-0.50619609*(z+6912.)))
}
fn mapa_muge((x,y):Pe)->Pe{
 let (x,y)=((x-384.)/927.,(y-256.)/927.);
 let k=3240./(0.50619609+0.86241841*y);
 (46.+k*x,-6912.+k*(0.86241841-0.50619609*y))
}
fn dist_muge(a:Pe,b:Pe)->f32{(b.0-a.0).hypot(b.1-a.1)}
fn anda_muge(id:u32,anim:u8,q:f32)->f32{
 let q=q.max(0.);
 if id==0{return q*if anim==3 {50.}else{20.};}
 if anim==4{return crate::atores::avanco_corrida(id,q);}
 if id==116{
   // ANLG #2. O passo de volta começa sem a oscilação lateral da raiz.
   let u=q.rem_euclid(12.);
   let n=u as usize;
   let a=[0.,17.5,35.,44.,53.,67.25,81.5,95.75,110.,127.5,145.,177.5,210.];
   return (q/12.).floor()*210.+a[n]+(a[n+1]-a[n])*u.fract()
 }
 // Os deslocamentos #2 dos parceiros foram conferidos na loja do cânion.
 const D:&[u8;12436]=include_bytes!("../recursos/dados/passos-monochromon.dat");
 let ler=|k:usize|u32::from_le_bytes(D[k..k+4].try_into().unwrap());
 if id>65||id==62{return 20.*q;}
 let base=4+8*id as usize;
 let pos=ler(base)as usize;
 let n=ler(base+4)as usize;
 if pos==0||n==0{return 20.*q;}
 let z=|i:usize|f32::from_bits(ler(pos+8*i+4));
 let j=q as usize % n;
 (q/n as f32).floor()*z(n)+z(j)+(z(j+1)-z(j))*q.fract()
}
fn dura_muge(id:u32,anim:u8,a:Pe,b:Pe)->f32 {
 let d=dist_muge(a,b);
 (0..=360).find(|&i|anda_muge(id,anim,i as f32)>=d).unwrap_or(360) as f32
}
fn final_dupla(ovo:bool)->(Pe,Pe) {
 if ovo{((150.,-1050.),(-250.,-1050.))}else{(SALA_FD,SALA_FC)}
}
fn final_fila(j:&crate::jogo::Jogo)->(Pe,Pe){
 j.pc.origem_desfecho.unwrap_or(((405.237,254.076),(405.,316.)))
}
fn fim_dupla(id:u32)->f32{
 dura_muge(id,2,SALA_FC,(-50.,424.)).max(dura_muge(0,3,SALA_FD,(-50.,-261.)))
}
fn duracao_desfecho(j:&crate::jogo::Jogo,cena:CenaDesfecho,i:u8,entrada:bool)->f32{
 use CenaDesfecho::*;
 let id=j.f.amigo;
 match (cena,i,entrada){
  (Machinedramon|Digitamamon,0,true)=>5.,
  (Machinedramon|Digitamamon,0,false)=>{
   let (a,b)=final_dupla(matches!(cena,Digitamamon));let(t,p)=final_fila(j);
   5.+dura_muge(0,3,mapa_muge(t),a).max(dura_muge(id,4,mapa_muge(p),b))
  }
  (Digitamamon,2,false)=>40.,
  (Digitamamon,3,false)=>1.,
  // DG.SCN 577832, 084E em q0,20,40 e 60 até P101=3. A última
  // emissão vai direto a 084A/0848. EDIG #4 avança 772 por período.
  (Digitamamon,4,true)=>60.,
  (Digitamamon,4,false)=>10.,
  (Machinedramon,1,false)=>40.,
  (Machinedramon,8|9|23|26|34,false)=>20.,
  (Machinedramon,11,false)=>49.+20.+5.,
  (Machinedramon,12,false)=>96.+40.+40.+1.,
  (Machinedramon,13,true)=>48.,
  (Machinedramon,13,false)=>fim_dupla(id)+72.,
  (Machinedramon,14,false)=>10.,
  (Machinedramon,15,false)=>11.,
  (Machinedramon,16,false)=>15.+33.+5.+20.,
  (Machinedramon,18,false)=>11.+5.+40.,
  (Machinedramon,19|27,false)=>5.,
  (Machinedramon,20|24,false)=>40.,
  (Machinedramon,32,false)=>80.,
  (Machinedramon,36,false)=>5.+20.+10.+20.+40.+10.,
  (Machinedramon,38,false)=>30.+80.,
  (Despedida,0,true)=>22.,
  (Despedida,4,false)=>120.,
  (Despedida,7,true)=>40.,
  (Despedida,7,false)=>70.,
  (Volta,0,true)=>45.,
  (Volta,0,false)=>25.,
  (Volta,1,false)=>60.,
  (Volta,3,true)=>1.,
  _=>0.,
 }
}

fn sons_desfecho(j:&crate::jogo::Jogo,cena:CenaDesfecho,i:u8,m:MovimentoDesfecho,ate:f32,tocar:&mut dyn FnMut(u8)){
 use CenaDesfecho::*;
 let id=j.f.amigo;
 let fim=ate.min(m.fim);
 let marca=|q:f32|m.q<q.max(0.001)&&q.max(0.001)<=fim;
 let mut toque=|q:f32,n:u8|if marca(q){tocar(n)};
 match (cena,i,m.entrada){
  (Machinedramon,11,false)=>toque(69.,200),
  (Machinedramon,12,false)=>{toque(136.,198);toque(142.,37);toque(152.,37);}
  (Machinedramon,13,true)=>{toque(18.,37);toque(24.,37);toque(42.,35);}
  (Machinedramon,13,false)=>toque(fim_dupla(id)+20.,18),
  (Machinedramon,18,false)=>toque(16.,200),
  (Machinedramon,20,false)=>toque(40.,201),
  (Machinedramon,32,false)=>toque(0.,202),
  (Machinedramon,38,false)=>{toque(30.,203);toque(50.,204);toque(70.,205);toque(90.,203);}
  (Digitamamon,4,true)=>{toque(0.,199);toque(60.,12);}
  (Despedida,7,false)=>{toque(52.,26);toque(63.,26);}
  (Volta,0,false)=>toque(20.,18),
  (Volta,3,true)=>toque(0.,116),
  _=>{}
 }
 let mut passos=|ator:u32,anim:u8,inicio:f32,dur:f32|{
  let a=(m.q-inicio).max(0.).floor()as u32;
  let b=(fim-inicio).max(0.).min(dur)as u32;
  for q in a..=b {
   if q as f32>=dur||!marca(inicio+q as f32){continue;}
   match ator {
    116 if q%12==2=>tocar(18),
    174 if q%10==5=>tocar(10),
    116|174=>{},
    _ if anim==11=>crate::atores::sons_kokatorimon(ator,anim,q).for_each(&mut *tocar),
    _=>if let Some(s)=crate::atores::som_fatorial(ator,anim,q){tocar(s)}
   }
  }
 };
 match(cena,i,m.entrada){
  (Machinedramon|Digitamamon,0,false)=>{
   let (a,b)=final_dupla(matches!(cena,Digitamamon));let(t,p)=final_fila(j);
   passos(0,3,0.,dura_muge(0,3,mapa_muge(t),a));
   passos(id,4,0.,dura_muge(id,4,mapa_muge(p),b));
  }
  (Digitamamon,4,true)=>passos(174,4,0.,60.),
  (Machinedramon,11,false)=>passos(116,2,0.,49.),
  (Machinedramon,12,false)=>passos(116,2,0.,96.),
  (Machinedramon,13,false)=>{
    passos(0,3,0.,24.);
    passos(id,2,0.,fim_dupla(id));
    passos(116,2,fim_dupla(id),72.);
  }
  (Machinedramon,15,false)=>passos(116,2,0.,11.),
  (Machinedramon,16,false)=>{passos(116,2,0.,15.);passos(0,2,15.,33.);}
  (Machinedramon,18,false)=>passos(116,2,0.,11.),
  (Machinedramon,36,false)=>passos(0,3,95.,10.),
  (Machinedramon,38,false)=>{passos(0,3,0.,4.);passos(id,4,0.,dura_muge(id,4,(-50.,424.),(-566.,345.)).min(30.));}
  (Despedida,0,true)=>passos(id,2,0.,dura_muge(id,2,(113.,-2261.),(-340.,-2263.)).min(22.)),
  (Volta,1,false)=>passos(id,11,10.,40.),
  _=>{}
 }
}
fn sons_fala_desfecho(_: &crate::jogo::Jogo,_:CenaDesfecho,_:u8,_:f32,_:f32,_:&mut dyn FnMut(u8)){}

// Pontos de apoio originais. Para MGEN99 todo deslocamento é feito em
// unidades do jogo e só então projetado. As pausas não alteram os pés.
fn passo_final(id:u32,a:Pe,b:Pe,anim:u8,q:f32,alvo:Pe)->AtorCanion{
 let u=anda_muge(id,anim,q)/dist_muge(a,b).max(0.001);
 let pe=piso_muge(interpolar_gc(a,b,u));
 if u>=1. {AtorCanion::novo(id,pe,olhar_gc(pe,alvo)).pose(0,(q-dura_muge(id,anim,a,b)).max(0.))}
 else {AtorCanion::novo(id,pe,olhar_gc(piso_muge(a),piso_muge(b))).pose(anim,q)}
}

fn plano_desfecho(j:&crate::jogo::Jogo,cena:CenaDesfecho,i:u8,t:Pe,p:Pe)->PlanoCanion{
 use CenaDesfecho::*;
 let (t,p)=j.pc.origem_desfecho.unwrap_or((t,p));
 let m=j.pc.cena_desfecho;
 let q=m.map_or(0.,|m|m.q.clamp(0.,m.fim));
 let sai=m.is_some_and(|m|!m.entrada);
 let entra=m.is_some_and(|m|m.entrada);
 let id=j.f.amigo;
 let tempo=if m.is_some(){q}else{(j.pc.tempo_fala*20.).max(0.)};
 let mut atores=Vec::with_capacity(5);
 let ator=|id,pe,ang|AtorCanion::novo(id,pe,ang).pose(0,tempo);
 let cena_fim=|centro:Pe,zoom:f32,atores|PlanoCanion{centro,zoom,atores};
 let pi=std::f32::consts::PI;
 let d=&dados().desfecho;
 if matches!(cena,Despedida){
  // TEND01/02 têm a mesma câmera e elenco. Greymon permanece no
  // ponto de chão do MAP. Em widescreen ajustamos o centro da tomada.
  let fd=d.treinador;
  let fc=d.parceiro;
  let jijimon=d.plateia[0].p;
  let amigo=if i==0&&entra {
    let u=anda_muge(id,2,q)/453.;
    let pe=interpolar_gc((399.72,467.653),fc,u);
    if u<1.{AtorCanion::novo(id,pe,-pi/2.).pose(2,q)}
    else {ator(id,fc,olhar_gc(fc,fd))}
  }else{ator(id,fc,olhar_gc(fc,if i==7{fd}else{jijimon}))};
  let ang=if i==4&&sai{[0.,-pi/2.,pi,pi/2.][(q/30.).min(3.)as usize]}
  else if i==7{olhar_gc(fd,fc)}else if i<5{olhar_gc(fd,jijimon)}else{pi/2.};
  atores.push(ator(0,fd,ang));atores.push(amigo);
  for n in d.plateia{
    let (npc,pe)=(n.id,n.p);
    let mut a=ator(npc,pe,olhar_gc(pe,fd));
    if i==7&&sai&&q>=30.&&npc==117{a=a.pose(32,q-30.);}
    atores.push(a);
  }
  return cena_fim((405.,581.),2.53,atores);
 }
 if matches!(cena,Volta){
   let fd=(421.053,455.495);
   let fc=d.parceiro_volta;
   let fc=if i==0&&entra{interpolar_gc((395.053,463.495),fc,q/5.)}else{fc};
   let mut a=ator(0,fd,if i==0&&(!sai||q<20.){pi}else{olhar_gc(fd,fc)});
   let mut b=ator(id,fc,pi);
   if i==0&&sai{a=a.pose(11,q);}
   if i==1{a=a.pose(11,25.+tempo);}
   if i==1&&sai{
      a=a.pose(5,q);
      if q>=10.{b=b.pose(11,q-10.);}
   }else if i>1{a=a.pose(5,10.);b=b.pose(11,40.+tempo);}
   return cena_fim((424.,526.),3.0,vec![a,b]);
 }
 let ovo=matches!(cena,Digitamamon);
 let (dest_t,dest_p)=final_dupla(ovo);
 let fd=d.lutas[ovo as usize].treinador;let fc=d.lutas[ovo as usize].parceiro;
 let chef=piso_muge(SALA_K);
 let chefe_inicial=if ovo{chef}else{piso_muge(SALA_A[0])};
 let ent=(383.,300.);
 let plano=if ovo{(382.,253.)}else{(384.,263.)};
 let painel=(415.,152.);
 if i==0{
    let ang=olhar_gc(chefe_inicial,t);
    let dur=if sai {m.map_or(1.,|m|(m.fim-5.).max(1.))}else{1.};
    let atual=if sai{q/dur}else{0.};
    if sai{
      atores.push(passo_final(0,mapa_muge(t),dest_t,3,q,chefe_inicial));
      atores.push(passo_final(id,mapa_muge(p),dest_p,4,q,chefe_inicial));
    }else{
      atores.push(ator(0,t,olhar_gc(t,chefe_inicial)));
      atores.push(ator(id,p,olhar_gc(p,chefe_inicial)));
    }
    atores.push(ator(if ovo{174}else{116},chefe_inicial,ang));
    let topo=(t.1.max(p.1)-10.).max(249.); let z0=(365./(topo-106.)).clamp(1.7,2.66);
    return cena_fim(interpolar_gc((ent.0,topo),plano,atual),z0+((if ovo{3.1}else{2.7})-z0)*atual.clamp(0.,1.),atores);
 }
 if ovo{
   let corre=i==4&&entra;
   let alvo=if corre{piso_muge(interpolar_gc(SALA_K,(0.,-2500.),crate::atores::avanco_corrida(174,q)/2300.))}else if i==4{piso_muge((0.,-2500.))}else{chef};
   atores.push(ator(0,fd,olhar_gc(fd,alvo)));
   atores.push(ator(id,fc,olhar_gc(fc,alvo)));
   if i!=4||(corre&&q<60.){
    let mut ovo=ator(174,alvo,if corre{0.}else{olhar_gc(chef,fd)});
    if corre{ovo=ovo.pose(4,q);}
    else if i==2&&sai||i==3{ovo=ovo.pose(28,if i==3{tempo+40.}else{q});}
    atores.push(ovo);
   }
   let y=if corre {plano.1+54.*(q/60.).clamp(0.,1.)}else if i==4{307.-54.*(q/10.).clamp(0.,1.)}else{plano.1};
   return cena_fim((382.,y),3.1,atores);
 }
 let apos=(451.,244.);
 if i<13||i==13&&entra{
   let ang=if i==1&&(!sai||q<40.){olhar_gc(piso_muge(SALA_A[0]),fd)}else{olhar_gc(piso_muge(SALA_A[0]),fc)};
   let mut an=ator(116,piso_muge(SALA_A[0]),ang);
   if i==8&&sai||i==9||i==10||i==11{an=an.pose(29,if i==8{q}else if i==9{tempo+20.}else{50.});}
   if i==11&&sai{
     an=passo_final(116,SALA_A[0],SALA_A[1],2,q,fd);
     if q>=49. {an.angulo=-pi/4.;}
     if q>=69. {an=an.pose(28,q-69.);}
   }
   if i==12{
     an=ator(116,piso_muge(SALA_A[1]),-pi/4.).pose(28,tempo+5.);
     if sai{an=passo_final(116,SALA_A[1],SALA_A[2],2,q,fd);if q>=96.{an.angulo=-pi/4.;}}
   }
   if i==13{an=ator(116,piso_muge(SALA_A[2]),-pi/4.);}
   let nasce=i==13||i==12&&sai&&q>=96.;
   let alvo=if nasce {chef}else{an.pe};
   let mut f=ator(0,fd,olhar_gc(fd,alvo));
   if i==9&&sai||i==10{f=f.pose(19,if i==9{q}else{20.+tempo});}
   atores.push(f);atores.push(ator(id,fc,olhar_gc(fc,alvo)));atores.push(an);
   if nasce{
     let mut a=ator(115,chef,0.);
     if i==13{a=a.pose(43,q);}else if q>=136.{a=a.pose(28,q-136.);}
     atores.push(a);
   }
   let centro=if i==1 {interpolar_gc(plano,(388.,247.),q/20.)}
    else if i<=10{(388.,247.)}
    else if i==11{interpolar_gc((388.,247.),(410.,242.),q/49.)}
    else if i==12{interpolar_gc((410.,242.),(451.,244.),q/96.)}
    else{interpolar_gc((451.,244.),apos,q/48.)};
   let zoom=if i<=11{2.70}else if i==12{2.70-0.70*(q/84.).clamp(0.,1.)}else{2.};
   return cena_fim(centro,zoom,atores);
 }
 let fd0=(-50.,-261.);
 let fc0=(-50.,424.);
 let fd1=(395.,204.);
 let barco=d.atores[1].pouso.unwrap_or_else(||piso_muge(SALA_B[1]));
 let subida=d.atores[1].embarque.unwrap_or_else(||piso_muge(SALA_B[2]));
 let a0=d.atores[0].passos.get(1).copied().unwrap_or_else(||piso_muge(SALA_A[2]));
 let afastar=fim_dupla(id);
 let centro_fim=(450.,190.);
 let mut centro=centro_fim;
 let mut zoom=2.52;
 let mut a=ator(116,a0,-pi/4.);
 if i==13 {
   let u=(q/38.).clamp(0.,1.);
   centro=interpolar_gc(apos,centro_fim,u);zoom=2.+0.52*u;
   if sai && q>=afastar {a=passo_final(116,SALA_A[2],SALA_A[3],2,q-afastar,piso_muge(fd0));}
 }else if i<=15{
    a=ator(116,piso_muge(SALA_A[3]),olhar_gc(piso_muge(SALA_A[3]),piso_muge(fd0)));
    if i==15&&sai{a=passo_final(116,SALA_A[3],SALA_A[4],2,q,piso_muge(fd0));}
 }else if i==16{
    a=if sai{passo_final(116,SALA_A[4],SALA_A[5],2,q,piso_muge(fd1))}else{ator(116,piso_muge(SALA_A[4]),olhar_gc(piso_muge(SALA_A[4]),piso_muge(fd0)))};
 }else if i<=18{
    a=ator(116,piso_muge(SALA_A[5]),olhar_gc(piso_muge(SALA_A[5]),piso_muge(fd1)));
    if i==18&&sai{
      a=passo_final(116,SALA_A[5],SALA_A[6],2,q,piso_muge(fd1));
      if q>=11.{a.angulo=pi;}
      if q>=16.{a=a.pose(28,q-16.);}
    }
 }else if i<=20{
    a=ator(116,piso_muge(SALA_A[6]),if i==20||i==19&&sai{-pi/2.}else{pi}).pose(28,40.+tempo);
    if i==20&&sai{a=a.pose(29,q);}
 }
 let mut f=ator(0,piso_muge(fd1),olhar_gc(piso_muge(fd1),piso_muge(SALA_A[6])));
 let mut b=ator(id,piso_muge(fc0),olhar_gc(piso_muge(fc0),if i<=20{a.pe}else{piso_muge(SALA_A[6])}));
 if i==13{
   f=ator(0,fd,olhar_gc(fd,fc));b=ator(id,fc,olhar_gc(fc,fd));
   if sai{
     f=passo_final(0,SALA_FD,fd0,3,q,a0);b=passo_final(id,SALA_FC,fc0,2,q,a0);
     if q>=afastar{f=f.pose(11,q-afastar);}
   }
 }else if i<=16{
   f=ator(0,piso_muge(fd0),olhar_gc(piso_muge(fd0),a.pe));
   if i==16&&sai&&q>=15.{f=passo_final(0,fd0,fd1,2,q-15.,a.pe);}
 }else if i<=20{f.angulo=olhar_gc(f.pe,a.pe);}
 if (13..=16).contains(&i){
   // Os alvos do FD e do FC na volta têm o mesmo x = −50. Abrir o par
   // na imagem e devolver o FC à posição original antes de mudar a câmera.
   let u=if i==13{(q/afastar).clamp(0.,1.)}else if i==16{1.-((q-15.)/33.).clamp(0.,1.)}else{1.};
   b.pe.0-=22.*u;
 }
 if i<=20{atores.push(a);}
 if i==16&&sai{
    centro=interpolar_gc(centro_fim,painel,(q-53.)/20.);
    zoom+=0.12*((q-53.)/20.).clamp(0.,1.);
 }else if i>=17{centro=painel;zoom=2.64;}
 if i==23&&sai||i==24{f=f.pose(22,if i==23{q}else{20.+tempo});}
 if i==24&&sai{f.angulo=if q<20.{-pi/2.}else{pi/2.};}
 if matches!(i,25|26){f.angulo=if i==26&&sai{0.}else{pi/2.};}
 if i>=27&&i<=32{
    f.angulo=0.;
    if i==27&&sai||i>27{f=f.pose(23,if i==27{q}else{tempo+5.});}
    if i==32&&sai&&q>=60.{f.angulo=pi;}
 }
 if i==34&&sai||i==35||i==36{f.angulo=0.;}
 if i==36&&sai||i>=37{
    let salvamento=(341.,173.);
    centro=interpolar_gc(painel,salvamento,if i==36{(q-5.)/20.}else{1.});
    f.angulo=-pi/2.;
    if i>36||q>=55. {
     let voo=if i==36{(q-55.).clamp(0.,15.)}else{15.};
     let pe=piso_muge(interpolar_gc(SALA_B[0],SALA_B[1],voo/15.));
     atores.push(ator(131,pe,pi/2.));
     b.angulo=olhar_gc(b.pe,pe);
     if i==36&&q>=95.{f=passo_final(0,fd1,SALA_B[2],3,q-95.,pe);}
     if i>=37{f=ator(0,subida,olhar_gc(subida,pe));}
     if i==38&&sai||i>=39{
       let u=if i==38{q.min(30.)}else{30.};
       // FD51 e FC51 se aproximam até contato. Não atravessar o corpo de EAIR.
       let base=(SALA_B[1].0+306.,65.);
       f=passo_final(0,SALA_B[2],base,3,u,barco);
       let alt=(SALA_B[1].0+242.,345.);
       b=passo_final(id,fc0,alt,4,u,barco);
     }
    }
 }
 atores.push(f);atores.push(b);
 cena_fim(centro,zoom,atores)
}
include!("transferencia.rs");

#[cfg(test)]
mod ensaio_gestos_finais{
 use super::*;
 #[test]
 fn desfecho_projecao_dos_sete_apoios(){
  for (pt,pe) in SALA_A.into_iter().zip([(377.918,159.905),(468.438,144.082),(582.493,96.683),(492.212,128.435),(481.424,133.083),(463.040,141.005),(446.516,142.057)]){
   assert!(dist_muge(piso_muge(pt),pe)<0.003);
   assert!(dist_muge(mapa_muge(pe),pt)<0.03);
  }
  for (i,q) in [49.,96.,72.,11.,15.,11.].into_iter().enumerate(){
   assert_eq!(dura_muge(116,2,SALA_A[i],SALA_A[i+1]),q);
  }
  assert!(dist_muge(piso_muge(SALA_K),(377.636,180.709))<0.001);
  assert_eq!(dura_muge(174,4,SALA_K,(0.,-2500.)),60.);
  assert_eq!(crate::atores::avanco_corrida(174,59.),2235.);
  assert_eq!(crate::atores::avanco_corrida(174,60.),2316.);
  assert!((piso_muge((0.,-2500.)).1-351.491).abs()<0.002);
 }
 #[test]
 fn desfecho_clarao_durante_embarque(){
   let cam=crate::paisagem::Camera{x:130.,y:0.,zoom:3.};
   let mut t=crate::tela::Tela::nova();
   transferencia_final(25,0.,false,0.,&cam,&mut t);
   assert!(t.px.iter().filter(|&&c|c>0).count()>50_000);
   let foto=t.px.clone();
   transferencia_final(38,30.,true,0.,&cam,&mut t);
   assert!(t.px==foto);
   transferencia_final(38,40.,true,0.,&cam,&mut t);
   assert!(t.px!=foto && t.px[0]==0x7f7f7f);
   transferencia_final(38,50.,true,0.,&cam,&mut t);
   assert!(t.px.iter().all(|&p|p==0xffffff));
 }
}
