//! Buster Dive (47, EFE 303). Um teste de segmento por ciclo da janela.
use super::reacao::{angulo, girar};

type Ponto = [i32; 3];
type Alvo = Option<(Ponto, i32, i32)>;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Mergulho {
    /// Último contato válido, na superfície do alvo, em unidades de campo.
    pub pos: Ponto,
    /// Bit da vítima só neste ciclo. Uma defesa pode liberar o alvo no próximo.
    pub vitima: u8,
    pub fim: Option<i32>,
}

impl Mergulho {
    /// SLUS 800DA740. Classifica os extremos na grade 3×3 ao redor do
    /// quadrado. No caso oblíquo a CPU testa o sinal da palavra baixa do
    /// produto de dois determinantes, inclusive se houve estouro em i32.
    fn segmento(junta: Ponto, pe: Ponto, alvo: Ponto, r: i32) -> bool {
        let [x, _, z] = alvo;
        let classe = |p: Ponto| {
            let eixo = |d: i32| {
                if d < -r {
                    0
                } else if d > r {
                    2
                } else {
                    1
                }
            };
            eixo(p[0] - x) + 3 * eixo(p[2] - z)
        };
        let a = classe(junta);
        let b = classe(pe);
        if a == 4 || b == 4 || a + b == 8 {
            return true;
        }
        if a / 3 == b / 3 || a % 3 == b % 3 {
            return false;
        }
        let dx = pe[0] - junta[0];
        let dz = pe[2] - junta[2];
        let lado = |u: i32, v: i32| dx * (v - junta[2]) - dz * (u - junta[0]);
        let s = lado(x - r, z - r);
        [lado(x + r, z - r), lado(x - r, z + r), lado(x + r, z + r)]
            .into_iter()
            .any(|t| s.wrapping_mul(t) < 0)
    }

    /// BTL_REL +13EDC, API 59. A altura mínima usa o segundo componente
    /// do volume [110,750,110]. O retângulo XZ usa o raio inteiro do alvo.
    pub(super) fn toca(pe: Ponto, junta: Ponto, alvo: Ponto, raio: i32, altura: i32) -> bool {
        Self::toca_com_margem(pe, junta, alvo, raio, altura, 750)
    }

    /// Varia a extensão vertical do efeito sem alterar a ficha do alvo.
    pub(super) fn toca_com_margem(
        pe: Ponto,
        junta: Ponto,
        alvo: Ponto,
        raio: i32,
        altura: i32,
        margem: i32,
    ) -> bool {
        junta[1] >= -altura - margem && Self::segmento(junta, pe, alvo, raio)
    }

    /// BTL_REL +1BC6C. Projeta na superfície voltada para os pés do autor,
    /// com o rumo da tabela do SLUS. A coordenada Y vem direto da junta.
    pub(super) fn ponto(pe: Ponto, junta: Ponto, alvo: Ponto, raio: i32) -> Ponto {
        let rumo = angulo((pe[0] - alvo[0]) as f32, (pe[2] - alvo[2]) as f32);
        let [x, z] = girar(0, -raio, rumo);
        [alvo[0] + (x >> 12), junta[1], alvo[2] + (z >> 12)]
    }

