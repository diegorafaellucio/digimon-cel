//! Voo de Wind Cutter 13, efeito 269 da edição USA.
//! Recebe posições absolutas do mundo, Y positivo para baixo. A mira de
//! cada ciclo só muda o passo seguinte. O render pode girar em separado.
use super::reacao::girar;

type V3 = [i32; 3];

// SLUS 8011b960 contém 1025 entradas. Guarda as diferenças de 1 bit,
// distintas dos 512 ângulos usados para orientar a marcha.
const ATAN: [u16; 1025] = {
    let aumentos: [u64; 16] = [
        0xb6b6b6d6dadb5b6b,
        0x6b6b6d6d6dadadb5,
        0xad6d6d6b6b6b6b6b,
        0xad6b6b5ad6b6b5ad,
        0xb5ab5ad5ad6b5ab5,
        0x6ad56ad5ab56ad5a,
        0x6aab556aad55aad5,
        0x55555556aaaad555,
        0x5555552aaaaaaad5,
        0x52aa95552aaaa555,
        0xa54a954aa554aa55,
        0xa52a52952a52a54a,
        0x529294a525294a94,
        0x9292524a4a4a4a52,
        0x4924925249252494,
        0x4492492492492492,
    ];
    let mut a = [0; 1025];
    let mut i = 0;
    while i < 1024 {
        a[i + 1] = a[i] + ((aumentos[i / 64] >> (i % 64)) & 1) as u16;
        i += 1;
    }
    a
};

fn arco(x: i32, z: i32) -> i32 {
    let (ax, az) = (x.unsigned_abs(), z.unsigned_abs());
    if ax | az == 0 {
        return 0;
    }
    let mut a = i32::from(ATAN[((ax.min(az) << 10) / ax.max(az)) as usize]);
    if ax >= az {
        a = 1024 - a;
    }
    if z < 0 {
        a = 2048 - a;
    }
    if x < 0 {
        a = -a;
    }
    ((a + 2048) & 4095) - 2048
}

// SLUS 800e4300. O índice da semente é o quadrado normalizado.
// Para números maiores que um byte a rotina faz duas iterações inteiras.
fn horizontal(x: i32, z: i32) -> i32 {
    let (x, z) = (x.unsigned_abs(), z.unsigned_abs());
    let b = 17_u32.saturating_sub((x + z).leading_zeros());
    let n = (x >> b).pow(2) + (z >> b).pow(2);
    let k = 25_u32.saturating_sub(n.leading_zeros()) >> 1;
    let mut v = (n >> (2 * k)).isqrt() << k;
    if n >= 256 {
        v = (v + n / v) >> 1;
        v = (v + n / v) >> 1;
    }
    (v << b) as i32
}

fn direcao([x, y, z]: V3, [a, b, c]: V3) -> (i32, i32) {
    (-arco(b - y, horizontal(a - x, c - z)), arco(a - x, c - z))
}

