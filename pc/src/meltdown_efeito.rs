//! Meltdown. Posições relativas e textura TIM do efeito 263 (visual-07-v56).
//! Gradientes de calor, casca e silhueta da erupção são da versão para PC.
use super::*;

fn ponto(u:usize,v:usize)->f32 {
    let b=TIM[v*124+u/2];
    (15-((b>>((u&1)*4))&15)) as f32/15.
}

fn tex(x:f32,y:f32)->f32 {
    let fx=x.clamp(0.,246.999);
    let fy=y.clamp(0.,30.999);
    let (u,v)=(fx as usize,fy as usize);
    let (a,b)=(fx.fract(),fy.fract());
    let c=ponto(u,v)*(1.-a)+ponto(u+1,v)*a;
    let d=ponto(u,v+1)*(1.-a)+ponto(u+1,v+1)*a;
    c*(1.-b)+d*b
}

fn fogo(t:&mut Tela,p:P,r:f32,idade:i32,giro:f32,alfa:f32) {
    if r<1. || alfa<=0. {return;}
    let (s,c)=giro.sin_cos();
    let u0=139.5+((idade-1)/2).clamp(0,3) as f32*32.;
    brilho(t,p,1.45*r,1.45*r,0xff640b,alfa*0.49,false);
    for y in ((p.1-r) as i32).max(0)..((p.1+r).ceil() as i32).min(H as i32) {
        let dy=(y as f32-p.1)*15./r;
        for x in ((p.0-r) as i32).max(0)..((p.0+r).ceil() as i32).min(W as i32) {
            let dx=(x as f32-p.0)*15./r;
            if dx*dx+dy*dy>225. {continue;}
            let a=tex(u0+dx*c-dy*s,15.5+dx*s+dy*c);
            if a<=0. {continue;}
            let cor=lerp(lerp(0xe42809,0xffad10,(255.*suave(0.,0.48,a)) as u32),
                0xffffc2,(255.*suave(0.42,0.85,a)) as u32);
            let k=y as usize*W+x as usize;
            t.px[k]=lerp(t.px[k],cor,(alfa*suave(0.,0.42,a)) as u32);
        }
    }
}


// A superfície abre um espaço translúcido no centro para manter a leitura
// da pose. A frente da onda chega às bordas da arena antes do dano.
fn onda(t:&mut Tela,p:P,r:f32,q:f32,a:f32) {
    let h=r*0.48;
    for y in ((p.1-h) as i32).max(0)..((p.1+h).ceil() as i32).min(H as i32) {
        let dy=(y as f32-p.1)/h;
        for x in ((p.0-r) as i32).max(0)..((p.0+r).ceil() as i32).min(W as i32) {
            let dx=(x as f32-p.0)/r;
            let d=(dx*dx+dy*dy).sqrt();
            if d>=1. {continue;}
            let u=46.-((dx*82.+dy*16.+q*1.42).rem_euclid(92.)-46.).abs();
            let v=(dy*50.+d*18.+q*0.63).rem_euclid(32.);
            let g=tex(u,30.-(v-16.).abs()*1.87);
            let k=y as usize*W+x as usize;
            let cor=lerp(0xe73708,0xffc11d,(255.*g) as u32);
            let alfa=suave(0.09,0.67,d)*(0.23+g*g)*a;
            let b=lerp(t.px[k],cor,(alfa*90.) as u32);
            let frente=suave(0.83,0.985,d)*(1.-suave(0.985,1.,d));
            t.px[k]=lerp(b,0xffdf4a,(frente*a*(87.+98.*g)) as u32);
        }
    }
    for i in 0..9 {
        let f=2.*PI*i as f32/9.+q*0.033;
        arco(t,p,(r,h),f,f+0.63,0xfa5909,122.*a);
        arco(t,p,(r-4.,h-2.),f+0.09,f+0.49,0xffff96,168.*a);
    }
}

// Camadas animadas da faixa de labaredas do TIM. Deslocar a faixa
// por fase evita que vinte colunas tenham uma ponta idêntica.
fn labareda(t:&mut Tela,o:P,h:f32,f:f32,k:f32) {
    let w=13.+0.16*h;
    let x0=((o.0-1.6*w) as i32).max(0);
    let x1=((o.0+1.6*w) as i32).min(W as i32);
    let a=suave(0.,3.,k)*(1.-suave(4.,8.,k));
    for y in ((o.1-h) as i32).max(0)..((o.1+6.) as i32).min(H as i32) {
        let v=((o.1-y as f32)/h).clamp(-0.18,1.);
        let fase=f+0.66*k+v*6.;
        let m=0.29*v*fase.sin()+0.17*v*f.cos();
        let b=(0.81-0.66*v+0.1*(fase*1.5).cos()).max(0.1);
        let luz=a*(1.-suave(0.49,1.,v))*suave(-0.012,0.19,v);
        for x in x0..x1 {
            let u=(x as f32-o.0)/w-m;
            let g=tex(57.+(31.+u*26.+f*11.+k*2.).rem_euclid(64.),30.-v*28.);
            let calor=(1.-u.abs()/b+0.65*g).clamp(0.,1.);
            if calor<=0. {continue;}
            let cor=lerp(lerp(0xf42c04,0xff990c,(suave(0.,0.48,calor)*255.) as u32),
                         0xfff986,(suave(0.63,1.,calor)*255.) as u32);
            let i=y as usize*W+x as usize;
            t.px[i]=lerp(t.px[i],cor,(luz*calor.sqrt()*180.) as u32);
        }
    }
}


