// FRZL15/7 e FRZL14/5,6. Todos os tempos são ciclos a 20 Hz.
// A marcha usa XZ original até projetar no plano do cenário.
fn alvo_mojyamon(posto: usize) -> (Pe, Pe, f32) {
    match posto {
        0 => ((733., -1881.), (-1300., -1351.), 20.),
        1 => ((2012., -3381.), (1931., -1543.), 10.),
        _ => ((392., -2355.), (-1605., -856.), 10.),
    }
}

fn tela_mojyamon(posto: usize, (x, z): Pe) -> Pe {
    if posto == 0 {
        let (u, v, w) = (x + 4054., 650., z + 432.);
        let k = 772. / (0.99763855 * u + 0.06070099 * v - 0.03213582 * w);
        (
            384. + k * (-0.03219518 * u - 0.9994816 * w),
            128. + k * (-0.06066952 * u + 0.99815599 * v + 0.00195428 * w),
        )
    } else {
        let (u, v, w) = (x + 1432., 6018., z + 6018.);
        let k = 1081. / (0.2648849 * u + 0.77554476 * v + 0.57303256 * w);
        (
            448. + k * (0.90771312 * u - 0.41959134 * w),
            256. + k * (-0.32541186 * u + 0.63129258 * v - 0.70397216 * w),
        )
    }
}

fn passo_mojyamon(posto: usize, q: f32) -> (Pe, f32, bool) {
    let (inicio, fim, periodo) = alvo_mojyamon(posto);
    let vezes = (q / periodo).floor().min(60. / periodo);
    let u = q - vezes * periodo;
    let d =
        vezes * crate::atores::avanco_corrida(170, periodo) + crate::atores::avanco_corrida(170, u);
    let dist = (fim.0 - inicio.0).hypot(fim.1 - inicio.1);
    let p = interpolar_gc(inicio, fim, d / dist);
    (tela_mojyamon(posto, p), u, d < dist)
}

// Após as esperas de 3 × 20 ou 6 × 10, 074A/054A/064A aguarda
// o último trecho. Só o feirante do oeste ainda não chegou.
pub(crate) fn duracao_mojyamon(posto: usize) -> f32 {
    if posto == 2 {
        65.
    } else {
        60.
    }
}

pub(crate) fn sons_mojyamon(posto: usize, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    let fim = duracao_mojyamon(posto);
    let ate = ate.min(fim);
    // Notas 272 do clipe #4 nos quadros 3 e 10, período de 14.
    for n in (de as u16 + 1)..=ate as u16 {
        let (_, u, anda) = passo_mojyamon(posto, n as f32);
        if anda && matches!((u as u16) % 14, 3 | 10) {
            tocar(10);
        }
    }
    if de < fim && ate >= fim {
        tocar(12);
    }
}

fn marcas_posto_mojyamon(anim: u8, de: f32, ate: f32, tocar: &mut dyn FnMut(u8)) {
    // 2xxx do MMD delimita a volta. As notas no último quadro são
    // disparadas na borda, antes de retornar ao início do trecho.
    let (inicio, fim) = match anim {
        30 => (5, 39),
        31 => (4, 54),
        _ => return,
    };
    for n in de.max(0.) as u32 + 1..=ate.max(0.) as u32 {
        let q = if n <= fim {
            n
        } else {
            inicio + 1 + (n - fim - 1) % (fim - inicio)
        };
        if matches!(q, 13 | 19 | 24 | 30 | 36)
            || (anim == 30 && q == 39)
            || (anim == 31 && matches!(q, 40 | 54))
        {
            tocar(10);
        }
    }
}

fn local_mojyamon(e: EventoGelo) -> Option<usize> {
    use EventoGelo::*;
    match e {
        Saudacao { posto }
        | Colecionador { posto }
        | Trocas { posto, .. }
        | Confirmar { posto, .. }
        | Recibo { posto }
        | Despedida { posto, .. }
        | Anuncio { posto } => Some(posto),
        _ => None,
    }
}

pub(crate) fn sons_posto_mojyamon(
    j: &crate::jogo::Jogo,
    de: f32,
    ate: f32,
    tocar: &mut dyn FnMut(u8),
) {
    if j.pc.saida_mojyamon.is_some() || matches!(j.pc.inverno, EventoGelo::Anuncio { .. }) {
        return;
    }
    let Some(posto) = local_mojyamon(j.pc.inverno) else {
        return;
    };
    let p = dados().inverno.trocas[posto].ator.p;
    if let Some(clip) = gesto_mojyamon(&j.f.campanha, p) {
        marcas_posto_mojyamon(clip, de, ate, tocar);
    }
}

pub(crate) fn plano_mojyamon(
    j: &crate::jogo::Jogo,
    area: usize,
    t: Pe,
    _p: Pe,
) -> Option<PlanoCanion> {
    if !j.f.original || j.modo != crate::jogo::Modo::Conversa {
        return None;
    }
    let posto = local_mojyamon(j.pc.inverno)?;
    let m = &dados().inverno.trocas[posto];
    if area != m.ator.area {
        return None;
    }
    let anim = gesto_mojyamon(&j.f.campanha, m.ator.p).unwrap_or(0);
    let painel = matches!(
        j.pc.inverno,
        EventoGelo::Trocas { .. } | EventoGelo::Confirmar { .. }
    );
    let anuncio = matches!(j.pc.inverno, EventoGelo::Anuncio { .. });
    Some(compor_mojyamon(
        posto,
        j.f.amigo,
        t,
        anim,
        j.pc.exibicao * 20.,
        painel,
        anuncio,
        j.pc.saida_mojyamon,
    ))
}

