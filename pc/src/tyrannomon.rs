// KODA00, KODA03, KODA04 e KODA07. O roteiro usa ciclos de 1/20 s.
// A posição visual dos atores não aciona as células de entrada do treinador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcaoKoda {
    Entrada,
    Reunir,
    Saida,
    Permitir,
    Recuar,
    Aproximar,
    Romper,
    Examinar,
    Despertar,
    Partir,
    Mestre,
    Recrutar,
    Gesto(u8, u8),
}
impl AcaoKoda {
    fn duracao(self) -> f32 {
        use AcaoKoda::*;
        match self {
            Entrada => 28.,
            Reunir => 15.,
            Saida | Recrutar => 60.,
            Permitir => 8.,
            Recuar => 16.,
            Aproximar => 10.,
            Romper => 32.,
            Examinar => 35.,
            Despertar => 10.,
            Partir => 70.,
            Mestre => 80.,
            Gesto(_, n) => n as f32,
        }
    }

    fn ator(self, q: f32) -> Option<(u32, Pe, f32, u8)> {
        use AcaoKoda::*;
        let (id, a, b, n, ang, clipe) = match self {
            Entrada => (132, (69.608, 223.414), (266.498, 245.049), 28., 1.38967, 4),
            Saida => (
                132,
                (266.498, 245.049),
                (140.718, 238.205),
                17.,
                -1.66123,
                4,
            ),
            Permitir => (132, (212.962, 85.048), (168.617, 94.611), 8., -1.22575, 4),
            Mestre => (
                124,
                (267.972, 338.710),
                (264.856, 166.431),
                80.,
                -3.13074,
                2,
            ),
            Recrutar => (132, (168.617, 94.611), (209.371, 355.807), 57., 0.09334, 4),
            Partir => {
                // INSE #30. A trajetória 056C começa após dez ciclos.
                // Três repetições da ordem conservam o passo inteiro (+7,-49).
                let x = (q - 10.).clamp(0., 41.);
                let p = if x < 20. {
                    Self::entre((154.755, 117.689), (172.636, 199.846), x / 20.)
                } else if x < 40. {
                    Self::entre((172.636, 199.846), (202.187, 335.617), (x - 20.) / 20.)
                } else {
                    Self::entre((202.187, 335.617), (202.951, 335.947), x - 40.)
                };
                return Some((113, p, 0.13173, 30));
            }
            _ => return None,
        };
        Some((
            id,
            Self::entre(a, b, q / n),
            ang,
            if q < n { clipe } else { 0 },
        ))
    }

    fn entre(a: Pe, b: Pe, t: f32) -> Pe {
        let t = t.clamp(0., 1.);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }

