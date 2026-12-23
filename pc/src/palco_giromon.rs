// FACT08B, DG.SCN 448546..450478. FACT08A, DG.SCN 446478..447254.
// Tempos em amostras de 20 Hz. Nas duas salas há um único ator 5, EGIR 161.
const GIRO_REPOUSO: Pe = (291.345, 251.404);
const GIRO_FD: Pe = (309.579, 316.218);
const GIRO_FC: Pe = (371.229, 336.079);
const GIRO_CORRIDA: f32 = 27. + 37. + 20.;

// O gatilho 51 atravessa a passarela. O avanço de BOYS #3 é 50 por ciclo.
// A duração da ação não recebe os pés de partida, portanto a reação de FC
// usa o percurso de referência de 700 unidades até a fileira dianteira.
fn corrida_fc_giro(id: u32) -> u32 {
    (1..=60)
        .find(|q| crate::atores::avanco_corrida(id, *q as f32) >= 700.)
        .unwrap_or(16)
}

fn acao_giromon(cena: CenaFabrica, i: u8, entrada: bool, id: u32) -> Option<AcaoFabrica> {
    use CenaFabrica::{Pane, Restaurado};
    let duracao = match (cena, i, entrada) {
        (Pane, 0, true) => 5.,
        (Pane, 0, false) => 20. + 40.,
        (Pane, 1, false) => GIRO_CORRIDA + corrida_fc_giro(id).max(12) as f32 + 5. + 15.,
        (Pane, 2 | 4, false) | (Restaurado, 1 | 5, false) => 1.,
        (Pane, 3, false) => 53. + 37. + 20. + 5.,
        (Pane, 5, false) => 5. + 37.,
        (Pane, 6, false) => 18.,
        (Restaurado, 6, false) => 60.,
        (Pane | Restaurado, 7, false) => 10.,
        _ => return None,
    };
    Some(AcaoFabrica {
        duracao,
        sons: if matches!(cena, Pane) {
            sons_pane_giro
        } else {
            sons_saida_giro
        },
    })
}

fn sons_pane_giro(id: u32, i: u8, entrada: bool, q0: f32, q1: f32, tocar: &mut dyn FnMut(u8)) {
    if entrada || q1 <= q0 {
        return;
    }
    let inicio_golpe = match i {
        1 => 27,
        3 => 53,
        5 => 5,
        _ => u32::MAX,
    };
    // Percorrer as marcas cruzadas em ordem, mesmo se o quadro foi longo.
    // A primeira marca pertence a (0, q1] e não é repetida no próximo quadro.
    let corrida = if i == 1 { corrida_fc_giro(id) } else { 0 };
    for q in q0.max(0.) as u32..=q1 as u32 {
        let marca = (q as f32).max(0.001);
        if marca <= q0 || marca > q1 {
            continue;
        }
        if matches!((i, q), (0, 60) | (2 | 4, 0)) {
            tocar(74);
        }
        if q >= inicio_golpe {
            let u = q - inicio_golpe;
            if matches!((i, u), (1 | 3, 7) | (5, 13 | 31)) {
                tocar(75);
            }
            if u < 37 {
                if let Some(slot) = crate::atores::som_fatorial(161, 28, u) {
                    tocar(slot);
                }
            }
        }
        if i == 1 && q >= GIRO_CORRIDA as u32 {
            let u = q - GIRO_CORRIDA as u32;
            for (ator, clipe, fim) in [(0, 3, 12), (id, 4, corrida)] {
                if u < fim {
                    if let Some(slot) = crate::atores::som_fatorial(ator, clipe, u) {
                        tocar(slot);
                    }
                }
            }
        }
        if i == 6 && q < 18 {
            if let Some(slot) = crate::atores::som_fatorial(161, 43, q) {
                tocar(slot);
            }
        }
    }
}

fn sons_saida_giro(_id: u32, i: u8, entrada: bool, q0: f32, q1: f32, tocar: &mut dyn FnMut(u8)) {
    // EGIR #4 não marca passos. O anúncio 8/10 só vem após remover o ator.
    if !entrada {
        let (q, slot) = match i {
            1 | 5 => (0.001, 79),
            6 => (60., 12),
            _ => return,
        };
        if q0 < q && q <= q1 {
            tocar(slot);
        }
    }
}

