// FRZL08/5. O segundo registro do MAP repete a mesma posição, mas o
// retorno usa outro destino de 054E. As poses são as do EGAR 144.
const GAR_PE: Pe = (429.452, 294.184);
fn duracao_garurumon(_j: &crate::jogo::Jogo, i: u8, entrada: bool) -> f32 {
    if entrada {
        return 0.;
    }
    match i {
        0 | 10 => 1., // espera 0067 antes do início do duelo
        6 => 70.,     // corrida e 0050 0AFD na primeira despedida
        9 => 4.,      // giro para o parceiro, 004C FCFD e FD4A
        14 => 40.,
        15 => 60.,
        16 => 10., // câmera no treinador
        _ => 0.,
    }
}
fn garurumon_gesto(i: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    // #16 é lançado de novo antes da promessa, no offset 263212.
    if !(2..=6).contains(&i) {
        return;
    }
    for q in [32., 40.] {
        if de < q && q <= ate {
            tocar(18);
        }
    }
}
fn sons_fala_garurumon(
    _j: &crate::jogo::Jogo,
    i: u8,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    garurumon_gesto(i, de, ate, tocar)
}
fn garurumon_marcas(i: u8, m: MovimentoGarurumon, ate: f32, tocar: &mut dyn FnMut(u8)) {
    if m.entrada || !matches!(i, 6 | 15) {
        return;
    }
    let fim = ate.min(m.fim);
    // 054E é reemitido a cada dez ciclos. As marcas q10 e q12 de
    // uma corrida livre não são alcançadas entre duas dessas emissões.
    let (dist, _, _) = garurumon_destino(i);
    for q in m.q as u32 + 1..=fim as u32 {
        if q < 60 && matches!(q % 10, 5 | 6) && garurumon_avanco(q as f32) < dist {
            tocar(26);
        }
        if i == 15 && q == 60 {
            tocar(12);
        } // 264254, banco 8, efeito 11
    }
}
fn sons_garurumon(
    _j: &crate::jogo::Jogo,
    i: u8,
    m: MovimentoGarurumon,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    garurumon_marcas(i, m, ate, tocar);
}

