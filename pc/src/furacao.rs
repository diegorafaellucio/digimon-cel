//! Hurricane, técnica 15 do disco USA. EFE 271 +0x5ce, API 5A.
use super::reacao::{angulo, girar};

type Ponto = [i32; 3];
type Alvo = Option<(Ponto, i32, i32)>;

#[derive(Default, Copy, Clone, Debug)]
pub(super) struct Furacao {
    /// Pés do emissor no nascimento do filho, q24.
    pub centro: Ponto,
    /// Idade do filho. Zero durante a preparação.
    pub idade: i32,
    /// Ângulo acumulado, em voltas de 4096. Pode ser negativo.
    pub rumo: i32,
    pub escala: Ponto,
    /// Primeiro ciclo em que o filho está invisível por fim ou cancelamento.
    pub fim: Option<i32>,
    /// Pontos das entradas na fila deste ciclo. Ler apenas os bits devolvidos.
    pub impactos: [Ponto; 4],
}

impl Furacao {
    /// BTL_REL +13D44..13DA0. O raio da vítima é elevado ao quadrado
    /// separadamente. Nem altura nem fração Q15 entram no teste.
    pub(super) fn toca(centro: Ponto, alvo: Ponto, raio: i32) -> bool {
        let x = centro[0] - alvo[0];
        let z = centro[2] - alvo[2];
        x * x + z * z <= 1_000_000 + raio * raio
    }

    /// BTL_REL +1BC6C e +13E2C. A normal aponta para o autor atual.
    fn ponto(pe: Ponto, p: Ponto, r: i32, h: i32) -> Ponto {
        let a = angulo((pe[0] - p[0]) as f32, (pe[2] - p[2]) as f32);
        let [x, z] = girar(0, r, a + 2048);
        [p[0] + (x >> 12), -h / 2, p[2] + (z >> 12)]
    }