// Objetos 425..427. Os cinco pontos de cada sequência vêm das ordens 71.
// O retorno é a projeção no fundo e a idade em ciclos do lampejo corrente.
pub fn faiscas_giromon(cena: CenaFabrica, i: u8, m: Option<MovimentoFabrica>) -> Option<(Pe, f32)> {
    let m = m?;
    if !matches!(cena, CenaFabrica::Pane) || m.entrada {
        return None;
    }
    let (inicio, pontos) = match i {
        1 => (
            27.,
            [
                (150., 180.),
                (195., 164.),
                (136., 139.),
                (167., 143.),
                (140., 188.),
            ],
        ),
        3 => (
            53.,
            [
                (424., 165.),
                (378., 164.),
                (397., 139.),
                (418., 189.),
                (376., 197.),
            ],
        ),
        5 => (
            5.,
            [
                (410., 198.),
                (429., 159.),
                (387., 134.),
                (356., 179.),
                (395., 164.),
            ],
        ),
        _ => return None,
    };
    let q = m.q - inicio - 7.;
    (0.0..30.0)
        .contains(&q)
        .then(|| (pontos[(q / 6.) as usize], q % 6.))
}

// A projeção é comum às duas variantes. Aplicar a distância da raiz no
// plano XZ da sala antes da projeção, inclusive na descida da passarela.
fn projetar_giro(x: f32, z: f32) -> Pe {
    let f = 929. / (-0.61631952 * x + 0.35703738 * z + 5315.097585);
    (
        320. + f * (0.50126844 * x + 0.86529183 * z - 1189.894659),
        384. + f * (0.60735508 * x - 0.35184423 * z - 1267.372227),
    )
}

fn ataque_giro(corte: u8, q: f32) -> AtorCanion {
    // Os alvos do MAP não mudam. Só a malha do primeiro apoio recua
    // (6,8) para a lâmina não atravessar o painel na amostra 27.
    let (origem, destino, dur, angulo, recuo): (Pe, Pe, f32, f32, Pe) = match corte {
        1 => ((1257., 479.), (708., 102.), 27., -2.01903, (0., 1.)),
        2 => ((708., 102.), (1392., 1228.), 53., 1.55078, (1., 0.)),
        _ => ((1392., 1228.), (1392., 1228.), 5., -0.64686, (0., 0.)),
    };
    let f = (q / dur).clamp(0., 1.);
    let (x, z) = interpolar_gc(origem, destino, f);
    let (u, v) = projetar_giro(x, z);
    let r = recuo.0 + (recuo.1 - recuo.0) * f;
    let ator = AtorCanion::novo(161, (u + 6. * r, v + 8. * r), angulo);
    if q < dur && corte != 3 {
        ator.pose(2, q)
    } else if (dur..dur + 37.).contains(&q) {
        ator.pose(28, q - dur)
    } else {
        ator
    }
}

fn retorno_giro(marcha: f32, queda: Option<f32>) -> AtorCanion {
    let f = (marcha / 31.).clamp(0., 1.);
    let pe = projetar_giro(1392. - f * 135., 1228. - f * 749.);
    let ator = AtorCanion::novo(161, pe, olhar_gc((428.249, 221.944), GIRO_REPOUSO));
    if f < 1. {
        ator.pose(2, marcha.max(0.))
    } else if let Some(u) = queda {
        ator.pose(43, u.clamp(0., 17.))
    } else {
        ator
    }
}

fn partir_giro(q: f32) -> AtorCanion {
    let n = (q / 20.).floor().clamp(0., 3.);
    let u = q - n * 20.;
    let d = n * crate::atores::avanco_corrida(161, 20.) + crate::atores::avanco_corrida(161, u);
    let f = (d / 1793f32.hypot(629.)).clamp(0., 1.);
    let pe = projetar_giro(1257. + f * 1793., 479. - f * 629.);
    let ator = AtorCanion::novo(161, pe, 0.16631);
    if f < 1. {
        ator.pose(4, u)
    } else {
        ator
    }
}

// Ao sair pelo eixo do corredor em FACT08A, preservar o ponto de interação.
// Se os pés da dupla estiverem justamente sobre o trilho da corrida, eles
// dão licença no desenho e retornam ao encerrar a mensagem de adesão.
fn abrir_caminho_giro(pe: Pe, outro: Pe, treinador: bool, f: f32) -> Pe {
    if !(235.0..=460.0).contains(&pe.1) {
        return pe;
    }
    let via = 291.345 + (pe.1 - 251.404) * 0.27977;
    let d = pe.0 - via;
    let espaco = if treinador { 41. } else { 62. };
    if d.abs() >= espaco {
        return pe;
    }
    let vizinho = outro.0 - (291.345 + (outro.1 - 251.404) * 0.27977);
    let esquerda = if (pe.1 - outro.1).abs() < 46. && vizinho.abs() < 41. {
        if d == vizinho {
            treinador
        } else {
            d < vizinho
        }
    } else {
        d < 0.
    };
    let x = via + if esquerda { -espaco } else { espaco };
    interpolar_gc(pe, (x, pe.1), f)
}