fn compor_mojyamon(
    posto: usize,
    id: u32,
    _t: Pe,
    anim: u8,
    tempo: f32,
    painel: bool,
    anuncio: bool,
    saida: Option<f32>,
) -> PlanoCanion {
    let (inicio, fim, _) = alvo_mojyamon(posto);
    let vitrine = tela_mojyamon(posto, inicio);
    // O painel de escolha termina em x=914. A câmera recua para descobrir
    // o comerciante à direita e volta ao conjunto ao fechar o painel.
    let (fd, fc, centro, normal) = match posto {
        0 => ((543., 201.), (668., 190.), (595., 192.), 4.7),
        1 => ((712., 397.), (804., 349.), (737., 384.), 3.5),
        _ => ((411., 379.), (337., 411.), (397., 405.), 3.82),
    };
    let q = saida.unwrap_or(0.).clamp(0., duracao_mojyamon(posto));
    let (pe, u, anda) = if anuncio {
        (tela_mojyamon(posto, fim), 0., false)
    } else {
        passo_mojyamon(posto, q)
    };
    // A lista lateral cobre a dupla. Ficam em cena apenas o feirante e o tapete.
    let mut atores = if painel {
        Vec::new()
    } else {
        vec![
            AtorCanion::novo(0, fd, olhar_gc(fd, pe)).pose(0, tempo),
            AtorCanion::novo(id, fc, olhar_gc(fc, pe)).pose(0, tempo),
        ]
    };
    if !anuncio && q < duracao_mojyamon(posto) {
        let (clipe, quadro, ang) = if saida.is_none() {
            (anim, tempo, olhar_gc(pe, fd).clamp(-1.12, 1.12))
        } else {
            let a = olhar_gc(vitrine, tela_mojyamon(posto, fim));
            if anda {
                (4, u, a)
            } else {
                (0, q, a)
            }
        };
        atores.push(AtorCanion::novo(170, pe, ang).pose(clipe, quadro));
    }
    let (centro, zoom) = if painel {
        let z = if posto == 0 { 4.7 } else { 4.62 };
        ((vitrine.0 - 448. / z, vitrine.1), z)
    } else {
        let alvo = match posto {
            0 => (centro.0 + 15., 216.),
            1 => (664., 296.),
            _ => (280., 353.),
        };
        let s = (q / 38.).min(1.);
        let s = s * s * (3. - 2. * s);
        (
            interpolar_gc(centro, alvo, s),
            normal
                + (match posto {
                    0 => 3.45,
                    1 => 2.69,
                    _ => 2.92,
                } - normal)
                    * s,
        )
    };
    PlanoCanion {
        centro,
        zoom,
        atores,
    }
}

#[cfg(test)]
mod testes_palco_mojyamon {
    use super::*;
    #[test]
    fn mojyamon_tres_trajetos_e_discursos() {
        let perto = |a: Pe, b: Pe| (a.0 - b.0).hypot(a.1 - b.1) < 0.004;
        for (posto, origem, alvo, chegada, fim) in [
            (0, (589.497, 184.458), (611.465, 259.547), 51., 60.),
            (1, (755.915, 381.323), (604.376, 196.706), 48., 60.),
            (2, (465.701, 349.483), (116.691, 287.593), 65., 65.),
        ] {
            assert_eq!(duracao_mojyamon(posto), fim);
            assert!(perto(passo_mojyamon(posto, 0.).0, origem));
            assert!(passo_mojyamon(posto, chegada - 1.).2);
            assert!(!passo_mojyamon(posto, chegada).2);
            assert!(perto(passo_mojyamon(posto, fim).0, alvo));
            let mut p = origem;
            for q in 0..=fim as u32 {
                let a = passo_mojyamon(posto, q as f32).0;
                assert!((a.0 - p.0).hypot(a.1 - p.1) < 19.);
                p = a;
            }
            for (q, n) in [(fim - 1., 3), (fim, 2)] {
                let plano = compor_mojyamon(posto, 5, origem, 31, 27., false, false, Some(q));
                assert_eq!(plano.atores.len(), n);
            }
            let sons = |passo: f32| {
                let mut v = vec![];
                let mut q = 0.;
                while q < fim + 1. {
                    sons_mojyamon(posto, q, q + passo, &mut |s| v.push(s));
                    q += passo;
                }
                v
            };
            let marcas = sons(0.33);
            assert_eq!(marcas, sons(83.));
            assert_eq!(marcas.last(), Some(&12));
            assert_eq!(marcas.iter().filter(|&&s| s == 12).count(), 1);
        }
    }

    #[test]
    fn mojyamon_gestos_com_introducao() {
        for (anim, n) in [(0, 0), (29, 0), (30, 12), (31, 14)] {
            let mut v = vec![];
            let fim = if anim == 30 { 73. } else { 104. };
            marcas_posto_mojyamon(anim, 0., fim, &mut |s| v.push(s));
            assert_eq!(v, vec![10; n]);
        }
    }
}