// Rotação da coluna +Z por pitch e rumo. Aplicar >> aritmético
// em vez de divisão que trunca em direção a zero.
fn passo_q12(pitch: i32, rumo: i32) -> V3 {
    let [s, c] = girar(0, 1, pitch);
    let [x, z] = girar(0, c, rumo);
    [x >> 17, -s >> 5, z >> 17]
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Vento {
    pub pos: V3,
    pub velocidade: V3,
    pub pitch: i32,
    pub rumo: i32,
    pub idade: i32,
    pub sobra: i32,
    // Interseções geométricas no último passo, inclusive marcas.
    pub cobertura: u8,
}

impl Vento {
    /// No ciclo 14 passar o ponto Q12 da junta já somado aos pés. A
    /// correção de Y reproduz EFE +0740..+0796 antes de armar o filho.
    pub(super) fn novo([x, y, z]: V3, osso: V3) -> Self {
        let pos = [x, y - 1, z];
        let (pitch, rumo) = direcao(pos, osso);
        Self {
            pos,
            velocidade: [0; 3],
            pitch,
            rumo,
            idade: 1,
            sobra: 0,
            cobertura: 0,
        }
    }

    pub(super) fn fim(&self) -> bool {
        self.idade < 0
    }

    /// Medidas integrais do SLUS 8012cecc + 52*id. A outra metade da
    /// caixa está centrada acima dos pés. Os três limites são inclusivos.
    pub(super) fn toca(pos: V3, pe: V3, raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 160 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 50 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 160 + (raio >> 1)
    }

    /// Um passo por ciclo a partir do 15, mesmo se o autor sofrer dano.
    /// 'caixas' devolve os bits das entidades sobrepostas em ordem de
    /// slot, excluindo só o autor. Conta inclusive aliados e marcados.
    /// O retorno é um bit único para a fila, ou zero se não houver.
    pub(super) fn passo(&mut self, osso: V3, marcados: u8, caixas: impl FnOnce(V3) -> u8) -> u8 {
        self.cobertura = 0;
        if self.fim() {
            return 0;
        }
        self.idade += 1;
        let freando = self.sobra != 0;
        self.velocidade = if freando {
            self.velocidade.map(|v| v - (v >> 3))
        } else {
            passo_q12(self.pitch, self.rumo)
        };
        for (p, v) in self.pos.iter_mut().zip(self.velocidade) {
            *p += v;
        }
        if freando {
            self.sobra -= 1;
            if self.sobra == 0 {
                self.idade = -1;
            }
            return 0;
        }
        if self.idade < 60 {
            self.cobertura = caixas(self.pos);
            if self.cobertura == 0 {
                (self.pitch, self.rumo) = direcao(self.pos, osso);
                return 0;
            }
        }
        self.sobra = 10;
        let livres = self.cobertura & !marcados;
        livres & livres.wrapping_neg()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn marcas_e_intercepcao_em_grupo() {
        let mut v = Vento::novo([1400, -248, 1298], [700, -98, 1300]);
        assert_eq!(v.pos, [1400, -249, 1298]);
        assert_eq!((v.pitch, v.rumo), (-138, -1022));
        assert_eq!(v.passo([0; 3], 4, |_| 12), 8);
        for _ in 0..10 {
            assert_eq!(v.passo([0; 3], 0, |_| panic!()), 0);
        }
        assert!(v.fim());
        let mut v = Vento::novo([0; 3], [0; 3]);
        assert_eq!(v.passo([0; 3], 12, |_| 12), 0);
        assert_eq!(v.sobra, 10);
    }

    #[test]
    fn caixa_de_agumon_inclusiva() {
        let origem = [0; 3];
        assert!(Vento::toca([220, 50, -220], origem, 120, 250));
        assert!(Vento::toca([220, -300, -220], origem, 120, 250));
        for p in [[221, 0, 0], [0, 51, 0], [0, -301, 0], [0, 0, -221]] {
            assert!(!Vento::toca(p, origem, 120, 250));
        }
    }
}

use super::{Corpo, Duelo, EfeitoFisico, Pista, P, S, delta, origem_vento, reacao, aleatorio_efeito};

// Manter o voo separado do gesto. A área usa a ordem da tabela do mapa,
// que pode divergir da ordem em que os oponentes entraram no grupo.
pub(super) struct Rajada {
    inicio: u32,
    base: P,
    escala: f32,
    pub(super) disco: Option<Vento>,
    giro: i32,
    parou: Option<u32>,
    vitima: u8,
}
fn ciclos(q:u32, inicio:u32)->i32 {
    ((q-q/3).saturating_sub(inicio-inicio/3)) as i32
}
fn pes(c:Corpo)->V3 {
    let [x,z]=Pista::mundo_praca(c.p);
    [x,0,z]
}

impl Rajada {
    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, alvo:usize, vivos:u8)->(u8,bool) {
        if self.parou.is_some() {return (0,true);}
        if f.idade<14 {return (0,f.interrompido);}
        let a=corpos[autor];
        let c=corpos[alvo];
        let osso=c.postura.osso(c.especie,c.p,a.p);
        if f.idade==14 && !f.interrompido {
            let (dx,dz)=delta(a.p,c.p);
            let rumo=reacao::angulo(dx,dz);
            let (x,y,z)=origem_vento::origem(a.especie as usize,14,rumo).unwrap();
            let [px,_,pz]=pes(a);
            self.disco=Some(Vento::novo([px+x,y,pz+z],osso));
            f.vento_em_voo=true;
            return (0,false);
        }
        let Some(v)=self.disco.as_mut() else {return (0,true);};
        let mut ordem=[0,1,2,3];
        ordem.sort_unstable_by_key(|&k|(vivos&(1<<k)==0,corpos[k].indice_mapa,k));
        let posicoes=&ordem[..vivos.count_ones() as usize];
        let mut marcas=0;
        for (bit,&k) in posicoes.iter().enumerate() {
            if corpos[k].invulneravel>0 || corpos[k].reacao>0 {marcas|=1<<bit;}
        }
        self.giro=aleatorio_efeito(&mut f.sorte,129)-64;
        let bit=v.passo(osso,marcas,|p|{
            let mut mask=0;
            for (b,&k) in posicoes.iter().enumerate() {
                let alvo=corpos[k];
                if Vento::toca(p,pes(alvo),alvo.raio,alvo.altura) {mask|=1<<b;}
            }
            mask
        });
        if v.sobra==0 {return (0,false);}
        self.parou=Some(quadro);
        f.vento_em_voo=false;
        if bit==0 {return (0,true);}
        let k=ordem[bit.trailing_zeros() as usize];
        let [x0,z0]=Pista::mundo_praca((0.,0.));
        f.impacto[k]=Some(((v.pos[0]-x0) as f32,(v.pos[2]-z0) as f32));
        self.vitima=1<<k;
        f.som_do_vento=true;
        (self.vitima,true)
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_vento(&mut self) {
        let i=self.atacante();
        let c=self.pista.corpos[i];
        self.pista.ventos[i]=Some(Rajada{inicio:self.quadro,base:c.p,
            escala:c.raio as f32*35./4096.*S,disco:None,giro:0,parou:None,vitima:0});
    }
    pub(crate) fn carga_vento(&self,i:usize)->Option<(P,i32,f32)> {
        let r=self.pista.ventos[i].as_ref()?;
        let q=ciclos(self.quadro,r.inicio)+1;
        (q<=27).then(||(self.pista.apresentar(r.base),q,r.escala))
    }
    pub(crate) fn placa_vento(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=13 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let r=self.pista.ventos[autor].as_ref()?;
        let q=ciclos(self.quadro,r.parou?);
        (r.vitima&(1<<i)!=0 && (1..=12).contains(&q)).then_some(0.4+(q-1) as f32*0.035)
    }
    pub(crate) fn lamina_vento(&self,i:usize)->Option<(P,P,i32,f32,i32,i32)> {
        let r=self.pista.ventos[i].as_ref()?;
        let mut v=r.disco?;
        // Após tocar algo ou expirar, apenas o desenho avança. Usar uma
        // cópia impede que redesenhar uma tela altere a luta ou a sorte.
        if let Some(t)=r.parou {
            let n=ciclos(self.quadro,t);
            if n>=10 {return None;}
            for _ in 0..n {v.passo([0;3],0,|_|0);}
        }
        if v.fim() {return None;}
        let [x0,z0]=Pista::mundo_praca((0.,0.));
        let tela=|[x,y,z]:V3|{
            let (a,b)=self.pista.apresentar(((x-x0) as f32,(z-z0) as f32));
            (a,b+y as f32*S*0.8)
        };
        let antes=std::array::from_fn(|k|v.pos[k]-v.velocidade[k]);
        Some((tela(v.pos),tela(antes),v.idade,r.escala,r.giro,if v.sobra==0 {10} else {v.sobra}))
    }
}