    /// q1 é o início do clipe. Em q23..33 passar (pé atual, junta mundial
    /// atual) depois do avanço, ou None se interrompido. Incluir aliados,
    /// excluir autor e inativos. Ordenar alvos e marcas pelo slot original.
    /// O resultado é um bit por chamada, sem memória de acertos passados.
    pub(super) fn passo(
        &mut self,
        q: i32,
        origem: Option<(Ponto, Ponto)>,
        marcados: u8,
        alvos: [Alvo; 4],
    ) -> u8 {
        self.vitima = 0;
        if self.fim.is_some() || q < 23 {
            return 0;
        }
        let Some((pe, junta)) = origem.filter(|_| q <= 33) else {
            self.fim = Some(q);
            return 0;
        };
        for (k, alvo) in alvos.into_iter().enumerate() {
            let Some((p, r, h)) = alvo else {
                continue;
            };
            let bit = 1u8 << k;
            if marcados & bit == 0 && Self::toca(pe, junta, p, r, h) {
                self.vitima = bit;
                self.pos = Self::ponto(pe, junta, p, r);
                break;
            }
        }
        self.vitima
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hyogamon_acerta_dois_aliados_sucessivos() {
        let mut m = Mergulho::default();
        let origem = Some(([400, 0, -946], [-70, -120, -946]));
        let alvos = [
            None,
            Some(([0, 0, -970], 105, 310)),
            None,
            Some(([0, 0, -970], 180, 390)),
        ];
        assert_eq!(m.passo(23, origem, 0, alvos), 2);
        assert_eq!(m.pos, [104, -120, -964]);
        assert_eq!(m.passo(24, origem, 2, alvos), 8);
        assert_eq!(m.pos, [179, -120, -960]);
        assert_eq!(m.passo(25, origem, 10, alvos), 0);
    }

    #[test]
    fn borda_da_junta_e_da_altura() {
        let t = |x, z, y| Mergulho::toca([1455, 0, 1298], [965, y, 1298], [x, 0, z], 120, 250);
        assert!(t(845, 1418, -170));
        assert!(!t(844, 1418, -170));
        assert!(!t(845, 1419, -170));
        assert!(t(845, 1418, -1000));
        assert!(!t(845, 1418, -1001));
    }

    #[test]
    fn encerra_sem_contato_no_34_ou_na_interrupcao() {
        let o = Some(([1280, 0, 1299], [790, -170, 1299]));
        let a = [None, Some(([800, 0, 1300], 120, 250)), None, None];
        let mut m = Mergulho::default();
        assert_eq!(m.passo(22, None, 0, a), 0);
        assert_eq!(m.passo(23, None, 0, a), 0);
        assert_eq!(m.fim, Some(23));
        assert_eq!(m.passo(24, o, 0, a), 0);
        let mut m = Mergulho::default();
        for q in 24..=33 {
            assert_eq!(m.passo(q, o, 0, a), 2);
            assert_eq!(m.pos, [920, -170, 1299]);
        }
        assert_eq!(m.passo(34, o, 0, a), 0);
        assert_eq!(m.fim, Some(34));
    }
}

use super::{Pista, Corpo, Duelo, EfeitoFisico, P, S, delta, origem_mergulho};

#[derive(Default)]
pub(super) struct Investida {
    pub(super) golpe: Mergulho,
    rumo: i32,
    anterior: Ponto,
    pisos: Vec<(u32,Ponto,i32)>,
    contatos: Vec<(u32,Ponto,usize)>,
}

fn pe(c: Corpo) -> Ponto {
    let [x,z]=Pista::mundo_praca(c.p);
    [x,0,z]
}
fn tela(pista:&Pista, [x,y,z]:Ponto) -> P {
    let [x0,z0]=Pista::mundo_praca((0.,0.));
    let (a,b)=pista.apresentar(((x-x0) as f32,(z-z0) as f32));
    (a,b+y as f32*S*0.8)
}
fn ciclos(q:u32, inicio:u32) -> i32 {
    (q-q/3).saturating_sub(inicio-inicio/3) as i32
}

pub(super) fn bloqueado(p:P, alvo:P, soma:i32) -> bool {
    let [x,z]=Pista::mundo_praca(p);
    let [a,b]=Pista::mundo_praca(alvo);
    (x-a).abs()<=soma && (z-b).abs()<=soma
}

impl Investida {
    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, vivos:u8) -> (u8,bool) {
        let q=f.idade;
        if f.interrompido || q>=34 {
            self.golpe.passo(q,None,0,[None;4]);
            return (0,true);
        }
        let c=corpos[autor];
        let ultimo=std::mem::replace(&mut self.anterior,pe(c));
        if q<23 {return (0,false);}
        if q<=26 {
            // API 20(0) vê a matriz que já estava pronta. A direção
            // para o deslocamento de 25 unidades tem só 512 valores.
            let [dx,dz]=girar(0,-25,self.rumo & !7);
            self.pisos.push((quadro,[ultimo[0]+(dx>>12),0,ultimo[2]+(dz>>12)],q));
        }
        let [x,_,z]=pe(c);
        let (a,b,d)=origem_mergulho::origem(c.especie as usize,q,self.rumo).unwrap();
        let junta=[x+a,b,z+d];
        // A ordem de chegada no grupo pode diferir da tabela do mapa.
        let mut ids=[0,1,2,3];
        ids.sort_unstable_by_key(|&k|(vivos&(1<<k)==0,corpos[k].indice_mapa,k));
        let mut alvos=[None;4];
        let mut marcas=0;
        for (n,&k) in ids.iter().take(vivos.count_ones() as usize).enumerate() {
            let outro=corpos[k];
            alvos[n]=Some((pe(outro),outro.raio,outro.altura));
            if outro.invulneravel>0 || outro.reacao>0 {marcas|=1<<n;}
        }
        let bit=self.golpe.passo(q,Some((pe(c),junta)),marcas,alvos);
        if bit==0 {return (0,false);}
        let k=ids[bit.trailing_zeros() as usize];
        let [x0,z0]=Pista::mundo_praca((0.,0.));
        let [x,_,z]=self.golpe.pos;
        f.impacto[k]=Some(((x-x0) as f32,(z-z0) as f32));
        f.som_mergulho=true;
        // O ponto na superfície do alvo e o centro da fumaça são distintos.
        self.contatos.push((quadro,junta,k));
        (1<<k,false)
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_mergulho(&mut self) {
        let i=self.atacante();
        let d=self.pista.disparo.unwrap();
        let (x,z)=delta(d.origem,d.destino);
        self.pista.mergulhos[i]=Some(Investida{rumo:angulo(x,z),
            anterior:pe(self.pista.corpos[i]),pisos:Vec::with_capacity(4),
            contatos:Vec::with_capacity(11),..Default::default()});
    }
    pub(crate) fn aro_mergulho(&self,i:usize)->Option<(P,i32,i32)> {
        let &(t,p,_)=self.pista.mergulhos[i].as_ref()?.pisos.first()?;
        let n=ciclos(self.quadro,t)+1;
        (n<=10).then(||(tela(&self.pista,p),n,self.pista.corpos[i].raio))
    }
    pub(crate) fn poeira_mergulho(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        self.pista.mergulhos[i].iter().flat_map(|r|r.pisos.iter()).filter_map(move |&(t,p,q)|{
            let n=ciclos(self.quadro,t)+1;
            (n<=14).then(||(tela(&self.pista,p),q,n))
        })
    }
    pub(crate) fn impactos_mergulho(&self,i:usize)->impl Iterator<Item=(P,i32)>+'_ {
        self.pista.mergulhos[i].iter().flat_map(|r|r.contatos.iter()).filter_map(move |&(t,p,_)|{
            let n=ciclos(self.quadro,t)+1;
            (n<=10).then(||(tela(&self.pista,p),n))
        })
    }
    pub(crate) fn placa_mergulho(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=47 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let r=self.pista.mergulhos[autor].as_ref()?;
        let &(t,_,_)=r.contatos.iter().rev().find(|e|e.2==i)?;
        let n=ciclos(self.quadro,t);
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
