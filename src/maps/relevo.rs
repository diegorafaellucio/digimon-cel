//! Conversão do TFS em malha de relevo regular com cor por vértice.
//! A vista é ortográfica. Cada quadrado da grade se divide em duas faces.
//! Mantenha o índice original para corrigir luz e hora no motor.
use std::{fs, path::Path, io::Write};
type Cor=[f32;3];
fn lum(c:Cor)->f32 { c[0]*0.285+c[1]*0.585+c[2]*0.13 }
fn mistura(a:Cor,b:Cor,v:f32)->Cor{
    let t=v.clamp(0.,1.);
    [0,1,2].map(|k|a[k]+t*(b[k]-a[k]))
}
fn smooth(x:f32)->f32{let a=x.clamp(0.,1.); a*a*(3.-2.*a)}
fn distancia(a:Cor,b:Cor)->f32{
    let d=[0,1,2].map(|k|a[k]-b[k]);
    d[0]*d[0]+d[1]*d[1]+d[2]*d[2]
}
// A difusão para na borda entre materiais de cor ou valor distintos.
fn difusao(src:&[Cor],w:usize,h:usize,p:usize,k:f32)->Vec<Cor>{
    let mut dst=src.to_vec();
    for y in 2..h-2{
        for x in 2..w-2{
            let i=y*w+x;
            let a=src[i];
            let mut t=1.;
            let mut c=a;
            for (j,v) in [(i-p,0.96),(i+p,0.96),(i-p*2,0.46),(i+p*2,0.46)] {
                let b=src[j];let d=distancia(a,b)/k;
                let peso=v/(1.+d*d);
                t+=peso;
                for n in 0..3{c[n]+=b[n]*peso}
            }
            dst[i]=c.map(|a|a/t)
        }
    }
    dst
}
fn processar(nome:&str){
    let raw=fs::read(format!("{nome}.raw")).unwrap();
    let w=u16::from_le_bytes([raw[0],raw[1]]) as usize;
    let h=u16::from_le_bytes([raw[2],raw[3]]) as usize;
    let pal=raw[4] as usize;
    let cores:Vec<Cor>=raw[8..520].chunks_exact(2).map(|q|{
        let v=u16::from_le_bytes([q[0],q[1]]);
        [0,5,10].map(|s|((v>>s)&31) as f32 * (255./31.))
    }).collect();
    let ids=&raw[8+512*pal..];
    assert_eq!(ids.len(),w*h);
    let orig:Vec<_>=ids.iter().map(|&i|cores[i as usize]).collect();
    let mut base=orig.clone();
    let industrial=nome.starts_with("FACT")||nome.starts_with("MGEN")||nome.starts_with("GOMI");
    let frio=nome.starts_with("FRZL")||nome.starts_with("ICSA");
    let natural=pal>=3 && !industrial && !frio;
    for k in [4500.,1800.] {
        base=difusao(&difusao(&base,w,h,1,k),w,h,w,k)
    }
    for (i,p) in base.iter_mut().enumerate(){
        let original=orig[i];
        let contorno=smooth((lum(original)-lum(*p)).abs()/36.);
        let [r,g,b]=*p;
        let grama=natural && g>r+7. && g>b+10.;
        let a=if grama{0.038}else if industrial{0.23}else{0.14};
        *p=mistura(*p,original,a+contorno*if grama{0.05}else{0.24});
    }
    let mut amplo=base.clone();
    for d in [1usize,2,4,8]{
        let mut q=amplo.clone();
        for y in d..h-d{
            for x in d..w-d{
                let i=y*w+x;
                for k in 0..3{
                    q[i][k]=(amplo[i][k]*4.+amplo[i+d][k]+amplo[i-d][k]+amplo[i+d*w][k]+amplo[i-d*w][k])*0.125
                }
            }
        }
        amplo=q;
    }
    let mut vertices=Vec::with_capacity(w*h*5+524);
    vertices.extend(b"CEL3");
    vertices.extend(&raw[..4]);
    vertices.extend(&raw[8..520]);
    let mut ref_img=Vec::new();
    for y in 0..h {
        for x in 0..w{
            let i=y*w+x;
            let [r,g,b]=base[i];
            let v=lum(base[i]);
            let media=lum(amplo[i]);
            let borda=(v-media).abs();
            let u=x as f32;
            let t=y as f32;
            let ondas=(0.089*u+0.131*t).cos()+(0.124*u-0.055*t).sin()*0.9+
              (0.021*u+0.027*t).sin()*1.15+0.45*(0.32*u-0.51*t).cos();
            let folhas=if natural {smooth(((g-r+1.).min(g-b-3.)+2.)*0.066)*smooth((v-9.)/28.)}else{0.};
            let agua=if natural{smooth((b-r-15.)/32.)*smooth((g-r-7.)/22.)}else{0.};
            let esc=if industrial{25.}else{29.};
            let l=v+ondas*(1.2+folhas*3.5)+(v-media)*0.14;
            let j=l/esc;
            let luz=esc*(j.floor()+smooth((j.fract()-0.36)*3.6));
            let l=0.53*l+0.47*luz;
            let sombra=1.-smooth((l-18.)/121.);
            let calor=smooth((r-b+3.)/61.);
            let mut c=[l*1.065+(r-v)*1.24+9.+calor*10.,
                       l*1.025+(g-v)*1.21+10.+4.*sombra,
                       l*0.953+(b-v)*1.14+13.+16.*sombra-4.*calor];
            if industrial {
                c=mistura(c,[l*1.12+(r-v)*1.36,l*1.02+7.+(g-v)*1.2,l*0.88+31.+(b-v)*1.24],0.61);
            }
            if frio {
                c=mistura(c,[l*1.04-17.,l*0.99+4.,l*0.86+48.],0.51*smooth((b+24.-r)/28.));
            }
            if folhas>0.{
                let mut arvore=[13.,39.,55.];
                for (q,pig) in [(22.,[18.,68.,67.]),(41.,[25.,99.,72.]),(60.,[50.,129.,73.]),
                    (79.,[88.,160.,76.]),(99.,[123.,184.,75.]),(118.,[166.,205.,83.]),
                    (139.,[192.,224.,98.]),(165.,[217.,233.,129.]),(198.,[253.,241.,151.])]{
                    arvore=mistura(arvore,pig,smooth((l-q+6.)/12.))
                }
                c=mistura(c,arvore,folhas*0.71)
            }
            if agua>0.{
                c=mistura(c,[l*0.56-9.,l*1.27+20.,l*1.19+35.],agua*0.68)
            }
            let z=(91.+media*0.29+(v-media).clamp(-45.,45.)*0.65+
                (folhas*3.5+0.38)*ondas+folhas*8.-agua*12.).clamp(1.,254.);
            c=mistura([1.,3.,9.],c,smooth(v/18.));
            if borda>14. && v<media{
                c=mistura(c,[14.,18.,41.],smooth((borda-14.)/45.)*0.48)
            }
            vertices.extend(c.map(|q|q.clamp(0.,255.) as u8));
            vertices.push(z as u8);
            vertices.push(ids[i]);
            ref_img.extend(orig[i].map(|q|q as u8));
        }
    }
    fs::create_dir_all("mapas").unwrap();
    fs::write(format!("mapas/{nome}.cel"),vertices).unwrap();
    if Path::new("amostras").exists(){
        let mut img=fs::File::create(format!("amostras/{nome}.ppm")).unwrap();
        write!(img,"P6\n{w} {h}\n255\n").unwrap();
        img.write_all(&ref_img).unwrap();
    }
}
fn main(){
    let txt=fs::read_to_string("lista.txt").unwrap();
    let lista:Vec<_>=txt.lines().collect();
    std::thread::scope(|s|for k in 0..8{
        let lista=&lista;
        s.spawn(move|| for nome in lista.iter().skip(k).step_by(8){processar(nome)});
    });
    println!("Processados {} cenários",lista.len());
}
