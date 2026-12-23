// As pausas do roteiro usam ciclos de 20 Hz. As de entrada atrasam a
// exibição da fala, as de saída adiam a alteração de itens e do elenco.
#[derive(Clone, Copy, Debug)]
pub struct MovimentoLeomon {
    pub(crate) q: f32,
    pub(crate) entrada: bool,
    pub(crate) fim: f32,
}

fn movimento_leomon(
    j: &crate::jogo::Jogo,
    cena: CenaLeomon,
    i: u8,
    entrada: bool,
) -> Option<MovimentoLeomon> {
    use CenaLeomon::*;
    let fim = match cena {
        Resgate => duracao_resgate(j, i, entrada),
        Convite => duracao_convite(j, i, entrada),
        _ => duracao_pedra(j, cena, i, entrada),
    };
    (fim > 0.).then_some(MovimentoLeomon {
        q: 0.,
        entrada,
        fim,
    })
}

pub(crate) fn abrir_plano_leomon(j: &mut crate::jogo::Jogo) {
    use CenaLeomon::*;
    let Some((cena, i)) = j.f.campanha.fala_leomon() else {
        return;
    };
    if i == 0 || (cena == Convite && i == 16) {
        j.pc.leomon_reencontro = i == 16;
        j.pc.tema_leomon = false;
    }
    j.pc.tempo_fala = 0.;
    j.pc.cena_leomon = movimento_leomon(j, cena, i, true);
}

fn fechar_fala_leomon(j: &mut crate::jogo::Jogo, cena: CenaLeomon, i: u8) {
    use CenaLeomon::*;
    // A pilha só é retirada no seletor de descarte, após a confirmação.
    // Permanecer no modo que avancar_leomon escolheu, inclusive na bolsa.
    if avancar_leomon(j) {
        return;
    }
    match (cena, i) {
        (Resgate, 10) => {
            j.pc.retomada_canion = Some((76, (300.663, 298.363), Some((309.855, 279.737))))
        }
        (Pedra, 5) => j.pc.retomada_canion = Some((113, (301.944, 144.196), None)),
        _ => {}
    }
    j.modo = crate::jogo::Modo::Atlas;
    j.pc.origem_leomon = None;
    j.pc.tema_leomon = false;
    j.pc.leomon_reencontro = false;
}

pub(crate) fn animar_leomon(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, COMPARAR, OK, VOLTAR};
    use CenaLeomon::*;
    let Some((cena, i)) = j.f.campanha.fala_leomon() else {
        return false;
    };
    if let Some(mut m) = j.pc.cena_leomon {
        let ate = (m.q + dt.max(0.) * 20.).min(m.fim);
        if ate <= m.q {
            return true;
        }
        match (cena, i, m.entrada) {
            (Resgate, 0, true) if m.q < 5. && ate >= 5. => j.f.campanha.creditar_resgate(),
            (Convite, 0, true) if m.q == 0. => j.f.campanha.creditar_convite(),
            _ => {}
        }
        let mut tocar = |slot| s.efeito(slot);
        match cena {
            Resgate => sons_resgate(j, i, m, ate, &mut tocar),
            Convite => sons_convite(j, i, m, ate, &mut tocar),
            _ => sons_pedra(j, cena, i, m, ate, &mut tocar),
        }
        if ate >= m.fim {
            j.pc.cena_leomon = None;
            j.pc.tempo_fala = 0.;
            if !m.entrada {
                fechar_fala_leomon(j, cena, i);
            }
        } else {
            m.q = ate;
            j.pc.cena_leomon = Some(m);
        }
        return true;
    }
    let antes = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    if cena == Resgate && matches!(i, 3 | 9) {
        sons_leitura_resgate(j, i, antes, j.pc.tempo_fala * 20., &mut |slot| {
            s.efeito(slot)
        });
    }
    if cena == Pedra {
        sons_leitura_pedra(cena, i, antes, j.pc.tempo_fala * 20., &mut |slot| {
            s.efeito(slot)
        });
    }
    if k.nova(OK | CLICK | VOLTAR | COMPARAR) {
        s.efeito(1);
        if (cena, i) == (Resgate, 3) {
            // PStat 245 = 3 seleciona o tema de Leomon (disco 18).
            j.pc.tema_leomon = s.disco(18, true);
        }
        j.pc.cena_leomon = movimento_leomon(j, cena, i, false);
        if j.pc.cena_leomon.is_none() {
            fechar_fala_leomon(j, cena, i);
        }
    }
    true
}

