//! Electric Cloud, EFE 266. Os pontos são projetados pela simulação.
//! A variação das faíscas é visual e não consome o sorteio de batalha.
use super::*;

fn raio(t:&mut Tela,a:P,b:P,r:f32,choque:bool) {
    let (halo,azul,luz)=if choque {(0x0808ad,0x005aff,0x5affff)} else {(0x103142,0x106b84,0x19a5ce)};
    risco(t,a,b,r*3.6,halo,28.);
    risco(t,a,b,r*2.3,azul,82.);
    risco(t,a,b,r,luz,218.);
    risco(t,a,b,r*0.25,0xffffff,if choque {232.} else {149.});
}

pub(super) fn desenhar(t:&mut Tela,(o,p,anterior,q,[carga,raios,nucleo,satelites,fumaca,fragmentos]):(P,P,P,i32,[usize;6])) {
    let tempo=q as f32;
    let polar=|c:P,ang:f32,r:f32| (c.0+r*ang.cos(),c.1+0.85*r*ang.sin());
    if carga>0 || raios>0 {
        let f=(tempo/15.).min(1.);
        brilho(t,o,69.,57.,0x106b84,94.*f,false);
        for i in 0..carga {
            let idade=((q-2).min(10)-i as i32) as f32;
            let ang=2.4*(tempo-idade)+idade*0.19;
            let a=polar(o,ang,85.-6.9*idade);
            let b=polar(o,ang+0.18,78.-6.9*idade);
            risco(t,a,b,2.,0x19a5ce,135.);
            brilho(t,b,7.,7.,0x5affff,161.,false);
            brilho(t,b,2.,2.,0xffffff,243.,true);
        }
        for i in 0..raios {
            let ang=i as f32*2.*PI/9.+tempo*0.18;
            let r=f*(46.+13.*(3.*ang+tempo).cos());
            let a=polar(o,ang,r);
            let b=polar(o,ang+0.31,r*0.56);
            let c=polar(o,ang-0.09,r*0.61);
            raio(t,a,b,0.8,false);raio(t,b,c,1.,false);raio(t,c,o,1.3,false);
        }
        brilho(t,o,23.*f,23.*f,0x5affff,211.,false);
        brilho(t,o,6.*f,6.*f,0xffffff,235.,true);
    }
    if nucleo>0 {
        let r=[150.,172.,187.,195.,187.,172.,150.,135.,128.,135.][(q-21) as usize%10]*0.2175;
        brilho(t,anterior,r,r,0x1084a5,95.,false);
        brilho(t,p,2.*r,2.*r,0x19a5ce,110.,false);
        for i in 0..satelites {
            let ang=i as f32*2.*PI/15.+tempo*0.25;
            let a=polar(p,ang,r*(1.14+0.34*(5.*ang-tempo).sin()));
            let b=polar(p,ang+0.19,r*0.72);
            let c=polar(p,ang-0.07,r*0.77);
            raio(t,a,b,1.1,false);raio(t,b,c,1.,false);raio(t,c,p,1.7,false);
            brilho(t,a,3.,3.,0x5affff,185.,false);
        }
        brilho(t,p,26.,26.,0x19a5ce,232.,false);
        brilho(t,p,19.,19.,0x5affff,250.,false);
        brilho(t,p,11.,11.,0xffffff,246.,false);
    }
    if fumaca>0 {
        let k=(q-40) as usize;
        let r=[120.,169.,219.,268.,318.,367.,417.,466.][k]*0.2175;
        let op=[102.,195.,155.,111.,64.,51.,39.,27.][k];
        for n in 0..fumaca*3 {
            let ang=n as f32*2.4;
            let a=polar(p,ang,r*0.82);
            brilho(t,(a.0,a.1*0.56+p.1*0.44-k as f32*4.),r*0.74,r*0.69,0xe1e9f2,op*0.47,false);
        }
    }
    // Objetos 0..4 do TMD +0x2934, o final se desfaz a partir da base.
    if fragmentos>0 {
        let (primeiro,fim)=if q<=44 {(0,q-39)} else {(q-45,4)};
        brilho(t,p,62.,62.,0x00adff,130.,false);
        for i in 0..fragmentos {
            let ang=2.*PI*i as f32/7.-1.27;
            let (s,c)=ang.sin_cos();
            let escala=0.435*(0.65+0.28*((i*13) as f32).sin());
            let proj=|x:f32,y:f32| (p.0+escala*(x*c-y*s),p.1+escala*(x*s+y*c)*0.81);
            let mut a=p;
            for (k,(x,y)) in [(180.,-62.),(254.,-237.),(440.,-280.),(548.,-436.),(738.,-419.)].into_iter().take(fim as usize).enumerate() {
                let b=proj(x*0.8,y*0.5);
                if k<primeiro as usize {a=b;continue;}
                raio(t,a,b,2.4-k as f32*0.38,true);
                if k==1 || k==3 {
                    let d=proj(x*0.8+44.,y*0.5+49.);
                    raio(t,b,d,0.63,true);
                    raio(t,d,proj(x*0.8+115.,y*0.5+25.),0.42,true);
                }
                a=b;
            }
        }
        brilho(t,p,20.,20.,0xffffff,249.,false);
    }
}