    fn efeitos(self, anterior: f32, atual: f32, mut tocar: impl FnMut(u8)) {
        use AcaoKoda::*;
        let mut emitir = |ciclo: f32, slot: u8| {
            if anterior + 0.0001 < ciclo && atual + 0.0001 >= ciclo {
                tocar(slot);
            }
        };
        match self {
            Entrada | Saida | Permitir | Recrutar => {
                let fim = match self {
                    Entrada => 28,
                    Saida => 17,
                    Permitir => 8,
                    _ => 57,
                };
                for q in (1..fim).step_by(10) {
                    emitir(q as f32, 16);
                }
                if self == Entrada {
                    emitir(28., 25);
                }
                if self == Recrutar {
                    emitir(60., 24);
                }
            }
            Mestre => {
                for q in 1..=80 {
                    if q % 15 == 2 {
                        emitir(q as f32, 16);
                    }
                    if matches!(q, 15 | 30 | 45 | 80) {
                        emitir(q as f32, 21);
                    }
                }
            }
            Partir => {
                for q in [30., 50., 70.] {
                    emitir(q, 20);
                }
            }
            Despertar => emitir(10., 16),
            Examinar => {
                for q in [10., 19., 26., 28., 35.] {
                    emitir(q, 16);
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PassoKoda {
    pub acao: AcaoKoda,
    pub q: f32,
    // No início de uma conversa, a fala já está carregada mas fica oculta.
    pub abertura: bool,
}

pub fn abrir_plano_bosque(j: &mut crate::jogo::Jogo) {
    use CenaBosque::*;
    let acao = match j.f.campanha.fala_bosque() {
        Some((Entrada, 0)) => AcaoKoda::Entrada,
        Some((Entrada, 4)) => AcaoKoda::Reunir,
        Some((Portao, 0)) => AcaoKoda::Aproximar,
        Some((Tempo, 0)) => AcaoKoda::Gesto(24, 20),
        Some((Meteoro, 2)) => AcaoKoda::Gesto(5, 20),
        _ => return,
    };
    j.pc.koda = Some(PassoKoda {
        acao,
        q: 0.,
        abertura: true,
    });
}

pub fn animar_koda(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    use AcaoKoda as A;
    use CenaBosque::*;
    if let Some(mut p) = j.pc.koda {
        let q = p.q + dt.max(0.) * 20.;
        p.acao.efeitos(p.q, q, |slot| s.efeito(slot));
        if q + 0.0001 >= p.acao.duracao() {
            j.pc.koda = None;
            if p.acao == A::Recuar {
                j.pc.recuar_bosque = true;
            }
            if !p.abertura && !crate::original::continuacao(j) {
                j.modo = crate::jogo::Modo::Atlas;
            }
        } else {
            p.q = q;
            j.pc.koda = Some(p);
        }
        return true;
    }
    let Some((cena, i)) = j.f.campanha.fala_bosque() else {
        return false;
    };
    let antes = j.pc.tempo_fala * 20.;
    j.pc.tempo_fala += dt.max(0.);
    let agora = j.pc.tempo_fala * 20.;
    if cena == Meteoro && i == 5 {
        for ciclo in [19., 26., 28.] {
            if antes + 0.0001 < ciclo - 10. && agora + 0.0001 >= ciclo - 10. {
                s.efeito(16);
            }
        }
    }
    if !k.nova(OK | CLICK | VOLTAR) {
        return false;
    }
    let acao = match (cena, i) {
        (Entrada, 0) | (Portao, 0 | 10) => A::Gesto(19, 15),
        (Entrada, 4) => A::Gesto(7, 15),
        (Entrada, 13) => A::Gesto(16, 15),
        (Entrada, 1 | 22) => {
            s.efeito(25);
            return false;
        }
        (Entrada, 25) => {
            j.f.campanha.saida_guarda();
            A::Saida
        }
        (Portao, 13) => A::Permitir,
        (Portao, 16) => A::Recuar,
        (Meteoro, 2) => A::Gesto(16, 5),
        (Meteoro, 22) => A::Romper,
        (Meteoro, 23) => A::Examinar,
        (Meteoro, 4) => A::Despertar,
        (Meteoro, 6 | 16) => A::Gesto(0, 5),
        (Meteoro, 14) => A::Gesto(19, 5),
        (Meteoro, 20) => A::Partir,
        (Regresso, 9 | 19) => {
            s.efeito(22);
            return false;
        }
        (Regresso, 10) => A::Mestre,
        (Regresso, 13) => {
            s.efeito(23);
            A::Gesto(16, 15)
        }
        (Regresso, 16) => {
            s.efeito(23);
            return false;
        }
        (Regresso, 17) => A::Gesto(0, 10),
        (Regresso, 23) => A::Recrutar,
        _ => return false,
    };
    j.pc.koda = Some(PassoKoda {
        acao,
        q: 0.,
        abertura: false,
    });
    true
}

pub fn quadro_koda(
    j: &crate::jogo::Jogo,
    area: usize,
    jogador: Pe,
    apoio: Pe,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    use AcaoKoda as A;
    use CenaBosque::*;
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let (cena, i) = j.f.campanha.fala_bosque()?;
    let (acao, q) = j.pc.koda.map_or((None, 0.), |p| (Some(p.acao), p.q));
    let olhar = |a: Pe, b: Pe| (b.0 - a.0).atan2((b.1 - a.1) / 0.6);
    let mov = acao.and_then(|a| a.ator(q));
    let mut elenco = vec![];
    let mut t_anda = false;
    let mut p_anda = false;
    let (centro, zoom, t, p, alvo) = match (area, cena) {
        (79, Entrada) => {
            let (t, p) = if acao == Some(A::Reunir) {
                t_anda = true;
                p_anda = true;
                (
                    A::entre((365., 281.), (393.46, 224.698), q / 15.),
                    A::entre((461., 293.), (448., 257.), q / 15.),
                )
            } else if i >= 4 {
                ((393.46, 224.698), (448., 257.))
            } else {
                ((366., 256.), (447., 289.))
            };
            let ator = mov.map_or((266.498, 245.049), |m| m.1);
            let ang = mov.map_or_else(|| olhar(ator, t), |m| m.2);
            elenco.push((132, ator, ang, false, 0.));
            let centro = if acao == Some(A::Entrada) {
                A::entre((269., 266.), (345., 266.), q / 28.)
            } else {
                (325., 265.)
            };
            (centro, 2.55, t, p, ator)
        }
        (82, Portao | Regresso | Mestre) => {
            let mut t = (147., 168.);
            let mut p = (98., 144.);
            if acao == Some(A::Recuar) {
                t = A::entre(t, (211.685, 157.786), q / 16.);
                t_anda = true;
            }
            if acao == Some(A::Aproximar) {
                p = A::entre((89., 191.), p, q / 10.);
                p_anda = true;
            }
            let mut guarda = if j.f.campanha.flag(187) {
                (168.617, 94.611)
            } else {
                (212.962, 85.048)
            };
            let mut chefe = if cena == Mestre {
                (168.617, 94.611)
            } else if i == 10 {
                (267.972, 338.71)
            } else {
                (264.856, 166.431)
            };
            if let Some((id, pos, _, _)) = mov {
                if id == 124 {
                    chefe = pos;
                } else {
                    guarda = pos;
                }
            }
            let segue_mestre =
                cena == Mestre || (cena == Regresso && matches!(i,10..=17|19..=20|24..=25));
            let alvo = if segue_mestre { chefe } else { guarda };
            if cena != Mestre && !(cena == Regresso && i >= 24) {
                let ang = if let Some((132, _, ang, _)) = mov {
                    ang
                } else {
                    olhar(guarda, if segue_mestre { chefe } else { t })
                };
                elenco.push((132, guarda, ang, false, 0.));
            }
            if cena == Mestre || (cena == Regresso && i >= 10) {
                let ang = if i == 10 && cena == Regresso {
                    // 233936. O mestre entra virado para a câmera. Depois
                    // da fala, ele se volta para o grupo na trilha.
                    let f = (q / 8.).min(1.);
                    -0.90 + (-3.13074 + 0.90) * f
                } else {
                    olhar(chefe, if acao == Some(A::Recrutar) { guarda } else { t })
                };
                elenco.push((124, chefe, ang, false, 0.));
            }
            // A distância até a entrada do mestre excede a altura útil do
            // mapa com a caixa de texto. Acompanhar sua marcha preserva o
            // ponto de partida e os 80 ciclos até o grupo.
            let (centro, zoom) = if cena == Regresso && i == 10 {
                let f = (q / 80.).clamp(0., 1.);
                let suavizado = f * f * (3. - 2. * f);
                (
                    A::entre((268., 349.), (187., 170.), suavizado),
                    3.34 - 0.82 * suavizado,
                )
            } else if acao == Some(A::Recrutar) {
                ((187., 170. + q * 0.8), 2.52)
            } else {
                ((187., 170.), 2.52)
            };
            (centro, zoom, t, p, alvo)
        }
        (83, Tempo) => (
            (jogador.0, jogador.1 + 26.),
            2.7,
            jogador,
            apoio,
            (jogador.0 + 100., jogador.1 - 60.),
        ),
        (86, Meteoro) => {
            let t = (92., 164.);
            let mut p = (232., 172.);
            if acao == Some(A::Romper) {
                p = A::entre(p, (208., 145.), q / 12.);
                p_anda = q < 12.;
            }
            if i == 23 {
                p = (208., 145.);
            }
            let alvo = mov.map_or((154.755, 117.689), |m| m.1);
            if i != 21 {
                elenco.push((113, alvo, mov.map_or(-0.16, |m| m.2), false, 0.));
            }
            ((171., 169. + (alvo.1 - 117.689) * 0.45), 2.65, t, p, alvo)
        }
        _ => return None,
    };
    elenco.push((
        0,
        t,
        if t_anda {
            olhar(
                t,
                if acao == Some(A::Recuar) {
                    (211.685, 157.786)
                } else {
                    (393.46, 224.698)
                },
            )
        } else {
            olhar(t, alvo)
        },
        t_anda,
        0.,
    ));
    elenco.push((j.f.amigo, p, olhar(p, alvo), p_anda, 0.));
    Some((centro, zoom, elenco))
}

pub fn pose_koda(j: &crate::jogo::Jogo, id: u32) -> Option<(u8, f32)> {
    use AcaoKoda as A;
    use CenaBosque::*;
    let (cena, i) = j.f.campanha.fala_bosque()?;
    let livre = j.pc.tempo_fala * 20.;
    if let Some(p) = j.pc.koda {
        if id == 0 {
            if let A::Gesto(gesto, _) = p.acao {
                return Some((gesto, p.q));
            }
        }
        if let Some((ator, _, _, anim)) = p.acao.ator(p.q) {
            if ator == id {
                return Some((anim, p.q));
            }
        }
        if id == 113 && p.acao == A::Examinar {
            return Some((29, if p.q < 25. { p.q } else { p.q - 25. }));
        }
        if id == 113 && p.acao == A::Despertar {
            return Some((29, p.q));
        }
    }
    if id == 0 {
        let (gesto, inicio) = match (cena, i) {
            (Entrada, 1) | (Portao, 1 | 2 | 11) => (19, 15.),
            (Entrada, 5) => (7, 15.),
            (Entrada, 14) | (Regresso, 14) => (16, 15.),
            (Tempo, 0) => (24, 20.),
            (Regresso, 8..=10) => (22, 0.),
            (Mestre, _) | (Regresso, 11..=13) => (23, 0.),
            (Regresso, 22..=23) => (19, 0.),
            (Meteoro, 2) => (5, 20.),
            (Meteoro, 3 | 4) => (16, 5.),
            (Meteoro, 15 | 16) => (19, 5.),
            _ => return None,
        };
        return Some((gesto, inicio + livre));
    }
    match (cena, id, i) {
        (Meteoro, 113, 0..=4 | 22 | 23) => Some((28, 2.)),
        (Meteoro, 113, 5) => Some((29, 10. + livre)),
        (_, 113 | 124 | 132, _) => Some((0, j.tempo * 20.)),
        _ => None,
    }
}

#[cfg(test)]
mod testes_koda {
    use super::AcaoKoda::*;
    #[test]
    fn koda_passos_e_esperas_nao_dependem_da_taxa_de_quadro() {
        for (acao, esperado) in [
            (Entrada, vec![16, 16, 16, 25]),
            (Saida, vec![16, 16]),
            (Permitir, vec![16]),
            (Mestre, vec![16, 21, 16, 21, 16, 21, 16, 16, 16, 21]),
            (Partir, vec![20, 20, 20]),
            (Recrutar, vec![16, 16, 16, 16, 16, 16, 24]),
            (Examinar, vec![16; 5]),
            (Despertar, vec![16]),
        ] {
            for hz in [10., 20., 30., 60., 120., 144.] {
                let mut q = 0.;
                let mut medido = vec![];
                while q + 0.0001 < acao.duracao() {
                    let novo = q + 20. / hz;
                    acao.efeitos(q, novo, |id| medido.push(id));
                    q = novo;
                }
                assert_eq!(medido, esperado, "{acao:?} a {hz}");
            }
        }
    }

    #[test]
    fn koda_ordens_repetidas_conservam_o_destino() {
        for (acao, chegada) in [(Saida, 17.), (Recrutar, 57.), (Partir, 51.)] {
            let fim = acao.ator(chegada).unwrap().1;
            assert_eq!(acao.ator(acao.duracao()).unwrap().1, fim);
            assert_ne!(acao.ator(chegada - 1.).unwrap().1, fim);
        }
        assert_eq!(Partir.ator(10.).unwrap().1, (154.755, 117.689));
        assert_eq!(Partir.ator(30.).unwrap().1, (172.636, 199.846));
    }
}