fn palco_restaurado_giro(i: u8, q: Option<f32>, t: Pe, p: Pe, id: u32) -> PlanoCanion {
    let volta = if i == 7 { q.unwrap_or(0.) / 10. } else { 0. };
    let partida = if i == 6 { q } else { None };
    let abrir = if i == 7 {
        1. - volta
    } else {
        partida.unwrap_or(0.) / 8.
    };
    let fd = abrir_caminho_giro(t, p, true, abrir);
    let fc = abrir_caminho_giro(p, t, false, abrir);
    let giro = match partida {
        Some(q) => partir_giro(q),
        None => AtorCanion::novo(161, GIRO_REPOUSO, olhar_gc(GIRO_REPOUSO, t)),
    };
    let mirada = if i == 7 { (377.464, 559.219) } else { giro.pe };
    let mut atores = vec![
        AtorCanion::novo(0, fd, olhar_gc(fd, mirada)),
        AtorCanion::novo(id, fc, olhar_gc(fc, mirada)),
    ];
    if i != 7 {
        atores.push(giro);
    }
    let sala = ((t.0 + p.0 + 291.345) / 3., t.1.max(p.1).max(251.404) - 16.);
    let corrida = partida.unwrap_or(0.);
    // Acompanhar a corrida, depois reenquadrar o treinador antes do anúncio.
    let seguir = (corrida / 35.).min(1.) * ((60. - corrida) / 19.).clamp(0., 1.);
    let centro = interpolar_gc(sala, (337., 440.), seguir);
    PlanoCanion {
        centro: interpolar_gc(centro, t, volta),
        zoom: 2.85 - 0.77 * seguir - 0.35 * volta,
        atores,
    }
}

#[allow(clippy::too_many_arguments)]
fn palco_giromon(
    j: &crate::jogo::Jogo,
    cena: CenaFabrica,
    i: u8,
    m: Option<MovimentoFabrica>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let saida = m.filter(|a| !a.entrada).map(|a| a.q);
    if matches!(cena, CenaFabrica::Restaurado) {
        return palco_restaurado_giro(i, saida, t, p, id);
    }
    let q = saida.unwrap_or(0.);
    let giro = match i {
        0 => AtorCanion::novo(161, GIRO_REPOUSO, -1.051),
        1 if saida.is_none() => AtorCanion::novo(161, GIRO_REPOUSO, -1.051),
        1 => ataque_giro(1, q),
        2 | 3 if i == 2 || saida.is_none() => ataque_giro(1, GIRO_CORRIDA),
        3 => ataque_giro(2, q),
        4 | 5 if i == 4 || saida.is_none() => ataque_giro(2, 110.),
        5 => ataque_giro(3, q),
        // A fala 6 começa junto à marcha de 450234. O controlador mantém
        // q da queda em zero até completar os 31 ciclos de aproximação.
        6 => retorno_giro(j.pc.tempo_fabrica, saida),
        _ => retorno_giro(31., Some(17.)),
    };
    let (mut fd, fc) = if i < 2 {
        let u = if i == 1 { q - GIRO_CORRIDA } else { -1. };
        let dur = corrida_fc_giro(id) as f32;
        let a = marcha_mar(0, t, GIRO_FD, u, 12., 3, giro.pe);
        let mut b = marcha_mar(id, p, GIRO_FC, u, dur, 4, giro.pe);
        if (0.0..dur).contains(&u) {
            let d = crate::atores::avanco_corrida(id, dur);
            if d > 0. {
                b.pe = interpolar_gc(p, GIRO_FC, crate::atores::avanco_corrida(id, u) / d);
            }
        }
        (a, b)
    } else {
        (
            AtorCanion::novo(0, GIRO_FD, olhar_gc(GIRO_FD, giro.pe)),
            AtorCanion::novo(id, GIRO_FC, olhar_gc(GIRO_FC, giro.pe)),
        )
    };
    if i == 1 {
        if let Some(a) = m {
            let gesto = q - (a.acao.duracao - 15.);
            if gesto >= 0. {
                fd = fd.pose(7, gesto);
            }
        }
    } else if i == 2 && saida.is_none() {
        fd = fd.pose(7, (15. + tempo).min(16.));
    }
    // Abrir com os pés em campo. A ordem 144F centra o primeiro plano no
    // painel. Reabrir o quadro durante a pausa de 20 antes da corrida.
    let perto = (294.530, 221.097);
    let geral = (311., 333.);
    let (centro, zoom) = match i {
        0 => {
            let f = (q / 20.).min(1.);
            let centro = ((t.0 + p.0 + 291.345) / 3., t.1.max(p.1) - 22.);
            (interpolar_gc(centro, perto, f), 2.1 + 0.65 * f)
        }
        1 => {
            let f = ((q - 64.) / 20.).clamp(0., 1.);
            (interpolar_gc(perto, geral, f), 2.75 - 0.55 * f)
        }
        7 => {
            let f = (q / 10.).min(1.);
            (interpolar_gc(geral, GIRO_FD, f), 2.20 + 0.30 * f)
        }
        _ => (geral, 2.20),
    };
    PlanoCanion {
        centro,
        zoom,
        atores: vec![fd, fc, giro],
    }
}

