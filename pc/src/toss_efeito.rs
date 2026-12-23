//! EFEDAT 54 +1520. Perfil dos seis anéis e da ponta do TMD.
//! A silhueta gira em três dimensões. Luz em faixas, sombra nos sulcos
//! e amostragem 2x por eixo na pequena superfície de cada projétil.
use super::*;

const L:usize=112;
const N:usize=24;
#[derive(Clone,Copy,Default)]
struct Vertice { x:f32, y:f32, z:f32, luz:f32, espec:f32 }
fn modelo(t:&mut Tela,p:P,giro:f32,sentido:f32,largura:f32,altura:f32) {
    let mut prof=[f32::NEG_INFINITY;L*L];
    let mut cor=[0_u32;L*L];
    let (s,c)=giro.sin_cos();
    let (ss,cc)=sentido.sin_cos();
    let rot=|x:f32,y:f32,z:f32| {
        let (a,b)=(x*c-y*s,x*s+y*c);
        let (u,w)=(a*cc-z*ss,a*ss+z*cc);
        (u,0.91*b-0.415*w,0.415*b+0.91*w)
    };
    let mut prev=[Vertice::default();N];
    let perfil:[(f32,f32,f32);10]=[(0.,0.,1.),(0.,43.,0.76),(9.,52.,0.36),(16.,54.,0.),
        (30.,39.,-0.6),(38.,44.,0.1),(44.,43.,-0.35),(56.,23.,-0.62),(67.,26.,-0.27),(100.,0.,-0.74)];
    let mut face=|a:Vertice,b:Vertice,c:Vertice,faixa:usize| {
        let (u,v,w,h)=(b.x-a.x,b.y-a.y,c.x-a.x,c.y-a.y);
        let det=u*h-v*w;
        if det.abs()<0.001 {return;}
        let x0=a.x.min(b.x).min(c.x).floor().max(1.) as usize;
        let x1=(a.x.max(b.x).max(c.x).ceil() as usize).min(L-2);
        let y0=a.y.min(b.y).min(c.y).floor().max(1.) as usize;
        let y1=(a.y.max(b.y).max(c.y).ceil() as usize).min(L-2);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx,dy)=(x as f32-a.x,y as f32-a.y);
                let j=(dx*h-dy*w)/det;
                let k=(dy*u-dx*v)/det;
                let i=1.-j-k;
                if i< -0.001 || j< -0.001 || k< -0.001 {continue;}
                let z=a.z*i+b.z*j+c.z*k;
                let indice=y*L+x;
                if z<=prof[indice] {continue;}
                prof[indice]=z;
                let l=a.luz*i+b.luz*j+c.luz*k;
                let e=a.espec*i+b.espec*j+c.espec*k;
                let sulco=matches!(faixa,5|8);
                cor[indice]=if e>0.90 && !sulco {0xfff3ac}
                    else if sulco && l<0.43 {0x714016}
                    else if l>0.79 {0xffdc69} else if l>0.38 {0xdebd4a}
                    else if l>0.02 {0xc28d2c} else {0x915221};
            }
        }
    };
    for (i,(alt,r,ny)) in perfil.into_iter().enumerate() {
        let atual:[Vertice;N]=std::array::from_fn(|j|{
            let (sn,cs)=(2.*PI*j as f32/N as f32).sin_cos();
            let topo=if i==9 {1.} else {0.};
            let (x,y,z)=rot((r*cs+10.*topo)*largura,(43.-alt)*altura,(r*sn+4.*topo)*largura);
            let peso=(1.-ny*ny).sqrt();
            let (nx,ny,nz)=rot(peso*cs,ny,peso*sn);
            Vertice{x:55.5+x,y:55.5+y,z,
                luz:-0.52*nx-0.69*ny+0.5*nz,espec:-0.32*nx-0.5*ny+0.79*nz}
        });
        if i>0 {
            for j in 0..N {
                let k=(j+1)%N;
                face(prev[j],prev[k],atual[k],i);
                face(prev[j],atual[k],atual[j],i);
            }
        }
        prev=atual;
    }
    for y in 1..L/2-1 {
        let py=p.1.round() as i32+y as i32-28;
        if !(0..647).contains(&py){continue;}
        for x in 1..L/2-1 {
            let px=p.0.round() as i32+x as i32-28;
            if !(30..1251).contains(&px){continue;}
            let idx=py as usize*W+px as usize;
            let atual=t.px[idx];
            let pixel=|i:usize| if cor[i]!=0 {cor[i]} else if cor[i-2]|cor[i+2]|cor[i-2*L]|cor[i+2*L]!=0 {0x562c1a} else {atual};
            let i=2*y*L+2*x;
            let a=pixel(i);let b=pixel(i+1);let c=pixel(i+L);let d=pixel(i+L+1);
            if a==atual && b==a && c==a && d==a {continue;}
            let media=|m:u32| (((a&m)+(b&m)+(c&m)+(d&m))>>2)&m;
            t.px[idx]=media(0xff00ff)|media(0xff00);
        }
    }
}

