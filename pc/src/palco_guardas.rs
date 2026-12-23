// FACT04 e FACT06, seções 149 e 151 de DG.SCN. As marcações de página
// seguem o evento, inclusive nos saltos dos menus de Guardromon.
const POSTO_FATORIAL: Pe = (415.913, 142.699);
const VIGIAS_FATORIAL: [Pe; 2] = [(413.852, 136.134), (419.322, 169.681)];
const CENTRAL_FATORIAL: Pe = (236.626, 169.911);

fn acao_guardas(cena: CenaFabrica, i: u8, entrada: bool, _id: u32) -> Option<AcaoFabrica> {
    use CenaFabrica::*;
    // Para um som sem espera explícita, só exigir a passagem pelo início
    // da ação. Nenhuma pergunta de múltipla escolha consome a tecla aqui.
    let duracao = match (cena, i, entrada) {
        (Turno, 0, true) => 15.,
        (Turno, 0, false) => 35.,
        (Guarda(11 | 12), 0, true) | (Guarda(11), 12 | 14 | 17 | 19, true) => 0.001,
        (Guarda(11), 5, true) => 40., // 5 + 5 + 5 + 10 + 15
        (Guarda(11), 6, true) => 5.,
        (Guarda(11), 9, true) => 15.,
        (Andromon, 2 | 5, true) => 0.001,
        (Andromon, 4 | 11 | 43 | 49, true) => 20.,
        (Andromon, 9 | 13 | 22 | 41, true) => 15.,
        (Andromon, 39 | 64, true) => 10.,
        (Andromon, 58 | 60 | 63, true) => 5.,
        _ => return None,
    };
    Some(AcaoFabrica {
        duracao,
        sons: match cena {
            Andromon => sons_central_fatorial,
            Guarda(_) => sons_posto_fatorial,
            _ => |_, _, _, _, _, _| {},
        },
    })
}

fn sons_posto_fatorial(
    id: u32,
    i: u8,
    entrada: bool,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if !entrada {
        return;
    }
    if matches!(i, 0 | 6 | 12 | 14 | 17 | 19) && de < 0.001 && ate >= 0.001 {
        tocar(78);
    }
    if i == 5 {
        // 431016 e 431028. O segundo par de 0056 reinicia o clipe e
        // interrompe os efeitos que cairiam na segunda metade do primeiro.
        for inicio in [5., 10.] {
            for quadro in 0..5 {
                let instante = inicio + quadro as f32;
                if de < instante && instante <= ate {
                    if let Some(slot) = crate::atores::som_fatorial(id, 22, quadro) {
                        tocar(slot);
                    }
                }
            }
        }
    }
}

fn sons_central_fatorial(
    _id: u32,
    i: u8,
    entrada: bool,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if !entrada {
        return;
    }
    let (q, som) = match i {
        2 => (0.001, 12),    // 436514, anúncio
        4 | 43 => (20., 76), // 436704 e 440808, painel
        5 => (0.001, 77),    // 436730, dados
        _ => return,
    };
    if de < q && q <= ate {
        tocar(som);
    }
}