#[cfg(test)]
mod teste_palco_giro {
    use super::CenaFabrica::{Pane, Restaurado};
    use super::*;

    fn marcacoes(cena: CenaFabrica, i: u8, passo: f32) -> Vec<u8> {
        let a = acao_giromon(cena, i, false, 5).unwrap();
        let mut lista = Vec::new();
        let mut q = 0.;
        while q < a.duracao {
            let fim = (q + passo).min(a.duracao);
            (a.sons)(5, i, false, q, fim, &mut |s| lista.push(s));
            q = fim;
        }
        lista
    }

    #[test]
    fn fatorial_giromon_sons_por_intervalo() {
        for (cena, i, sons) in [
            (Pane, 0, vec![74]),
            (Pane, 1, vec![75, 34, 34, 34, 34, 18, 16, 18, 16]),
            (Pane, 2, vec![74]),
            (Pane, 3, vec![75, 34, 34, 34, 34]),
            (Pane, 4, vec![74]),
            (Pane, 5, vec![34, 75, 34, 34, 75, 34]),
            (Pane, 6, vec![7]),
            (Restaurado, 1, vec![79]),
            (Restaurado, 5, vec![79]),
            (Restaurado, 6, vec![12]),
        ] {
            assert_eq!(marcacoes(cena, i, 0.375), sons);
            assert_eq!(marcacoes(cena, i, 200.), sons);
        }
    }

    #[test]
    fn fatorial_giromon_faiscas_terminais() {
        for (i, q, p, fim) in [
            (1, 34., (150., 180.), (140., 188.)),
            (3, 60., (424., 165.), (376., 197.)),
            (5, 12., (410., 198.), (395., 164.)),
        ] {
            let acao = acao_giromon(Pane, i, false, 5).unwrap();
            let ver = |q| {
                faiscas_giromon(
                    Pane,
                    i,
                    Some(MovimentoFabrica {
                        q,
                        acao,
                        entrada: false,
                    }),
                )
            };
            assert_eq!(ver(q - 0.1), None);
            assert_eq!(ver(q), Some((p, 0.)));
            assert_eq!(ver(q + 29.), Some((fim, 5.)));
            assert_eq!(ver(q + 30.), None);
        }
    }

    #[test]
    fn fatorial_giromon_volta_queda_e_partida() {
        let perto = |a: Pe, b: Pe| (a.0 - b.0).hypot(a.1 - b.1) < 0.01;
        assert!(perto(ataque_giro(1, 27.).pe, (184.861, 226.949)));
        assert!(perto(ataque_giro(1, 64.).pe, ataque_giro(2, 0.).pe));
        assert!(perto(ataque_giro(2, 53.).pe, ataque_giro(3, 0.).pe));
        assert!(perto(ataque_giro(3, 42.).pe, retorno_giro(0., None).pe));
        assert_eq!(retorno_giro(24., Some(0.)).clipe, Some((2, 24.)));
        let queda = retorno_giro(31., Some(18.));
        assert!(perto(queda.pe, GIRO_REPOUSO));
        assert_eq!(queda.clipe, Some((43, 17.)));
        assert_eq!(partir_giro(20.).clipe, Some((4, 0.)));
        assert_eq!(partir_giro(40.).clipe, Some((4, 0.)));
        assert!(perto(partir_giro(41.).pe, (377.464, 559.219)));
        assert_eq!(partir_giro(41.).clipe, None);
        let a = palco_restaurado_giro(7, Some(10.), GIRO_FD, GIRO_FC, 5);
        assert_eq!(a.atores.len(), 2);
        assert!(perto(a.atores[0].pe, GIRO_FD));
        assert!(perto(a.atores[1].pe, GIRO_FC));
    }
}