pub(crate) fn quadro_leomon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_leomon()?;
    use CenaLeomon::*;
    match (area, cena) {
        (76, Resgate) => Some(plano_resgate(j, i, t, p)),
        (78, Convite) => Some(plano_convite(j, i, t, p)),
        (113, Monumento | Pedra) | (114, Mineiro) => plano_pedra(j, cena, i, t, p),
        _ => None,
    }
}

#[cfg(test)]
mod testes_palco_leomon {
    use super::*;
    use crate::{
        janela::{Teclas, OK},
        jogo::{Jogo, Modo},
        som::Som,
    };
    #[test]
    fn leomon_giro_antes_do_credito_musica_e_retomada() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos");
        let mut j = Jogo::novo(&dir, Default::default());
        let mut s = Som::silencioso();
        j.f.original = true;
        j.f.amigo = 5;
        j.explorando = Some(76);
        j.f.campanha.campo(76, 51, 1);
        j.pc.origem_leomon = Some(((320., 335.), (367., 362.)));
        assert!(cena_savana(&mut j, 76, 51, false));
        let ok = Teclas {
            novas: OK,
            pressionadas: OK,
            ..Default::default()
        };
        assert!(animar_leomon(&mut j, ok, 0.2, &mut s));
        assert!(!j.f.campanha.flag(196));
        assert!(animar_leomon(&mut j, ok, 0.051, &mut s));
        assert!(j.f.campanha.flag(196));
        for i in 0..=10 {
            if j.pc.cena_leomon.is_some() {
                animar_leomon(&mut j, ok, 30., &mut s);
            }
            assert_eq!(j.f.campanha.fala_leomon(), Some((CenaLeomon::Resgate, i)));
            assert_eq!(j.faixa(), if i > 3 { crate::som::VITROLA } else { 2 });
            assert!(animar_leomon(&mut j, ok, 0.05, &mut s));
            if i == 2 {
                assert_eq!(j.f.campanha.fala_leomon(), Some((CenaLeomon::Resgate, 3)));
                assert!(j.pc.cena_leomon.is_none(), "a fala 3 deve poder receber X");
            }
            if i == 8 {
                assert_eq!(j.pc.cena_leomon.unwrap().fim, 20.);
            }
            if matches!(i, 3 | 9) {
                let (t, p) = j.pc.origem_leomon.unwrap();
                let quadro = quadro_leomon(&j, 76, t, p).unwrap();
                let clipe = |n| quadro.atores.iter().find(|a| a.id == n).unwrap().clipe;
                if i == 3 {
                    assert_eq!(clipe(0), Some((3, 1.)));
                    assert_eq!(clipe(5), Some((4, 1.)));
                } else {
                    assert_eq!(clipe(166), Some((4, 21.)));
                    assert_eq!(clipe(151), Some((4, 0.)));
                }
            }
            if j.pc.cena_leomon.is_some_and(|m| !m.entrada) {
                animar_leomon(&mut j, ok, 30., &mut s);
            }
        }
        assert_eq!(j.modo, Modo::Atlas);
        assert_eq!(j.faixa(), 2);
        assert_eq!(j.pc.retomada_canion.take().unwrap().0, 76);
        assert!(j.pc.origem_leomon.is_none());
        assert!(!j.pc.tema_leomon);
    }
}