fn garurumon_mapa((x, z): Pe) -> Pe {
    let (x, z) = (x - 1138., z + 4842.);
    let d = 1081. / (-0.19839847 * x + 0.60916715 * 4070. + 0.76782383 * z);
    (
        448. + d * (0.96820089 * x + 0.25017403 * z),
        256. + d * (0.1523978 * x + 0.79304186 * 4070. - 0.58979617 * z),
    )
}
fn garurumon_destino(i: u8) -> (f32, Pe, Pe) {
    let inicio = (-201.0_f32, -98.0_f32);
    let alvo = if i == 6 {
        (-2050., -150.)
    } else {
        (-2000., -100.)
    };
    ((alvo.0 - inicio.0).hypot(alvo.1 - inicio.1), inicio, alvo)
}
fn garurumon_avanco(q: f32) -> f32 {
    let q = q.clamp(0., 60.);
    crate::atores::avanco_corrida(144, 10.) * (q / 10.).floor()
        + crate::atores::avanco_corrida(144, q % 10.)
}
fn garurumon_correr(i: u8, q: f32) -> AtorCanion {
    let (dist, origem, alvo) = garurumon_destino(i);
    let d = garurumon_avanco(q);
    let pe = garurumon_mapa(interpolar_gc(origem, alvo, d / dist));
    let f = AtorCanion::novo(144, pe, olhar_gc(GAR_PE, garurumon_mapa(alvo)));
    if d >= dist {
        f.pose(0, q)
    } else {
        f.pose(4, q % 10.)
    }
}
fn plano_garurumon(j: &crate::jogo::Jogo, i: u8, t: Pe, p: Pe) -> PlanoCanion {
    palco_garurumon(
        j.f.amigo,
        i,
        j.pc.origem_garurumon.unwrap_or((t, p)),
        j.pc.cena_garurumon,
        j.pc.tempo_fala.max(0.) * 20.,
    )
}
fn palco_garurumon(
    id: u32,
    i: u8,
    (t, p): (Pe, Pe),
    m: Option<MovimentoGarurumon>,
    fala: f32,
) -> PlanoCanion {
    let saida = m.is_some_and(|m| !m.entrada);
    let q = m.map_or(0., |m| m.q.max(0.).min(m.fim));
    let tempo = fala + q;
    let correndo = saida && matches!(i, 6 | 15);
    let oculto = i >= 16 || (correndo && q >= 60.);
    // Dar espaço ao focinho e às caudas. A câmera ajusta o enquadramento
    // sem modificar a posição guardada da dupla no terreno.
    let lado = if t.0 < GAR_PE.0 { -1. } else { 1. };
    let porte = crate::portes::raio(id);
    let fd = (
        GAR_PE.0 + lado * ((t.0 - GAR_PE.0).abs().clamp(62., 86.)),
        if lado < 0. {
            GAR_PE.1 + 44.
        } else {
            t.1.clamp(GAR_PE.1 + 9., GAR_PE.1 + 24.)
        },
    );
    let fc = (
        fd.0 + lado * ((p.0 - t.0).abs().max(porte * 1.3 + 18.).clamp(50., 111.)),
        if lado < 0. {
            GAR_PE.1 + porte.clamp(22., 54.) + 27.
        } else {
            p.1.clamp(GAR_PE.1 - 23., GAR_PE.1 - 8.)
        },
    );
    let rival = if correndo {
        garurumon_correr(i, q)
    } else {
        AtorCanion::novo(144, GAR_PE, olhar_gc(GAR_PE, fd)).pose(0, tempo)
    };
    let alvo = if i >= 16 {
        garurumon_mapa(garurumon_destino(15).2)
    } else {
        rival.pe
    };
    let mut olhar = olhar_gc(fd, alvo);
    if i == 10 || (i == 9 && saida) {
        let b = olhar_gc(fd, fc);
        let delta = (b - olhar).sin().atan2((b - olhar).cos());
        olhar += delta * if i == 10 { 1. } else { (q * 0.25).min(1.) };
    }
    let (gesto, ciclo) = match i {
        2..=6 => (16, tempo.min(50.)),
        10 => (20, tempo.min(6.)),
        14 if saida => (19, q),
        15 => (19, 40. + tempo),
        _ => (0, tempo),
    };
    let mut atores = vec![
        AtorCanion::novo(0, fd, olhar).pose(gesto, ciclo),
        AtorCanion::novo(id, fc, olhar_gc(fc, alvo)).pose(0, tempo),
    ];
    if !oculto {
        atores.push(rival);
    }
    let volta = if i == 6 {
        ((q - 60.) / 10.).clamp(0., 1.)
    } else if i == 16 {
        (q / 10.).min(1.)
    } else {
        0.
    };
    if volta > 0. {
        atores[0].pe = interpolar_gc(fd, t, volta);
        atores[1].pe = interpolar_gc(fc, p, volta);
    }
    let centro = ((GAR_PE.0 + fc.0) * 0.5, fd.1.max(fc.1) - 4.);
    let zoom = (1180. / ((fc.0 - GAR_PE.0).abs() + 110. + porte * 1.55))
        .clamp(2.9, if lado < 0. { 3.15 } else { 3.65 });
    PlanoCanion {
        centro: interpolar_gc(centro, t, volta),
        zoom: zoom + (3.1 - zoom) * volta,
        atores,
    }
}
#[cfg(test)]
mod testes_garurumon_palco {
    use super::*;
    fn movimento(i: u8, q: f32) -> MovimentoGarurumon {
        MovimentoGarurumon {
            entrada: false,
            q,
            fim: if i == 6 { 70. } else { 60. },
        }
    }
    #[test]
    fn garurumon_frzl08_duas_despedidas() {
        let perto = |a: Pe, b: Pe| (a.0 - b.0).hypot(a.1 - b.1) < 0.005;
        assert!(perto(garurumon_mapa((-201., -98.)), GAR_PE));
        let origem = ((480.64, 293.707), (551.64, 293.707));
        let quadro = |i, q| palco_garurumon(5, i, origem, Some(movimento(i, q)), 0.);
        for (i, fim) in [(6, (140.045, 251.897)), (15, (151.111, 248.408))] {
            let mut antes = GAR_PE;
            for q in 0..60 {
                let a = quadro(i, q as f32);
                let p = a.atores[2].pe;
                assert!(p.0 <= antes.0 + 0.01 && antes.0 - p.0 < 10.);
                antes = p;
            }
            assert!(perto(antes, fim));
            assert_eq!(quadro(i, 60.).atores.len(), 2);
        }
        assert_eq!(quadro(6, 70.).centro, origem.0);
        assert_eq!(quadro(16, 10.).centro, origem.0);
        assert!(perto(quadro(16, 10.).atores[1].pe, origem.1));
        let oposta = ((379.64, 293.707), (310.64, 293.707));
        for q in 0..60 {
            let a = palco_garurumon(5, 6, oposta, Some(movimento(6, q as f32)), 0.);
            assert!(a.atores[0].pe.1 - a.atores[2].pe.1 >= 43.);
            assert!(a.atores[1].pe.1 - a.atores[2].pe.1 >= 60.);
        }
        let fim = palco_garurumon(5, 6, oposta, Some(movimento(6, 70.)), 0.);
        assert!(perto(fim.atores[0].pe, oposta.0) && perto(fim.atores[1].pe, oposta.1));
        assert!((quadro(9, 4.).atores[0].angulo - quadro(10, 0.).atores[0].angulo).abs() < 0.001);
        assert_eq!(
            quadro(14, 40.).atores[0].clipe,
            quadro(15, 0.).atores[0].clipe
        );
    }
    #[test]
    fn garurumon_pulsos_nao_se_repetem() {
        let mut sons = vec![];
        for (i, de, ate) in [
            (2, 0., 6.),
            (3, 6., 32.),
            (4, 32., 39.),
            (5, 39., 50.),
            (6, 0., 50.),
        ] {
            garurumon_gesto(i, de, ate, &mut |s| sons.push(s));
        }
        assert_eq!(sons, [18, 18, 18, 18]);
        for i in [6, 15] {
            let efeitos = |passo: f32| {
                let mut m = movimento(i, 0.);
                let mut s = vec![];
                while m.q < m.fim {
                    let ate = (m.q + passo).min(m.fim);
                    garurumon_marcas(i, m, ate, &mut |n| s.push(n));
                    m.q = ate;
                }
                s
            };
            let s = efeitos(75.);
            assert_eq!(s, efeitos(0.31));
            assert_eq!(s.iter().filter(|&&n| n == 26).count(), 10);
            assert_eq!(s.contains(&12), i == 15);
        }
    }
}
