//! Aurora Freeze, bloco 278. O centro segue a peça 1 até a saída da raiz.
//! As trajetórias locais do ensaio 23base+ e o TIM foram extraídos com
//! visual-22-v55/extrair.py. A luz e os contornos são da versão para PC.
use super::*;

fn ponto(u:usize,v:usize)->f32 {
    if u>=136 || v>=32 {return 0.;}
    let b=TIM[v*68+u/2];
    (15-((b >> ((u&1)*4))&15)) as f32/15.
}

fn estrela(t:&mut Tela,p:P,raio:f32,quadro:usize,alfa:f32) {
    if alfa<=0. || raio<1. {return;}
    let x0=((p.0-raio).floor() as i32).max(30);
    let x1=((p.0+raio).ceil() as i32).min(1250);
    let y0=((p.1-raio).floor() as i32).max(1);
    let y1=((p.1+raio).ceil() as i32).min(646);
    let ajuste=11.5/raio;
    for y in y0..=y1 {
        let fy=((y as f32-p.1)*ajuste+11.5).clamp(0.,22.999);
        let v=fy as usize;
        let b=fy-v as f32;
        for x in x0..=x1 {
            let fx=((x as f32-p.0)*ajuste+11.5).clamp(0.,22.999);
            let u=fx as usize+quadro*24;
            let a=fx.fract();
            let c=ponto(u,v)*(1.-a)+ponto(u+1,v)*a;
            let d=ponto(u,v+1)*(1.-a)+ponto(u+1,v+1)*a;
            let k=c*(1.-b)+d*b;
            if k<=0. {continue;}
            let idx=y as usize*W+x as usize;
            let luz=lerp(0x60ffff,WHITE,(k*384.).min(255.) as u32);
            t.px[idx]=lerp(t.px[idx],luz,(alfa*k.sqrt()).min(255.) as u32);
        }
    }
}

// A cor acompanha a intensidade do EFE 278, de 0 a 45. As faixas
// transparentes são interpoladas entre as colunas antes da composição.
fn cortina(t:&mut Tela,p:P,q:i32) {
    if !(11..93).contains(&q) {return;}
    let carga=if q<=50 {suave(11.,50.,q as f32)} else {1.-suave(83.,93.,q as f32)};
    let v=q as f32;
    let raio=190.+185.*carga;
    for camada in 0..2 {
        let c=camada as f32;
        let mut anterior=None;
        for x in ((p.0-raio) as i32).max(24)..=((p.0+raio) as i32).min(1255) {
            let k=(x as f32-p.0)/raio;
            let f=(1.-k*k).max(0.);
            let fase=4.3*k+v*0.078+c*1.92;
            let onda=fase.sin()+0.34*(fase*2.6).sin();
            let y=p.1-102.-c*62.-68.*carga+37.*onda;
            let alt=(65.+96.*carga)*(1.+0.2*onda);
            let intensidade=f*carga*(0.81+0.12*(fase*16.).cos()+0.06*(fase*43.).cos());
            let contorno=if camada==0 {0x76fff3} else {0xa2b2ff};
            for linha in ((y-alt) as i32).max(0)..((y+18.) as i32).min(647) {
                let h=(y-linha as f32)/alt;
                let alfa=if h>=0. {(1.-h).powi(2)} else {(1.+h*alt/18.).max(0.)};
                let tom=lerp(contorno,0x4565d4,(h.clamp(0.,1.)*255.) as u32);
                let i=linha as usize*W+x as usize;
                t.px[i]=lerp(t.px[i],tom,(intensidade*alfa*146.) as u32);
            }
            if x%4==0 {
                let topo=(x as f32,y);
                if let Some(a)=anterior {risco(t,a,topo,0.42,contorno,intensidade*118.);}
                anterior=Some(topo);
            }
        }
    }
}

fn cristal(t:&mut Tela,p:P,r:f32,ang:f32,a:f32) {
    if r<=0.1 || a<=0. {return;}
    brilho(t,p,r*1.6,r*1.6,0x387eda,124.*a,false);
    for k in 0..6 {
        let (s,c)=(ang+PI*k as f32/3.).sin_cos();
        let ponta=|x:f32,y:f32|(p.0+r*(x*c-y*s),p.1+r*(x*s+y*c));
        risco(t,p,ponta(1.,0.),1.5,0x8aefff,128.*a);
        risco(t,p,ponta(1.,0.),0.4,WHITE,219.*a);
        for lado in [-1.,1.] {
            risco(t,ponta(0.54,0.),ponta(0.78,lado*0.18),0.15,0xc4ffff,192.*a);
        }
    }
    brilho(t,p,0.42*r,0.42*r,WHITE,199.*a,false);
}

