//! Prominence Beam (1, EFE 257). A ponta testa antes do avanço.
//! Depois de parar, o raio ainda encolhe até consumir o próprio comprimento.
use super::reacao::girar;

type Ponto = [i32; 3];

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Feixe {
    pub pos: Ponto,
    pub velocidade: Ponto,
    pub rumo: i32,
    pub idade: i32,
    /// Bit da primeira e única vítima, mantido inclusive durante a retração.
    pub vitima: u8,
    /// Primeiro ciclo em que a ponta para, por contato ou por tempo.
    pub parada: Option<i32>,
    /// Primeiro ciclo sem desenho. Antes do disparo, idade e comprimento são zero.
    pub fim: Option<i32>,
    /// Registro +40 do filho, pode ficar negativo somente no encerramento.
    pub comprimento: i32,
    /// Escala Z da última apresentação (+36 após o fator de 80%).
    pub escala: i32,
}

impl Feixe {
    /// BTL_REL API 06. Raio e altura são as dimensões inteiras da ficha.
    pub(super) fn toca(pos: Ponto, pe: Ponto, raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 120 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 720 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 120 + (raio >> 1)
    }

    /// Uma chamada por ciclo, q1 no primeiro quadro do clipe. Em q28, passar
    /// a junta mundial e o rumo desse quadro se o autor ainda estiver atacando.
    /// A partir daí o raio caminha sozinho. caixas(p) devolve todos os alvos
    /// ativos exceto o autor em ordem de entidade. Retorna só o novo contato.
    pub(super) fn passo(
        &mut self,
        q: i32,
        origem: Option<(Ponto, i32)>,
        marcados: u8,
        mut caixas: impl FnMut(Ponto) -> u8,
    ) -> u8 {
        if self.fim.is_some() || q < 28 {
            return 0;
        }
        if q == 28 {
            let Some((pos, rumo)) = origem else {
                return 0;
            };
            self.pos = pos;
            self.rumo = rumo;
            // +1126 e +1128..+114B. Rotação Q12 seguida de três
            // deslocamentos de bit, preservando o sinal também nas diagonais.
            let [x, z] = girar(0, -688, rumo);
            self.velocidade = [x >> 15, 0, z >> 15];
        } else if self.idade == 0 {
            return 0;
        }
        self.idade += 1;
        let mut novo = 0;
        if self.parada.is_none() {
            if self.idade > 30 {
                self.parada = Some(q);
            } else {
                let livres = caixas(self.pos) & !marcados;
                if livres != 0 {
                    novo = livres & livres.wrapping_neg();
                    self.vitima = novo;
                    self.parada = Some(q);
                }
            }
        }
        if self.parada.is_some() {
            self.comprimento -= 86;
            if self.comprimento <= 0 {
                self.fim = Some(q);
                return novo;
            }
        } else {
            self.pos[0] += self.velocidade[0];
            self.pos[2] += self.velocidade[2];
            self.comprimento = (self.comprimento + 86).min(1000);
        }
        // +11D6 e +120A. Duas divisões inteiras, uma por fase do efeito.
        self.escala = self.comprimento * 2060 / 1000 * 80 / 100;
        novo
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const GREY: Option<(Ponto, i32)> = Some(([1358, -183, 1298], 1025));

    #[test]
    fn greymon_testa_antes_do_avanco_e_some_em_zero() {
        let mut f = Feixe::default();
        for q in 28..=37 {
            let bit = f.passo(q, if q == 28 { GREY } else { None }, 0, |p| {
                assert!(q <= 33);
                if Feixe::toca(p, [800, 0, 1300], 120, 250) {
                    2
                } else {
                    0
                }
            });
            assert_eq!(bit, if q == 33 { 2 } else { 0 });
            if q >= 32 {
                assert_eq!(f.pos, [928, -183, 1298]);
            }
            assert_eq!(f.comprimento, 86 * (q - 27).min(37 - q));
            assert_eq!(f.fim, (q == 37).then_some(37));
        }
        assert_eq!((f.vitima, f.parada, f.escala), (2, Some(33), 141));
    }

    #[test]
    fn greymon_limite_de_trinta_testes_e_retracao_ate_negativo() {
        let mut f = Feixe::default();
        let mut testes = 0;
        for q in 28..=70 {
            let bit = f.passo(q, if q == 28 { GREY } else { None }, 0, |_| {
                testes += 1;
                assert!(q <= 57);
                0
            });
            assert_eq!(bit, 0);
            if q >= 57 {
                assert_eq!(f.pos, [-1222, -183, 1298]);
            }
            if q == 57 {
                assert_eq!((f.comprimento, f.escala), (1000, 1648));
            }
            if q == 68 {
                assert_eq!((f.comprimento, f.escala), (54, 88));
            }
            assert_eq!(f.fim, (q >= 69).then_some(69));
        }
        assert_eq!((testes, f.parada, f.comprimento), (30, Some(58), -32));
    }

    #[test]
    fn grupo_no_nascimento_e_prioridade_da_marca() {
        for (marca, vitima) in [(0, 4), (4, 8), (12, 0)] {
            let mut f = Feixe::default();
            let origem = Some(([-204, -183, -1038], 2363));
            let novo = f.passo(28, origem, marca, |_| 12);
            assert_eq!(novo, vitima);
            if novo != 0 {
                assert_eq!(f.pos, [-204, -183, -1038]);
                assert_eq!((f.comprimento, f.parada, f.fim), (-86, Some(28), Some(28)));
                assert_eq!(f.passo(29, None, 0, |_| panic!()), 0);
            } else {
                assert_eq!(f.pos, [-165, -183, -962]);
                assert_eq!(f.passo(29, None, 0, |_| 12), 4);
                assert_eq!((f.fim, f.comprimento), (Some(29), 0));
            }
        }
    }

    #[test]
    fn sem_lancamento_se_interrompido_antes() {
        let mut f = Feixe::default();
        for q in 1..=69 {
            assert_eq!(f.passo(q, None, 0, |_| panic!()), 0);
        }
        assert_eq!((f.idade, f.fim, f.vitima), (0, None, 0));
    }
}


use super::{Pista, Corpo, Duelo, EfeitoFisico, P, S, delta, reacao, origem_feixe};

// A junta acompanha a orientação herdada. A API 58 só muda a direção
// depois da leitura, até q27. Em q28 a ponta segue por conta própria.
#[derive(Default)]
pub(super) struct Lancamento {
    pub(super) tiro: Feixe,
    carga: Vec<Ponto>,
    pub(super) rumo: i32,
    aros: Vec<(u32,Ponto)>,
    contato: Option<(u32,usize)>,
}

fn pe(c: Corpo) -> Ponto {
    let [x,z] = Pista::mundo_praca(c.p);
    [x,0,z]
}
fn tela(pista: &Pista, [x,y,z]: Ponto) -> P {
    let [x0,z0] = Pista::mundo_praca((0.,0.));
    let (a,b) = pista.apresentar(((x-x0) as f32,(z-z0) as f32));
    (a,b+y as f32*S*0.8)
}
fn ciclos(q:u32, inicio:u32) -> i32 {
    ((q-q/3).saturating_sub(inicio-inicio/3)) as i32
}

impl Lancamento {
    fn guardar(&mut self, q:i32, autor:Corpo, alvo:Corpo) -> Ponto {
        let [px,_,pz]=pe(autor);
        let (x,y,z)=origem_feixe::origem(autor.especie as usize,q,self.rumo).unwrap();
        let p=[px+x,y,pz+z];
        if q<28 {
            self.carga.push(p);
            let (dx,dz)=delta(autor.p,alvo.p);
            self.rumo=reacao::angulo(dx,dz);
        }
        p
    }

    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, alvo:usize, vivos:u8) -> (u8,bool) {
        let q=f.idade;
        if q<28 {
            if !f.interrompido {self.guardar(q,corpos[autor],corpos[alvo]);}
            return (0,f.interrompido);
        }
        let origem=if q==28 && !f.interrompido {
            Some((self.guardar(q,corpos[autor],corpos[alvo]),self.rumo))
        } else {None};
        if self.tiro.fim.is_some() || (origem.is_none() && self.tiro.idade==0) {
            return (0,true);
        }
        let anterior=self.tiro.pos;
        let mut ids=[0,1,2,3];
        ids.sort_unstable_by_key(|&k|(vivos&(1<<k)==0,corpos[k].indice_mapa,k));
        let slots=&ids[..vivos.count_ones() as usize];
        let mut protegidos=0;
        for (i,&k) in slots.iter().enumerate() {
            let c=corpos[k];
            if c.invulneravel>0 || c.reacao>0 {protegidos|=1<<i;}
        }
        let contato=self.tiro.passo(q,origem,protegidos,|p|{
            let mut mask=0;
            for (i,&k) in slots.iter().enumerate() {
                let c=corpos[k];
                if Feixe::toca(p,pe(c),c.raio,c.altura) {mask|=1<<i;}
            }
            mask
        });
        f.feixe_em_voo=self.tiro.idade>0 && self.tiro.fim.is_none();
        if self.tiro.parada.is_none() && self.tiro.idade%2==0 {
            self.aros.push((quadro,anterior));
        }
        let fim=!f.feixe_em_voo;
        if contato==0 {return (0,fim);}
        let k=slots[contato.trailing_zeros() as usize];
        let [x0,z0]=Pista::mundo_praca((0.,0.));
        let [x,_,z]=self.tiro.pos;
        f.impacto[k]=Some(((x-x0) as f32,(z-z0) as f32));
        f.som_do_feixe=true;
        self.contato=Some((quadro,k));
        (1<<k,fim)
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_feixe(&mut self) {
        let i=self.atacante();
        let alvo=self.pista.disparo.unwrap().alvo;
        let (dx,dz)=delta(self.pista.corpos[i].p,self.pista.corpos[alvo].p);
        let mut r=Lancamento{rumo:reacao::angulo(dx,dz),carga:Vec::with_capacity(27),aros:Vec::with_capacity(15),..Default::default()};
        r.guardar(1,self.pista.corpos[i],self.pista.corpos[alvo]);
        self.pista.feixes[i]=Some(r);
    }

    pub(crate) fn carga_feixe(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        let q=match self.efeito_clipe(i) {
            Some((1,f)) if !f.interrompido && f.idade<28 => f.idade,
            _=>0,
        };
        self.pista.feixes[i].iter().flat_map(|r|r.carga.iter().enumerate())
            .filter_map(move |(n,&p)|{
                let idade=q-n as i32;
                (1..=8).contains(&idade).then(||(tela(&self.pista,p),n as i32+1,idade))
            })
    }

    pub(crate) fn ponta_feixe(&self,i:usize)->Option<(P,i32,i32,i32)> {
        let a=self.pista.feixes[i].as_ref()?.tiro;
        (a.idade>0 && a.fim.is_none()).then(||(tela(&self.pista,a.pos),a.rumo,a.idade,a.comprimento))
    }

    pub(crate) fn aros_feixe(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        self.pista.feixes[i].iter().flat_map(|r|r.aros.iter().rev().take(4)
            .map(move |&(q,p)|(q,p,r.tiro.rumo)))
            .filter_map(move |(q,p,rumo)|{
                let idade=ciclos(self.quadro,q)+1;
                (idade<=8).then(||(tela(&self.pista,p),rumo,idade))
            })
    }

    pub(crate) fn explosao_feixe(&self,i:usize)->Option<(P,i32)> {
        let r=self.pista.feixes[i].as_ref()?;
        let idade=ciclos(self.quadro,r.contato?.0)+1;
        (idade<=13).then(||(tela(&self.pista,r.tiro.pos),idade))
    }

    pub(crate) fn placa_feixe(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=1 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let (t,k)=self.pista.feixes[autor].as_ref()?.contato?;
        let n=ciclos(self.quadro,t);
        (k==i && (1..=12).contains(&n)).then_some(0.4+(n-1) as f32*0.035)
    }
}