// O núcleo ganha raios no alto da carga. O clarão central cobre uma
// área pequena, enquanto as pontas se desfazem na luz do campo.
fn erupcao(t:&mut Tela,p:P,q:f32) {
    let energia=suave(30.,40.,q)*(1.-suave(41.,47.,q));
    let r=14.+39.*energia;
    brilho(t,p,4.*r,4.*r,0xff7211,157.*energia,false);
    if q>=37. {
        let pulso=suave(36.,42.,q);
        for i in 0..13 {
            let f=i as f32*2.*PI/13.+0.035*q;
            let (s,c)=f.sin_cos();
            let d=(115.+54.*(f*7.).sin()+156.*pulso)*energia;
            let ponta=(p.0+d*c,p.1+d*s);
            let base=(p.0+0.11*d*c,p.1+0.11*d*s);
            risco(t,base,ponta,6.5*energia,0xff9710,170.*energia);
            risco(t,base,entre(base,ponta,0.89),3.6*energia,0xfffca6,207.*energia);
        }
    }
    fogo(t,p,1.88*r,1,0.13*q,221.*energia);
    brilho(t,p,0.65*r,0.65*r,0xfffff1,245.*energia,true);
}

pub(super) fn desenhar(t:&mut Tela,centro:[i32;3],q:i32,projetar:impl Fn([i32;3])->P) {
    if !(7..=54).contains(&q) {return;}
    let p=projetar(centro);
    let n=q as usize;
    let v=q as f32;
    let calor=(1.-suave(40.,49.,v))*suave(6.,14.,v);
    if calor>0. {
        let r=92.+608.*suave(7.,33.,v);
        onda(t,p,r,v,calor);
        brilho(t,p,r*0.9,r*0.57,0xff7210,44.*calor,false);
        let d=50.+r*(0.34+0.17*(0.3*v).sin());
        for i in 0..6 {
            let f=i as f32*PI/3.+0.053*v;
            arco(t,p,(d,d*0.49),f,f+0.82,0xffc632,87.*calor);
        }
    }
    let pulso=1.-suave(7.,13.,v);
    if pulso>0. {
        brilho(t,p,240.,174.,0xff8108,184.*pulso,false);
        brilho(t,p,173.,118.,0xfffee2,235.*pulso,false);
    }
    if (31..=50).contains(&q) {
        let h=ALTURAS[n-31] as i32;
        erupcao(t,projetar([centro[0],h,centro[2]]),v);
    }
    // Os 24 primeiros focos ardem por 6 ciclos. Na segunda leva,
    // vinte fragmentos seguem o perfil vertical medido por 15 ciclos.
    for &(dx,dy,dz,idade,passo,rumo) in &TRILHAS[OFF[n-1]..OFF[n]] {
        let idade=idade as i32;
        let k=idade as f32;
        let f=rumo as f32*(2.*PI/4096.);
        let x=centro[0]+dx as i32;
        let z=centro[2]+dz as i32;
        if passo==0 {
            let o=projetar([x,dy as i32,z]);
            let r=34.+6.*k;
            let a=(1.-suave(3.,7.,k))*(0.56+0.44*suave(52.,148.,(o.0-p.0).abs()));
            fogo(t,o,r,idade,f,178.*a);
            brilho(t,o,1.57*r,1.57*r,0xffc119,105.*a,false);
        } else {
            // Leitura de +1C em porcentagem. O XZ é constante, apenas
            // a altura do modelo e a posição vertical da luz variam.
            let o=projetar([x,dy as i32,z]);
            let base=projetar([x,0,z]);
            let a=1.-suave(1.,16.,k);
            if idade<=7 {
                let escala=[0,4915,8601,11059,12288,11059,8601,4915];
                let h=(escala[idade as usize]*passo as i32/100) as f32*0.013;
                labareda(t,base,h,f,k);
            }
            fogo(t,o,12.+18.*a,1,f,225.*a);
        }
    }
}
include!("meltdown_efeito.in");
