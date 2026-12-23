//! Ice Needle (19, EFE 275). Um único disparo retilíneo, com colisão após o passo.
use super::reacao::girar;

type Ponto = [i32; 3];

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Agulha {
    pub pos: Ponto,
    pub velocidade: Ponto,
    pub rumo: i32,
    pub idade: i32,
    pub fim: Option<i32>,
    /// Bit da única vítima. Permanece zero se o projétil expirar no ar.
    pub vitima: u8,
}

impl Agulha {
    /// O raio e a altura são as dimensões INTEIRAS da ficha do alvo.
    pub(super) fn toca(pos: Ponto, pe: Ponto, raio: i32, altura: i32) -> bool {
        (pos[0] - pe[0]).abs() <= 120 + (raio >> 1)
            && (pos[1] - pe[1] + (altura >> 1)).abs() <= 680 + (altura >> 1)
            && (pos[2] - pe[2]).abs() <= 120 + (raio >> 1)
    }

    /// Uma chamada por ciclo, q1 = início do clipe. Somente em q13 e se não
    /// interrompido, passar a junta mundial e o rumo guardados ao fim de q12.
    /// O projétil segue mesmo se o autor entrar em reação depois do lançamento.
    /// caixas(pos) devolve os bits de todos os corpos exceto o autor, inclusive
    /// aliados, em ordem de slot. marcados traz as proteções atuais, não históricas.
    pub(super) fn passo(
        &mut self,
        q: i32,
        origem: Option<(Ponto, i32)>,
        marcados: u8,
        mut caixas: impl FnMut(Ponto) -> u8,
    ) -> u8 {
        if self.fim.is_some() || q < 13 {
            return 0;
        }
        if q == 13 {
            let Some((pos, rumo)) = origem else {
                return 0;
            };
            self.pos = pos;
            self.rumo = rumo;
            // EFE +49C gira (0, 0, -920) em Q12 e depois desloca
            // aritmeticamente mais três bits, inclusive nos eixos negativos.
            let [x, z] = girar(0, -920, rumo);
            self.velocidade = [x >> 15, 0, z >> 15];
        } else if self.idade == 0 {
            return 0;
        }
        if q >= 33 {
            self.fim = Some(q);
            return 0;
        }
        self.idade += 1;
        self.pos[0] += self.velocidade[0];
        self.pos[2] += self.velocidade[2];
        let livres = caixas(self.pos) & !marcados;
        if livres != 0 {
            self.vitima = livres & livres.wrapping_neg();
            self.fim = Some(q);
            return self.vitima;
        }
        0
    }
}
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn frigimon_percorre_vinte_passos_mas_nao_testa_o_vigesimo_primeiro() {
        let mut a = Agulha::default();
        let o = ([1188, -200, 1299], 1025);
        for q in 13..=32 {
            assert_eq!(a.passo(q, (q == 13).then_some(o), 0, |_| 0), 0);
            assert_eq!(a.fim, None);
        }
        assert_eq!((a.idade, a.pos), (20, [-1112, -200, 1299]));
        assert_eq!(a.passo(33, None, 0, |_| panic!()), 0);
        assert_eq!((a.fim, a.vitima), (Some(33), 0));
    }

    #[test]
    fn primeiro_slot_livre_e_protecao() {
        let o = Some(([-212, -200, -933], 2382));
        for (marca, alvo) in [(0u8, 4u8), (4, 8), (12, 0)] {
            let mut a = Agulha::default();
            assert_eq!(a.passo(13, o, 0, |_| 0), 0);
            assert_eq!(a.passo(14, None, marca, |_| 12), alvo);
            assert_eq!(a.pos, [-100, -200, -733]);
            if alvo == 0 {
                assert_eq!(a.passo(15, None, 0, |_| 4), 4);
            } else {
                assert_eq!(a.passo(15, None, 0, |_| panic!()), 0);
                assert_eq!((a.fim, a.vitima), (Some(14), alvo));
            }
        }
    }

    #[test]
    fn caixa_inclusiva_do_agumon() {
        let colide = |x, y, z| Agulha::toca([843, -200, 1299], [843 + x, y, 1299 + z], 120, 250);
        assert!(colide(180, 730, 180));
        assert!(colide(-180, -880, -180));
        assert!(!colide(181, 0, 180));
        assert!(!colide(180, 0, 181));
        assert!(!colide(0, 731, 0));
        assert!(!colide(0, -881, 0));
    }
}