pub(super) fn desenhar(t:&mut Tela,p:P,antes:P,piso:P,idade:i32,fim:i32,k:i32) {
    if p.0< -90. || p.0>1370. || p.1< -80. || p.1>765. {return;}
    let c=(p.0,p.1-13.);
    if fim>0 {
        let q=fim as f32/9.;
        let r=12.+q.sqrt()*25.;
        for k in 0..8 {
            let (s,a)=(k as f32*PI/4.+0.25).sin_cos();
            let ponto=|l:f32| (c.0+r*l*a,c.1+r*l*s*0.74+13.*q*q);
            risco(t,ponto(0.44+0.5*q),ponto(1.),3.2*(1.-q)+0.6,0x85501d,225.*(1.-q));
            brilho(t,ponto(0.86),4.5*(1.-q),3.8*(1.-q),0xffcf5d,240.,true);
        }
        brilho(t,c,r,r*0.74,0xffed89,187.*(1.-q),false);
        return;
    }
    if idade<0 {
        // Rotina +8B8. Uma forma nova a cada cinco ciclos.
        let i=(-idade).min(7) as usize;
        let escala=|v:i32| ((v*(110-8*k))/100) as f32 * 0.63 / 4096.;
        let sx=escala([2457,1638,1228,1638,3481,4710,3891,4096][i]);
        let sy=escala([3276,5734,6553,5734,3481,4096,4382,4096][i]);
        modelo(t,(p.0,p.1-21.*sy),0.,0.,sx,sy);
        return;
    }
    let (dx,dy)=(p.0-antes.0,p.1-antes.1);
    let dir=dx.atan2(dy);
    let d=dx.hypot(dy).max(1.);
    let (u,v)=(dx/d,dy/d);
    if (30.0..1251.).contains(&piso.0) && (0.0..647.).contains(&piso.1) {
        brilho(t,piso,15.,6.,0x251320,80.,false);
    }
    for lado in [-1.,1.] {
        let cauda=|z:f32|(c.0-u*z+v*lado*7.,c.1-v*z-u*lado*7.);
        risco(t,cauda(8.),cauda(d.min(55.)*0.9),1.6,0xffdf68,180.);
    }
    if idade>=5 {
        let n=idade%5;
        let r=6.-n as f32;
        brilho(t,(c.0-dx*(n+1) as f32,c.1-dy*(n+1) as f32),r,r,0x79401e,165.,true);
    }
    modelo(t,c,-(idade as f32)*341.*(2.*PI/4096.),dir,0.63,0.63);
}

// Lotes de partículas do EFE +D40. A posição é apenas visual.
pub(super) fn poeira(t:&mut Tela,p:P,q:i32) {
    for (j,n) in [2,3,4,5,5].into_iter().enumerate() {
        let dt=q-6-6*j as i32;
        if !(0..12).contains(&dt) {continue;}
        for i in 0..n {
            let a=(i*12+j*3) as f32*0.71+dt as f32*0.29;
            let r=5.+(dt as f32*0.65).min(3.);
            let ponto=(p.0+a.sin()*(12.+dt as f32),p.1-24.*j as f32-4.*dt as f32+a.cos()*4.);
            let luz=1.-dt as f32/12.;
            brilho(t,ponto,r*1.3,r,0x59341d,168.*luz,false);
            brilho(t,(ponto.0+1.,ponto.1-2.),r*0.6,r*0.7,0xe0a84d,145.*luz,false);
        }
    }
}
