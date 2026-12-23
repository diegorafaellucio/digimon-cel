// BETL03 299692 e BETL04 303750. As ordens de marcha não acionam
// as saídas do jogador. Distâncias projetadas dos clipes EKAB e EKUW.
#[derive(Clone, Copy, Debug)]
pub enum MovimentoBesouro {
    Gesto(f32),
    Corrida(usize, f32),
}
impl MovimentoBesouro {
    fn posicao(area: usize, q: f32) -> Pe {
        let pontos: &[(f32, f32, f32)] = if area == 107 {
            &[
                (0., 69.165, 258.807),
                (5., 77., 279.27),
                (10., 89., 301.35),
                (15., 100., 325.25),
                (20., 104., 351.2),
                (25., 108., 379.48),
                (30., 115.77, 410.41),
                (35., 126.21, 444.4),
                (38., 134.257, 470.565),
            ]
        } else {
            &[
                (0., 262.934, 115.025),
                (20., 312.52, 152.48),
                (40., 374.46, 199.27),
                (60., 454.02, 259.38),
                (80., 560., 339.44),
                (87., 606.51, 374.58),
            ]
        };
        let q = q.clamp(0., pontos.last().unwrap().0);
        let i = pontos.partition_point(|p| p.0 < q).max(1);
        let (a, x, y) = pontos[i - 1];
        let (b, u, v) = pontos[i];
        let f = (q - a) / (b - a);
        // Só o desenho se afasta da placa e do supino. A posição da
        // interação e o mapa de colisão continuam sendo os do disco.
        let dy = if area == 107 {
            0.
        } else {
            15. + 10. * (q / 46.).min(1.) - 25. * ((q - 63.) / 24.).clamp(0., 1.)
        };
        (x + (u - x) * f, y + (v - y) * f + dy)
    }
}

pub fn pausa_besouro(j: &crate::jogo::Jogo) -> bool {
    use MovimentoBesouro::*;
    matches!(j.pc.besouro, Some(Corrida(..)))
        || matches!(j.pc.besouro,Some(Gesto(q)) if q+0.001<15.)
}
pub fn animar_besouro(
    j: &mut crate::jogo::Jogo,
    k: crate::janela::Teclas,
    dt: f32,
    s: &mut crate::som::Som,
) -> bool {
    use crate::janela::{CLICK, OK, VOLTAR};
    use MovimentoBesouro::*;
    let avancar = k.nova(OK | VOLTAR | CLICK);
    let passo = dt.max(0.) * 20.;
    if let Some(Corrida(area, antes)) = j.pc.besouro {
        let q = antes + passo;
        let chegada = if area == 107 { 38. } else { 87. };
        for n in 1..=8 {
            let t = (10 * n) as f32;
            if t < chegada && antes + 0.001 < t && q + 0.001 >= t {
                s.efeito(10);
            }
        }
        if q + 0.001 >= chegada.max(60.) {
            j.pc.besouro = None;
            s.efeito(19);
            crate::original::continuacao(j);
        } else {
            j.pc.besouro = Some(Corrida(area, q));
        }
        return true;
    }
    if let Some(Gesto(antes)) = j.pc.besouro {
        let q = (antes + passo).min(60.);
        j.pc.besouro = Some(Gesto(q));
        if antes + 0.001 < 15. {
            if q + 0.001 >= 15. {
                crate::original::continuacao(j);
            }
            return true;
        }
        if avancar {
            j.pc.besouro = None;
        }
        return false;
    }
    let c = &j.f.campanha;
    if !avancar {
        return false;
    }
    let Some((area @ (107 | 108), Some(_))) = c.despedida else {
        return false;
    };
    if area == 108 && c.falas.len() == 4 && c.falas.back().is_some_and(|(a, _)| *a == 255) {
        j.pc.besouro = Some(Gesto(0.));
        return true;
    }
    if c.falas.len() == 1 && c.falas.front().is_some_and(|(a, _)| *a == 255) {
        j.pc.besouro = Some(Corrida(area, 0.));
        s.efeito(10);
        return true;
    }
    false
}

// Em cada academia só o primeiro dos três atores fala sobre mudar-se.
// Os colegas continuam no cenário nas suas posições normais.
pub fn ator_besouro(j: &crate::jogo::Jogo, area: usize) -> Option<Pe> {
    if !matches!(area, 107 | 108)
        || !j.f.original
        || j.modo != crate::jogo::Modo::Conversa
        || j.f.campanha.despedida?.0 != area
    {
        return None;
    }
    Some(dados().lago.atores[if area == 107 { 0 } else { 3 }].p)
}

pub fn quadro_besouro(
    j: &crate::jogo::Jogo,
    area: usize,
) -> Option<(Pe, f32, Vec<(u32, Pe, f32, bool, f32)>)> {
    ator_besouro(j, area)?;
    let (_, ator) = j.f.campanha.despedida?;
    let (centro, treinador, parceiro) = if area == 107 {
        ((180., 276.), (137., 247.), (198., 270.))
    } else {
        ((346., 178.), (254., 213.), (181., 180.))
    };
    let q = if let Some(MovimentoBesouro::Corrida(_, q)) = j.pc.besouro {
        q
    } else {
        0.
    };
    let pos = MovimentoBesouro::posicao(area, q);
    let foco = MovimentoBesouro::posicao(area, (q / 20.).floor().min(3.) * 20.);
    let olhar = |a: Pe, b: Pe| (b.0 - a.0).atan2((b.1 - a.1) / 0.6);
    let mut atores = vec![
        (0, treinador, olhar(treinador, foco), false, 0.),
        (j.f.amigo, parceiro, olhar(parceiro, foco), false, 0.),
    ];
    if let Some(id) = ator {
        let ang = if matches!(j.pc.besouro, Some(MovimentoBesouro::Corrida(..))) {
            if area == 107 {
                0.182385
            } else {
                0.671211
            }
        } else {
            olhar(pos, treinador)
        };
        atores.push((id, pos, ang, false, 0.));
    }
    Some((centro, 2.75, atores))
}
pub fn gesto_besouro(j: &crate::jogo::Jogo, area: usize, id: u32, pe: Pe) -> Option<(u8, f32)> {
    if !matches!((area, id), (107, 141) | (108, 169)) {
        return None;
    }
    let q = match j.pc.besouro {
        Some(MovimentoBesouro::Corrida(_, q)) => q,
        _ => 0.,
    };
    if pe != MovimentoBesouro::posicao(area, q) {
        return None;
    }
    if matches!(j.pc.besouro, Some(MovimentoBesouro::Corrida(..))) {
        if area == 107 && q >= 38. {
            Some((0, q - 38.))
        } else {
            Some((4, q))
        }
    } else {
        Some((0, j.tempo * 20.))
    }
}
