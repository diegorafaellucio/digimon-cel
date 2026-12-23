#[derive(Clone, Copy, Debug)]
pub struct MovimentoEtemon {
    pub(crate) q: f32,
    pub(crate) entrada: bool,
    pub(crate) fim: f32,
}

fn movimento_etemon(
    j: &crate::jogo::Jogo,
    cena: CenaEtemon,
    i: u8,
    entrada: bool,
) -> Option<MovimentoEtemon> {
    let fim = duracao_etemon(j, cena, i, entrada);
    (fim > 0.).then_some(MovimentoEtemon {
        q: 0.,
        entrada,
        fim,
    })
}

pub(crate) fn abrir_plano_etemon(j: &mut crate::jogo::Jogo) {
    let Some((cena, i)) = j.f.campanha.fala_etemon() else {
        return;
    };
    j.pc.tempo_fala = 0.;
    j.pc.cena_etemon = movimento_etemon(j, cena, i, true);
}

fn fechar_fala_etemon(j: &mut crate::jogo::Jogo, recusar: bool) {
    if !avancar_etemon(j, recusar) {
        j.pc.cena_etemon = None;
        j.pc.origem_etemon = None;
        j.modo = crate::jogo::Modo::Atlas;
    }
}

// 35354..35370. A colisão e o som 8/6 acontecem ao pousar, antes de
// trinta ciclos de reação. Cruzar o instante também vale em passo longo.
fn impacto_etemon(j: &mut crate::jogo::Jogo, m: MovimentoEtemon, ate: f32) {
    let pouso = m.fim - 30.;
    if !m.entrada && m.q < pouso && pouso <= ate {
        let dano = i64::from(j.f.max) * i64::from(dados().savana.dano) / 100;
        j.f.pv = (i64::from(j.f.pv) - dano).max(1) as i32;
    }
}

pub(crate) fn animar_etemon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    let Some((cena, i)) = j.f.campanha.fala_etemon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_etemon {
        // A primeira captura de Passeio pode ocorrer após a abertura da fala.
        if m.q == 0. && m.entrada && (cena, i) == (CenaEtemon::Arvore, 0) {
            m.fim = duracao_etemon(j, cena, i, true);
        }
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        if (cena, i) == (CenaEtemon::Arvore, 1) {
            impacto_etemon(j, m, ate);
        }
        sons_etemon(j, cena, i, m, ate, &mut |slot| s.efeito(slot));
        if ate >= m.fim {
            j.pc.cena_etemon = None;
            j.pc.tempo_fala = 0.;
            if !m.entrada {
                fechar_fala_etemon(j, false);
            }
        } else {
            m.q = ate;
            j.pc.cena_etemon = Some(m);
        }
        return true;
    }

    let antes = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    sons_fala_etemon(j, cena, i, antes, j.pc.tempo_fala * 20., &mut |slot| {
        s.efeito(slot)
    });
    if k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        s.efeito(1);
        if (cena, i) == (CenaEtemon::Vendedor, 7) {
            fechar_fala_etemon(j, k.nova(COMPARAR | VOLTAR));
        } else {
            j.pc.cena_etemon = movimento_etemon(j, cena, i, false);
            if j.pc.cena_etemon.is_none() {
                fechar_fala_etemon(j, false);
            }
        }
    }
    true
}

pub(crate) fn quadro_etemon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    use CenaEtemon::*;
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_etemon()?;
    match (area, cena) {
        (3, Arvore | Inscricao) | (9, Vendedor) => Some(plano_etemon(j, cena, i, t, p)),
        _ => None,
    }
}