pub(super) fn desenhar(t:&mut Tela,centro:[i32;3],q:i32,fim:i32,
    impactos:[Option<[i32;3]>;4],projetar:impl Fn([i32;3])->P) {
    if !(1..=92).contains(&q) {return;}
    let o=projetar(centro);
    let n=q as usize;
    let p=projetar([centro[0],0,centro[2]]);
    let v=q as f32;
    let carga=suave(1.,10.,v)*(1.-suave(19.,30.,v));
    let luz=suave(30.,50.,v)*(1.-suave(73.,93.,v));
    let energia=carga+luz;
    if energia>0.001 {
        let r=82.+47.*carga+165.*luz;
        brilho(t,p,r*1.45,r*0.67,0x407dff,77.*energia,false);
        for i in 0..5 {
            let fase=i as f32*2.*PI/5.+v*0.11;
            arco(t,p,(r,r*0.47),fase,fase+0.97,0x69e7ff,87.*energia);
            arco(t,p,(r*0.96,r*0.45),fase+0.18,fase+0.79,WHITE,132.*energia);
        }
    }
    cortina(t,p,q);
    // 40 centelhas na carga, 52 na subida e cinco cristais.
    for &(dx,dy,dz,idade,tipo) in &TRILHAS[OFF[n-1]..OFF[n]] {
        let idade=idade as i32;
        let inicio=q-idade+1;
        if tipo!=10 && inicio>=fim {continue;}
        let pos=[centro[0]+dx as i32,centro[1]+dy as i32,centro[2]+dz as i32];
        let a=projetar(pos);
        let k=idade as f32;
        if tipo==10 {
            let env=suave(0.,6.,k)*(1.-suave(18.,30.,k));
            cristal(t,a,env*40.,0.035*v+dx as f32*0.02,env);
            continue;
        }
        let subida=tipo==1 || tipo==9;
        let cor=if tipo>=8 {0x40eeff} else {0x8b96ff};
        let duracao=if subida {31.} else {20.};
        let forte=(1.-suave(duracao-7.,duracao,k))*suave(0.,3.,k);
        let raio=(if subida {20.} else {15.})*(0.85+0.23*(k*0.52+dx as f32).cos());
        if subida && idade<=15 {
            let b=projetar([pos[0],pos[1]+(idade*60).min(260),pos[2]]);
            risco(t,a,b,1.8,cor,64.*forte);
        }
        brilho(t,a,raio*1.27,raio*1.27,cor,162.*forte,false);
        estrela(t,a,raio,((idade/3)%3) as usize,246.*forte);
    }
    if q<30 {
        brilho(t,o,42.,37.,0x55e7ff,92.*carga,false);
        estrela(t,o,36.,1,200.*carga);
    }
    if (57..=76).contains(&q) {
        let b=suave(57.,67.,v);
        let r=42.+b*535.;
        let a=suave(57.,62.,v)*(1.-suave(64.,76.,v));
        arco(t,p,(r,r*0.45),0.,2.*PI,0x50cdff,98.*a);
        arco(t,p,(r+4.,r*0.45+2.),0.,2.*PI,WHITE,106.*a);
    }
    if (64..=79).contains(&q) {
        let k=(v-64.)/16.;
        for ponto in impactos.into_iter().flatten() {
            let p=projetar(ponto);
            brilho(t,p,85.,65.,0x82f5ff,176.*(1.-k),false);
            cristal(t,p,(23.+52.*k)*(1.-k*k),k*0.62,1.-k);
            for i in 0..8 {
                let (s,c)=(i as f32*PI/4.+0.13).sin_cos();
                let r=16.+87.*k;
                estrela(t,(p.0+r*c,p.1+r*s+18.*k*k),16.-10.*k,2,247.*(1.-k));
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn aurora_conta_particulas_e_respeita_as_janelas() {
        assert_eq!((OFF[0],OFF[92],TRILHAS.len()),(0,2465,2465));
        for (tipo,esperado) in [(0,380),(8,380),(1,780),(9,780),(10,145)] {
            assert_eq!(TRILHAS.iter().filter(|t|t.4==tipo).count(),esperado);
        }
        for q in 1..=92 {
            let l=&TRILHAS[OFF[q-1]..OFF[q]];
            assert_eq!(l.iter().filter(|a|a.3==1 && a.4!=10).count(),
                match q {1..=10=>4,30..=55=>2,_=>0});
            assert_eq!(l.iter().filter(|a|a.3==1 && a.4==10).count(),
                usize::from((40..=60).contains(&q) && q%5==0));
        }
    }
}

include!("aurora_efeito.in");
