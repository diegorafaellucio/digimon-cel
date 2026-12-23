// MGEN99. Índices de figura da lista de objetos em MAP+20, não do TIM.
// A interferência alterna a cada ciclo, o vórtice a cada dois.
fn figura_desfecho(t:&mut crate::tela::Tela,cam:&crate::paisagem::Camera,i:usize){
 use crate::tela::{W,H,lerp};
 const D:&[u8;310980]=include_bytes!("../recursos/dados/transferencia.dat");
 let j=4+i*12;
 let ler=|n|u16::from_le_bytes([D[n],D[n+1]])as usize;
 let pos=ler(j)+65536*ler(j+2);
 let (x0,y0)=(ler(j+4),ler(j+6));
 let (w,h)=(ler(j+8),ler(j+10));
 let (x,y)=cam.tela((x0 as f32,y0 as f32));
 let z=cam.zoom;
 let (u,v)=(x.round() as i32,y.round()as i32);
 let a=(x+z*w as f32).round()as i32;
 let b=(y+z*h as f32).round()as i32;
 for py in v.max(0)..b.min(H as i32){
  let cy=(((py as f32+0.5-y)/z)as usize).min(h-1);
  // Não pintar o painel sobre a cabeça de alguém que esteja à frente dele.
  let altura=(if i<14{112.}else{169.}-y0 as f32-cy as f32)*1.25;
  for px in u.max(0)..a.min(W as i32){
   let k=py as usize*W+px as usize;
   if t.z[k]>5. && t.z[k]>altura+1. {continue;}
   let cx=(((px as f32+0.5-x)/z)as usize).min(w-1);
   let s=ler(pos+(cy*w+cx)*2)as u32;
   if s==0 || s==32768 {continue;}
   let c=((s&31)<<19)|((s&992)<<6)|((s&31744)>>7);
   let c=c|((c>>5)&0x070707);
   let f=if i>=14 {((s&31)*8).min(235)}
    else if i>=12{45}
    else if i==7 {216} else {256};
   t.px[k]=lerp(t.px[k],c,f);
  }
 }
}
fn transferencia_final(i:u8,q:f32,saida:bool,tempo:f32,cam:&crate::paisagem::Camera,t:&mut crate::tela::Tela){
 let mut exibir=|n|figura_desfecho(t,cam,n);
 if (21..=32).contains(&i) && !(i==32&&saida&&q>=60.) {
   exibir(10);exibir(11);
   if i==32&&saida{
     exibir(6);
   }else{
     match i{
       22..=25=>exibir(0),
       26..=31=>{exibir(1);exibir(2+(tempo as usize/5)%2);}
       32=>{exibir(4);exibir(5);}
       _=>{}
     }
   }
   exibir(12+(tempo as usize%2));
 }else if i==32&&saida&&q<69.{
   exibir(if q<63.{7}else if q<66.{8}else{9});
 }
 if i==36&&saida&&q>=35.{exibir(14+q as usize/2%2);}
 // P254=20 e 2D64 logo após os trinta ciclos do embarque (581766).
 let f=if i>=39{1.}else if i==38&&saida{((q-30.)/20.).clamp(0.,1.)}else{0.};
 if f==1.{t.px.fill(0xffffff);}
 else if f>0.{for c in &mut t.px{*c=crate::tela::lerp(*c,0xffffff,(256.*f)as u32);}}
}

pub(crate) fn efeito_desfecho(j:&crate::jogo::Jogo,cam:&crate::paisagem::Camera,t:&mut crate::tela::Tela){
 let Some((CenaDesfecho::Machinedramon,i))=j.f.campanha.fala_desfecho() else{return;};
 let m=j.pc.cena_desfecho;
 let q=m.map_or(0.,|m|m.q);
 transferencia_final(i,q,m.is_some_and(|m|!m.entrada),if m.is_some(){q}else{j.pc.tempo_fala*20.},cam,t);
}
