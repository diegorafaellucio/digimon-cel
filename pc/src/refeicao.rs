//! Oferecer e comer. `bolsa::usar` é o único ponto que cobra o item e
//! aplica os efeitos. Os gestos podem ser interrompidos sem mudar a ficha.
use crate::{
    atores::{duracao_cuidado, sons_cuidado},
    janela::*,
    jogo::{Jogo, Modo},
    som::Som,
    tela::Tela,
};
type P = (f32, f32);
const RECEBER: f32 = 8.;
const MORDIDA: f32 = RECEBER + 10.;
const REPOUSO: f32 = RECEBER + 14.;

#[derive(Clone, Copy)]
pub(crate) struct Refeicao {
    id: u32,
    item: u8,
    q: f32,
    comeu: f32,
    fim: f32,
}

pub(crate) fn oferecer(j: &mut Jogo, item: u8, fome: bool) {
    if j.explorando.is_none() || !j.f.original || j.modo != Modo::Bolsa || j.luta.is_some() {
        return;
    }
    let id = j.f.amigo;
    let mastigar = duracao_cuidado(id, 8);
    if mastigar <= 0. {
        return;
    }
    let comemorar = j.f.preferido(item) || (fome && !j.f.pede_comida());
    let comeu = RECEBER + mastigar;
    let fim = comeu
        + if comemorar {
            duracao_cuidado(id, 11)
        } else {
            0.
        };
    j.pc.refeicao = Some(Refeicao {
        id,
        item,
        q: 0.,
        comeu,
        fim,
    });
}

pub(crate) fn avancar(j: &mut Jogo, k: Teclas, dt: f32, s: &mut Som) -> bool {
    let Some(mut r) = j.pc.refeicao.take() else {
        return false;
    };
    if j.modo != Modo::Bolsa || r.id != j.f.amigo || k.nova(MENU | VOLTAR) {
        return false;
    }
    if k.nova(OK) {
        return true;
    }
    let de = r.q;
    r.q = (r.q + 20. * dt.max(0.)).min(r.fim);
    let mut som = |v| s.efeito(v);
    sons_cuidado(0, 5, de, r.q.min(REPOUSO), &mut som);
    sons_cuidado(r.id, 8, de - RECEBER, r.q.min(r.comeu) - RECEBER, &mut som);
    sons_cuidado(r.id, 11, de - r.comeu, r.q - r.comeu, &mut som);
    if r.q < r.fim {
        j.pc.refeicao = Some(r);
    }
    true
}

impl Refeicao {
    pub fn foco(&self, a: P, b: P) -> P {
        ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5 - 16.)
    }
    pub fn pose(&self, id: u32, origem: P, alvo: P) -> (u8, f32, f32) {
        let (anim, q) = if id == 0 {
            if self.q < REPOUSO {
                (5, self.q.min(9.))
            } else {
                (0, self.q - REPOUSO)
            }
        } else if self.q < RECEBER {
            (0, self.q)
        } else if self.q < self.comeu {
            (8, self.q - RECEBER)
        } else {
            (11, self.q - self.comeu)
        };
        (
            anim,
            q,
            (alvo.0 - origem.0).atan2((alvo.1 - origem.1) / 0.8),
        )
    }
    pub fn alimento(&self, t: &mut Tela, a: P, b: P, z: f32) {
        if self.q < 3. || self.q >= MORDIDA {
            return;
        }
        // Centro da mão em BOYS, clipe 5, junta 9. A palma fica
        // estendida no quadro 9 enquanto o parceiro começa a mastigar.
        const PALMA: [[f32; 3]; 10] = [
            [-24., 144., -24.],
            [-28., 132., 0.],
            [-36., 130., 24.],
            [-45., 135., 45.],
            [-51., 145., 61.],
            [-43., 149., 74.],
            [-37., 159., 89.],
            [-34., 173., 114.],
            [-23., 168., 137.],
            [-10., 167., 154.],
        ];
        let q = self.q.min(9.);
        let i = q as usize;
        let [lado, alto, frente] = std::array::from_fn(|c| {
            PALMA[i][c] + (PALMA[(i + 1).min(9)][c] - PALMA[i][c]) * q.fract()
        });
        let (sn, cs) = (b.0 - a.0).atan2((b.1 - a.1) / 0.8).sin_cos();
        let k = 0.145 * z;
        let mao = (
            a.0 + k * (lado * cs + frente * sn),
            a.1 + k * (0.6 * (frente * cs - lado * sn) - 0.8 * (alto + 40.)),
        );
        let h = crate::portes::corpo_luta(self.id).1 as f32 * k * crate::portes::fator(self.id);
        let r = crate::portes::raio(self.id) * z;
        let boca = (b.0 - r * sn, b.1 - h * 0.45 - 0.6 * r * cs);
        let d = (boca.0 - mao.0).hypot(boca.1 - mao.1);
        let f = ((self.q - 9.) / (MORDIDA - 9.)).clamp(0., 1.);
        let arco = (crate::atores::distancia_cuidado(self.id) * 0.115 * z).min(d * 0.12);
        let x = mao.0 + (boca.0 - mao.0) * f;
        let y = mao.1 + (boca.1 - mao.1) * f - 4. * arco * f * (1. - f);
        let r = (z * 6.2 * ((self.q - 3.) / 3.).clamp(0., 1.) * ((MORDIDA - self.q) / 2.).min(1.))
            as i32;
        if r > 1 {
            crate::bolsa::icone(t, x.round() as i32, y.round() as i32, self.item, r);
        }
    }
}