use super::{Pista, Corpo, Duelo, EfeitoFisico, P, S, delta, reacao, origem_agulha};

// A raiz só vive até o ciclo 12. O tiro e o rastro continuam mesmo
// depois de uma interrupção ou da saída do clipe do atacante.
#[derive(Default)]
pub(super) struct Lancamento {
    pub(super) tiro: Agulha,
    carga: Vec<Ponto>,
    rumo: i32,
    passos: Vec<(u32,Ponto,i32)>,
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
    fn guardar(&mut self, q:i32, autor:Corpo, alvo:Corpo) {
        let (dx,dz)=delta(autor.p,alvo.p);
        self.rumo=reacao::angulo(dx,dz);
        let [px,_,pz]=pe(autor);
        let (x,y,z)=origem_agulha::origem(autor.especie as usize,q,self.rumo).unwrap();
        self.carga.push([px+x,y,pz+z]);
    }

    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, alvo:usize, vivos:u8) -> (u8,bool) {
        let q=f.idade;
        if q<=12 {
            if !f.interrompido {self.guardar(q,corpos[autor],corpos[alvo]);}
            return (0,f.interrompido);
        }
        // A junta e os pés do fim de q12 são anteriores à passada de q13.
        let origem=if q==13 && !f.interrompido {
            self.carga.get(11).map(|&p|(p,self.rumo))
        } else {None};
        if self.tiro.fim.is_some() || (origem.is_none() && self.tiro.idade==0) {
            return (0,true);
        }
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
                if Agulha::toca(p,pe(c),c.raio,c.altura) {mask|=1<<i;}
            }
            mask
        });
        f.agulha_em_voo=self.tiro.idade>0 && self.tiro.fim.is_none();
        if f.agulha_em_voo {
            self.passos.push((quadro,self.tiro.pos,self.tiro.idade));
            return (0,false);
        }
        if contato==0 {return (0,true);}
        let k=slots[contato.trailing_zeros() as usize];
        let [x0,z0]=Pista::mundo_praca((0.,0.));
        let [x,_,z]=self.tiro.pos;
        f.impacto[k]=Some(((x-x0) as f32,(z-z0) as f32));
        f.som_da_agulha=true;
        self.contato=Some((quadro,k));
        (1<<k,true)
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_agulha(&mut self) {
        let i=self.atacante();
        let alvo=self.pista.disparo.unwrap().alvo;
        let mut r=Lancamento{carga:Vec::with_capacity(12),passos:Vec::with_capacity(20),..Default::default()};
        r.guardar(1,self.pista.corpos[i],self.pista.corpos[alvo]);
        self.pista.agulhas[i]=Some(r);
    }

    pub(crate) fn carga_agulha(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        let q=match self.efeito_clipe(i) {
            Some((19,f)) if !f.interrompido && f.idade<=12 => f.idade,
            _=>0,
        };
        self.pista.agulhas[i].iter().flat_map(|r|r.carga.iter().enumerate())
            .filter_map(move |(n,&p)|{
                let idade=q-n as i32;
                (1..=8).contains(&idade).then(||(tela(&self.pista,p),n as i32+1,idade))
            })
    }

    pub(crate) fn cristal_agulha(&self,i:usize)->Option<(P,i32)> {
        let a=self.pista.agulhas[i].as_ref()?.tiro;
        (a.idade>0 && a.fim.is_none()).then(||(tela(&self.pista,a.pos),a.rumo))
    }

    pub(crate) fn flocos_agulha(&self,i:usize,desvios:fn(i32)->[Ponto;2])->impl Iterator<Item=(P,i32)>+'_ {
        self.pista.agulhas[i].iter().flat_map(|r|r.passos.iter().rev().take(7))
            .filter_map(move |&(q,p,passo)|{
                let idade=ciclos(self.quadro,q)+1;
                (idade<=7).then_some((p,passo,idade))
            }).flat_map(move |([x,y,z],passo,idade)|{
                desvios(passo).map(|[a,b,c]|(tela(&self.pista,[x+a,y+b,z+c]),idade))
            })
    }

    pub(crate) fn placa_agulha(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=19 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let (t,k)=self.pista.agulhas[autor].as_ref()?.contato?;
        let n=ciclos(self.quadro,t);
        (k==i && (1..=12).contains(&n)).then_some(0.4+(n-1) as f32*0.035)
    }
}
