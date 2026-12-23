//! Rnd Spd Toss (EFE 310). A trajetória é fixada no lançamento.
//! O desenho, a escolha inicial de mira e a caixa de contato são independentes.
use super::*;

// SLUS +0x92480. A API 19 usa truncamento e a de direção do ator usa
// arredondamento. Em 260 dos 512 rumos as duas tabelas divergem.
const QUARTO: [i32;129] = [0,50,100,150,200,251,301,351,401,451,501,551,601,650,700,749,799,848,897,946,995,1043,1092,1140,1189,1237,1284,1332,1379,1427,1474,1520,1567,1613,1659,1705,1751,1796,1841,1886,1930,1975,2018,2062,2105,2148,2191,2233,2275,2317,2358,2399,2439,2480,2519,2559,2598,2637,2675,2713,2750,2787,2824,2860,2896,2931,2966,3000,3034,3068,3101,3134,3166,3197,3229,3259,3289,3319,3348,3377,3405,3433,3460,3487,3513,3538,3563,3588,3612,3635,3658,3680,3702,3723,3744,3764,3784,3803,3821,3839,3856,3873,3889,3904,3919,3933,3947,3960,3973,3985,3996,4007,4017,4026,4035,4043,4051,4058,4065,4071,4076,4080,4084,4088,4091,4093,4094,4095,4096];
fn seno(a:i32)->i32 {
    let n=(a&255) as usize;
    QUARTO[n.min(256-n)] * if a&256==0 {1} else {-1}
}
pub(super) type V3=[i32;3];
#[derive(Default,Debug,Clone,Copy)]
pub(super) struct Globo {
    pub pos:V3,
    pub passo:V3,
    pub fim:Option<u32>,
    pub vitima:Option<usize>,
}
impl Globo {
    fn novo([x,y,z]:V3,[ax,az]:[i32;2])->Self {
        // BTL +18A5C recebe os componentes na ordem inversa.
        let yaw=1024-reacao::angulo((az-z) as f32,(ax-x) as f32);
        let [dx,dz]=reacao::girar(0,-1040,yaw);
        Self{pos:[x,y,z],passo:[dx>>15,-(y/19),dz>>15],..Default::default()}
    }
    fn toca(&self,c:Corpo,volume:[i32;3])->bool {
        let r=c.raio/2;
        let h=c.altura/2;
        (self.pos[0]-c.p.0.round() as i32).abs() <= volume[0]+r
            && (self.pos[1]+h).abs() <= volume[1]+h
            && (self.pos[2]-c.p.1.round() as i32).abs() <= volume[2]+r
    }
}
#[derive(Default)]
pub(super) struct Rajada {
    pub carga:Option<(V3,i32)>,
    pub bolas:Vec<Globo>,
    pub idade:i32,
    pub ultimo_quadro:u32,
}
impl Rajada {
    pub(super) fn origem(ator:u32,pe:P,q:i32,rumo:i32)->V3 {
        let (x,y,z)=origem_toss::origem(ator as usize,q,rumo).unwrap();
        [pe.0.round() as i32+x,y,pe.1.round() as i32+z]
    }
    pub(super) fn preparar(&mut self,q:i32,pos:V3,sorte:&mut u32) {
        self.carga=Some((pos,q));
        // As partículas do preparo também consomem sorteios do efeito.
        let chamadas=match q {
            6=>8,7..=11=>4,12=>16,13..=17=>10,18=>22,19..=23=>14,
            24=>28,25..=29=>18,30=>30,31..=35=>20,_=>0,
        };
        for _ in 0..chamadas {aleatorio_efeito(sorte,32768);}
    }
    pub(super) fn lancar(&mut self,o:V3,ordem:&[usize],corpos:&[Corpo;4],sorte:&mut u32) {
        self.carga=None;
        self.idade=0;
        self.bolas.clear();
        let setor=512/(5-ordem.len() as i32);
        for j in 0..5 {
            let destino=if let Some(&k)=ordem.get(j) {
                // API 0E lê a matriz pronta antes do passo atual.
                let p=corpos[k].anterior.unwrap_or(corpos[k].p);
                [p.0.round() as i32,p.1.round() as i32]
            } else {
                let a=(j-ordem.len()) as i32*setor+aleatorio_efeito(sorte,setor);
                let r=400+aleatorio_efeito(sorte,700);
                [o[0]+((r*seno(a))>>12),o[2]+((r*seno(128-a))>>12)]
            };
            self.bolas.push(Globo::novo([o[0],o[1]-80*j as i32,o[2]],destino));
        }
        for _ in 0..10 {aleatorio_efeito(sorte,32768);}
    }
    // No ciclo 36 já há deslocamento e contato. Em 55, só pouso.
    pub(super) fn avancar(&mut self,quadro:u32,ordem:&[usize],corpos:&[Corpo;4],perfil:&Perfil)->(u8,bool) {
        if self.bolas.is_empty(){return (0,true);}
        self.ultimo_quadro=quadro;
        self.idade+=1;
        let mut mask=0;
        for b in &mut self.bolas {
            if b.fim.is_some(){continue;}
            if self.idade>perfil.contato[1] {
                b.pos[1]=0;
                b.fim=Some(quadro);
                continue;
            }
            for a in 0..3 {b.pos[a]+=b.passo[a];}
            for &k in ordem {
                // A marca +53 continua durante a reação de dano (40/41).
                // A guarda 37 pode liberar a entidade para outra bola.
                if mask & (1<<k)!=0 || corpos[k].invulneravel!=0 || corpos[k].reacao>0 {continue;}
                if b.toca(corpos[k],perfil.volume) {
                    mask|=1<<k;
                    b.fim=Some(quadro);
                    b.vitima=Some(k);
                    break;
                }
            }
        }
        (mask,self.bolas.iter().all(|b| b.fim.is_some()))
    }
}