// BOYS #16 continua durante a página 9. Na 49, o 0056 de repouso
// encerra o mesmo clipe antes do texto, e portanto antes dos dois sons.
pub(crate) fn sons_leitura_guardas(
    cena: CenaFabrica,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if cena == CenaFabrica::Andromon && i == 9 {
        for q in [32, 40] {
            let instante = (q - 15) as f32;
            if de < instante && instante <= ate {
                if let Some(slot) = crate::atores::som_fatorial(0, 16, q) {
                    tocar(slot);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn palco_guardas(
    _j: &crate::jogo::Jogo,
    cena: CenaFabrica,
    i: u8,
    m: Option<MovimentoFabrica>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let entrada = m.filter(|a| a.entrada).map(|a| a.q);
    let saida = m.filter(|a| !a.entrada).map(|a| a.q);
    match cena {
        CenaFabrica::Turno => posto_vazio_fatorial(entrada, saida, tempo, t, p, id),
        CenaFabrica::Guarda(n) => posto_guardas_fatorial(n, i, entrada, tempo, t, p, id),
        CenaFabrica::Andromon => central_andromon_fatorial(i, entrada, tempo, t, p, id),
        _ => unreachable!("cena sem posto ou central"),
    }
}

// A posição de cada NPC é a do MAP. FD e FC não recebem marcha nesses
// eventos. Abrir espaço entre as silhuetas só na composição da conversa,
// sem transferir esses apoios ao passeio. O painel começa em y=502.
fn posto_vazio_fatorial(
    entrada: Option<f32>,
    saida: Option<f32>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let q = saida.unwrap_or(0.);
    let foco = if q <= 20. { q / 20. } else { (35. - q) / 15. };
    let fd = (t.0.clamp(149., 524.), t.1.clamp(145., 180.));
    let lado = if fd.0 < 238. {
        fd.0 + 90.
    } else {
        (fd.0 - 90.).min(334.)
    };
    // A espécie 26 chega a projetar 45 px diante dos pés.
    let y = if id == 26 {
        (fd.1 - 21.).max(125.)
    } else {
        p.1.clamp(149., fd.1.clamp(149., 161.))
    };
    let fc = (lado, y);
    let mut treinador = AtorCanion::novo(0, fd, olhar_gc(fd, POSTO_FATORIAL));
    if saida.is_none() {
        treinador = treinador.pose(24, entrada.unwrap_or(15. + tempo).min(30.));
    }
    let parceiro = AtorCanion::novo(id, fc, olhar_gc(fc, fd));
    // 144F, 0AEF, 004A, C84A espera no alvo. 0050, 0FFD volta a FD.
    // Não recriar os inimigos do turno seguinte durante o deslocamento.
    PlanoCanion {
        centro: interpolar_gc(fd, POSTO_FATORIAL, foco),
        zoom: 2.92,
        atores: vec![treinador, parceiro],
    }
}

fn posto_guardas_fatorial(
    n: u8,
    i: u8,
    entrada: Option<f32>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let [alto, baixo] = VIGIAS_FATORIAL;
    // Escalonar os dois vigias no desenho sem deslocar os pontos de interação.
    let baixo = (baixo.0 + 48., baixo.1);
    let alvo = if n == 11 { alto } else { baixo };
    let fd = (t.0.clamp(354., 362.), t.1.clamp(142., 164.));
    let fc = (
        fd.0 - 88.,
        if id == 26 {
            138.
        } else {
            p.1.clamp(150., 155.)
        },
    );
    let mut treinador = AtorCanion::novo(0, fd, olhar_gc(fd, alvo));
    let mut parceiro = AtorCanion::novo(id, fc, olhar_gc(fc, alvo));
    if n == 11 && i == 5 {
        let q = entrada.unwrap_or(40. + tempo);
        if q < 15. {
            treinador.angulo = olhar_gc(fd, fc);
            if q >= 5. {
                let fase = if q < 10. { q - 5. } else { q - 10. };
                treinador = treinador.pose(22, fase);
                parceiro = parceiro.pose(22, fase);
            }
        } else if q < 25. {
            // Após olhar de volta para 11, só FC recebe #0.
            treinador = treinador.pose(22, q - 10.);
        } else {
            treinador = treinador.pose(19, q - 25.);
        }
    } else if n == 11 && i == 9 {
        treinador = treinador.pose(25, entrada.unwrap_or(15. + tempo));
    }
    let g11 = if n == 11 {
        olhar_gc(alto, fd)
    } else {
        -1.57243
    };
    let g12 = if n == 12 {
        olhar_gc(baixo, fd)
    } else {
        -1.57253
    };
    PlanoCanion {
        centro: (337., 164.),
        zoom: if matches!(id, 12 | 21 | 26 | 59) {
            2.92
        } else {
            3.39
        },
        atores: vec![
            treinador,
            parceiro,
            AtorCanion::novo(92, alto, g11),
            AtorCanion::novo(92, baixo, g12),
        ],
    }
}

fn central_andromon_fatorial(
    i: u8,
    entrada: Option<f32>,
    tempo: f32,
    t: Pe,
    p: Pe,
    id: u32,
) -> PlanoCanion {
    let a = CENTRAL_FATORIAL;
    let fd = (t.0.clamp(280., 292.), t.1.clamp(198., 212.));
    let fc = (p.0.clamp(144., 152.), p.1.clamp(189., 195.));
    let mut treinador = AtorCanion::novo(0, fd, olhar_gc(fd, a));
    let parceiro = AtorCanion::novo(id, fc, olhar_gc(fc, a));
    // Os rumos são relativos aos eixos da sala. 054D 0800 mira a tela,
    // 054D 0000 torna a olhar a sala depois da leitura do arquivo.
    let angulo = match i {
        4..=10 | 43..=44 => -2.9202,
        11..=20 => 0.2214,
        _ => olhar_gc(a, fd),
    };
    let pose = match i {
        9 => Some((16, entrada.unwrap_or(15. + tempo))),
        13 => Some((25, entrada.unwrap_or(15. + tempo))),
        22 => Some((19, entrada.unwrap_or(15. + tempo))),
        39 => Some((7, entrada.unwrap_or(10. + tempo))),
        40 => Some((7, 25.)),
        41 => Some((7, entrada.unwrap_or(15. + tempo))),
        49 => entrada.map(|q| (16, q)),
        58 | 63 => Some((19, entrada.unwrap_or(5. + tempo))),
        59 => Some((19, 20.)),
        64 => Some((22, entrada.unwrap_or(10. + tempo))),
        _ => None,
    };
    if let Some((clipe, q)) = pose {
        treinador = treinador.pose(clipe, q);
    }
    PlanoCanion {
        centro: (224., 215.),
        zoom: if matches!(id, 12 | 21 | 26 | 59) {
            2.72
        } else {
            3.43
        },
        atores: vec![treinador, parceiro, AtorCanion::novo(160, a, angulo)],
    }
}

#[cfg(test)]
mod testes_palco_guardas {
    use super::*;
    use CenaFabrica::*;

    fn sons(c: CenaFabrica, i: u8, entrada: bool, id: u32, passo: f32) -> Vec<u8> {
        let a = acao_guardas(c, i, entrada, id).unwrap();
        let mut slots = Vec::new();
        let mut q = 0.;
        while q < a.duracao {
            let ate = (q + passo).min(a.duracao);
            (a.sons)(id, i, entrada, q, ate, &mut |s| slots.push(s));
            q = ate;
        }
        slots
    }

    #[test]
    fn posto_nao_confunde_guarda_com_turno_nem_consume_escolhas() {
        for entrada in [false, true] {
            for i in [11, 13, 18] {
                assert!(acao_guardas(Guarda(11), i, entrada, 5).is_none());
            }
            assert!(sons(Turno, 0, entrada, 5, 1.).is_empty());
        }
        for i in [0, 6, 12, 14, 17, 19] {
            assert_eq!(sons(Guarda(11), i, true, 5, 0.5), vec![78]);
        }
        assert_eq!(sons(Guarda(12), 0, true, 5, 0.5), vec![78]);
    }

    #[test]
    fn posto_repete_os_dois_gestos_e_reinicia_os_sons() {
        let quadro =
            |q| posto_guardas_fatorial(11, 5, Some(q), 0., (366.621, 136.795), (305., 147.), 1);
        for inicio in [5., 10.] {
            let a = quadro(inicio);
            assert_eq!(a.atores[0].clipe, Some((22, 0.)));
            assert_eq!(a.atores[1].clipe, Some((22, 0.)));
        }
        assert_eq!(quadro(15.).atores[1].clipe, None);
        assert_eq!(quadro(25.).atores[0].clipe, Some((19, 0.)));
        assert_eq!(quadro(40.).atores[0].clipe, Some((19, 15.)));
        for passo in [0.5, 4., 40.] {
            assert_eq!(sons(Guarda(11), 5, true, 1, passo), vec![36, 36]);
        }
    }

    #[test]
    fn posto_deserto_camera_vai_e_volta_em_35() {
        let t = (157.252, 173.971);
        let quadro = |q| posto_vazio_fatorial(None, Some(q), 0., t, (106., 162.), 5);
        assert_eq!(quadro(0.).atores.len(), 2);
        assert_eq!(quadro(0.).centro, t);
        for (q, alvo) in [(20., POSTO_FATORIAL), (35., t)] {
            let p = quadro(q).centro;
            assert!((p.0 - alvo.0).hypot(p.1 - alvo.1) < 0.001);
        }
    }

    #[test]
    fn central_opera_painel_e_respeita_leitura_interrompida() {
        let palco = |i| central_andromon_fatorial(i, None, 0., (232.255, 211.784), (231., 244.), 5);
        assert_eq!(palco(4).atores[2].angulo, -2.9202);
        assert_eq!(palco(11).atores[2].angulo, 0.2214);
        assert_eq!(palco(9).atores[0].clipe, Some((16, 15.)));
        assert!(palco(49).atores[0].clipe.is_none());
        assert_eq!(palco(41).atores[0].clipe, Some((7, 15.)));
        assert!(palco(42).atores[0].clipe.is_none());
        for (i, som) in [(2, 12), (4, 76), (5, 77), (43, 76)] {
            assert_eq!(sons(Andromon, i, true, 5, 1.), vec![som]);
        }
        let mut slots = Vec::new();
        for (i, de, ate) in [
            (49, 0., 50.),
            (9, 0., 16.99),
            (9, 16.99, 17.),
            (9, 17., 25.),
            (9, 25., 40.),
        ] {
            sons_leitura_guardas(Andromon, i, de, ate, &mut |s| slots.push(s));
        }
        assert_eq!(slots, vec![18, 18]);
    }
}