    /// Uma chamada por ciclo, q=1 no início do clipe. Após aplicar as reações
    /// anteriores e o avanço da raiz. Excluir autor e entidades inativas.
    /// Os alvos trazem posição, raio inteiro e altura. Uma defesa pode
    /// liberar a marca outra vez quando a fila de contatos for consumida.
    pub(super) fn passo(
        &mut self,
        q: i32,
        interrompido: bool,
        pe: Ponto,
        rumo: i32,
        marcados: u8,
        alvos: [Alvo; 4],
    ) -> u8 {
        self.impactos = [[0; 3]; 4];
        if self.fim.is_some() {
            return 0;
        }
        if interrompido {
            self.fim = Some(q);
            return 0;
        }
        if q < 24 {
            return 0;
        }
        if q == 24 {
            self.centro = pe;
            self.rumo = rumo;
        }
        self.idade = q - 23;
        self.rumo -= 750;
        let i = self.idade;
        let a = if i <= 30 {
            (i - 1) * 6200 / 29
        } else {
            6200 - (i - 36).max(0) * 6200 / 3
        };
        let h = if i <= 30 {
            2048 + (i - 1) * 4152 / 29
        } else {
            6200 - (i - 36).max(0) * 4152 / 3
        };
        self.escala = [a, h, a];
        if q >= 62 {
            self.fim = Some(q);
            return 0;
        }
        if !(54..=58).contains(&q) {
            return 0;
        }
        let mut fila = 0;
        for (k, item) in alvos.into_iter().enumerate() {
            let Some((p, r, h)) = item else { continue };
            if marcados & (1 << k) == 0 && Self::toca(self.centro, p, r) {
                self.impactos[k] = Self::ponto(pe, p, r, h);
                fila |= 1 << k;
            }
        }
        fila
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    const VAZIO: [Alvo; 4] = [None; 4];
    fn preparar() -> Furacao {
        let mut f = Furacao::default();
        for q in 1..=53 {
            assert_eq!(f.passo(q, false, [1300, 0, 1300], 1025, 0, VAZIO), 0);
        }
        assert_eq!(f.escala, [6200; 3]);
        f
    }
    #[test]
    fn borda_e_ultimo_ciclo() {
        let mut f = preparar();
        let mut a = VAZIO;
        a[1] = Some(([300, 0, 1421], 120, 250));
        for q in 54..=57 {
            assert_eq!(f.passo(q, false, [1300, 0, 1300], 1025, 0, a), 0);
        }
        a[1] = Some(([300, 0, 1420], 120, 250));
        assert_eq!(f.passo(58, false, [1300, 0, 1300], 1025, 0, a), 2);
        assert_eq!(f.impactos[1], [419, -125, 1405]);
        for q in 59..=62 {
            assert_eq!(f.passo(q, false, [1300, 0, 1300], 1025, 0, a), 0);
        }
        assert_eq!(f.fim, Some(62));
    }
    #[test]
    fn grupo_e_reentrada_da_defesa() {
        let mut f = preparar();
        let a = [
            None,
            Some(([710, 0, 1320], 180, 390)),
            Some(([660, 0, 1420], 180, 390)),
            Some(([940, 0, 1520], 105, 310)),
        ];
        assert_eq!(f.passo(54, false, [1300, 0, 1300], 1025, 0, a), 14);
        for q in 55..=58 {
            assert_eq!(f.passo(q, false, [1300, 0, 1300], 1025, 6, a), 8);
        }
    }
    #[test]
    fn reacao_do_autor_no_mesmo_ciclo_cancela() {
        let mut f = preparar();
        let a = [None, Some(([800, 0, 1300], 120, 250)), None, None];
        assert_eq!(f.passo(54, true, [1300, 0, 1300], 1025, 0, a), 0);
        assert_eq!(f.passo(55, false, [1300, 0, 1300], 1025, 0, a), 0);
        assert_eq!(f.fim, Some(54));
    }
    #[test]
    fn unimon_marcha_mantem_centro_e_muda_contato() {
        let mut f = Furacao::default();
        for q in 1..=53 {
            f.passo(q, false, [1383, 0, 1299], 1025, 0, VAZIO);
        }
        let a = [
            None,
            Some(([300, 0, 1300], 120, 250)),
            Some(([2300, 0, 1300], 120, 250)),
            None,
        ];
        assert_eq!(f.passo(54, false, [1254, 0, 1300], 1025, 0, a), 4);
        assert_eq!(f.centro, [1383, 0, 1299]);
        assert_eq!(f.impactos[2], [2180, -125, 1300]);
    }
}

use super::{Pista, Corpo, Duelo, EfeitoFisico, P, S, delta};

#[derive(Default)]
pub(super) struct Vendaval {
    pub(super) golpe: Furacao,
    rumo: i32,
    inicio: Ponto,
    anterior: Ponto,
    rajadas: Vec<(u32,i32)>,
    poeira: Vec<(u32,Ponto,i32)>,
    contatos: [Option<u32>;4],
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

impl Vendaval {
    pub(super) fn passo(&mut self, quadro:u32, f:&mut EfeitoFisico, corpos:&[Corpo;4],
                         autor:usize, vivos:u8) -> (u8,bool) {
        let q=f.idade;
        let atual=pe(corpos[autor]);
        let ultimo=std::mem::replace(&mut self.anterior,atual);
        if !f.interrompido {
            // Os dez anéis partem de q1. O de q33 não encontra vaga.
            if q%3==0 && (3..=30).contains(&q) {
                self.rajadas.push((quadro,q));
            }
            if q%4==0 && (16..=64).contains(&q) {
                self.poeira.push((quadro,ultimo,q));
            }
        }
        let mut marcas=0;
        let mut alvos=[None;4];
        for (i,c) in corpos.iter().copied().enumerate() {
            if i==autor || vivos&(1<<i)==0 {continue;}
            alvos[i]=Some((pe(c),c.raio,c.altura));
            if c.invulneravel>0 || c.reacao>0 {marcas|=1<<i;}
        }
        let mask=self.golpe.passo(q,f.interrompido,atual,self.rumo,marcas,alvos);
        if mask!=0 {
            let [x0,z0]=Pista::mundo_praca((0.,0.));
            for k in 0..4 {
                if mask&(1<<k)==0 {continue;}
                let [x,_,z]=self.golpe.impactos[k];
                f.impacto[k]=Some(((x-x0) as f32,(z-z0) as f32));
                self.contatos[k]=Some(quadro);
            }
            f.som_furacao=true;
        }
        (mask,f.interrompido || q>=66)
    }
}

impl Duelo {
    pub(in crate::combate) fn iniciar_furacao(&mut self) {
        let i=self.atacante();
        let d=self.pista.disparo.unwrap();
        let (x,z)=delta(d.origem,d.destino);
        let inicio=pe(self.pista.corpos[i]);
        self.pista.furacoes[i]=Some(Vendaval{rumo:angulo(x,z),inicio,anterior:inicio,
            rajadas:Vec::with_capacity(10),poeira:Vec::with_capacity(13),..Default::default()});
    }
    pub(crate) fn centro_furacao(&self,i:usize)->Option<(P,i32,i32,[i32;3])> {
        let a=self.pista.furacoes[i].as_ref()?.golpe;
        (a.idade>0 && a.fim.is_none()).then(||(tela(&self.pista,a.centro),a.idade,a.rumo,a.escala))
    }
    pub(crate) fn rajadas_furacao(&self,i:usize)->impl Iterator<Item=(P,i32,i32,i32)>+'_ {
        self.pista.furacoes[i].iter().flat_map(|r|r.rajadas.iter()
            .map(move |&(t,q)|(t,q,r.inicio,r.rumo))).filter_map(move |(t,q,p,rumo)|{
            let idade=ciclos(self.quadro,t)+1;
            (idade<=30).then(||(tela(&self.pista,p),q,idade,rumo))
        })
    }
    pub(crate) fn poeira_furacao(&self,i:usize)->impl Iterator<Item=(P,i32,i32)>+'_ {
        self.pista.furacoes[i].iter().flat_map(|r|r.poeira.iter()).filter_map(move |&(t,p,q)|{
            let idade=ciclos(self.quadro,t)+1;
            (idade<=20).then(||(tela(&self.pista,p),q,idade))
        })
    }
    pub(crate) fn placa_furacao(&self,i:usize)->Option<f32> {
        if self.fase!=0 || self.atual!=15 || self.dano(i)<=0 {return None;}
        let autor=if self.pista.disparo?.alvo==0 {self.ativo} else {0};
        let t=self.pista.furacoes[autor].as_ref()?.contatos[i]?;
        let n=ciclos(self.quadro,t);
        (1..=12).contains(&n).then_some(0.4+(n-1) as f32*0.035)
    }
}
